use super::ITEMS_PER_PAGE;
use super::types::Menu;

pub(super) struct MenuState {
    pub menu: Menu,
    pub page: usize,
    pub cursor: usize,
    pub prev_buttons: u64,
    pub debounce: u32,
}

impl MenuState {
    pub fn total_pages(&self) -> usize {
        let count = self.menu.items.len();

        if count == 0 {
            return 1;
        }

        count.div_ceil(ITEMS_PER_PAGE)
    }

    pub fn page_item_range(&self) -> (usize, usize) {
        let start = self.page * ITEMS_PER_PAGE;
        let end = (start + ITEMS_PER_PAGE).min(self.menu.items.len());
        (start, end)
    }

    pub fn items_on_page(&self) -> usize {
        let (s, e) = self.page_item_range();
        e - s
    }

    pub fn has_next(&self) -> bool {
        self.page + 1 < self.total_pages()
    }

    pub fn total_rows(&self) -> usize {
        self.items_on_page()
    }

    pub fn find_enabled_down(&self, from: usize) -> Option<usize> {
        let count = self.items_on_page();
        let base = self.page * ITEMS_PER_PAGE;
        (from..count).find(|&i| base + i < self.menu.items.len() && !self.menu.items[base + i].disabled)
    }

    pub fn find_enabled_up(&self, from: usize) -> Option<usize> {
        let base = self.page * ITEMS_PER_PAGE;
        (0..=from)
            .rev()
            .find(|&i| base + i < self.menu.items.len() && !self.menu.items[base + i].disabled)
    }

    pub fn snap_cursor(&mut self) {
        if let Some(pos) = self.find_enabled_down(self.cursor) {
            self.cursor = pos;
        } else if self.cursor > 0
            && let Some(pos) = self.find_enabled_up(self.cursor - 1)
        {
            self.cursor = pos;
        }
    }
}
