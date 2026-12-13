#include "custom_hud.hpp"

#include "../core/sdk/custom_hud.hpp"

namespace source2rust
{
int32_t CreateCustomHud(const char* layout, const char* targetName)
{
    return custom_hud::Create(layout, targetName);
}

bool CustomHudSetHasClass(const RSSchemaObject* object, const RSSchemaObject* player, const char* panel, const char* className, bool enabled)
{
    custom_hud::Target target;
    return panel && className && target.Resolve(object, player) && target.SetHasClass(panel, className, enabled);
}

bool CustomHudSetDialogVariableString(const RSSchemaObject* object, const RSSchemaObject* player, const char* panel, const char* variable, const char* value)
{
    custom_hud::Target target;
    return panel && variable && value && target.Resolve(object, player) && target.SetDialogVariableString(panel, variable, value);
}

bool CustomHudSetInputCaptureEnabled(const RSSchemaObject* object, const RSSchemaObject* player, bool enabled)
{
    custom_hud::Target target;
    return target.Resolve(object, player) && target.SetInputCaptureEnabled(enabled);
}

bool CustomHudIsInputCaptureEnabled(const RSSchemaObject* object, const RSSchemaObject* player, uint8_t* outValue)
{
    custom_hud::Target target;
    if (!outValue || !target.Resolve(object, player, false))
        return false;

    *outValue = target.IsInputCaptureEnabled() ? 1 : 0;
    return true;
}
}  // namespace source2rust
