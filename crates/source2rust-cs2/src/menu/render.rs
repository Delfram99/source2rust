use std::fmt::Write;

use super::state::MenuState;
use crate::translations::CORE;

pub(super) fn render_html(state: &MenuState, language: &str, spectator: bool) -> String {
    let pages = state.total_pages();
    let (start, end) = state.page_item_range();
    let mut html = String::with_capacity(1024);

    html.push_str("<b><font class='fontSize-sm' color='gold'>");
    html.push_str(&state.menu.title);
    if pages > 1 {
        write!(html, " ({}/{pages})", state.page + 1).expect("writing to String");
    }
    html.push_str("</font></b><br>");

    let separator = "<font class='fontSize-s' color='#555'>─────────────── ◆ ───────────────</font><br>";
    html.push_str(separator);

    for (row, item) in state.menu.items[start..end].iter().enumerate() {
        html.push_str(if item.disabled {
            "<font class='fontSize-sm' color='#666666'>  "
        } else if row == state.cursor {
            "<font class='fontSize-sm' color='lime'>► "
        } else {
            "<font class='fontSize-sm' color='white'>  "
        });
        html.push_str(&item.text);
        html.push_str("</font><br>");
    }

    html.push_str(separator);
    html.push_str("<font class='fontSize-s' color='#888888'>");

    let key = match (pages > 1, spectator) {
        (true, false) => "menu.hint_paged",
        (false, false) => "menu.hint_single",
        (true, true) => "menu.hint_paged_obs",
        (false, true) => "menu.hint_single_obs",
    };
    html.push_str(&CORE.t(key, language, &[]));
    if pages == 1 && state.menu.on_back.is_some() {
        html.push_str("  A=◄");
    }
    html.push_str("</font><br>");
    html
}
