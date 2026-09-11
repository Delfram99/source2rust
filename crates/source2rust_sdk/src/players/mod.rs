use crate::{ApiError, expect_api};

#[derive(Clone, PartialEq, Eq, Hash)]
pub struct CCSPlayerController {
    slot: i32,
    handle: i32,
    inner: crate::schema::wrappers::CCSPlayerController,
}

impl CCSPlayerController {
    pub fn from_slot(slot: i32) -> Option<Self> {
        let handle = source2rust_host::players::get_player_controller_handle(slot).ok()??;
        Some(Self {
            slot,
            handle,
            inner: crate::schema::wrappers::CCSPlayerController::new(source2rust_host::schema::SchemaObject::from_entity(handle)),
        })
    }

    pub fn slot(&self) -> i32 {
        self.slot
    }

    pub fn handle(&self) -> i32 {
        self.handle
    }

    pub fn is_valid(&self) -> bool {
        self.checked_slot().is_ok()
    }

    pub(crate) fn checked_slot(&self) -> Result<i32, ApiError> {
        let handle = source2rust_host::players::get_player_controller_handle(self.slot)?;
        if handle == Some(self.handle) {
            Ok(self.slot)
        } else {
            Err(ApiError::InvalidPlayer)
        }
    }
}

impl core::ops::Deref for CCSPlayerController {
    type Target = crate::schema::wrappers::CCSPlayerController;

    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

impl crate::schema::wrappers::CCSPlayerController {
    /// Changes the player's team through the engine: 0 = unassigned, 1 = spectator, 2 = T, 3 = CT.
    #[track_caller]
    pub fn change_team(&self, team: i32) {
        expect_api(
            source2rust_host::players::change_team(self.schema(), team),
            "CCSPlayerController::ChangeTeam",
        );
    }
}

impl core::fmt::Debug for CCSPlayerController {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("CCSPlayerController")
            .field("slot", &self.slot)
            .field("handle", &self.handle)
            .finish()
    }
}
