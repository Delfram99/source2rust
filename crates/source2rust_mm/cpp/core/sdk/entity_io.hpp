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

#include "entity2/entityinstance.h"
#include "entity2/ientity2_entityio.h"
#include "entity2/variant.h"

namespace source2rust
{
class InputData_t
{
public:
    CEntityInstance* pActivator;
    CEntityInstance* pCaller;
    variant_t value;
    int nOutputID;
};
}  // namespace source2rust
