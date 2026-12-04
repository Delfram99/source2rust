#pragma once

#include <tier0/convar.h>

namespace source2rust::sdk_adapters
{
inline bool ConVarRefAbstract_GetAs_Bool(const ConVarRefAbstract* self, int slot)
{
    return self->GetAs<bool>(CSplitScreenSlot(slot));
}

inline void ConVarRefAbstract_SetAs_Bool(ConVarRefAbstract* self, bool value, int slot)
{
    self->SetAs<bool>(value, CSplitScreenSlot(slot));
}

inline int16 ConVarRefAbstract_GetAs_Int16(const ConVarRefAbstract* self, int slot)
{
    return self->GetAs<int16>(CSplitScreenSlot(slot));
}

inline void ConVarRefAbstract_SetAs_Int16(ConVarRefAbstract* self, int16 value, int slot)
{
    self->SetAs<int16>(value, CSplitScreenSlot(slot));
}

inline uint16 ConVarRefAbstract_GetAs_UInt16(const ConVarRefAbstract* self, int slot)
{
    return self->GetAs<uint16>(CSplitScreenSlot(slot));
}

inline void ConVarRefAbstract_SetAs_UInt16(ConVarRefAbstract* self, uint16 value, int slot)
{
    self->SetAs<uint16>(value, CSplitScreenSlot(slot));
}

inline int32 ConVarRefAbstract_GetAs_Int32(const ConVarRefAbstract* self, int slot)
{
    return self->GetAs<int32>(CSplitScreenSlot(slot));
}

inline void ConVarRefAbstract_SetAs_Int32(ConVarRefAbstract* self, int32 value, int slot)
{
    self->SetAs<int32>(value, CSplitScreenSlot(slot));
}

inline uint32 ConVarRefAbstract_GetAs_UInt32(const ConVarRefAbstract* self, int slot)
{
    return self->GetAs<uint32>(CSplitScreenSlot(slot));
}

inline void ConVarRefAbstract_SetAs_UInt32(ConVarRefAbstract* self, uint32 value, int slot)
{
    self->SetAs<uint32>(value, CSplitScreenSlot(slot));
}

inline int64 ConVarRefAbstract_GetAs_Int64(const ConVarRefAbstract* self, int slot)
{
    return self->GetAs<int64>(CSplitScreenSlot(slot));
}

inline void ConVarRefAbstract_SetAs_Int64(ConVarRefAbstract* self, int64 value, int slot)
{
    self->SetAs<int64>(value, CSplitScreenSlot(slot));
}

inline uint64 ConVarRefAbstract_GetAs_UInt64(const ConVarRefAbstract* self, int slot)
{
    return self->GetAs<uint64>(CSplitScreenSlot(slot));
}

inline void ConVarRefAbstract_SetAs_UInt64(ConVarRefAbstract* self, uint64 value, int slot)
{
    self->SetAs<uint64>(value, CSplitScreenSlot(slot));
}

inline float32 ConVarRefAbstract_GetAs_Float32(const ConVarRefAbstract* self, int slot)
{
    return self->GetAs<float32>(CSplitScreenSlot(slot));
}

inline void ConVarRefAbstract_SetAs_Float32(ConVarRefAbstract* self, float32 value, int slot)
{
    self->SetAs<float32>(value, CSplitScreenSlot(slot));
}

inline float64 ConVarRefAbstract_GetAs_Float64(const ConVarRefAbstract* self, int slot)
{
    return self->GetAs<float64>(CSplitScreenSlot(slot));
}

inline void ConVarRefAbstract_SetAs_Float64(ConVarRefAbstract* self, float64 value, int slot)
{
    self->SetAs<float64>(value, CSplitScreenSlot(slot));
}

inline CUtlString ConVarRefAbstract_GetAs_String(const ConVarRefAbstract* self, int slot)
{
    return self->GetAs<CUtlString>(CSplitScreenSlot(slot));
}

inline void ConVarRefAbstract_SetAs_String(ConVarRefAbstract* self, const CUtlString& value, int slot)
{
    self->SetAs<CUtlString>(value, CSplitScreenSlot(slot));
}

inline Color ConVarRefAbstract_GetAs_Color(const ConVarRefAbstract* self, int slot)
{
    return self->GetAs<Color>(CSplitScreenSlot(slot));
}

inline void ConVarRefAbstract_SetAs_Color(ConVarRefAbstract* self, const Color& value, int slot)
{
    self->SetAs<Color>(value, CSplitScreenSlot(slot));
}

inline Vector2D ConVarRefAbstract_GetAs_Vector2(const ConVarRefAbstract* self, int slot)
{
    return self->GetAs<Vector2D>(CSplitScreenSlot(slot));
}

inline void ConVarRefAbstract_SetAs_Vector2(ConVarRefAbstract* self, const Vector2D& value, int slot)
{
    self->SetAs<Vector2D>(value, CSplitScreenSlot(slot));
}

inline Vector ConVarRefAbstract_GetAs_Vector3(const ConVarRefAbstract* self, int slot)
{
    return self->GetAs<Vector>(CSplitScreenSlot(slot));
}

inline void ConVarRefAbstract_SetAs_Vector3(ConVarRefAbstract* self, const Vector& value, int slot)
{
    self->SetAs<Vector>(value, CSplitScreenSlot(slot));
}

inline Vector4D ConVarRefAbstract_GetAs_Vector4(const ConVarRefAbstract* self, int slot)
{
    return self->GetAs<Vector4D>(CSplitScreenSlot(slot));
}

inline void ConVarRefAbstract_SetAs_Vector4(ConVarRefAbstract* self, const Vector4D& value, int slot)
{
    self->SetAs<Vector4D>(value, CSplitScreenSlot(slot));
}

inline QAngle ConVarRefAbstract_GetAs_QAngle(const ConVarRefAbstract* self, int slot)
{
    return self->GetAs<QAngle>(CSplitScreenSlot(slot));
}

inline void ConVarRefAbstract_SetAs_QAngle(ConVarRefAbstract* self, const QAngle& value, int slot)
{
    self->SetAs<QAngle>(value, CSplitScreenSlot(slot));
}

inline VectorWS ConVarRefAbstract_GetAs_VectorWS(const ConVarRefAbstract* self, int slot)
{
    return self->GetAs<VectorWS>(CSplitScreenSlot(slot));
}

inline void ConVarRefAbstract_SetAs_VectorWS(ConVarRefAbstract* self, const VectorWS& value, int slot)
{
    self->SetAs<VectorWS>(value, CSplitScreenSlot(slot));
}
}  // namespace source2rust::sdk_adapters
