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

#include "custom_hud.hpp"

#include "../entities.hpp"
#include "../utils/module.hpp"
#include "../utils/utils.hpp"
#include "entity2/entitykeyvalues.h"
#include "interfaces/interfaces.h"
#include "schemasystem/schemasystem.h"

#include <limits>
#include <string>

namespace source2rust
{
namespace
{
void* g_DialogVariableVTable = nullptr;

int FindOrAdd(CUtlVector<CUtlString>& strings, const char* value)
{
    for (int index = 0; index < strings.Count(); ++index)
        if (strings[index] == value)
            return index;
    if (strings.Count() > (std::numeric_limits<uint16>::max)())
        return -1;
    return strings.AddToTail(value);
}
}  // namespace

bool InitializeCustomHud(char* error, std::size_t maxlen)
{
    g_DialogVariableVTable = utils::CModule::FindVirtualTable(*reinterpret_cast<void**>(g_pSource2Server),
                                                              "HUDPanelDialogVariableString_t");
    if (!g_DialogVariableVTable)
    {
        utils::SetError(error, maxlen, "Source2Rust could not find HUDPanelDialogVariableString_t vtable");
        return false;
    }
    return true;
}

HUDPanelDialogVariableString_t::HUDPanelDialogVariableString_t(uint16 nPanelIdIndex, uint16 nDialogVariableIndex, CUtlString sValue,
                                                               bool bIsSet)
    : m_nPanelIdIndex(nPanelIdIndex),
      m_nDialogVariableIndex(nDialogVariableIndex),
      m_sValue(sValue),
      m_bIsSet(bIsSet)
{
    // Since we're constructing a new object, the vtable pointer will be incorrect so fix it
    ((void**) this)[0] = g_DialogVariableVTable;
}

int32_t CCSCustomHudLayout::Create(const char* layout, const char* targetName)
{
    auto* pLayout = entities::Create("custom_hud_layout");
    if (!pLayout)
        return INVALID_EHANDLE_INDEX;

    const int32_t handle = entities::Handle(pLayout);
    auto* pKeyValues = new CEntityKeyValues();
    pKeyValues->AddRef();
    std::string sLayoutPath = "panorama/layout/custom_game/" + std::string(layout) + ".vxml_c";
    pKeyValues->SetString("layout", sLayoutPath.c_str());
    if (*targetName)
        pKeyValues->SetString("targetname", targetName);

    entities::DispatchSpawn(pLayout, pKeyValues);
    pKeyValues->Release();
    return handle;
}

CCSCustomHudLayoutState* CCSCustomHudLayout::GetLayoutState(int slot)
{
    if (slot == -1)
        return m_globalLayoutState;

    static const auto key = schema::GetOffset("CCSCustomHudLayout", hash_32_fnv1a_const("CCSCustomHudLayout"), "m_vecPlayerLayoutStates",
                                              hash_32_fnv1a_const("m_vecPlayerLayoutStates"));
    auto* collection = key.field ? key.field->m_pType->ReinterpretAs<CSchemaType_Atomic_CollectionOfT>() : nullptr;
    if (!collection || !collection->m_pfnManipulator)
        return nullptr;

    auto* states = m_vecPlayerLayoutStates.Get();
    const auto count =
        reinterpret_cast<uintptr_t>(collection->m_pfnManipulator(SCHEMA_COLLECTION_MANIPULATOR_ACTION_GET_COUNT, states, 0, 0));
    if (slot < 0 || static_cast<uintptr_t>(slot) >= count)
        return nullptr;

    return static_cast<CCSCustomHudLayoutState*>(
        collection->m_pfnManipulator(SCHEMA_COLLECTION_MANIPULATOR_ACTION_GET_ELEMENT, states, slot, 0));
}

bool CCSCustomHudLayout::SetHasClass(const char* panelId, const char* className, bool hasClassValue, int slot)
{
    auto* layoutState = GetLayoutState(slot);
    if (!layoutState)
        return false;

    const int panelCount = m_vecPanelIds->Count();
    auto panelIndex = FindOrAdd(*m_vecPanelIds.Get(), panelId);
    const int classCount = m_vecClassNames->Count();
    auto classIndex = FindOrAdd(*m_vecClassNames.Get(), className);
    if (panelIndex == -1 || classIndex == -1)
        return false;
    if (m_vecPanelIds->Count() != panelCount)
        m_vecPanelIds.NetworkStateChanged();
    if (m_vecClassNames->Count() != classCount)
        m_vecClassNames.NetworkStateChanged();

    HUDPanelHasClass_t hasClass(panelIndex, classIndex, hasClassValue);
    auto hasClassIndex = layoutState->m_vecHasClasses->Find(hasClass);
    if (hasClassIndex == -1)
        layoutState->m_vecHasClasses->AddToTail(hasClass);
    else
        layoutState->m_vecHasClasses->Element(hasClassIndex).m_eClassStatus = hasClass.m_eClassStatus;

    layoutState->m_vecHasClasses.NetworkStateChanged();
    return true;
}

bool CCSCustomHudLayout::SetDialogVariableString(const char* panelId, const char* variableName, const char* value, int slot)
{
    auto* layoutState = GetLayoutState(slot);
    if (!layoutState)
        return false;

    const int panelCount = m_vecPanelIds->Count();
    auto panelIndex = FindOrAdd(*m_vecPanelIds.Get(), panelId);
    const int variableCount = m_vecDialogVariableNames->Count();
    auto variableIndex = FindOrAdd(*m_vecDialogVariableNames.Get(), variableName);
    if (panelIndex == -1 || variableIndex == -1)
        return false;
    if (m_vecPanelIds->Count() != panelCount)
        m_vecPanelIds.NetworkStateChanged();
    if (m_vecDialogVariableNames->Count() != variableCount)
        m_vecDialogVariableNames.NetworkStateChanged();

    HUDPanelDialogVariableString_t dialogVariable(panelIndex, variableIndex, "", true);
    auto dialogVariableIndex = layoutState->m_vecDialogVariableStrings->Find(dialogVariable);
    if (dialogVariableIndex == -1)
        dialogVariableIndex = layoutState->m_vecDialogVariableStrings->AddToTail(dialogVariable);

    auto& stored = layoutState->m_vecDialogVariableStrings->Element(dialogVariableIndex);
    stored.m_sValue = value;
    stored.m_bIsSet = true;

    layoutState->m_vecDialogVariableStrings.NetworkStateChanged();
    return true;
}

}  // namespace source2rust
