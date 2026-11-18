#pragma once

#include <engine2/networkgameserverbase.h>
#include <engine2/serversideclient.h>
#include <engine2/ivengineserver2.h>
#include <gameentitysystem.h>
#include <ehandle.h>
#include <tier0/icvar.h>
#include <filesystem/ifilesystem.h>
#include <tier0/utlbuffer.h>
#include <tier0/keyvalues.h>
#include <tier0/logging.h>
#include <networksystem/inetworkmessages.h>
#include <memory>

#include "adapters/convar.hpp"
#include "adapters/schema.hpp"
#include "adapters/vector.hpp"
#include "adapters/protobuf.hpp"

namespace source2rust::sdk_adapters
{
class LoggingRegistry
{
public:
    void Register(ILoggingListener* listener)
    {
        LoggingSystem_RegisterLoggingListener(listener);
    }

    void Unregister(ILoggingListener* listener)
    {
        LoggingSystem_UnregisterLoggingListener(listener);
    }
};

inline LoggingRegistry* LoggingRegistry_Global()
{
    static LoggingRegistry registry;
    return &registry;
}

inline CUtlString CUtlString_FromText(const char* text)
{
    return CUtlString(text);
}

inline const char* CUtlString_Text(const CUtlString* self)
{
    return self->Get();
}

inline void CUtlString_Destroy(CUtlString* self)
{
    std::destroy_at(self);
}

inline CEntitySystem* CEntitySystem_GetGlobal()
{
    return GameEntitySystem();
}

inline CEntityInstance* CEntitySystem_SpawnEntityByClassname(const char* classname, CEntityKeyValues* keyValues, SpawnGroupHandle_t spawnGroup)
{
    auto* system = GameEntitySystem();
    return system && classname && *classname ? system->SpawnEntityByClassname(classname, keyValues, spawnGroup) : nullptr;
}

inline CKV3MemberName CKV3MemberName_FromText(const char* text, UtlSymLargeId_t symbol)
{
    return CKV3MemberName(text, symbol);
}

inline void CServerSideClientBase_ClientPrintfText(CServerSideClientBase* self, const char* text)
{
    self->ClientPrintf("%s", text);
}

inline google::protobuf::Message* CNetMessage_Message(CNetMessage* message)
{
    return message ? static_cast<google::protobuf::Message*>(message->AsProto()) : nullptr;
}

inline void CNetMessage_Delete(CNetMessage* message)
{
    delete message;
}

inline void INetworkGameServer_BroadcastPrintfText(INetworkGameServer* self, const char* text)
{
    self->BroadcastPrintf("%s", text);
}

inline void IVEngineServer2_ClientCommandText(IVEngineServer2* self, int slot, const char* text)
{
    self->ClientCommand(CPlayerSlot(slot), "%s", text);
}

inline int IFileSystem_FPrintfText(IFileSystem* self, FileHandle_t file, const char* text)
{
    return self->FPrintf(file, "%s", text);
}

inline FileFindHandle_t FileFindHandle_Create()
{
    return {};
}

inline CBufferString CBufferString_Create()
{
    return CBufferString();
}

inline const char* CBufferString_Text(const CBufferString* self)
{
    return self->Get();
}

inline void CBufferString_Destroy(CBufferString* self)
{
    std::destroy_at(self);
}

inline CUtlBuffer CUtlBuffer_Create(int grow, int capacity, CUtlBuffer::BufferFlags_t flags)
{
    return CUtlBuffer(grow, capacity, flags);
}

inline const void* CUtlBuffer_Data(const CUtlBuffer* self)
{
    return self->Base();
}

inline int CUtlBuffer_Size(const CUtlBuffer* self)
{
    return self->TellPut();
}

inline void CUtlBuffer_Destroy(CUtlBuffer* self)
{
    std::destroy_at(self);
}

inline void KeyValues_Delete(KeyValues* self)
{
    delete self;
}

using ConVarChangeCallback = void (*)(void*, ConVarRefAbstract*, int, const char*, const char*, ConVarUserInfoSet_t*);
using CallbackDrop = void (*)(void*);

// A nonzero token transfers data ownership until removal or plugin unload.
uintptr_t ICvar_InstallGlobalChangeCallback(ICvar* self, ConVarChangeCallback callback, void* data, CallbackDrop release);
bool ICvar_RemoveGlobalChangeCallback(ICvar* self, uintptr_t token);

// All pointers are borrowed for this game-thread callback only. The payload is protobuf wire data.
using NetworkObserverCallback = void (*)(void* data, int player_slot, int user_id, uint64_t steam_id, int message_id, bool outgoing, int buffer_type, uint64_t time_ns, bool worker,
                                         const char* name, const uint8_t* payload, size_t payload_size, uint64_t dropped);

// Observes calls to CServerSideClientBase::SendNetMessage and INetworkMessageProcessingPreFilter::FilterMessage.
// sample must be live during registration; its concrete vtables must remain loaded until Metamod shuts down.
// A nonzero token owns data until removal/plugin unload. Failure leaves ownership with the caller.
uint64_t NetworkObserver_Subscribe(CServerSideClientBase* sample, bool incoming, bool outgoing, bool payload, int message_id, uint32_t max_events, uint32_t max_bytes,
                                   NetworkObserverCallback callback, void* data, CallbackDrop release);
bool NetworkObserver_Unsubscribe(uint64_t token);
uint64_t NetworkObserver_Dropped(uint64_t token);
}  // namespace source2rust::sdk_adapters
