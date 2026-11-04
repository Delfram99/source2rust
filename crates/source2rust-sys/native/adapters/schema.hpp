#pragma once

#include <schemalib/schematype.h>

namespace source2rust::sdk_adapters
{
inline bool CSchemaType_IsA_Builtin(CSchemaType* self)
{
    return self->IsA<CSchemaType_Builtin>();
}

inline CSchemaType_Builtin* CSchemaType_ReinterpretAs_Builtin(CSchemaType* self)
{
    return self->ReinterpretAs<CSchemaType_Builtin>();
}

inline bool CSchemaType_IsA_Ptr(CSchemaType* self)
{
    return self->IsA<CSchemaType_Ptr>();
}

inline CSchemaType_Ptr* CSchemaType_ReinterpretAs_Ptr(CSchemaType* self)
{
    return self->ReinterpretAs<CSchemaType_Ptr>();
}

inline bool CSchemaType_IsA_Atomic(CSchemaType* self)
{
    return self->IsA<CSchemaType_Atomic>();
}

inline CSchemaType_Atomic* CSchemaType_ReinterpretAs_Atomic(CSchemaType* self)
{
    return self->ReinterpretAs<CSchemaType_Atomic>();
}

inline bool CSchemaType_IsA_Atomic_T(CSchemaType* self)
{
    return self->IsA<CSchemaType_Atomic_T>();
}

inline CSchemaType_Atomic_T* CSchemaType_ReinterpretAs_Atomic_T(CSchemaType* self)
{
    return self->ReinterpretAs<CSchemaType_Atomic_T>();
}

inline bool CSchemaType_IsA_Atomic_CollectionOfT(CSchemaType* self)
{
    return self->IsA<CSchemaType_Atomic_CollectionOfT>();
}

inline CSchemaType_Atomic_CollectionOfT* CSchemaType_ReinterpretAs_Atomic_CollectionOfT(CSchemaType* self)
{
    return self->ReinterpretAs<CSchemaType_Atomic_CollectionOfT>();
}

inline bool CSchemaType_IsA_Atomic_TT(CSchemaType* self)
{
    return self->IsA<CSchemaType_Atomic_TT>();
}

inline CSchemaType_Atomic_TT* CSchemaType_ReinterpretAs_Atomic_TT(CSchemaType* self)
{
    return self->ReinterpretAs<CSchemaType_Atomic_TT>();
}

inline bool CSchemaType_IsA_Atomic_I(CSchemaType* self)
{
    return self->IsA<CSchemaType_Atomic_I>();
}

inline CSchemaType_Atomic_I* CSchemaType_ReinterpretAs_Atomic_I(CSchemaType* self)
{
    return self->ReinterpretAs<CSchemaType_Atomic_I>();
}

inline bool CSchemaType_IsA_DeclaredClass(CSchemaType* self)
{
    return self->IsA<CSchemaType_DeclaredClass>();
}

inline CSchemaType_DeclaredClass* CSchemaType_ReinterpretAs_DeclaredClass(CSchemaType* self)
{
    return self->ReinterpretAs<CSchemaType_DeclaredClass>();
}

inline bool CSchemaType_IsA_DeclaredEnum(CSchemaType* self)
{
    return self->IsA<CSchemaType_DeclaredEnum>();
}

inline CSchemaType_DeclaredEnum* CSchemaType_ReinterpretAs_DeclaredEnum(CSchemaType* self)
{
    return self->ReinterpretAs<CSchemaType_DeclaredEnum>();
}

inline bool CSchemaType_IsA_FixedArray(CSchemaType* self)
{
    return self->IsA<CSchemaType_FixedArray>();
}

inline CSchemaType_FixedArray* CSchemaType_ReinterpretAs_FixedArray(CSchemaType* self)
{
    return self->ReinterpretAs<CSchemaType_FixedArray>();
}

inline bool CSchemaType_IsA_Bitfield(CSchemaType* self)
{
    return self->IsA<CSchemaType_Bitfield>();
}

inline CSchemaType_Bitfield* CSchemaType_ReinterpretAs_Bitfield(CSchemaType* self)
{
    return self->ReinterpretAs<CSchemaType_Bitfield>();
}

// SetAs follows the SDK contract: do not call it while a ConVar change callback is active.
}  // namespace source2rust::sdk_adapters
