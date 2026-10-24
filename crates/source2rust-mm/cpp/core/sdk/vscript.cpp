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

#include "vscript.hpp"

#include "../memory.hpp"
#include "../utils/module.hpp"
#include "../utils/utils.hpp"
#include "../utils/virtual.hpp"
#include "entity2/entityinstance.h"
#include "vscript/ivscript.h"
#include <khook.hpp>

#include <filesystem>
#include <string>

namespace source2rust::vscript
{

CVScriptFunction<void, CEntityInstance, const char*> SetModel;
CVScriptFunction<void, CEntityInstance, float> SetGravity;
CVScriptFunction<void, CEntityInstance, const char*> SetEntityName;
CVScriptFunction<void, CEntityInstance, const char*, int, float, float> EmitSoundParams;
CVScriptFunction<void, CEntityInstance, const char*> StopSound;
CVScriptFunction<void, CEntityInstance, int> ChangeTeam;
CVScriptFunction<bool, CEntityInstance> IsPlayerPawn;
CVScriptFunction<bool, CEntityInstance> IsPlayerController;

namespace
{

ScriptClassDesc_t* FindScriptClass(const utils::CModule& module, const char* className, char* error, std::size_t maxlen)
{
    void* pVTable = module.FindVirtualTable(className);
    if (!pVTable)
    {
        utils::SetError(error, maxlen, (std::string("Source2Rust could not find vtable for ") + className).c_str());
        return nullptr;
    }

    const auto index = KHook::GetVtableIndex(&CEntityInstance::GetScriptDesc);
    if (index < 0)
    {
        utils::SetError(error, maxlen, "Source2Rust could not resolve the GetScriptDesc vtable index");
        return nullptr;
    }

    // GetScriptDesc returns a class descriptor without accessing instance state. Dispatch through
    // its ABI slot: a direct virtual call on &pVTable would pretend that a CEntityInstance lives there.
    auto* descriptor = vmt::CallVirtual<ScriptClassDesc_t*>(index, &pVTable);
    if (!descriptor)
        utils::SetError(error, maxlen, (std::string("Source2Rust could not find script descriptor for ") + className).c_str());

    return descriptor;
}

template <typename Function>
bool ResolveFunction(ScriptClassDesc_t* descriptor, const char* name, Function& function, char* error, std::size_t maxlen)
{
    if (function.Initialize(GetVScriptFunction(descriptor, name)))
        return true;

    utils::SetError(error, maxlen, (std::string("Source2Rust could not resolve ") + descriptor->m_pszClassname + "::" + name).c_str());
    return false;
}

}  // namespace

bool Initialize(const char* gameDirectory, char* error, std::size_t maxlen)
{
    Shutdown();

    const auto path = (std::filesystem::path(gameDirectory) / MODULE_DIR / (MODULE_PREFIX "server" MODULE_EXT)).make_preferred().string();
    const utils::CModule module(path.c_str());
    auto* entity = FindScriptClass(module, "CBaseEntity", error, maxlen);
    if (!entity)
        return false;

    auto* model = FindScriptClass(module, "CBaseModelEntity", error, maxlen);
    if (!model)
        return false;

    if (!ResolveFunction(model, "SetModel", SetModel, error, maxlen) || !ResolveFunction(entity, "SetGravity", SetGravity, error, maxlen) ||
        !ResolveFunction(entity, "SetEntityName", SetEntityName, error, maxlen) ||
        !ResolveFunction(entity, "EmitSoundParams", EmitSoundParams, error, maxlen) ||
        !ResolveFunction(entity, "StopSound", StopSound, error, maxlen) ||
        !ResolveFunction(entity, "SetTeam", ChangeTeam, error, maxlen) ||
        !ResolveFunction(entity, "IsPlayerPawn", IsPlayerPawn, error, maxlen) ||
        !ResolveFunction(entity, "IsPlayerController", IsPlayerController, error, maxlen))
    {
        Shutdown();
        return false;
    }

    return true;
}

void Shutdown()
{
    SetModel = {};
    SetGravity = {};
    SetEntityName = {};
    EmitSoundParams = {};
    StopSound = {};
    ChangeTeam = {};
    IsPlayerPawn = {};
    IsPlayerController = {};
}

}  // namespace source2rust::vscript
