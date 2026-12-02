#pragma once

#include <ISmmPlugin.h>
#include "engine2/isource2server.h"
#include "entity2/entityinstance.h"
#include "igamesystem.h"

#include <array>
#include <memory>
#include <unordered_set>

class CTakeDamageInfo;
struct CTakeDamageResult;
class CUserCmd;
class CEntityIOOutput;

namespace source2rust
{

class ListenerHooks
{
public:
    bool Initialize(char* error, std::size_t maxlen);
    void Shutdown();
    void AddEntity(CEntityInstance* entity);
    void RefreshEntities();
    void OnListenerRegistered(int32_t listenerId);

private:
    KHook::Return<void> PostThink(CEntityInstance* pawn);
    KHook::Return<int64_t> TakeDamage(CEntityInstance* entity, CTakeDamageInfo* info, CTakeDamageResult* result);
    KHook::Return<int64_t> TakeDamagePost(CEntityInstance* entity, CTakeDamageInfo* info, CTakeDamageResult* result);
    KHook::Return<int> CanAcquire(void* services, void* item, int method, uint64_t unknown);
    KHook::Return<void> FireOutput(CEntityIOOutput* output, CEntityInstance* activator, CEntityInstance* caller, CPulseArgumentPack* arguments, float delay,
                                   CPulseInputParamMap* parameterMap, const CVariant* value);
    KHook::Return<void> FireOutputPost(CEntityIOOutput* output, CEntityInstance* activator, CEntityInstance* caller, CPulseArgumentPack* arguments, float delay,
                                       CPulseInputParamMap* parameterMap, const CVariant* value);
    KHook::Return<void> TerminateRound(void*, float delay, int reason, int64_t);
    KHook::Return<void*> ProcessUsercmds(CEntityInstance* controller, CUserCmd* commands, int count, bool paused, float margin);
    KHook::Return<void> BuildManifest(IGameSystem*, const EventBuildGameSessionManifest_t* message);
    KHook::Return<void> CheckTransmit(ISource2GameEntities*, CCheckTransmitInfo** infos, int count, CBitVec<16384>&, CBitVec<16384>&, const Entity2Networkable_t**, const uint16*,
                                      int);

    using TouchHook = KHook::Virtual<CEntityInstance, void, CEntityInstance*>;
    using DamageHook = KHook::Function<int64_t, CEntityInstance*, CTakeDamageInfo*, CTakeDamageResult*>;
    using OutputHook = KHook::Function<void, CEntityIOOutput*, CEntityInstance*, CEntityInstance*, CPulseArgumentPack*, float, CPulseInputParamMap*, const CVariant*>;

    struct TouchListener
    {
        int32_t id;
        std::unique_ptr<TouchHook> hook;
        std::unordered_set<void*> tables;

        void Initialize(int32_t listenerId, int offset);
        void AddEntity(CEntityInstance* entity);
        void RefreshEntities();
        KHook::Return<void> OnTouch(CEntityInstance* entity, CEntityInstance* other);
    };

    std::array<TouchListener, 3> m_TouchListeners{};
    std::unique_ptr<KHook::Function<void, CEntityInstance*>> m_PostThink;
    std::unique_ptr<DamageHook> m_TakeDamage;
    std::unique_ptr<KHook::Function<int, void*, void*, int, uint64_t>> m_CanAcquire;
    std::unique_ptr<OutputHook> m_FireOutput;
    std::unique_ptr<KHook::Function<void, void*, float, int, int64_t>> m_TerminateRound;
    std::unique_ptr<KHook::Function<void*, CEntityInstance*, CUserCmd*, int, bool, float>> m_ProcessUsercmds;
    std::unique_ptr<KHook::Function<void, IGameSystem*, const EventBuildGameSessionManifest_t*>> m_BuildManifest;
    std::unique_ptr<KHook::Virtual<ISource2GameEntities, void, CCheckTransmitInfo**, int, CBitVec<16384>&, CBitVec<16384>&, const Entity2Networkable_t**, const uint16*, int>>
        m_CheckTransmit;
};

extern ListenerHooks g_ListenerHooks;

}  // namespace source2rust
