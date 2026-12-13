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

#include "schema_internal.hpp"
#include "../entities.hpp"
#include "../logger.hpp"
#include "entity2/entitykeyvalues.h"
#include "gameentitysystem.h"
#include "schemasystem/schemasystem.h"
#include "tier0/utlstring.h"

#include <cstring>
#include <limits>
#include <string>

namespace source2rust::custom_hud
{
namespace
{
constexpr auto Layout = "CCSCustomHudLayout";
constexpr auto State = "CCSCustomHudLayoutState";
constexpr auto HasClass = "HUDPanelHasClass_t";
constexpr auto Dialog = "HUDPanelDialogVariableString_t";

bool InvalidField(const char* owner, const char* name)
{
    logger::Write(LOG_WARN, (std::string("Custom HUD disabled: missing or incompatible schema field ") + owner + "::" + name).c_str());
    return false;
}

// Resolve the live server schema before touching any HUD entity. Offset zero is valid.
CSchemaType* Resolve(const char* owner, const char* name, int& offset, int& size)
{
    SchemaKey key{};
    if (!schema_access::detail::LookupField(owner, name, key) || !key.field || !key.owner || !key.owner->m_pName)
        return nullptr;
    if (std::strcmp(key.owner->m_pName, owner) != 0 || !schema::CanAccessField(key))
        return nullptr;

    auto* type = key.field->m_pType;
    uint8 alignment = 0;
    if (!type || !type->GetSizeAndAlignment(size, alignment) || size <= 0)
        return nullptr;
    if (key.offset < 0 || key.owner->m_nSizeOf < size || key.offset > key.owner->m_nSizeOf - size)
        return nullptr;

    offset = key.offset;
    return type;
}

template <typename T>
struct Field
{
    int offset = 0;

    bool Bind(const char* owner, const char* name, const char* expected)
    {
        int size = 0;
        auto* type = Resolve(owner, name, offset, size);
        if (!type || !type->IsTypeByName(expected) || size != sizeof(T) || offset % alignof(T) != 0)
            return InvalidField(owner, name);
        return true;
    }

    const T& Get(const void* object) const
    {
        return *reinterpret_cast<const T*>(static_cast<const uint8_t*>(object) + offset);
    }

    T& Get(void* object) const
    {
        return *reinterpret_cast<T*>(static_cast<uint8_t*>(object) + offset);
    }
};

// Let CS2 construct collection elements and handle network notifications.
struct Collection
{
    const CSchemaType_Atomic_CollectionOfT* type;
    void* data;

    void* Append(int index) const
    {
        type->InsertBefore(data, index);
        if (type->GetCount(data) != index + 1)
            return nullptr;

        return type->GetElementForModify(data, index);
    }
};

struct VectorField
{
    int offset = 0;
    const CSchemaType_Atomic_CollectionOfT* type = nullptr;

    bool Bind(const char* owner, const char* name, const char* element)
    {
        int size = 0;
        auto* field = Resolve(owner, name, offset, size);
        type = field ? field->ReinterpretAs<CSchemaType_Atomic_CollectionOfT>() : nullptr;
        if (!type || offset % alignof(void*) != 0 || !type->m_pfnManipulator || !type->m_pTemplateType || !type->m_pTemplateType->IsTypeByName(element))
            return InvalidField(owner, name);

        uint8 alignment = 0;
        if (!type->m_pTemplateType->GetSizeAndAlignment(size, alignment) || size <= 0 || size != type->m_nElementSize)
            return InvalidField(owner, name);

        if (std::strcmp(element, "CUtlString") == 0)
        {
            if (size != sizeof(CUtlString))
                return InvalidField(owner, name);
        }
        else if (!type->m_pTemplateType->IsDeclaredClass(element))
            return InvalidField(owner, name);

        return true;
    }

    Collection Get(void* object) const
    {
        return {type, static_cast<uint8_t*>(object) + offset};
    }
};

struct Entry
{
    Field<uint16_t> panel;
    Field<uint16_t> name;

    void* FindOrAdd(Collection entries, uint16_t panelIndex, uint16_t nameIndex) const
    {
        const int count = entries.type->GetCount(entries.data);
        if (count < 0 || count == (std::numeric_limits<int>::max)())
            return nullptr;

        for (int i = 0; i < count; ++i)
        {
            const auto* entry = entries.type->GetElement(entries.data, i);
            if (!entry)
                return nullptr;
            if (panel.Get(entry) == panelIndex && name.Get(entry) == nameIndex)
                return entries.type->GetElementForModify(entries.data, i);
        }

        auto* entry = entries.Append(count);
        if (entry)
        {
            panel.Get(entry) = panelIndex;
            name.Get(entry) = nameIndex;
        }
        return entry;
    }
};

struct HudSchema
{
    int global = 0;
    VectorField players, panels, classes, variables, classEntries, dialogEntries;
    Entry classKey, dialogKey;
    Field<int32_t> status;
    Field<CUtlString> text;
    Field<bool> isSet, capture;
    const SchemaClassInfoData_t* state = nullptr;

    bool Bind()
    {
        int size = 0;
        auto* field = Resolve(Layout, "m_globalLayoutState", global, size);
        auto* declared = field ? field->ReinterpretAs<CSchemaType_DeclaredClass>() : nullptr;
        state = declared ? declared->m_pClassInfo : nullptr;
        if (!state || !state->m_pName || std::strcmp(state->m_pName, State) != 0 || size != state->m_nSizeOf || global % alignof(void*) != 0)
            return InvalidField(Layout, "m_globalLayoutState");

        if (!players.Bind(Layout, "m_vecPlayerLayoutStates", State) || !panels.Bind(Layout, "m_vecPanelIds", "CUtlString") ||
            !classes.Bind(Layout, "m_vecClassNames", "CUtlString") || !variables.Bind(Layout, "m_vecDialogVariableNames", "CUtlString"))
            return false;

        if (!capture.Bind(State, "m_bInputCaptureEnabled", "bool") || !classEntries.Bind(State, "m_vecHasClasses", HasClass) ||
            !dialogEntries.Bind(State, "m_vecDialogVariableStrings", Dialog))
            return false;

        if (!classKey.panel.Bind(HasClass, "m_nPanelIdIndex", "uint16") || !classKey.name.Bind(HasClass, "m_nClassNameIndex", "uint16") ||
            !status.Bind(HasClass, "m_eClassStatus", "EHudPanelClassStatus_t"))
            return false;

        return dialogKey.panel.Bind(Dialog, "m_nPanelIdIndex", "uint16") && dialogKey.name.Bind(Dialog, "m_nDialogVariableIndex", "uint16") &&
               text.Bind(Dialog, "m_sValue", "CUtlString") && isSet.Bind(Dialog, "m_bIsSet", "bool");
    }
};

HudSchema hud;
bool available = false;

int FindOrAdd(Collection strings, const char* name)
{
    const int count = strings.type->GetCount(strings.data);
    if (count < 0 || count > (std::numeric_limits<uint16_t>::max)() + 1)
        return -1;

    for (int i = 0; i < count; ++i)
    {
        const auto* value = static_cast<const CUtlString*>(strings.type->GetElement(strings.data, i));
        if (!value)
            return -1;
        if (*value == name)
            return i;
    }

    if (count > (std::numeric_limits<uint16_t>::max)())
        return -1;

    auto* value = static_cast<CUtlString*>(strings.Append(count));
    if (!value)
        return -1;
    *value = name;
    return count;
}
}  // namespace

void Initialize()
{
    available = hud.Bind();
}

int32_t Create(const char* layout, const char* targetName)
{
    auto* system = entities::System();
    if (!available || !system || !layout || !*layout || !targetName)
        return INVALID_EHANDLE_INDEX;

    auto* keys = system->CreateEntityKeyValues("custom_hud_layout");
    if (!keys)
        return INVALID_EHANDLE_INDEX;

    const std::string path = "panorama/layout/custom_game/" + std::string(layout) + ".vxml_c";
    keys->SetString("layout", path.c_str());
    if (*targetName)
        keys->SetString("targetname", targetName);

    return entities::Handle(system->SpawnEntity(keys));
}

bool Target::Resolve(const RSSchemaObject* object, const RSSchemaObject* player, bool modify)
{
    if (!available)
        return false;

    layout = schema_access::ResolveObjectPointer(object, Layout);
    if (!layout)
        return false;

    if (!player)
    {
        state = static_cast<uint8_t*>(layout) + hud.global;
        return true;
    }

    auto* controller = static_cast<CEntityInstance*>(schema_access::ResolveObjectPointer(player, "CCSPlayerController"));
    if (!controller)
        return false;

    const int slot = controller->GetEntityIndex().Get() - 1;
    auto states = hud.players.Get(layout);
    if (slot < 0 || slot >= states.type->GetCount(states.data))
        return false;

    state = modify ? states.type->GetElementForModify(states.data, slot) : const_cast<void*>(states.type->GetElement(states.data, slot));
    return state != nullptr;
}

bool Target::SetHasClass(const char* panel, const char* name, bool enabled) const
{
    const int panelIndex = FindOrAdd(hud.panels.Get(layout), panel);
    const int nameIndex = FindOrAdd(hud.classes.Get(layout), name);
    if (panelIndex < 0 || nameIndex < 0)
        return false;

    auto* entry = hud.classKey.FindOrAdd(hud.classEntries.Get(state), panelIndex, nameIndex);
    if (!entry)
        return false;
    hud.status.Get(entry) = enabled ? 1 : 0;
    return true;
}

bool Target::SetDialogVariableString(const char* panel, const char* name, const char* value) const
{
    const int panelIndex = FindOrAdd(hud.panels.Get(layout), panel);
    const int nameIndex = FindOrAdd(hud.variables.Get(layout), name);
    if (panelIndex < 0 || nameIndex < 0)
        return false;

    auto* entry = hud.dialogKey.FindOrAdd(hud.dialogEntries.Get(state), panelIndex, nameIndex);
    if (!entry)
        return false;
    hud.text.Get(entry) = value;
    hud.isSet.Get(entry) = true;
    return true;
}

bool Target::SetInputCaptureEnabled(bool enabled) const
{
    auto* object = static_cast<uint8_t*>(state);
    schema_access::detail::Notification notification;
    if (!schema_access::detail::FindNotification(object, hud.state, object + hud.capture.offset, notification))
        return false;
    hud.capture.Get(state) = enabled;
    notification.Send();
    return true;
}

bool Target::IsInputCaptureEnabled() const
{
    return hud.capture.Get(state);
}

}  // namespace source2rust::custom_hud
