#include "convars.hpp"

#include "../core/convars.hpp"
#include "console.hpp"
#include "interfaces/interfaces.h"
#include "engine2/ivengineserver2.h"
#include "tier0/icvar.h"

#include <cmath>
#include <type_traits>

namespace source2rust
{
namespace
{
class ConVarWriteRef : public ConVarRefAbstract
{
public:
    explicit ConVarWriteRef(const ConVarRefAbstract& ref) : ConVarRefAbstract(ref)
    {
    }

    template <typename T>
    void Set(T value)
    {
        static_assert(std::is_same_v<T, bool> || std::is_same_v<T, int32_t> || std::is_same_v<T, float>);
        if (GetType() != TranslateConVarType<T>())
        {
            SetAs(value);
            return;
        }
        auto* current = m_ConVarData->Value(-1);
        if (!current)
            return;

        CVValue_t next(value), previous(static_cast<T>(*current));
        // Even an unchanged value must reach the engine's filter callback.
        if (!g_pCVar->CallFilterCallback(*this, -1, &next, &previous))
            return;
        *reinterpret_cast<T*>(current) = static_cast<T>(next);
        m_ConVarData->Clamp(-1);
        if (m_ConVarData->IsEqual(-1, &previous))
            return;

        CBufferStringN<64> previousText, nextText;
        TypeTraits()->ValueToString(&previous, previousText);
        TypeTraits()->ValueToString(current, nextText);
        m_ConVarData->IncrementTimesChanged();
        CallChangeCallbacks(-1, current, &previous, nextText.Get(), previousText.Get());
    }
};

template <typename T>
bool Read(uint64_t handle, T* value)
{
    auto* ref = g_ConVars.Get(handle);
    if (!ref || !value)
        return false;

    *value = ref->GetAs<T>();
    return true;
}

template <typename T>
bool Write(uint64_t handle, T value)
{
    auto* ref = g_ConVars.Get(handle);
    if (!ref || (!ref->IsValuePrimitive() && ref->GetType() != EConVarType_String))
        return false;

    if (ref->IsFlagSet(FCVAR_PERFORMING_CALLBACKS))
        return g_ConVars.QueueSet(handle, value);
    ConVarWriteRef(*ref).Set(value);
    return true;
}

uintptr_t HookConVar(void* self, S2RNativeConVarCallback callback, void* data, void (*release)(void*))
{
    return self && self == g_pCVar ? g_ConVars.HookGlobal(callback, data, release) : 0;
}

bool UnhookConVar(void* self, uintptr_t token)
{
    return self && self == g_pCVar && g_ConVars.Unhook(token);
}
}  // namespace

const S2RNativeConVarApi* NativeConVarApi() noexcept
{
    static const S2RNativeConVarApi api{&HookConVar, &UnhookConVar};
    return &api;
}

uint64_t CreateConVarBool(const char* name, const char* description, bool value, uint64_t flags)
{
    return g_ConVars.Create(name, description, EConVarType_Bool, CVValue_t(value), flags);
}

uint64_t CreateConVarI32(const char* name, const char* description, int32_t value, uint64_t flags, const int32_t* min, const int32_t* max)
{
    if (min && max && *min > *max)
        return 0;
    const CVValue_t minimum(min ? *min : 0), maximum(max ? *max : 0);
    return g_ConVars.Create(name, description, EConVarType_Int32, CVValue_t(value), flags, min ? &minimum : nullptr, max ? &maximum : nullptr);
}

uint64_t CreateConVarF32(const char* name, const char* description, float value, uint64_t flags, const float* min, const float* max)
{
    if (!std::isfinite(value) || (min && !std::isfinite(*min)) || (max && !std::isfinite(*max)) || (min && max && *min > *max))
        return 0;
    const CVValue_t minimum(min ? *min : 0.0f), maximum(max ? *max : 0.0f);
    return g_ConVars.Create(name, description, EConVarType_Float32, CVValue_t(value), flags, min ? &minimum : nullptr, max ? &maximum : nullptr);
}

uint64_t CreateConVarString(const char* name, const char* description, const char* value, uint64_t flags)
{
    if (!value)
        return 0;
    CVValue_t text{CUtlString(value)};
    const auto handle = g_ConVars.Create(name, description, EConVarType_String, text, flags);
    text.m_StringValue.~CUtlString();
    return handle;
}

uint64_t FindConVar(const char* name)
{
    return g_ConVars.Find(name);
}

const char* GetConVarName(uint64_t handle)
{
    const auto* ref = g_ConVars.Get(handle);
    return ref ? ref->GetName() : nullptr;
}

bool GetConVarType(uint64_t handle, int32_t* value)
{
    const auto* ref = g_ConVars.Get(handle);
    if (!ref || !value)
        return false;
    *value = static_cast<int32_t>(ref->GetType());
    return true;
}

uint64_t CreateConVarVector(const char* name, const char* description, const float* value, uint64_t flags)
{
    if (!value || !std::isfinite(value[0]) || !std::isfinite(value[1]) || !std::isfinite(value[2]))
        return 0;
    return g_ConVars.Create(name, description, EConVarType_Vector3, CVValue_t(Vector(value[0], value[1], value[2])), flags);
}

bool GetConVarVector(uint64_t handle, float* value)
{
    const auto* ref = g_ConVars.Get(handle);
    if (!ref || !value || ref->GetType() != EConVarType_Vector3)
        return false;
    const auto vector = ref->GetAs<Vector>();
    value[0] = vector.x;
    value[1] = vector.y;
    value[2] = vector.z;
    return true;
}

bool SetConVarVector(uint64_t handle, const float* value)
{
    auto* ref = g_ConVars.Get(handle);
    if (!ref || !value || ref->GetType() != EConVarType_Vector3 || !std::isfinite(value[0]) || !std::isfinite(value[1]) || !std::isfinite(value[2]))
        return false;
    const Vector vector(value[0], value[1], value[2]);
    if (ref->IsFlagSet(FCVAR_PERFORMING_CALLBACKS))
        return g_ConVars.QueueSet(handle, vector);
    ref->SetAs<Vector>(vector);
    return true;
}

bool GetConVarBool(uint64_t handle, bool* value)
{
    return Read(handle, value);
}

bool GetConVarI32(uint64_t handle, int32_t* value)
{
    return Read(handle, value);
}

bool GetConVarF32(uint64_t handle, float* value)
{
    return Read(handle, value);
}

const char* GetConVarString(uint64_t handle)
{
    auto* ref = g_ConVars.Get(handle);
    if (!ref)
        return nullptr;
    CBufferString value;
    ref->GetValueAsString(value);
    static thread_local std::string text;
    text = value.Get();
    return text.c_str();
}

bool SetConVarBool(uint64_t handle, bool value)
{
    return Write(handle, value);
}

bool SetConVarI32(uint64_t handle, int32_t value)
{
    return Write(handle, value);
}

bool SetConVarF32(uint64_t handle, float value)
{
    return std::isfinite(value) && Write(handle, value);
}

bool SetConVarString(uint64_t handle, const char* value)
{
    return g_ConVars.Set(handle, value);
}

bool GetConVarFlags(uint64_t handle, uint64_t* flags)
{
    auto* ref = g_ConVars.Get(handle);
    if (!ref || !flags)
        return false;
    *flags = ref->GetFlags();
    return true;
}

bool SetConVarFlags(uint64_t handle, uint64_t flags)
{
    auto* ref = g_ConVars.Get(handle);
    if (!ref)
        return false;
    const auto current = ref->GetFlags();
    flags = (flags & ~FCVAR_PERFORMING_CALLBACKS) | (current & FCVAR_PERFORMING_CALLBACKS);
    ref->RemoveFlags(current & ~flags);
    ref->AddFlags(flags & ~current);
    return true;
}

const char* GetClientConVarValue(int32_t slot, const char* name)
{
    if (!name || !*name || slot < 0 || slot >= ABSOLUTE_PLAYER_LIMIT)
        return nullptr;
    return g_pEngineServer->GetClientConVarValue(CPlayerSlot(slot), name);
}

bool QueryClientConVarValue(int32_t slot, const char* name, S2RConVarQueryCallback callback, void* data, S2RConVarDrop release)
{
    return g_ConVars.Query(slot, name, callback, data, release);
}

uintptr_t HookConVarChange(uint64_t handle, S2RConVarChangeCallback callback, void* data, S2RConVarDrop release)
{
    return g_ConVars.Hook(handle, callback, data, release);
}

bool UnhookConVarChange(uintptr_t id)
{
    return g_ConVars.Unhook(id);
}

bool ReplicateConVarToClient(int32_t slot, const char* name, const char* value)
{
    return SendMultipleConVarValues(slot, &name, &value, 1);
}

void* ConVarGetValuePtr(uint64_t handle)
{
    auto* ref = g_ConVars.Get(handle);
    return ref ? ref->GetConVarData()->ValueOrDefault(-1) : nullptr;
}

bool SendMultipleConVarValues(int32_t slot, const char* const* names, const char* const* values, uint32_t count)
{
    return g_ConVars.Replicate(slot, names, values, count);
}

void ClearPluginConVars(uintptr_t owner)
{
    g_ConVars.ClearPlugin(owner);
}
}  // namespace source2rust
