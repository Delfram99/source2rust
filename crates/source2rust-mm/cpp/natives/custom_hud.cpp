#include "custom_hud.hpp"

#include "../core/sdk/custom_hud.hpp"
#include "../core/sdk/schema_access.hpp"
#include "../core/entities.hpp"

namespace source2rust
{
namespace
{
CCSCustomHudLayout* ResolveTarget(const RSSchemaObject* object, const RSSchemaObject* player, int& slot)
{
    auto* layout = static_cast<CCSCustomHudLayout*>(schema_access::ResolveObjectPointer(object, "CCSCustomHudLayout"));
    slot = -1;
    if (layout && player)
    {
        auto* controller = static_cast<CEntityInstance*>(schema_access::ResolveObjectPointer(player, "CCSPlayerController"));
        if (!controller)
            return nullptr;
        slot = controller->GetEntityIndex().Get() - 1;
        if (slot < 0)
            return nullptr;
    }
    return layout;
}
}  // namespace

int32_t CreateCustomHud(const char* layout, const char* targetName)
{
    if (!layout || !*layout || !targetName || !entities::System())
        return INVALID_EHANDLE_INDEX;
    return CCSCustomHudLayout::Create(layout, targetName);
}

bool CustomHudSetHasClass(const RSSchemaObject* object, const RSSchemaObject* player, const char* panel, const char* className, bool enabled)
{
    int slot;
    auto* layout = ResolveTarget(object, player, slot);
    return layout && panel && className && layout->SetHasClass(panel, className, enabled, slot);
}

bool CustomHudSetDialogVariableString(const RSSchemaObject* object, const RSSchemaObject* player, const char* panel, const char* variable, const char* value)
{
    int slot;
    auto* layout = ResolveTarget(object, player, slot);
    return layout && panel && variable && value && layout->SetDialogVariableString(panel, variable, value, slot);
}

bool CustomHudSetInputCaptureEnabled(const RSSchemaObject* object, const RSSchemaObject* player, bool enabled)
{
    int slot;
    auto* layout = ResolveTarget(object, player, slot);
    auto* state = layout ? layout->GetLayoutState(slot) : nullptr;
    if (!state)
        return false;
    state->m_bInputCaptureEnabled = enabled;
    return true;
}

bool CustomHudIsInputCaptureEnabled(const RSSchemaObject* object, const RSSchemaObject* player, uint8_t* outValue)
{
    int slot;
    auto* layout = ResolveTarget(object, player, slot);
    auto* state = layout ? layout->GetLayoutState(slot) : nullptr;
    if (!state || !outValue)
        return false;
    *outValue = state->m_bInputCaptureEnabled ? 1 : 0;
    return true;
}
}  // namespace source2rust
