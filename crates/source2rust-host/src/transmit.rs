use std::marker::PhantomData;
use std::rc::Rc;

use source2rust_abi::S2RTransmitInfo;

use crate::{ApiError, expect_api, host};

/// Edits the engine's transmit sets for one recipient during `OnCheckTransmit`.
/// Entity arguments are full handles, including their serial number.
pub struct TransmitInfo<'a> {
    raw: &'a mut S2RTransmitInfo,
    _thread: PhantomData<Rc<()>>,
}

impl<'a> TransmitInfo<'a> {
    /// # Safety
    /// `raw.info_handle` must reference a live engine transmit context for the entire borrow.
    pub unsafe fn from_raw(raw: &'a mut S2RTransmitInfo) -> Self {
        Self { raw, _thread: PhantomData }
    }

    #[track_caller]
    pub fn set_entity(&mut self, entity_handle: i32) {
        expect_api(
            (|| {
                let function = host::transmit_api()?.transmit_set_entity.ok_or(ApiError::FunctionNotAvailable)?;
                unsafe { function(self.raw.info_handle, entity_handle) };
                Ok(())
            })(),
            "transmit.set_entity",
        )
    }

    #[track_caller]
    pub fn clear_entity(&mut self, entity_handle: i32) {
        expect_api(
            (|| {
                let function = host::transmit_api()?.transmit_clear_entity.ok_or(ApiError::FunctionNotAvailable)?;
                unsafe { function(self.raw.info_handle, entity_handle) };
                Ok(())
            })(),
            "transmit.clear_entity",
        )
    }

    #[track_caller]
    pub fn is_entity_set(&self, entity_handle: i32) -> bool {
        expect_api(
            (|| {
                let function = host::transmit_api()?.transmit_is_entity_set.ok_or(ApiError::FunctionNotAvailable)?;
                Ok(unsafe { function(self.raw.info_handle, entity_handle) })
            })(),
            "transmit.is_entity_set",
        )
    }

    /// Marks the entity for deletion-delta processing, including a player pawn removed from the main transmit set.
    #[track_caller]
    pub fn set_non_players(&mut self, entity_handle: i32) {
        expect_api(
            (|| {
                let function = host::transmit_api()?
                    .transmit_set_non_players
                    .ok_or(ApiError::FunctionNotAvailable)?;
                unsafe { function(self.raw.info_handle, entity_handle) };
                Ok(())
            })(),
            "transmit.set_non_players",
        )
    }

    #[track_caller]
    pub fn clear_non_players(&mut self, entity_handle: i32) {
        expect_api(
            (|| {
                let function = host::transmit_api()?
                    .transmit_clear_non_players
                    .ok_or(ApiError::FunctionNotAvailable)?;
                unsafe { function(self.raw.info_handle, entity_handle) };
                Ok(())
            })(),
            "transmit.clear_non_players",
        )
    }

    #[track_caller]
    pub fn is_non_players_set(&self, entity_handle: i32) -> bool {
        expect_api(
            (|| {
                let function = host::transmit_api()?
                    .transmit_is_non_players_set
                    .ok_or(ApiError::FunctionNotAvailable)?;
                Ok(unsafe { function(self.raw.info_handle, entity_handle) })
            })(),
            "transmit.is_non_players_set",
        )
    }

    #[track_caller]
    pub fn set_out_of_pvs(&mut self, entity_handle: i32) {
        expect_api(
            (|| {
                let function = host::transmit_api()?
                    .transmit_set_out_of_pvs
                    .ok_or(ApiError::FunctionNotAvailable)?;
                unsafe { function(self.raw.info_handle, entity_handle) };
                Ok(())
            })(),
            "transmit.set_out_of_pvs",
        )
    }

    #[track_caller]
    pub fn clear_out_of_pvs(&mut self, entity_handle: i32) {
        expect_api(
            (|| {
                let function = host::transmit_api()?
                    .transmit_clear_out_of_pvs
                    .ok_or(ApiError::FunctionNotAvailable)?;
                unsafe { function(self.raw.info_handle, entity_handle) };
                Ok(())
            })(),
            "transmit.clear_out_of_pvs",
        )
    }

    #[track_caller]
    pub fn is_out_of_pvs_set(&self, entity_handle: i32) -> bool {
        expect_api(
            (|| {
                let function = host::transmit_api()?
                    .transmit_is_out_of_pvs_set
                    .ok_or(ApiError::FunctionNotAvailable)?;
                Ok(unsafe { function(self.raw.info_handle, entity_handle) })
            })(),
            "transmit.is_out_of_pvs_set",
        )
    }

    #[track_caller]
    pub fn set_hltv(&mut self, entity_handle: i32) {
        expect_api(
            (|| {
                let function = host::transmit_api()?.transmit_set_hltv.ok_or(ApiError::FunctionNotAvailable)?;
                unsafe { function(self.raw.info_handle, entity_handle) };
                Ok(())
            })(),
            "transmit.set_hltv",
        )
    }

    #[track_caller]
    pub fn clear_hltv(&mut self, entity_handle: i32) {
        expect_api(
            (|| {
                let function = host::transmit_api()?.transmit_clear_hltv.ok_or(ApiError::FunctionNotAvailable)?;
                unsafe { function(self.raw.info_handle, entity_handle) };
                Ok(())
            })(),
            "transmit.clear_hltv",
        )
    }

    #[track_caller]
    pub fn is_hltv_set(&self, entity_handle: i32) -> bool {
        expect_api(
            (|| {
                let function = host::transmit_api()?.transmit_is_hltv_set.ok_or(ApiError::FunctionNotAvailable)?;
                Ok(unsafe { function(self.raw.info_handle, entity_handle) })
            })(),
            "transmit.is_hltv_set",
        )
    }

    #[track_caller]
    pub fn player_slot(&self) -> i32 {
        expect_api(
            (|| {
                let function = host::transmit_api()?
                    .transmit_get_player_slot
                    .ok_or(ApiError::FunctionNotAvailable)?;
                Ok(unsafe { function(self.raw.info_handle) })
            })(),
            "transmit.player_slot",
        )
    }

    #[track_caller]
    pub fn is_full_update(&self) -> bool {
        expect_api(
            (|| {
                let function = host::transmit_api()?
                    .transmit_is_full_update
                    .ok_or(ApiError::FunctionNotAvailable)?;
                Ok(unsafe { function(self.raw.info_handle) })
            })(),
            "transmit.is_full_update",
        )
    }
}
