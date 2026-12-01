use super::state::MenuState;
use super::types::{MenuBackFn, MenuSelectFn};
use super::{DEBOUNCE_TICKS, ITEMS_PER_PAGE};
use crate::schema::enums::InputBitMask_t;

pub(super) enum Action {
    None,
    Select { callback: MenuSelectFn, index: usize },
    Exit,
    Back { callback: MenuBackFn },
}

impl MenuState {
    pub(super) fn poll_buttons(&mut self, buttons: u64, spectator: bool) -> Action {
        let pressed = buttons & !self.prev_buttons;
        self.prev_buttons = buttons;

        if self.debounce > 0 {
            self.debounce -= 1;
            return Action::None;
        }

        process_input(self, pressed, spectator)
    }
}

fn process_input(state: &mut MenuState, pressed: u64, spectator: bool) -> Action {
    // Spectator pawns consume JUMP/DUCK before OnGameFrame reaches us,
    // so those buttons read as zero. Use E (+use) / R (+reload) instead.
    let select = if spectator {
        InputBitMask_t::IN_JUMP.0 | InputBitMask_t::IN_USE.0
    } else {
        InputBitMask_t::IN_JUMP.0
    };

    let exit = if spectator {
        InputBitMask_t::IN_DUCK.0 | InputBitMask_t::IN_RELOAD.0
    } else {
        InputBitMask_t::IN_DUCK.0
    };

    if pressed & InputBitMask_t::IN_FORWARD.0 != 0 {
        move_up(state);
    } else if pressed & InputBitMask_t::IN_BACK.0 != 0 {
        move_down(state);
    } else if pressed & InputBitMask_t::IN_MOVELEFT.0 != 0 {
        return page_left(state);
    } else if pressed & InputBitMask_t::IN_MOVERIGHT.0 != 0 {
        page_right(state);
    } else if pressed & select != 0 {
        return try_select(state);
    } else if pressed & exit != 0 {
        state.debounce = DEBOUNCE_TICKS;
        return Action::Exit;
    } else {
        return Action::None;
    }

    state.debounce = DEBOUNCE_TICKS;
    Action::None
}

fn move_up(state: &mut MenuState) {
    if state.cursor > 0
        && let Some(pos) = state.find_enabled_up(state.cursor - 1)
    {
        state.cursor = pos;
        return;
    }

    if state.page > 0 {
        state.page -= 1;
        let last = state.items_on_page().saturating_sub(1);
        state.cursor = state.find_enabled_up(last).unwrap_or(last);
    }
}

fn move_down(state: &mut MenuState) {
    let max = state.items_on_page().saturating_sub(1);

    if state.cursor < max
        && let Some(pos) = state.find_enabled_down(state.cursor + 1)
    {
        state.cursor = pos;
        return;
    }

    if state.has_next() {
        state.page += 1;
        state.cursor = 0;
        state.snap_cursor();
    }
}

fn page_left(state: &mut MenuState) -> Action {
    state.debounce = DEBOUNCE_TICKS;

    if state.page > 0 {
        state.page -= 1;
        state.cursor = 0;
        state.snap_cursor();
        return Action::None;
    }

    if let Some(cb) = state.menu.on_back {
        return Action::Back { callback: cb };
    }

    Action::None
}

fn page_right(state: &mut MenuState) {
    if state.has_next() {
        state.page += 1;
        state.cursor = 0;
        state.snap_cursor();
    }
}

fn try_select(state: &mut MenuState) -> Action {
    state.debounce = DEBOUNCE_TICKS;

    let abs_idx = state.page * ITEMS_PER_PAGE + state.cursor;
    let item = match state.menu.items.get(abs_idx) {
        Some(it) if !it.disabled => it,
        _ => return Action::None,
    };

    match item.on_select {
        Some(cb) => Action::Select {
            callback: cb,
            index: abs_idx,
        },
        None => Action::None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::menu::Menu;

    #[test]
    fn held_select_requires_a_new_press_after_open_and_debounce() {
        let select = InputBitMask_t::IN_JUMP.0;
        let menu = Menu::new("Test").item("Select", |_, _| {}).build();
        let mut state = MenuState::new(menu, select);

        assert!(matches!(state.poll_buttons(select, false), Action::None));
        state.poll_buttons(0, false);
        assert!(matches!(state.poll_buttons(select, false), Action::Select { index: 0, .. }));

        state.poll_buttons(0, false);
        for _ in 0..DEBOUNCE_TICKS {
            assert!(matches!(state.poll_buttons(select, false), Action::None));
        }

        state.poll_buttons(0, false);
        assert!(matches!(state.poll_buttons(select, false), Action::Select { index: 0, .. }));
    }

    #[test]
    fn navigation_handles_disabled_pages_back_and_observer_keys() {
        let mut builder = Menu::new("Test").on_back(|_| {});
        for _ in 0..6 {
            builder = builder.item_disabled("Disabled");
        }
        let menu = builder.item("Enabled", |_, _| {}).build();
        let mut state = MenuState::new(menu, 0);

        assert!(matches!(process_input(&mut state, InputBitMask_t::IN_JUMP.0, false), Action::None));
        process_input(&mut state, InputBitMask_t::IN_BACK.0, false);
        assert_eq!((state.page, state.cursor), (1, 0));
        assert!(matches!(process_input(&mut state, InputBitMask_t::IN_USE.0, false), Action::None));
        assert!(matches!(
            process_input(&mut state, InputBitMask_t::IN_USE.0, true),
            Action::Select { index: 6, .. }
        ));
        assert!(matches!(process_input(&mut state, InputBitMask_t::IN_RELOAD.0, true), Action::Exit));
        process_input(&mut state, InputBitMask_t::IN_MOVELEFT.0, false);
        assert!(matches!(
            process_input(&mut state, InputBitMask_t::IN_MOVELEFT.0, false),
            Action::Back { .. }
        ));
        state.menu.items.clear();
        state.page = 0;
        state.cursor = 0;
        process_input(&mut state, InputBitMask_t::IN_BACK.0, false);
        assert!(matches!(process_input(&mut state, InputBitMask_t::IN_JUMP.0, false), Action::None));
    }
}
