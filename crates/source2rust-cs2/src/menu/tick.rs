use std::ffi::CStr;
use std::rc::Rc;

use smallvec::SmallVec;
use source2rust_runtime::panic_guard;
use source2rust_sdk::players::Player;

use super::{MENUS, buttons, encode, finish, input, render, restore_pawn, send};
use crate::schema::enums::MoveType_t;
use crate::{CCSPlayerController, engine};

pub(super) extern "C" fn on_frame(simulating: bool, _: bool, _: bool) {
    if !simulating {
        return;
    }

    panic_guard::catch_or_ignore("menu frame", tick);
}

fn tick() {
    let active: SmallVec<[(i32, u64); 16]> = MENUS.with_borrow(|menus| menus.active.iter().map(|(&slot, menu)| (slot, menu.id)).collect());

    // html_hud_fix sets m_bGameRestart during live rounds. Longer gaps cause visible flicker without it.
    let stable_hud = engine::get_game_rules().is_some_and(|rules| rules.try_game_restart().unwrap_or(false));
    let interval = if stable_hud { 16 } else { 2 };
    let phase = engine::get_game_tick_count() % interval;

    for (slot, id) in active {
        if !panic_guard::catch_or_default("menu tick", || {
            update(slot, id, slot % interval == phase);
            true
        }) {
            panic_guard::catch_or_ignore("menu tick cleanup", || finish(slot, Some(id), false));
        }
    }
}

fn update(slot: i32, id: u64, refresh: bool) {
    let Some((player, previous_pawn, saved_move_type, was_spectator)) = MENUS.with_borrow(|menus| {
        let menu = menus.active.get(&slot).filter(|menu| menu.id == id)?;
        Some((menu.player.clone(), menu.pawn.clone(), menu.saved_move_type, menu.spectator))
    }) else {
        return;
    };

    if !player.is_in_game() {
        finish(slot, Some(id), false);
        return;
    }

    let Some(pawn) = player.current_pawn() else {
        finish(slot, Some(id), true);
        return;
    };

    let changed_pawn = pawn != previous_pawn;
    let current_move_type = pawn.move_type();
    let effective_move_type = if !changed_pawn && current_move_type == MoveType_t::MOVETYPE_NONE {
        saved_move_type
    } else {
        current_move_type
    };
    let spectator = player.team_num() == 1 || effective_move_type == MoveType_t::MOVETYPE_OBSERVER;
    if spectator != was_spectator {
        finish(slot, Some(id), true);
        return;
    }

    if changed_pawn {
        restore_pawn(&previous_pawn, saved_move_type);
    }

    let update_pawn = changed_pawn || current_move_type != MoveType_t::MOVETYPE_NONE;
    let pressed_buttons = buttons(&pawn);
    let result = source2rust_host::players::with_client_language(slot, |language| {
        MENUS.with_borrow_mut(|menus| {
            let menu = menus.active.get_mut(&slot).filter(|menu| menu.id == id)?;

            if update_pawn {
                menu.pawn = pawn.clone();
                menu.saved_move_type = current_move_type;
                if changed_pawn {
                    menu.state.prev_buttons = pressed_buttons;
                }
            }

            let before = (menu.state.page, menu.state.cursor);
            let action = menu.state.poll_buttons(pressed_buttons, spectator);

            if before != (menu.state.page, menu.state.cursor) || menu.language != language {
                menu.html = encode(render::render_html(&menu.state, language, spectator));
                language.clone_into(&mut menu.language);
            } else if !refresh && !update_pawn && matches!(action, input::Action::None) {
                return None;
            }

            Some((action, Rc::clone(&menu.html)))
        })
    });
    let Some((action, html)) = crate::expect_api(result, "menu::language") else {
        return;
    };

    if current_move_type != MoveType_t::MOVETYPE_NONE {
        pawn.set_entity_move_type(MoveType_t::MOVETYPE_NONE);
    }

    dispatch(slot, id, player, action, &html);
}

fn dispatch(slot: i32, id: u64, player: CCSPlayerController, action: input::Action, html: &CStr) {
    match action {
        input::Action::None => send(slot, html),
        input::Action::Select { callback, index } => {
            callback(player, index);

            let current = MENUS.with_borrow(|menus| {
                menus
                    .active
                    .get(&slot)
                    .filter(|menu| menu.id == id)
                    .map(|menu| Rc::clone(&menu.html))
            });
            if let Some(html) = current {
                send(slot, &html);
            }
        }
        input::Action::Exit => finish(slot, Some(id), true),
        input::Action::Back { callback } => {
            finish(slot, Some(id), false);
            callback(player);
        }
    }
}
