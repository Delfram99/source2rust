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

#include "rust_abi.hpp"

namespace source2rust::custom_hud
{
void Initialize();
int32_t Create(const char* layout, const char* targetName);

class Target
{
public:
    bool Resolve(const RSSchemaObject* object, const RSSchemaObject* player, bool modify = true);
    bool SetHasClass(const char* panel, const char* name, bool enabled) const;
    bool SetDialogVariableString(const char* panel, const char* name, const char* value) const;
    bool SetInputCaptureEnabled(bool enabled) const;
    bool IsInputCaptureEnabled() const;

private:
    void* layout = nullptr;
    void* state = nullptr;
};
}  // namespace source2rust::custom_hud
