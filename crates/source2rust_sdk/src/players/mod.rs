#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CCSPlayerController {
    slot: i32,
    handle: i32,
}

impl CCSPlayerController {
    pub fn from_slot(slot: i32) -> Option<Self> {
        let handle = source2rust_host::players::get_player_controller_handle(slot).ok()??;
        Some(Self { slot, handle })
    }

    pub fn slot(&self) -> i32 {
        self.slot
    }

    pub fn handle(&self) -> i32 {
        self.handle
    }

    pub fn is_valid(&self) -> bool {
        source2rust_host::players::get_player_controller_handle(self.slot).is_ok_and(|handle| handle == Some(self.handle))
    }
}
