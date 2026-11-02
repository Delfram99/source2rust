#pragma once

#include <engine2/networkgameserverbase.h>
#include <engine2/serversideclient.h>
#include <engine2/ivengineserver2.h>
#include <gameentitysystem.h>
#include <ehandle.h>
#include <schemalib/schematype.h>
#include <tier0/convar.h>
#include <tier0/icvar.h>
#include <tier0/utlvector.h>
#include <filesystem/ifilesystem.h>
#include <tier0/utlbuffer.h>
#include <tier0/keyvalues.h>
#include <memory>

namespace source2rust::sdk_adapters
{
inline bool CSchemaType_IsA_Builtin(CSchemaType* self) { return self->IsA<CSchemaType_Builtin>(); }
inline CSchemaType_Builtin* CSchemaType_ReinterpretAs_Builtin(CSchemaType* self) { return self->ReinterpretAs<CSchemaType_Builtin>(); }
inline bool CSchemaType_IsA_Ptr(CSchemaType* self) { return self->IsA<CSchemaType_Ptr>(); }
inline CSchemaType_Ptr* CSchemaType_ReinterpretAs_Ptr(CSchemaType* self) { return self->ReinterpretAs<CSchemaType_Ptr>(); }
inline bool CSchemaType_IsA_Atomic(CSchemaType* self) { return self->IsA<CSchemaType_Atomic>(); }
inline CSchemaType_Atomic* CSchemaType_ReinterpretAs_Atomic(CSchemaType* self) { return self->ReinterpretAs<CSchemaType_Atomic>(); }
inline bool CSchemaType_IsA_Atomic_T(CSchemaType* self) { return self->IsA<CSchemaType_Atomic_T>(); }
inline CSchemaType_Atomic_T* CSchemaType_ReinterpretAs_Atomic_T(CSchemaType* self) { return self->ReinterpretAs<CSchemaType_Atomic_T>(); }
inline bool CSchemaType_IsA_Atomic_CollectionOfT(CSchemaType* self) { return self->IsA<CSchemaType_Atomic_CollectionOfT>(); }
inline CSchemaType_Atomic_CollectionOfT* CSchemaType_ReinterpretAs_Atomic_CollectionOfT(CSchemaType* self) { return self->ReinterpretAs<CSchemaType_Atomic_CollectionOfT>(); }
inline bool CSchemaType_IsA_Atomic_TT(CSchemaType* self) { return self->IsA<CSchemaType_Atomic_TT>(); }
inline CSchemaType_Atomic_TT* CSchemaType_ReinterpretAs_Atomic_TT(CSchemaType* self) { return self->ReinterpretAs<CSchemaType_Atomic_TT>(); }
inline bool CSchemaType_IsA_Atomic_I(CSchemaType* self) { return self->IsA<CSchemaType_Atomic_I>(); }
inline CSchemaType_Atomic_I* CSchemaType_ReinterpretAs_Atomic_I(CSchemaType* self) { return self->ReinterpretAs<CSchemaType_Atomic_I>(); }
inline bool CSchemaType_IsA_DeclaredClass(CSchemaType* self) { return self->IsA<CSchemaType_DeclaredClass>(); }
inline CSchemaType_DeclaredClass* CSchemaType_ReinterpretAs_DeclaredClass(CSchemaType* self) { return self->ReinterpretAs<CSchemaType_DeclaredClass>(); }
inline bool CSchemaType_IsA_DeclaredEnum(CSchemaType* self) { return self->IsA<CSchemaType_DeclaredEnum>(); }
inline CSchemaType_DeclaredEnum* CSchemaType_ReinterpretAs_DeclaredEnum(CSchemaType* self) { return self->ReinterpretAs<CSchemaType_DeclaredEnum>(); }
inline bool CSchemaType_IsA_FixedArray(CSchemaType* self) { return self->IsA<CSchemaType_FixedArray>(); }
inline CSchemaType_FixedArray* CSchemaType_ReinterpretAs_FixedArray(CSchemaType* self) { return self->ReinterpretAs<CSchemaType_FixedArray>(); }
inline bool CSchemaType_IsA_Bitfield(CSchemaType* self) { return self->IsA<CSchemaType_Bitfield>(); }
inline CSchemaType_Bitfield* CSchemaType_ReinterpretAs_Bitfield(CSchemaType* self) { return self->ReinterpretAs<CSchemaType_Bitfield>(); }
// SetAs follows the SDK contract: do not call it while a ConVar change callback is active.
inline bool ConVarRefAbstract_GetAs_Bool(const ConVarRefAbstract* self, int slot) { return self->GetAs<bool>(CSplitScreenSlot(slot)); }
inline void ConVarRefAbstract_SetAs_Bool(ConVarRefAbstract* self, bool value, int slot) { self->SetAs<bool>(value, CSplitScreenSlot(slot)); }
inline int16 ConVarRefAbstract_GetAs_Int16(const ConVarRefAbstract* self, int slot) { return self->GetAs<int16>(CSplitScreenSlot(slot)); }
inline void ConVarRefAbstract_SetAs_Int16(ConVarRefAbstract* self, int16 value, int slot) { self->SetAs<int16>(value, CSplitScreenSlot(slot)); }
inline uint16 ConVarRefAbstract_GetAs_UInt16(const ConVarRefAbstract* self, int slot) { return self->GetAs<uint16>(CSplitScreenSlot(slot)); }
inline void ConVarRefAbstract_SetAs_UInt16(ConVarRefAbstract* self, uint16 value, int slot) { self->SetAs<uint16>(value, CSplitScreenSlot(slot)); }
inline int32 ConVarRefAbstract_GetAs_Int32(const ConVarRefAbstract* self, int slot) { return self->GetAs<int32>(CSplitScreenSlot(slot)); }
inline void ConVarRefAbstract_SetAs_Int32(ConVarRefAbstract* self, int32 value, int slot) { self->SetAs<int32>(value, CSplitScreenSlot(slot)); }
inline uint32 ConVarRefAbstract_GetAs_UInt32(const ConVarRefAbstract* self, int slot) { return self->GetAs<uint32>(CSplitScreenSlot(slot)); }
inline void ConVarRefAbstract_SetAs_UInt32(ConVarRefAbstract* self, uint32 value, int slot) { self->SetAs<uint32>(value, CSplitScreenSlot(slot)); }
inline int64 ConVarRefAbstract_GetAs_Int64(const ConVarRefAbstract* self, int slot) { return self->GetAs<int64>(CSplitScreenSlot(slot)); }
inline void ConVarRefAbstract_SetAs_Int64(ConVarRefAbstract* self, int64 value, int slot) { self->SetAs<int64>(value, CSplitScreenSlot(slot)); }
inline uint64 ConVarRefAbstract_GetAs_UInt64(const ConVarRefAbstract* self, int slot) { return self->GetAs<uint64>(CSplitScreenSlot(slot)); }
inline void ConVarRefAbstract_SetAs_UInt64(ConVarRefAbstract* self, uint64 value, int slot) { self->SetAs<uint64>(value, CSplitScreenSlot(slot)); }
inline float32 ConVarRefAbstract_GetAs_Float32(const ConVarRefAbstract* self, int slot) { return self->GetAs<float32>(CSplitScreenSlot(slot)); }
inline void ConVarRefAbstract_SetAs_Float32(ConVarRefAbstract* self, float32 value, int slot) { self->SetAs<float32>(value, CSplitScreenSlot(slot)); }
inline float64 ConVarRefAbstract_GetAs_Float64(const ConVarRefAbstract* self, int slot) { return self->GetAs<float64>(CSplitScreenSlot(slot)); }
inline void ConVarRefAbstract_SetAs_Float64(ConVarRefAbstract* self, float64 value, int slot) { self->SetAs<float64>(value, CSplitScreenSlot(slot)); }
inline CUtlString ConVarRefAbstract_GetAs_String(const ConVarRefAbstract* self, int slot) { return self->GetAs<CUtlString>(CSplitScreenSlot(slot)); }
inline void ConVarRefAbstract_SetAs_String(ConVarRefAbstract* self, const CUtlString& value, int slot) { self->SetAs<CUtlString>(value, CSplitScreenSlot(slot)); }
inline Color ConVarRefAbstract_GetAs_Color(const ConVarRefAbstract* self, int slot) { return self->GetAs<Color>(CSplitScreenSlot(slot)); }
inline void ConVarRefAbstract_SetAs_Color(ConVarRefAbstract* self, const Color& value, int slot) { self->SetAs<Color>(value, CSplitScreenSlot(slot)); }
inline Vector2D ConVarRefAbstract_GetAs_Vector2(const ConVarRefAbstract* self, int slot) { return self->GetAs<Vector2D>(CSplitScreenSlot(slot)); }
inline void ConVarRefAbstract_SetAs_Vector2(ConVarRefAbstract* self, const Vector2D& value, int slot) { self->SetAs<Vector2D>(value, CSplitScreenSlot(slot)); }
inline Vector ConVarRefAbstract_GetAs_Vector3(const ConVarRefAbstract* self, int slot) { return self->GetAs<Vector>(CSplitScreenSlot(slot)); }
inline void ConVarRefAbstract_SetAs_Vector3(ConVarRefAbstract* self, const Vector& value, int slot) { self->SetAs<Vector>(value, CSplitScreenSlot(slot)); }
inline Vector4D ConVarRefAbstract_GetAs_Vector4(const ConVarRefAbstract* self, int slot) { return self->GetAs<Vector4D>(CSplitScreenSlot(slot)); }
inline void ConVarRefAbstract_SetAs_Vector4(ConVarRefAbstract* self, const Vector4D& value, int slot) { self->SetAs<Vector4D>(value, CSplitScreenSlot(slot)); }
inline QAngle ConVarRefAbstract_GetAs_QAngle(const ConVarRefAbstract* self, int slot) { return self->GetAs<QAngle>(CSplitScreenSlot(slot)); }
inline void ConVarRefAbstract_SetAs_QAngle(ConVarRefAbstract* self, const QAngle& value, int slot) { self->SetAs<QAngle>(value, CSplitScreenSlot(slot)); }
inline VectorWS ConVarRefAbstract_GetAs_VectorWS(const ConVarRefAbstract* self, int slot) { return self->GetAs<VectorWS>(CSplitScreenSlot(slot)); }
inline void ConVarRefAbstract_SetAs_VectorWS(ConVarRefAbstract* self, const VectorWS& value, int slot) { self->SetAs<VectorWS>(value, CSplitScreenSlot(slot)); }

inline CUtlString CUtlString_FromText(const char* text) { return CUtlString(text); }
inline const char* CUtlString_Text(const CUtlString* self) { return self->Get(); }
inline void CUtlString_Destroy(CUtlString* self) { std::destroy_at(self); }
inline CEntitySystem* CEntitySystem_GetGlobal() { return GameEntitySystem(); }
inline CKV3MemberName CKV3MemberName_FromText(const char* text, UtlSymLargeId_t symbol) { return CKV3MemberName(text, symbol); }

template<class T> struct LessContext
{
    bool (*callback)(const T*, const T*, void*);
    void* data;
    static bool Invoke(const T& a, const T& b, void* context)
    {
        const auto& self = *static_cast<LessContext*>(context);
        return self.callback(std::addressof(a), std::addressof(b), self.data);
    }
};
using IntVectorBaseElement = int;
using IntVectorBaseLess = bool (*)(const IntVectorBaseElement*, const IntVectorBaseElement*, void*);
using IntVectorBaseMatch = bool (*)(const IntVectorBaseElement*, void*);
inline void IntVectorBase_SortWith(CUtlVectorBase<int>* self, IntVectorBaseLess callback, void* data)
{
    LessContext<int> context{callback, data};
    self->Sort(&LessContext<int>::Invoke, &context);
}
inline void IntVectorBase_SortPredicateWith(CUtlVectorBase<int>* self, IntVectorBaseLess callback, void* data)
{
    self->SortPredicate([=](const auto& a, const auto& b) { return callback(std::addressof(a), std::addressof(b), data); });
}
inline int IntVectorBase_FindMatchWith(const CUtlVectorBase<int>* self, IntVectorBaseMatch callback, void* data)
{
    return self->FindMatch([=](const auto& value) { return callback(std::addressof(value), data); });
}
inline int IntVectorBase_SortedFindWith(const CUtlVectorBase<int>* self, const IntVectorBaseElement& value, IntVectorBaseLess callback, void* data)
{
    LessContext<int> context{callback, data};
    return self->SortedFind(value, &LessContext<int>::Invoke, &context);
}
inline int IntVectorBase_SortedFindLessOrEqualWith(const CUtlVectorBase<int>* self, const IntVectorBaseElement& value, IntVectorBaseLess callback, void* data)
{
    LessContext<int> context{callback, data};
    return self->SortedFindLessOrEqual(value, &LessContext<int>::Invoke, &context);
}
inline int IntVectorBase_SortedFindLessOrEqualRangeWith(const CUtlVectorBase<int>* self, const IntVectorBaseElement& value, IntVectorBaseLess callback, void* data, int start, int stop)
{
    LessContext<int> context{callback, data};
    return self->SortedFindLessOrEqual(value, &LessContext<int>::Invoke, &context, start, stop);
}
inline int IntVectorBase_SortedInsertWith(CUtlVectorBase<int>* self, const IntVectorBaseElement& value, IntVectorBaseLess callback, void* data)
{
    LessContext<int> context{callback, data};
    return self->SortedInsert(value, &LessContext<int>::Invoke, &context);
}
using ClientVectorBaseElement = CServerSideClientBase*;
using ClientVectorBaseLess = bool (*)(const ClientVectorBaseElement*, const ClientVectorBaseElement*, void*);
using ClientVectorBaseMatch = bool (*)(const ClientVectorBaseElement*, void*);
inline void ClientVectorBase_SortWith(CUtlVectorBase<CServerSideClientBase*>* self, ClientVectorBaseLess callback, void* data)
{
    LessContext<CServerSideClientBase*> context{callback, data};
    self->Sort(&LessContext<CServerSideClientBase*>::Invoke, &context);
}
inline void ClientVectorBase_SortPredicateWith(CUtlVectorBase<CServerSideClientBase*>* self, ClientVectorBaseLess callback, void* data)
{
    self->SortPredicate([=](const auto& a, const auto& b) { return callback(std::addressof(a), std::addressof(b), data); });
}
inline int ClientVectorBase_FindMatchWith(const CUtlVectorBase<CServerSideClientBase*>* self, ClientVectorBaseMatch callback, void* data)
{
    return self->FindMatch([=](const auto& value) { return callback(std::addressof(value), data); });
}
inline int ClientVectorBase_SortedFindWith(const CUtlVectorBase<CServerSideClientBase*>* self, const ClientVectorBaseElement& value, ClientVectorBaseLess callback, void* data)
{
    LessContext<CServerSideClientBase*> context{callback, data};
    return self->SortedFind(value, &LessContext<CServerSideClientBase*>::Invoke, &context);
}
inline int ClientVectorBase_SortedFindLessOrEqualWith(const CUtlVectorBase<CServerSideClientBase*>* self, const ClientVectorBaseElement& value, ClientVectorBaseLess callback, void* data)
{
    LessContext<CServerSideClientBase*> context{callback, data};
    return self->SortedFindLessOrEqual(value, &LessContext<CServerSideClientBase*>::Invoke, &context);
}
inline int ClientVectorBase_SortedFindLessOrEqualRangeWith(const CUtlVectorBase<CServerSideClientBase*>* self, const ClientVectorBaseElement& value, ClientVectorBaseLess callback, void* data, int start, int stop)
{
    LessContext<CServerSideClientBase*> context{callback, data};
    return self->SortedFindLessOrEqual(value, &LessContext<CServerSideClientBase*>::Invoke, &context, start, stop);
}
inline int ClientVectorBase_SortedInsertWith(CUtlVectorBase<CServerSideClientBase*>* self, const ClientVectorBaseElement& value, ClientVectorBaseLess callback, void* data)
{
    LessContext<CServerSideClientBase*> context{callback, data};
    return self->SortedInsert(value, &LessContext<CServerSideClientBase*>::Invoke, &context);
}
inline void CServerSideClientBase_ClientPrintfText(CServerSideClientBase* self, const char* text) { self->ClientPrintf("%s", text); }
inline void INetworkGameServer_BroadcastPrintfText(INetworkGameServer* self, const char* text) { self->BroadcastPrintf("%s", text); }
inline void IVEngineServer2_ClientCommandText(IVEngineServer2* self, int slot, const char* text) { self->ClientCommand(CPlayerSlot(slot), "%s", text); }

inline int IFileSystem_FPrintfText(IFileSystem* self, FileHandle_t file, const char* text) { return self->FPrintf(file, "%s", text); }
inline FileFindHandle_t FileFindHandle_Create() { return {}; }
inline CBufferString CBufferString_Create() { return CBufferString(); }
inline const char* CBufferString_Text(const CBufferString* self) { return self->Get(); }
inline void CBufferString_Destroy(CBufferString* self) { std::destroy_at(self); }
inline CUtlBuffer CUtlBuffer_Create(int grow, int capacity, CUtlBuffer::BufferFlags_t flags) { return CUtlBuffer(grow, capacity, flags); }
inline const void* CUtlBuffer_Data(const CUtlBuffer* self) { return self->Base(); }
inline int CUtlBuffer_Size(const CUtlBuffer* self) { return self->TellPut(); }
inline void CUtlBuffer_Destroy(CUtlBuffer* self) { std::destroy_at(self); }
inline void KeyValues_Delete(KeyValues* self) { delete self; }

using ConVarChangeCallback = void (*)(void*, ConVarRefAbstract*, int, const char*, const char*, ConVarUserInfoSet_t*);
using CallbackDrop = void (*)(void*);
// A nonzero token transfers data ownership until removal or plugin unload.
uintptr_t ICvar_InstallGlobalChangeCallback(ICvar* self, ConVarChangeCallback callback, void* data, CallbackDrop release);
bool ICvar_RemoveGlobalChangeCallback(ICvar* self, uintptr_t token);

// All pointers are borrowed for this game-thread callback only. The payload is protobuf wire data.
using NetworkObserverCallback = void (*)(void* data, int player_slot, int user_id, uint64_t steam_id, int message_id, bool outgoing, int buffer_type,
    uint64_t time_ns, bool worker, const char* name, const uint8_t* payload, size_t payload_size, uint64_t dropped);
// Observes calls to CServerSideClientBase::SendNetMessage and INetworkMessageProcessingPreFilter::FilterMessage.
// sample must be live during registration; its concrete vtables must remain loaded until Metamod shuts down.
// A nonzero token owns data until removal/plugin unload. Failure leaves ownership with the caller.
uint64_t NetworkObserver_Subscribe(CServerSideClientBase* sample, bool incoming, bool outgoing,
    bool payload, int message_id, uint32_t max_events, uint32_t max_bytes, NetworkObserverCallback callback, void* data, CallbackDrop release);
bool NetworkObserver_Unsubscribe(uint64_t token);
uint64_t NetworkObserver_Dropped(uint64_t token);
}
