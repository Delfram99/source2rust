use crate::CCSPlayerController;

/// Callback when a menu item is selected: `(player, item_index)`.
pub type MenuSelectFn = fn(CCSPlayerController, usize);

/// Callback when the menu is closed.
pub type MenuCloseFn = fn(CCSPlayerController);

/// Callback when the back button is pressed.
pub type MenuBackFn = fn(CCSPlayerController);

/// A single item in a menu.
pub struct MenuItem {
    /// Display text.
    pub text: String,
    /// Selection handler (None = no action).
    pub on_select: Option<MenuSelectFn>,
    /// Whether this item is greyed out.
    pub disabled: bool,
}

/// A fully-built menu ready to display.
pub struct Menu {
    /// Menu title.
    pub title: String,
    /// Menu items.
    pub items: Vec<MenuItem>,
    /// Called when the menu is closed.
    pub on_close: Option<MenuCloseFn>,
    /// Called when the back button is pressed.
    pub on_back: Option<MenuBackFn>,
}

/// Builder for constructing menus.
pub struct MenuBuilder {
    title: String,
    items: Vec<MenuItem>,
    on_close: Option<MenuCloseFn>,
    on_back: Option<MenuBackFn>,
}

impl Menu {
    /// Creates a new [`MenuBuilder`] with the given title.
    #[allow(clippy::new_ret_no_self)]
    pub fn new(title: &str) -> MenuBuilder {
        MenuBuilder {
            title: title.to_string(),
            items: Vec::new(),
            on_close: None,
            on_back: None,
        }
    }
}

impl MenuBuilder {
    /// Adds a selectable menu item with a callback.
    pub fn item(mut self, text: &str, on_select: MenuSelectFn) -> Self {
        self.items.push(MenuItem {
            text: text.to_string(),
            on_select: Some(on_select),
            disabled: false,
        });
        self
    }

    /// Adds a disabled (non-selectable) menu item.
    pub fn item_disabled(mut self, text: &str) -> Self {
        self.items.push(MenuItem {
            text: text.to_string(),
            on_select: None,
            disabled: true,
        });
        self
    }

    /// Sets a callback invoked when the menu is closed.
    pub fn on_close(mut self, f: MenuCloseFn) -> Self {
        self.on_close = Some(f);
        self
    }

    /// Sets a callback invoked when the "back" action is triggered.
    pub fn on_back(mut self, f: MenuBackFn) -> Self {
        self.on_back = Some(f);
        self
    }

    /// Consumes the builder and produces a [`Menu`].
    pub fn build(self) -> Menu {
        Menu {
            title: self.title,
            items: self.items,
            on_close: self.on_close,
            on_back: self.on_back,
        }
    }
}
