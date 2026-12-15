//! HTML center menus with six-item pages and WASD navigation.
//!
//! # Controls
//!
//! W/S move through enabled items, including across pages; A/D change page.
//! A on the first page calls `on_back`, if present. Space selects and Ctrl closes.
//! Spectators also use E to select and R to close. Keys refer to their default binds.
//! Selecting an item leaves the menu open until its callback closes or replaces it.
//!
//! # Lifetime and ownership
//!
//! Opening freezes the current pawn; closing restores its previous movement type.
//! Disconnect, map end, and plugin unload clean up automatically. Replacing a menu
//! does not invoke `on_close`. Each player has at most one menu across all plugins.
//! The server administrator can enable the center HTML flicker workaround in `core.jsonc`.
//! Call from the game thread. Titles and items accept HTML;
//! escape untrusted text before embedding it. Navigation hints use the player's language.
//!
//! # Show a menu
//!
//! ```no_run
//! use source2rust_cs2::prelude::*;
//! fn show(player: &CCSPlayerController) {
//!     let menu = Menu::new("Example")
//!         .item("Select", |player, index| {
//!             console::print_to_chat(&player, format!("Selected item {index}"));
//!             menu::close(&player);
//!         })
//!         .item_disabled("Unavailable")
//!         .build();
//!     menu::open(player, menu);
//! }
//! ```

mod input;
mod render;
mod state;
mod tick;
mod types;

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::ffi::CString;
use std::mem::{self, ManuallyDrop};
use std::rc::Rc;

use source2rust_host::menus as host;
use source2rust_runtime::panic_guard;
use source2rust_sdk::players::Player;

use crate::schema::{enums::MoveType_t, wrappers::CBasePlayerPawn};
use crate::{CCSPlayerController, expect_api};
use state::MenuState;

pub use types::{Menu, MenuBackFn, MenuBuilder, MenuCloseFn, MenuItem, MenuSelectFn};

const ITEMS_PER_PAGE: usize = 6;
const DEBOUNCE_TICKS: u32 = 10;

struct ActiveMenu {
    id: u64,
    player: CCSPlayerController,
    pawn: CBasePlayerPawn,
    saved_move_type: MoveType_t,
    spectator: bool,
    state: MenuState,
    language: String,
    html: Rc<CString>,
}

#[derive(Default)]
struct Menus {
    active: BTreeMap<i32, ActiveMenu>,
    listeners: Vec<crate::listeners::ListenerHandle>,
    next_id: u64,
    closing_epoch: Option<u64>,
}

impl Menus {
    fn closing(&self) -> bool {
        self.closing_epoch == Some(source2rust_host::host_epoch())
    }
}

thread_local! {
    // A TLS destructor would keep the plugin mapped until the game thread exits on Linux.
    // shutdown() takes and drops the entire menu state while the host is still available.
    static MENUS: RefCell<ManuallyDrop<Menus>> = RefCell::new(ManuallyDrop::new(Menus::default()));
}

fn ensure_registered() {
    if MENUS.with_borrow(|menus| menus.listeners.is_empty()) {
        let handles = expect_api(
            host::register_listeners(tick::on_frame, on_map_end, on_disconnect),
            "menu::register",
        );
        MENUS.with_borrow_mut(|menus| menus.listeners = handles);
    }
}

fn unregister_if_empty() {
    let handles = MENUS.with_borrow_mut(|menus| {
        if menus.active.is_empty() {
            mem::take(&mut menus.listeners)
        } else {
            Vec::new()
        }
    });

    for handle in handles {
        handle.unregister();
    }
}

/// Opens a menu, replacing any active menu without calling its close callback.
#[track_caller]
pub fn open(player: &CCSPlayerController, menu: Menu) {
    expect_api(player.checked_slot(), "menu::open");

    if MENUS.with_borrow(|menus| menus.closing()) || !player.is_in_game() || player.is_fake_client() {
        return;
    }
    let Some(pawn) = player.current_pawn() else { return };

    if !expect_api(host::acquire(player.slot(), player.handle(), on_replaced), "menu::open") {
        return;
    }

    let opened = panic_guard::catch_or_default("menu::open", || {
        show_menu(player, &pawn, menu);
        true
    });

    if !opened {
        finish(player.slot(), None, false);
        expect_api(host::release(player.slot(), player.handle()), "menu::open cleanup");
        unregister_if_empty();
    }
}

fn show_menu(player: &CCSPlayerController, pawn: &CBasePlayerPawn, menu: Menu) {
    ensure_registered();
    let previous = MENUS.with_borrow_mut(|menus| menus.active.remove(&player.slot()));
    if let Some(previous) = previous {
        restore(&previous);
    }

    let saved_move_type = pawn.move_type();
    let spectator = player.team_num() == 1 || saved_move_type == MoveType_t::MOVETYPE_OBSERVER;
    let state = MenuState::new(menu, buttons(pawn));
    let language = player.client_language();
    let html = encode(render::render_html(&state, &language, spectator));

    MENUS.with_borrow_mut(|menus| {
        let id = menus.next_id.wrapping_add(1);
        menus.next_id = id;
        menus.active.insert(
            player.slot(),
            ActiveMenu {
                id,
                player: player.clone(),
                pawn: pawn.clone(),
                saved_move_type,
                spectator,
                state,
                language,
                html: Rc::clone(&html),
            },
        );
    });

    pawn.set_entity_move_type(MoveType_t::MOVETYPE_NONE);
    send(player.slot(), &html);
}

/// Closes the active menu for this player and releases its menu state.
pub fn close(player: &CCSPlayerController) {
    if is_open(player) {
        finish(player.slot(), None, true);
    }
}

/// Whether this player currently has an active framework menu.
pub fn is_open(player: &CCSPlayerController) -> bool {
    MENUS.with_borrow(|menus| {
        menus
            .active
            .get(&player.slot())
            .is_some_and(|menu| menu.player.handle() == player.handle())
    })
}

/// Closes menus owned by this plugin and invokes their close callbacks.
/// Menus cannot be reopened from callbacks during this cleanup.
pub fn close_all() {
    clear(false);
}

#[doc(hidden)]
pub fn shutdown() {
    clear(true);
}

fn clear(shutdown: bool) {
    let pending = MENUS.with_borrow_mut(|menus| {
        if menus.closing() {
            return None;
        }

        let pending = mem::take::<Menus>(menus);
        menus.next_id = pending.next_id;
        menus.closing_epoch = Some(source2rust_host::host_epoch());
        Some(pending)
    });
    let Some(pending) = pending else { return };

    for handle in pending.listeners {
        handle.unregister();
    }

    for menu in pending.active.into_values() {
        finish_menu(menu, true);
    }

    if !shutdown {
        MENUS.with_borrow_mut(|menus| menus.closing_epoch = None);
    }
}

fn finish(slot: i32, id: Option<u64>, notify: bool) {
    let menu = MENUS.with_borrow_mut(|menus| {
        if id.is_some_and(|id| menus.active.get(&slot).is_none_or(|menu| menu.id != id)) {
            return None;
        }
        menus.active.remove(&slot)
    });

    unregister_if_empty();
    if let Some(menu) = menu {
        finish_menu(menu, notify);
    }
}

fn finish_menu(menu: ActiveMenu, notify: bool) {
    expect_api(host::release(menu.player.slot(), menu.player.handle()), "menu::close");
    panic_guard::catch_or_ignore("menu restore movement", || restore(&menu));

    if menu.player.is_in_game() {
        panic_guard::catch_or_ignore("menu clear display", || {
            expect_api(
                source2rust_host::console::print_center_html_cstr(menu.player.slot(), c" ", 0),
                "menu::close",
            );
        });

        if notify && let Some(callback) = menu.state.menu.on_close {
            panic_guard::catch_or_ignore("menu on_close", || callback(menu.player));
        }
    }
}

fn restore(menu: &ActiveMenu) {
    restore_pawn(&menu.pawn, menu.saved_move_type);
}

fn restore_pawn(pawn: &CBasePlayerPawn, saved_move_type: MoveType_t) {
    // Restore this exact pawn only; never write a saved movement mode into a new occupant.
    if pawn.is_valid() && pawn.move_type() == MoveType_t::MOVETYPE_NONE {
        pawn.set_entity_move_type(saved_move_type);
    }
}

fn buttons(pawn: &CBasePlayerPawn) -> u64 {
    pawn.movement_services().buttons().button_states().get(0)
}

fn encode(html: String) -> Rc<CString> {
    Rc::new(CString::new(html).expect("menu text contains a NUL byte"))
}

fn send(slot: i32, html: &std::ffi::CStr) {
    expect_api(source2rust_host::console::print_center_html_cstr(slot, html, 1), "menu::display");
}

extern "C" fn on_replaced(slot: i32, controller: i32) {
    panic_guard::catch_or_ignore("menu replaced", || {
        if MENUS.with_borrow(|menus| menus.active.get(&slot).is_some_and(|menu| menu.player.handle() == controller)) {
            finish(slot, None, false);
        }
    });
}

extern "C" fn on_map_end() {
    panic_guard::catch_or_ignore("menu map end", close_all);
}

extern "C" fn on_disconnect(slot: i32, _: i32) {
    panic_guard::catch_or_ignore("menu disconnect", || finish(slot, None, false));
}
