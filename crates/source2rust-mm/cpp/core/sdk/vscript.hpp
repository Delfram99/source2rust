/**
 * =============================================================================
 * CS2Fixes
 * Copyright (C) 2023-2026 Source2ZE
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
 */
// Modified for Source2Rust.

#pragma once

#include "../utils/vscript_function.hpp"

#include <cstddef>

class CEntityInstance;

namespace source2rust::vscript
{

bool Initialize(const char* gameDirectory, char* error, std::size_t maxlen);
void Shutdown();

extern CVScriptFunction<void, CEntityInstance, const char*> SetModel;
extern CVScriptFunction<void, CEntityInstance, float> SetGravity;
extern CVScriptFunction<void, CEntityInstance, const char*> SetEntityName;
extern CVScriptFunction<void, CEntityInstance, const char*, int, float, float> EmitSoundParams;
extern CVScriptFunction<void, CEntityInstance, const char*> StopSound;
extern CVScriptFunction<void, CEntityInstance, int> ChangeTeam;
extern CVScriptFunction<bool, CEntityInstance> IsPlayerPawn;
extern CVScriptFunction<bool, CEntityInstance> IsPlayerController;

}  // namespace source2rust::vscript
