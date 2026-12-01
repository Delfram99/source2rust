/**
 * vim: set ts=4 sw=4 tw=99 noet :
 * =============================================================================
 * SourceMod
 * Copyright (C) 2004-2008 AlliedModders LLC.  All rights reserved.
 * =============================================================================
 *
 * This program is free software; you can redistribute it and/or modify it under
 * the terms of the GNU General Public License, version 3.0, as published by the
 * Free Software Foundation.
 *
 * This program is distributed in the hope that it will be useful, but WITHOUT
 * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS
 * FOR A PARTICULAR PURPOSE.  See the GNU General Public License for more
 * details.
 *
 * You should have received a copy of the GNU General Public License along with
 * this program.  If not, see <http://www.gnu.org/licenses/>.
 *
 * As a special exception, AlliedModders LLC gives you permission to link the
 * code of this program (as well as its derivative works) to "Half-Life 2," the
 * "Source Engine," the "SourcePawn JIT," and any Game MODs that run on software
 * by the Valve Corporation.  You must obey the GNU General Public License in
 * all respects for all other code used.  Additionally, AlliedModders LLC grants
 * this exception to all derivative works.  AlliedModders LLC defines further
 * exceptions, found in LICENSE.txt (as of this writing, version JULY-31-2007),
 * or <http://www.sourcemod.net/license.php>.
 *
 * Version: $Id$
 */
// Admin access and immunity rules adapted for Source2Rust.
// https://github.com/alliedmodders/sourcemod/blob/b34de51b8c7f92fc2a7242fc0195e2d64a69cefd/core/logic/AdminCache.cpp
use source2rust_abi::ADMIN_FLAG_ROOT;

use super::State;

impl State {
    pub(super) fn check_access(&self, id: u64, console: bool, command: &str, group: Option<&str>, default_flags: u32) -> bool {
        let flags = self.overrides.get(command, group).copied().unwrap_or(default_flags);
        if flags == 0 || console {
            return true;
        }

        let Some(admin) = self.admins.get(&id) else { return false };

        if admin.flags & ADMIN_FLAG_ROOT != 0 {
            return true;
        }

        // SourceMod checks both group override kinds against the command name.
        // Inheritance order matters; an exact command rule wins within each group.
        for id in &admin.groups {
            if let Some(allow) = self.groups.get(id).and_then(|group| group.overrides.get(command, Some(command))) {
                return *allow;
            }
        }

        admin.flags & flags == flags
    }

    pub(super) fn can_target(&self, source: u64, target: u64) -> bool {
        let Some(source_data) = self.admins.get(&source) else {
            return false;
        };

        if target == 0 {
            return true;
        }

        let Some(target_data) = self.admins.get(&target) else {
            return false;
        };

        if source == target || source_data.flags & ADMIN_FLAG_ROOT != 0 {
            return true;
        }

        match self.immunity_mode {
            1 if target_data.immunity > source_data.immunity => return false,
            3 if target_data.immunity == 0 && source_data.immunity == 0 => return true,
            2 | 3 if target_data.immunity >= source_data.immunity => return false,
            _ => {}
        }

        !target_data.groups.iter().any(|id| {
            self.groups
                .get(id)
                .is_some_and(|group| group.immunity_from.iter().any(|other| source_data.groups.contains(other)))
        })
    }
}
