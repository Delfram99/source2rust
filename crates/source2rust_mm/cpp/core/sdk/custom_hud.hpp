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

#include "schema.hpp"
#include "tier0/utlstring.h"
#include "tier0/utlvector.h"

namespace source2rust
{

bool InitializeCustomHud(char* error, std::size_t maxlen);

enum EHudPanelClassStatus_t : int
{
    k_eHudPanelClassStatus_Undefined = -1,
    k_eHudPanelClassStatus_DoesNotHaveClass = 0,
    k_eHudPanelClassStatus_HasClass = 1,
};

struct HUDPanelDialogVariableString_t
{
private:
    virtual void unk00()
    {
    }

public:
    HUDPanelDialogVariableString_t(uint16 nPanelIdIndex, uint16 nDialogVariableIndex, CUtlString sValue, bool bIsSet);

    HUDPanelDialogVariableString_t(const HUDPanelDialogVariableString_t& other)
        : HUDPanelDialogVariableString_t(other.m_nPanelIdIndex, other.m_nDialogVariableIndex, other.m_sValue, other.m_bIsSet)
    {
        ((void**) this)[0] = ((void* const*) &other)[0];
    }

    bool operator==(const HUDPanelDialogVariableString_t& other) const
    {
        return m_nPanelIdIndex == other.m_nPanelIdIndex && m_nDialogVariableIndex == other.m_nDialogVariableIndex;
    }

    uint16 m_nPanelIdIndex;
    uint16 m_nDialogVariableIndex;
    CUtlString m_sValue;
    bool m_bIsSet;
};

struct HUDPanelHasClass_t
{
public:
    HUDPanelHasClass_t(uint16 nPanelIdIndex, uint16 nClassNameIndex, bool bHasClass)
        : m_nPanelIdIndex(nPanelIdIndex),
          m_nClassNameIndex(nClassNameIndex),
          m_eClassStatus((EHudPanelClassStatus_t) bHasClass)
    {
    }

    bool operator==(const HUDPanelHasClass_t& other) const
    {
        return m_nPanelIdIndex == other.m_nPanelIdIndex && m_nClassNameIndex == other.m_nClassNameIndex;
    }

    uint16 m_nPanelIdIndex;
    uint16 m_nClassNameIndex;
    EHudPanelClassStatus_t m_eClassStatus;
};

class CCSCustomHudLayoutState
{
public:
    DECLARE_SCHEMA_CLASS_INLINE(CCSCustomHudLayoutState)

    SCHEMA_FIELD(int, m_playerSlot)
    SCHEMA_FIELD(bool, m_bInputCaptureEnabled)
    SCHEMA_FIELD_POINTER(CUtlVector<HUDPanelHasClass_t>, m_vecHasClasses)
    SCHEMA_FIELD_POINTER(CUtlVector<HUDPanelDialogVariableString_t>, m_vecDialogVariableStrings)
};

class CCSCustomHudLayout : public CEntityInstance
{
public:
    DECLARE_SCHEMA_CLASS(CCSCustomHudLayout)

    SCHEMA_FIELD_POINTER(CUtlVector<CCSCustomHudLayoutState>, m_vecPlayerLayoutStates);
    SCHEMA_FIELD_POINTER(CCSCustomHudLayoutState, m_globalLayoutState);
    SCHEMA_FIELD_POINTER(CUtlVector<CUtlString>, m_vecPanelIds);
    SCHEMA_FIELD_POINTER(CUtlVector<CUtlString>, m_vecClassNames);
    SCHEMA_FIELD_POINTER(CUtlVector<CUtlString>, m_vecDialogVariableNames);

    static int32_t Create(const char* layout, const char* targetName);
    CCSCustomHudLayoutState* GetLayoutState(int slot = -1);
    bool SetHasClass(const char* panelId, const char* className, bool hasClass, int slot = -1);
    bool SetDialogVariableString(const char* panelId, const char* variableName, const char* value, int slot = -1);
};

}  // namespace source2rust
