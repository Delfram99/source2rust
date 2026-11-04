//! Native storage types, constants and aliases.

/// C++: `AppSystemInfo_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct AppSystemInfo_t {
    _storage: [core::mem::MaybeUninit<u8>; 16],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `C2S_CONNECT_Message`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct C2S_CONNECT_Message {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CAtomicMutex`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CAtomicMutex {
    _storage: [core::mem::MaybeUninit<u8>; 16],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CBitVec<16384>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct CBitVec_16384_bc930745 {
    _storage: [core::mem::MaybeUninit<u8>; 2048],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CBitVec<64>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct CBitVec_64_74506a01 {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CBufferString`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CBufferString {
    _storage: [core::mem::MaybeUninit<u8>; 16],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CCircularBuffer`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CCircularBuffer {
    _storage: [core::mem::MaybeUninit<u8>; 24],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CClientFrame`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CClientFrame {
    _storage: [core::mem::MaybeUninit<u8>; 6184],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CCommand`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CCommand {
    _storage: [core::mem::MaybeUninit<u8>; 1640],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CCommandContext`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct CCommandContext {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CCompressedResourceManifestRefCounted`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CCompressedResourceManifestRefCounted {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CConCommandMemberAccessor<CSchemaSystem>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CConCommandMemberAccessor_CSchemaSystem_5550d0d0 {
    _storage: [core::mem::MaybeUninit<u8>; 64],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CConVar<int>`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CConVar_int_01713f26 {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CConcreteEntityList`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CConcreteEntityList {
    _storage: [core::mem::MaybeUninit<u8>; 2680],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CEntityClass`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CEntityClass {
    _storage: [core::mem::MaybeUninit<u8>; 296],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CEntityClassInfo`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CEntityClassInfo {
    _storage: [core::mem::MaybeUninit<u8>; 56],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `std::remove_reference_t<decltype(std::declval<CEntityClass>().m_AllHelpers)>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CEntityClass_m_AllHelpers_type {
    _storage: [core::mem::MaybeUninit<u8>; 24],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `std::remove_reference_t<decltype(std::declval<CEntityClass>().m_ComponentOffsets)>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CEntityClass_m_ComponentOffsets_type {
    _storage: [core::mem::MaybeUninit<u8>; 24],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `std::remove_reference_t<decltype(std::declval<CEntityClass>().m_classOutputInfos)>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CEntityClass_m_classOutputInfos_type {
    _storage: [core::mem::MaybeUninit<u8>; 24],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CEntityHandle`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct CEntityHandle {
    _storage: [core::mem::MaybeUninit<u8>; 4],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CEntityIdentity`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CEntityIdentity {
    _storage: [core::mem::MaybeUninit<u8>; 112],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CEntityIndex`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct CEntityIndex {
    _storage: [core::mem::MaybeUninit<u8>; 4],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CEntityInstance`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CEntityInstance {
    _storage: [core::mem::MaybeUninit<u8>; 48],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CEntityKeyValues`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CEntityKeyValues {
    _storage: [core::mem::MaybeUninit<u8>; 56],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CEntityKeyValues::Iterator_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CEntityKeyValues_Iterator_t {
    _storage: [core::mem::MaybeUninit<u8>; 16],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CEntityLump`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CEntityLump {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CEntityPrecacheContext`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CEntityPrecacheContext {
    _storage: [core::mem::MaybeUninit<u8>; 24],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CEntityResourceManifestLock`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(16))]
pub struct CEntityResourceManifestLock {
    _storage: [core::mem::MaybeUninit<u8>; 96],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CEntitySharedPulseSignature`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CEntitySharedPulseSignature {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CEntitySystem`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(16))]
pub struct CEntitySystem {
    _storage: [core::mem::MaybeUninit<u8>; 8480],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `std::remove_reference_t<decltype(std::declval<CEntitySystem>().m_DataDescKeyUnserializers)>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CEntitySystem_m_DataDescKeyUnserializers_type {
    _storage: [core::mem::MaybeUninit<u8>; 32],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `std::remove_reference_t<decltype(std::declval<CEntitySystem>().m_queuedCreations)>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CEntitySystem_m_queuedCreations_type {
    _storage: [core::mem::MaybeUninit<u8>; 24],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `std::remove_reference_t<decltype(std::declval<CEntitySystem>().m_queuedDeallocations)>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CEntitySystem_m_queuedDeallocations_type {
    _storage: [core::mem::MaybeUninit<u8>; 24],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `std::remove_reference_t<decltype(std::declval<CEntitySystem>().m_queuedDeferredDeletions)>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CEntitySystem_m_queuedDeferredDeletions_type {
    _storage: [core::mem::MaybeUninit<u8>; 24],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `std::remove_reference_t<decltype(std::declval<CEntitySystem>().m_queuedDeletions)>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CEntitySystem_m_queuedDeletions_type {
    _storage: [core::mem::MaybeUninit<u8>; 24],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `std::remove_reference_t<decltype(std::declval<CEntitySystem>().m_queuedDormancyChanges)>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CEntitySystem_m_queuedDormancyChanges_type {
    _storage: [core::mem::MaybeUninit<u8>; 24],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CEventDispatcher<CEventIDManager_Default>`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CEventDispatcher_CEventIDManager_Default_1c08bc6f {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CEventQueue`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CEventQueue {
    _storage: [core::mem::MaybeUninit<u8>; 264],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CFieldPath`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CFieldPath {
    _storage: [core::mem::MaybeUninit<u8>; 32],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CFrameSnapshot`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CFrameSnapshot {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CFrameSnapshotManager`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CFrameSnapshotManager {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CGameInfo`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CGameInfo {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CGamestatsData`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CGamestatsData {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CGlobalVars`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CGlobalVars {
    _storage: [core::mem::MaybeUninit<u8>; 128],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CGlobalVarsBase`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CGlobalVarsBase {
    _storage: [core::mem::MaybeUninit<u8>; 96],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CKV3Arena`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CKV3Arena {
    _storage: [core::mem::MaybeUninit<u8>; 4608],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CKV3MemberName`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CKV3MemberName {
    _storage: [core::mem::MaybeUninit<u8>; 16],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CKV3TransferLoadContext`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CKV3TransferLoadContext {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CKV3TransferSaveContext`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CKV3TransferSaveContext {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CKeyValues3Iterator`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CKeyValues3Iterator {
    _storage: [core::mem::MaybeUninit<u8>; 88],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CKeyValues3Table`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CKeyValues3Table {
    _storage: [core::mem::MaybeUninit<u8>; 192],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CMsgPlayerInfo`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CMsgPlayerInfo {
    _storage: [core::mem::MaybeUninit<u8>; 56],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CMsgSource2NetworkFlowQuality`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CMsgSource2NetworkFlowQuality {
    _storage: [core::mem::MaybeUninit<u8>; 304],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CMsgVoiceAudio`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CMsgVoiceAudio {
    _storage: [core::mem::MaybeUninit<u8>; 88],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CNetMessage`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CNetMessage {
    _storage: [core::mem::MaybeUninit<u8>; 48],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CNetMessagePB<CBaseCmdKeyValues<CCLCMsg_CmdKeyValues>>`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CNetMessagePB_CBaseCmdKeyValues_CCLCMsg_CmdKeyValues_a86eba1d {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CNetMessagePB<CCLCMsg_BaselineAck>`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CNetMessagePB_CCLCMsg_BaselineAck_dc3eeaaa {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CNetMessagePB<CCLCMsg_ClientInfo>`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CNetMessagePB_CCLCMsg_ClientInfo_09055ebd {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CNetMessagePB<CCLCMsg_Diagnostic>`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CNetMessagePB_CCLCMsg_Diagnostic_d5c5fbc1 {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CNetMessagePB<CCLCMsg_HltvFixupOperatorTick>`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CNetMessagePB_CCLCMsg_HltvFixupOperatorTick_b01ff7de {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CNetMessagePB<CCLCMsg_HltvReplay>`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CNetMessagePB_CCLCMsg_HltvReplay_25cac860 {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CNetMessagePB<CCLCMsg_LoadingProgress>`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CNetMessagePB_CCLCMsg_LoadingProgress_748b0bb5 {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CNetMessagePB<CCLCMsg_Move>`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CNetMessagePB_CCLCMsg_Move_115f2b3d {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CNetMessagePB<CCLCMsg_RconServerDetails>`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CNetMessagePB_CCLCMsg_RconServerDetails_48f79831 {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CNetMessagePB<CCLCMsg_RespondCvarValue>`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CNetMessagePB_CCLCMsg_RespondCvarValue_231b4b51 {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CNetMessagePB<CCLCMsg_SplitPlayerConnect>`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CNetMessagePB_CCLCMsg_SplitPlayerConnect_f409acd8 {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CNetMessagePB<CCLCMsg_SplitPlayerDisconnect>`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CNetMessagePB_CCLCMsg_SplitPlayerDisconnect_757589ce {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CNetMessagePB<CCLCMsg_VoiceData>`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CNetMessagePB_CCLCMsg_VoiceData_8eb88921 {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CNetMessagePB<CNETMsg_SetConVar>`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CNetMessagePB_CNETMsg_SetConVar_c036ddbd {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CNetMessagePB<CNETMsg_SignonState>`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CNetMessagePB_CNETMsg_SignonState_de860349 {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CNetMessagePB<CNETMsg_SpawnGroup_LoadCompleted>`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CNetMessagePB_CNETMsg_SpawnGroup_LoadCompleted_9fe82fd4 {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CNetMessagePB<CNETMsg_StringCmd>`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CNetMessagePB_CNETMsg_StringCmd_0a59812a {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CNetMessagePB<CNETMsg_Tick>`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CNetMessagePB_CNETMsg_Tick_e6c29609 {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CNetMessagePB<CSVCMsg_UserMessage>`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CNetMessagePB_CSVCMsg_UserMessage_56f14ba7 {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CNetMessagePB<NetMessageConnectionClosed>`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CNetMessagePB_NetMessageConnectionClosed_ddd7236a {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CNetMessagePB<NetMessageConnectionCrashed>`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CNetMessagePB_NetMessageConnectionCrashed_acea3de8 {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CNetMessagePB<NetMessagePacketEnd>`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CNetMessagePB_NetMessagePacketEnd_e0d5169e {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CNetMessagePB<NetMessagePacketStart>`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CNetMessagePB_NetMessagePacketStart_24d0965f {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CNetMessagePB<NetMessageSplitscreenUserChanged>`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CNetMessagePB_NetMessageSplitscreenUserChanged_8a4149c9 {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CNetworkGameServerBase`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CNetworkGameServerBase {
    _storage: [core::mem::MaybeUninit<u8>; 1808],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CNetworkGameServerBase::WorldGroupList_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CNetworkGameServerBase_WorldGroupList_t {
    _storage: [core::mem::MaybeUninit<u8>; 32],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CNetworkSerializerClassInfo`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CNetworkSerializerClassInfo {
    _storage: [core::mem::MaybeUninit<u8>; 456],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CNetworkSerializerClassInfo::ExcludeIncludeFilter_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CNetworkSerializerClassInfo_ExcludeIncludeFilter_t {
    _storage: [core::mem::MaybeUninit<u8>; 48],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CNetworkSerializerCodeGenDatabase`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CNetworkSerializerCodeGenDatabase {
    _storage: [core::mem::MaybeUninit<u8>; 136],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CNetworkSerializerFieldInfo`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CNetworkSerializerFieldInfo {
    _storage: [core::mem::MaybeUninit<u8>; 344],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CPeerToPeerAddress`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CPeerToPeerAddress {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CPlayerSlot`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct CPlayerSlot {
    _storage: [core::mem::MaybeUninit<u8>; 4],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CPlayerUserId`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(2))]
pub struct CPlayerUserId {
    _storage: [core::mem::MaybeUninit<u8>; 2],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CPulseAPIExtensionRegistrationContext`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CPulseAPIExtensionRegistrationContext {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CPulseArgumentPack`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CPulseArgumentPack {
    _storage: [core::mem::MaybeUninit<u8>; 144],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CPulseInputParamMap`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CPulseInputParamMap {
    _storage: [core::mem::MaybeUninit<u8>; 24],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CResourceName`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CResourceName {
    _storage: [core::mem::MaybeUninit<u8>; 224],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CSVCMsg_ServerInfo_t`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CSVCMsg_ServerInfo_t {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CSchemaClassInfo`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CSchemaClassInfo {
    _storage: [core::mem::MaybeUninit<u8>; 112],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CSchemaEnumInfo`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CSchemaEnumInfo {
    _storage: [core::mem::MaybeUninit<u8>; 72],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CSchemaPtrMap<AtomicTypeInfo_CollectionOfT_t, CSchemaType_Atomic_CollectionOfT *>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CSchemaPtrMap_AtomicTypeInfo_CollectionOfT_t_CSchemaType_Atomic_CollectionOfT_591c1c76 {
    _storage: [core::mem::MaybeUninit<u8>; 48],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CSchemaPtrMap<AtomicTypeInfo_I_t, CSchemaType_Atomic_I *>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CSchemaPtrMap_AtomicTypeInfo_I_t_CSchemaType_Atomic_I_4873e192 {
    _storage: [core::mem::MaybeUninit<u8>; 48],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CSchemaPtrMap<AtomicTypeInfo_TT_t, CSchemaType_Atomic_TT *>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CSchemaPtrMap_AtomicTypeInfo_TT_t_CSchemaType_Atomic_TT_f82d21cf {
    _storage: [core::mem::MaybeUninit<u8>; 48],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CSchemaPtrMap<AtomicTypeInfo_T_t, CSchemaType_Atomic_T *>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CSchemaPtrMap_AtomicTypeInfo_T_t_CSchemaType_Atomic_T_90caa5ac {
    _storage: [core::mem::MaybeUninit<u8>; 48],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CSchemaPtrMap<SchemaMetaInfoHandle_t<CSchemaType>, CSchemaType_Ptr *>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CSchemaPtrMap_SchemaMetaInfoHandle_t_CSchemaType_CSchemaType_Ptr_65da5c7e {
    _storage: [core::mem::MaybeUninit<u8>; 48],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CSchemaPtrMap<TypeAndCountInfo_t, CSchemaType_FixedArray *>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CSchemaPtrMap_TypeAndCountInfo_t_CSchemaType_FixedArray_17e727e9 {
    _storage: [core::mem::MaybeUninit<u8>; 48],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CSchemaPtrMap<int, CSchemaType_Atomic *>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CSchemaPtrMap_int_CSchemaType_Atomic_865b4a92 {
    _storage: [core::mem::MaybeUninit<u8>; 48],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CSchemaPtrMap<int, CSchemaType_Bitfield *>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CSchemaPtrMap_int_CSchemaType_Bitfield_2521155f {
    _storage: [core::mem::MaybeUninit<u8>; 48],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CSchemaPtrMap<int, SchemaMetaInfoHandle_t<SchemaAtomicTypeInfo_t>>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CSchemaPtrMap_int_SchemaMetaInfoHandle_t_SchemaAtomicTypeInfo_t_a0729db0 {
    _storage: [core::mem::MaybeUninit<u8>; 48],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CSchemaPtrMap<unsigned int, CSchemaType_DeclaredClass *>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CSchemaPtrMap_unsigned_int_CSchemaType_DeclaredClass_74a6a9a1 {
    _storage: [core::mem::MaybeUninit<u8>; 48],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CSchemaPtrMap<unsigned int, CSchemaType_DeclaredEnum *>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CSchemaPtrMap_unsigned_int_CSchemaType_DeclaredEnum_f513a291 {
    _storage: [core::mem::MaybeUninit<u8>; 48],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CSchemaSystem`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CSchemaSystem {
    _storage: [core::mem::MaybeUninit<u8>; 760],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CSchemaSystemTypeScope`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(16))]
pub struct CSchemaSystemTypeScope {
    _storage: [core::mem::MaybeUninit<u8>; 38464],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `std::remove_reference_t<decltype(std::declval<CSchemaSystem>().m_BindingsAddressRanges)>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CSchemaSystem_m_BindingsAddressRanges_type {
    _storage: [core::mem::MaybeUninit<u8>; 120],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `std::remove_reference_t<decltype(std::declval<CSchemaSystem>().m_DetectedSchemaMismatches)>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CSchemaSystem_m_DetectedSchemaMismatches_type {
    _storage: [core::mem::MaybeUninit<u8>; 24],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CSchemaType`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CSchemaType {
    _storage: [core::mem::MaybeUninit<u8>; 32],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CSchemaType_Atomic`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CSchemaType_Atomic {
    _storage: [core::mem::MaybeUninit<u8>; 48],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CSchemaType_Atomic_CollectionOfT`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CSchemaType_Atomic_CollectionOfT {
    _storage: [core::mem::MaybeUninit<u8>; 80],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CSchemaType_Atomic_I`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CSchemaType_Atomic_I {
    _storage: [core::mem::MaybeUninit<u8>; 56],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CSchemaType_Atomic_T`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CSchemaType_Atomic_T {
    _storage: [core::mem::MaybeUninit<u8>; 56],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CSchemaType_Atomic_TT`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CSchemaType_Atomic_TT {
    _storage: [core::mem::MaybeUninit<u8>; 64],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CSchemaType_Bitfield`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CSchemaType_Bitfield {
    _storage: [core::mem::MaybeUninit<u8>; 32],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CSchemaType_Builtin`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CSchemaType_Builtin {
    _storage: [core::mem::MaybeUninit<u8>; 40],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CSchemaType_DeclaredClass`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CSchemaType_DeclaredClass {
    _storage: [core::mem::MaybeUninit<u8>; 48],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CSchemaType_DeclaredEnum`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CSchemaType_DeclaredEnum {
    _storage: [core::mem::MaybeUninit<u8>; 48],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CSchemaType_FixedArray`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CSchemaType_FixedArray {
    _storage: [core::mem::MaybeUninit<u8>; 48],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CSchemaType_Ptr`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CSchemaType_Ptr {
    _storage: [core::mem::MaybeUninit<u8>; 40],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CScriptComponent`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CScriptComponent {
    _storage: [core::mem::MaybeUninit<u8>; 56],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CServerChangelevelState`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CServerChangelevelState {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CServerSideClientBase`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(16))]
pub struct CServerSideClientBase {
    _storage: [core::mem::MaybeUninit<u8>; 3024],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CServerSideClientBase::BuildServerInfoMessageAsync_t`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CServerSideClientBase_BuildServerInfoMessageAsync_t {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CServerSideClientBase::NetSpikeTrace_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CServerSideClientBase_NetSpikeTrace_t {
    _storage: [core::mem::MaybeUninit<u8>; 40],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CSharedEdictChangeInfo`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CSharedEdictChangeInfo {
    _storage: [core::mem::MaybeUninit<u8>; 2352016],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CSmartPtr<CThreadedJob>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CSmartPtr_CThreadedJob_a2968bd4 {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CSplitScreenSlot`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct CSplitScreenSlot {
    _storage: [core::mem::MaybeUninit<u8>; 4],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CSteamID`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(1))]
pub struct CSteamID {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CTSQueue<CDelayedCallBase<CServerSideClientBase> *, false>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(16))]
pub struct CTSQueue_CDelayedCallBase_CServerSideClientBase_false_9736ab36 {
    _storage: [core::mem::MaybeUninit<u8>; 64],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CTvDirectDemoRecorder`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CTvDirectDemoRecorder {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlAbstractDelegate`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CUtlAbstractDelegate {
    _storage: [core::mem::MaybeUninit<u8>; 24],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlBuffer`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CUtlBuffer {
    _storage: [core::mem::MaybeUninit<u8>; 80],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlDelegate<bool (const char *, const SetStringUserDataRequest_t *, CUtlVector<CUtlString, int, CUtlVectorMemory_Growable<CUtlString, int, 0>> *)>`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CUtlDelegate_bool_const_char_const_SetStringUserDataRequest_t_CUtlVector_CUtlString_int_CUtlVectorMemory_Growabl_142a8015 {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlDelegate<void (INetworkStringTable *, int, const char *, const SetStringUserDataRequest_t *)>`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CUtlDelegate_void_INetworkStringTable_int_const_char_const_SetStringUserDataRequest_t_363f197f {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlDelegate<void (const CUtlStringToken &, const char *)>`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CUtlDelegate_void_const_CUtlStringToken_const_char_40eac240 {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlDelegate<void (int, const EntitySpawnInfo_t *)>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CUtlDelegate_void_int_const_EntitySpawnInfo_t_1564bc4a {
    _storage: [core::mem::MaybeUninit<u8>; 24],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlDict<CNetworkSerializerCodeGenDatabase::EnumInfo_t, int, 2>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CUtlDict_CNetworkSerializerCodeGenDatabase_EnumInfo_t_int_2_95d347f7 {
    _storage: [core::mem::MaybeUninit<u8>; 40],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlDict<CUtlString, int, 2>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CUtlDict_CUtlString_int_2_c1c260da {
    _storage: [core::mem::MaybeUninit<u8>; 40],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlDict<empty_t, int, 2>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CUtlDict_empty_t_int_2_96e5837a {
    _storage: [core::mem::MaybeUninit<u8>; 40],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlDict<unsigned short, int, 2>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CUtlDict_unsigned_short_int_2_7b1b10ce {
    _storage: [core::mem::MaybeUninit<u8>; 40],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlHashMap<int, CSerializedEntity *>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CUtlHashMap_int_CSerializedEntity_aa7c96e1 {
    _storage: [core::mem::MaybeUninit<u8>; 80],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlHash<SerializerFieldLookup_t>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CUtlHash_SerializerFieldLookup_t_0d5a5cef {
    _storage: [core::mem::MaybeUninit<u8>; 32],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlHashtable<CUtlString, void *, DefaultHashFunctor<CUtlString>, DefaultEqualFunctor<CUtlString>, CUtlLeanVector<CUtlHashtableEntry<CUtlString, void *>>, true>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CUtlHashtable_CUtlString_void_DefaultHashFunctor_CUtlString_DefaultEqualFunctor_CUtlString_CUtlLeanVector_CUtlHa_abb3a4e0 {
    _storage: [core::mem::MaybeUninit<u8>; 32],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlHashtable<ServerClass *, CounterInstanceBaselines_t *, PointerHashFunctor, DefaultEqualFunctor<ServerClass *>, CUtlLeanVector<CUtlHashtableEntry<ServerClass *, CounterInstanceBaselines_t *>>, true>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CUtlHashtable_ServerClass_CounterInstanceBaselines_t_PointerHashFunctor_DefaultEqualFunctor_ServerClass_CUtlLean_62c36675 {
    _storage: [core::mem::MaybeUninit<u8>; 32],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlLeanVector<unsigned char>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CUtlLeanVector_unsigned_char_8ffc270e {
    _storage: [core::mem::MaybeUninit<u8>; 16],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlLinkedList<CNetworkServerSpawnGroupCreatePrerequisites *, unsigned short, false>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CUtlLinkedList_CNetworkServerSpawnGroupCreatePrerequisites_unsigned_short_false_bdd472a0 {
    _storage: [core::mem::MaybeUninit<u8>; 24],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlOrderedMap<CUtlSymbolLarge, EntityNameHandles_t *, CDefLess<CUtlSymbolLarge>, unsigned short>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CUtlOrderedMap_CUtlSymbolLarge_EntityNameHandles_t_CDefLess_CUtlSymbolLarge_unsigned_short_27d659f6 {
    _storage: [core::mem::MaybeUninit<u8>; 32],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlOrderedMap<const char *, CEntityComponentHelper *, CDefFastCaselessStringLess, unsigned short>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CUtlOrderedMap_const_char_CEntityComponentHelper_CDefFastCaselessStringLess_unsigned_short_5d36ee44 {
    _storage: [core::mem::MaybeUninit<u8>; 32],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlOrderedMap<unsigned int, CNetworkServerSpawnGroup *, CDefLess<unsigned int>, unsigned short>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CUtlOrderedMap_unsigned_int_CNetworkServerSpawnGroup_CDefLess_unsigned_int_unsigned_short_cea4827c {
    _storage: [core::mem::MaybeUninit<u8>; 32],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlQueue<CNetMessage *>`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CUtlQueue_CNetMessage_a10e2146 {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlScratchMemoryPool`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CUtlScratchMemoryPool {
    _storage: [core::mem::MaybeUninit<u8>; 16],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlSlot`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CUtlSlot {
    _storage: [core::mem::MaybeUninit<u8>; 40],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlString`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CUtlString {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlStringMap<CSchemaSystemTypeScope *>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CUtlStringMap_CSchemaSystemTypeScope_1bfa0222 {
    _storage: [core::mem::MaybeUninit<u8>; 120],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlStringToken`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct CUtlStringToken {
    _storage: [core::mem::MaybeUninit<u8>; 4],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlSymbolLarge`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CUtlSymbolLarge {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlSymbolTableLargeBase<true, 2048, CAtomicMutex>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CUtlSymbolTableLargeBase_true_2048_CAtomicMutex_44ece8c1 {
    _storage: [core::mem::MaybeUninit<u8>; 112],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlTSHash<CSchemaClassInfo *, 256, unsigned int>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(16))]
pub struct CUtlTSHash_CSchemaClassInfo_256_unsigned_int_df197881 {
    _storage: [core::mem::MaybeUninit<u8>; 18544],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlTSHash<CSchemaEnumInfo *, 256, unsigned int>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(16))]
pub struct CUtlTSHash_CSchemaEnumInfo_256_unsigned_int_3f125e12 {
    _storage: [core::mem::MaybeUninit<u8>; 18544],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlVectorFixedGrowable<CNetworkSerializerClassInfo *, 1>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CUtlVectorFixedGrowable_CNetworkSerializerClassInfo_1_7c56d405 {
    _storage: [core::mem::MaybeUninit<u8>; 32],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlVectorFixedGrowable<IEntityIONotify *, 2>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CUtlVectorFixedGrowable_IEntityIONotify_2_53b22ce3 {
    _storage: [core::mem::MaybeUninit<u8>; 40],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlVector<CDelayedCallBase<CNetworkGameServerBase> *>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CUtlVector_CDelayedCallBase_CNetworkGameServerBase_c7600f67 {
    _storage: [core::mem::MaybeUninit<u8>; 24],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlVector<CDelayedCallBase<CServerSideClientBase> *>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CUtlVector_CDelayedCallBase_CServerSideClientBase_e882cdfc {
    _storage: [core::mem::MaybeUninit<u8>; 24],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlVector<CNetworkGameServerBase::PendingSpawnGroupUnload_t>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CUtlVector_CNetworkGameServerBase_PendingSpawnGroupUnload_t_83d2f8ea {
    _storage: [core::mem::MaybeUninit<u8>; 24],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlVector<CNetworkGameServerBase::PendingSplitScreenRemoval_t>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CUtlVector_CNetworkGameServerBase_PendingSplitScreenRemoval_t_9bb37f9b {
    _storage: [core::mem::MaybeUninit<u8>; 24],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlVector<CNetworkSerializerFieldInfo *>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CUtlVector_CNetworkSerializerFieldInfo_e0a1175b {
    _storage: [core::mem::MaybeUninit<u8>; 24],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlVector<CUtlString, int, CUtlVectorMemory_Growable<CUtlString, int, 0>>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CUtlVector_CUtlString_int_CUtlVectorMemory_Growable_CUtlString_int_0_996bef84 {
    _storage: [core::mem::MaybeUninit<u8>; 24],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlVector<EntComponentNameEntry_t>`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CUtlVector_EntComponentNameEntry_t_7d8de16b {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlVector<IPVS *>`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CUtlVector_IPVS_810354d5 {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlVector<NetworkOverride_t *>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CUtlVector_NetworkOverride_t_3e5ce8d2 {
    _storage: [core::mem::MaybeUninit<u8>; 24],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlVector<NetworkReplayCompatField_t *>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CUtlVector_NetworkReplayCompatField_t_d037b221 {
    _storage: [core::mem::MaybeUninit<u8>; 24],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlVector<PostDataUpdateInfo_t>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CUtlVector_PostDataUpdateInfo_t_8c1720f5 {
    _storage: [core::mem::MaybeUninit<u8>; 24],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlVector<ResourceManifestDesc_t *>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CUtlVector_ResourceManifestDesc_t_fca314b5 {
    _storage: [core::mem::MaybeUninit<u8>; 24],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlVector<SerializedFieldTypeMapping_t *>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CUtlVector_SerializedFieldTypeMapping_t_f97ec19e {
    _storage: [core::mem::MaybeUninit<u8>; 24],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlVector<UserGroupProxy_t *>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CUtlVector_UserGroupProxy_t_f6a7c83a {
    _storage: [core::mem::MaybeUninit<u8>; 24],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlVector<char>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CUtlVector_char_6713fd36 {
    _storage: [core::mem::MaybeUninit<u8>; 24],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlVector<const CEntityKeyValues *>`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CUtlVector_const_CEntityKeyValues_a0769d95 {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlVector<const CSchemaClassInfo *>`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CUtlVector_const_CSchemaClassInfo_40baf2f8 {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlVector<const ResourceBindingBase_t *>`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CUtlVector_const_ResourceBindingBase_t_f4150040 {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlVector<unsigned int>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CUtlVector_unsigned_int_e43434f1 {
    _storage: [core::mem::MaybeUninit<u8>; 24],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlVector<void *>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CUtlVector_void_3cbfb12b {
    _storage: [core::mem::MaybeUninit<u8>; 24],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CVValue_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CVValue_t {
    _storage: [core::mem::MaybeUninit<u8>; 16],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CVarTypeTraits`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CVarTypeTraits {
    _storage: [core::mem::MaybeUninit<u8>; 88],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CVariantBase<>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CVariantBase_21083d4d {
    _storage: [core::mem::MaybeUninit<u8>; 16],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ChangeAccessorFieldPathIndexInfo_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct ChangeAccessorFieldPathIndexInfo_t {
    _storage: [core::mem::MaybeUninit<u8>; 296],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ChangeAccessorFieldPathIndex_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct ChangeAccessorFieldPathIndex_t {
    _storage: [core::mem::MaybeUninit<u8>; 4],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlVector<CServerSideClientBase *>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct ClientVector {
    _storage: [core::mem::MaybeUninit<u8>; 24],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlVectorBase<CServerSideClientBase *>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct ClientVectorBase {
    _storage: [core::mem::MaybeUninit<u8>; 24],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `Color`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct Color {
    _storage: [core::mem::MaybeUninit<u8>; 4],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ComponentUnserializerClassInfo_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct ComponentUnserializerClassInfo_t {
    _storage: [core::mem::MaybeUninit<u8>; 40],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ConCommand`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct ConCommand {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ConCommandCreation_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct ConCommandCreation_t {
    _storage: [core::mem::MaybeUninit<u8>; 56],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ConCommandData`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct ConCommandData {
    _storage: [core::mem::MaybeUninit<u8>; 48],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ConCommandRef`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct ConCommandRef {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ConVarCreation_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct ConVarCreation_t {
    _storage: [core::mem::MaybeUninit<u8>; 144],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ConVarData`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct ConVarData {
    _storage: [core::mem::MaybeUninit<u8>; 104],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ConVarRef`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct ConVarRef {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ConVarRefAbstract`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct ConVarRefAbstract {
    _storage: [core::mem::MaybeUninit<u8>; 16],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ConVarSnapshot_t`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct ConVarSnapshot_t {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ConVarUserInfoSet_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct ConVarUserInfoSet_t {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CoordSizeParams_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CoordSizeParams_t {
    _storage: [core::mem::MaybeUninit<u8>; 96],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EngineLoopState_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct EngineLoopState_t {
    _storage: [core::mem::MaybeUninit<u8>; 40],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EntClassComponentOverride_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct EntClassComponentOverride_t {
    _storage: [core::mem::MaybeUninit<u8>; 16],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EntInput_t`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct EntInput_t {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EntOutput_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct EntOutput_t {
    _storage: [core::mem::MaybeUninit<u8>; 32],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EntityActivation_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct EntityActivation_t {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlOrderedMap<const char *, CEntityClass *, CDefFastCaselessStringLess, unsigned short>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct EntityClassMap {
    _storage: [core::mem::MaybeUninit<u8>; 32],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EntityDeletion_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct EntityDeletion_t {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EntityDormancyChange_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct EntityDormancyChange_t {
    _storage: [core::mem::MaybeUninit<u8>; 16],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EntityIOConnectionDescFat_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct EntityIOConnectionDescFat_t {
    _storage: [core::mem::MaybeUninit<u8>; 64],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EntitySpawnInfo_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct EntitySpawnInfo_t {
    _storage: [core::mem::MaybeUninit<u8>; 24],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EventServerAdvanceTick_t`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct EventServerAdvanceTick_t {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EventServerBeginSimulate_t`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct EventServerBeginSimulate_t {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EventServerEndSimulate_t`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct EventServerEndSimulate_t {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EventServerPollNetworking_t`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct EventServerPollNetworking_t {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EventServerPostSimulate_t`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct EventServerPostSimulate_t {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EventServerProcessNetworking_t`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct EventServerProcessNetworking_t {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `FileFindHandle_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct FileFindHandle_t {
    _storage: [core::mem::MaybeUninit<u8>; 16],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `FileSystemStatistics`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct FileSystemStatistics {
    _storage: [core::mem::MaybeUninit<u8>; 20],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `FlattenedSerializerDesc_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct FlattenedSerializerDesc_t {
    _storage: [core::mem::MaybeUninit<u8>; 16],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `GameSessionConfiguration_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct GameSessionConfiguration_t {
    _storage: [core::mem::MaybeUninit<u8>; 152],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `GameTime_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct GameTime_t {
    _storage: [core::mem::MaybeUninit<u8>; 4],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `HResourceManifest__`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct HResourceManifest {
    _storage: [core::mem::MaybeUninit<u8>; 4],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `HltvReplayParams_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct HltvReplayParams_t {
    _storage: [core::mem::MaybeUninit<u8>; 44],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IAchievementMgr`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct IAchievementMgr {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IAppSystem`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct IAppSystem {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ICodeResourceManifestManager`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct ICodeResourceManifestManager {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IConVarListener`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct IConVarListener {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IConnectionlessPacketHandler`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct IConnectionlessPacketHandler {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ICvar`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct ICvar {
    _storage: [core::mem::MaybeUninit<u8>; 16],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IDemoRecorderBase`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct IDemoRecorderBase {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IEngineService`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct IEngineService {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IEntityDataInstantiator`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct IEntityDataInstantiator {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IEntityPrecacheConfiguration`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct IEntityPrecacheConfiguration {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IEntityReport`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct IEntityReport {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IEntityResourceManifest`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct IEntityResourceManifest {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IEntityResourceManifestBuilder`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct IEntityResourceManifestBuilder {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IEntityVisitor`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct IEntityVisitor {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IFieldChangeLimitSpew`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct IFieldChangeLimitSpew {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IFileSystem`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct IFileSystem {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IGameSpawnGroupMgr`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct IGameSpawnGroupMgr {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IInstantReplayIntercept`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct IInstantReplayIntercept {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ILoopModePrerequisiteRegistry`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct ILoopModePrerequisiteRegistry {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IMemoryMappedFile`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct IMemoryMappedFile {
    _storage: [core::mem::MaybeUninit<u8>; 32],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `INetChannel`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct INetChannel {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `INetChannelInfo`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct INetChannelInfo {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `INetMessageDispatcher`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct INetMessageDispatcher {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `INetworkChannelNotify`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct INetworkChannelNotify {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `INetworkFieldChangedEventQueue`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct INetworkFieldChangedEventQueue {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `INetworkFieldScratchData`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct INetworkFieldScratchData {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `INetworkGameServer`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct INetworkGameServer {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `INetworkMessageInternal`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct INetworkMessageInternal {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `INetworkMessageProcessingPreFilter`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct INetworkMessageProcessingPreFilter {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `INetworkMessages`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct INetworkMessages {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `INetworkSerializerBindingBuildFilter`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct INetworkSerializerBindingBuildFilter {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `INetworkServerService`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct INetworkServerService {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `INetworkStringTable`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct INetworkStringTable {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `INetworkStringTableContainer`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct INetworkStringTableContainer {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `INetworkSystem`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct INetworkSystem {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IPVS`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct IPVS {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IProtobufBinding`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct IProtobufBinding {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IRecipientFilter`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct IRecipientFilter {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IResourceEventListener`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct IResourceEventListener {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IResourceSystem`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct IResourceSystem {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IResourceSystemLeakTracker`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct IResourceSystemLeakTracker {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IResourceSystemProfiler`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct IResourceSystemProfiler {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IResourceTypeManager`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct IResourceTypeManager {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IResourceUpdater`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct IResourceUpdater {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IRestore`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct IRestore {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ISave`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct ISave {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ISceneViewDebugOverlays`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct ISceneViewDebugOverlays {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ISchemaSystem`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct ISchemaSystem {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ISchemaSystemTypeScope`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct ISchemaSystemTypeScope {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IScreenshotCallback`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct IScreenshotCallback {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ISource2Engine`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct ISource2Engine {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ISource2WorldSession`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct ISource2WorldSession {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ISteamNetworkingMessages`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct ISteamNetworkingMessages {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ISteamNetworkingSockets`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct ISteamNetworkingSockets {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ISteamNetworkingUtils`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct ISteamNetworkingUtils {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IToolsResourceListener`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct IToolsResourceListener {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IToolsResourcePreReloadListener`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct IToolsResourcePreReloadListener {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ITvStreamSink`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct ITvStreamSink {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IVDataTypeManager`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct IVDataTypeManager {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IVEngineServer2`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct IVEngineServer2 {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IVPKSignatureCallbacks`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct IVPKSignatureCallbacks {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `InstantReplayMessage_t`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct InstantReplayMessage_t {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlVector<int>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct IntVector {
    _storage: [core::mem::MaybeUninit<u8>; 24],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlVectorBase<int>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct IntVectorBase {
    _storage: [core::mem::MaybeUninit<u8>; 24],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `KV3ID_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct KV3ID_t {
    _storage: [core::mem::MaybeUninit<u8>; 24],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `KV3MetaData_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct KV3MetaData_t {
    _storage: [core::mem::MaybeUninit<u8>; 64],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `KeyValues`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(1))]
pub struct KeyValues {
    _storage: [core::mem::MaybeUninit<u8>; 28],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `KeyValues3`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct KeyValues3 {
    _storage: [core::mem::MaybeUninit<u8>; 16],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `NetMessageInfo_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct NetMessageInfo_t {
    _storage: [core::mem::MaybeUninit<u8>; 40],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `NetPacket_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct NetPacket_t {
    _storage: [core::mem::MaybeUninit<u8>; 128],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `NetScratchBuffer_t`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct NetScratchBuffer_t {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `NetworkStateChangedData`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct NetworkStateChangedData {
    _storage: [core::mem::MaybeUninit<u8>; 64],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `NetworkStateChangedRemove_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct NetworkStateChangedRemove_t {
    _storage: [core::mem::MaybeUninit<u8>; 56],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlVector<VarTypeOverride_t *>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct NetworkVarOverrides {
    _storage: [core::mem::MaybeUninit<u8>; 24],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `NetworkableDataType_t`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct NetworkableDataType_t {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `PlayerCommandStatus_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct PlayerCommandStatus_t {
    _storage: [core::mem::MaybeUninit<u8>; 60],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `PostDataUpdateInfo_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct PostDataUpdateInfo_t {
    _storage: [core::mem::MaybeUninit<u8>; 16],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `QAngle`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct QAngle {
    _storage: [core::mem::MaybeUninit<u8>; 12],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `QAngleByValue`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct QAngleByValue {
    _storage: [core::mem::MaybeUninit<u8>; 12],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `Quaternion`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(16))]
pub struct Quaternion {
    _storage: [core::mem::MaybeUninit<u8>; 16],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ResourceBindingBase_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct ResourceBindingBase_t {
    _storage: [core::mem::MaybeUninit<u8>; 40],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ResourceFileHeader_t`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct ResourceFileHeader_t {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ResourceId_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct ResourceId_t {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ResourceManifestCreationInfo_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct ResourceManifestCreationInfo_t {
    _storage: [core::mem::MaybeUninit<u8>; 56],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SNetChannelLatencyStats`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct SNetChannelLatencyStats {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SchemaMetaInfoHandle_t<CSchemaType_Atomic_CollectionOfT>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct SchemaAtomicCollectionHandle {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SchemaMetaInfoHandle_t<CSchemaType_Atomic>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct SchemaAtomicHandle {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SchemaMetaInfoHandle_t<CSchemaType_Atomic_I>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct SchemaAtomicIHandle {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SchemaMetaInfoHandle_t<CSchemaType_Atomic_T>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct SchemaAtomicTHandle {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SchemaMetaInfoHandle_t<CSchemaType_Atomic_TT>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct SchemaAtomicTTHandle {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SchemaAtomicTypeInfo_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct SchemaAtomicTypeInfo_t {
    _storage: [core::mem::MaybeUninit<u8>; 32],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SchemaBaseClassInfoData_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct SchemaBaseClassInfoData_t {
    _storage: [core::mem::MaybeUninit<u8>; 16],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SchemaMetaInfoHandle_t<CSchemaType_Bitfield>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct SchemaBitfieldHandle {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SchemaMetaInfoHandle_t<CSchemaType_Builtin>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct SchemaBuiltinHandle {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SchemaClassFieldData_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct SchemaClassFieldData_t {
    _storage: [core::mem::MaybeUninit<u8>; 32],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SchemaMetaInfoHandle_t<CSchemaClassInfo>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct SchemaClassHandle {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SchemaClassInfoData_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct SchemaClassInfoData_t {
    _storage: [core::mem::MaybeUninit<u8>; 112],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SchemaMetaInfoHandle_t<CSchemaType_DeclaredClass>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct SchemaDeclaredClassHandle {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SchemaMetaInfoHandle_t<CSchemaType_DeclaredEnum>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct SchemaDeclaredEnumHandle {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SchemaMetaInfoHandle_t<CSchemaEnumInfo>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct SchemaEnumHandle {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SchemaEnumInfoData_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct SchemaEnumInfoData_t {
    _storage: [core::mem::MaybeUninit<u8>; 72],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SchemaEnumeratorInfoData_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct SchemaEnumeratorInfoData_t {
    _storage: [core::mem::MaybeUninit<u8>; 32],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SchemaMetaInfoHandle_t<CSchemaType_FixedArray>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct SchemaFixedArrayHandle {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SchemaMetaInfoHandle_t<CSchemaType>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct SchemaMetaInfoHandle_t_CSchemaType_becdb3ff {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SchemaMetadataEntryData_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct SchemaMetadataEntryData_t {
    _storage: [core::mem::MaybeUninit<u8>; 16],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SchemaMetaInfoHandle_t<CSchemaType_Ptr>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct SchemaPointerHandle {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SchemaStaticFieldData_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct SchemaStaticFieldData_t {
    _storage: [core::mem::MaybeUninit<u8>; 40],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ScriptClassDesc_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct ScriptClassDesc_t {
    _storage: [core::mem::MaybeUninit<u8>; 80],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SearchPathStateHandle_t`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct SearchPathStateHandle_t {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SecondaryPrecacheMemberCallback_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct SecondaryPrecacheMemberCallback_t {
    _storage: [core::mem::MaybeUninit<u8>; 16],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlDict<CNetworkSerializerClassInfo *, int, 2>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct SerializerClassDict {
    _storage: [core::mem::MaybeUninit<u8>; 40],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ServerClass`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct ServerClass {
    _storage: [core::mem::MaybeUninit<u8>; 56],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SetStringUserDataRequest_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct SetStringUserDataRequest_t {
    _storage: [core::mem::MaybeUninit<u8>; 16],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SpawnGroupDesc_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(16))]
pub struct SpawnGroupDesc_t {
    _storage: [core::mem::MaybeUninit<u8>; 160],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SteamNetConnectionInfo_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct SteamNetConnectionInfo_t {
    _storage: [core::mem::MaybeUninit<u8>; 696],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `StringTableInit_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct StringTableInit_t {
    _storage: [core::mem::MaybeUninit<u8>; 24],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `StringUserData_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct StringUserData_t {
    _storage: [core::mem::MaybeUninit<u8>; 16],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `VarTypeOverride_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct VarTypeOverride_t {
    _storage: [core::mem::MaybeUninit<u8>; 16],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `Vector`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct Vector {
    _storage: [core::mem::MaybeUninit<u8>; 12],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `Vector2D`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct Vector2D {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `Vector4D`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct Vector4D {
    _storage: [core::mem::MaybeUninit<u8>; 16],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `VectorByValue`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct VectorByValue {
    _storage: [core::mem::MaybeUninit<u8>; 12],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `VectorWS`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct VectorWS {
    _storage: [core::mem::MaybeUninit<u8>; 12],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `WorldGroupId_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct WorldGroupId_t {
    _storage: [core::mem::MaybeUninit<u8>; 4],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `base_vector_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(1))]
pub struct base_vector_t {
    _storage: [core::mem::MaybeUninit<u8>; 1],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `bf_read`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct bf_read {
    _storage: [core::mem::MaybeUninit<u8>; 40],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `bf_write`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct bf_write {
    _storage: [core::mem::MaybeUninit<u8>; 40],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `characterset_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(1))]
pub struct characterset_t {
    _storage: [core::mem::MaybeUninit<u8>; 256],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `color32_s`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(1))]
pub struct color32_s {
    _storage: [core::mem::MaybeUninit<u8>; 4],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `datamap_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct datamap_t {
    _storage: [core::mem::MaybeUninit<u8>; 32],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `google::protobuf::Message`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct google_protobuf_Message {
    _storage: [core::mem::MaybeUninit<u8>; 16],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `matrix3x4_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct matrix3x4_t {
    _storage: [core::mem::MaybeUninit<u8>; 48],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `matrix3x4a_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(16))]
pub struct matrix3x4a_t {
    _storage: [core::mem::MaybeUninit<u8>; 48],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `netadr_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct netadr_t {
    _storage: [core::mem::MaybeUninit<u8>; 12],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ns_address`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct ns_address {
    _storage: [core::mem::MaybeUninit<u8>; 32],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `std::function<void (void (*)(ConVarRefAbstract *, CSplitScreenSlot, const CVValue_t *, const CVValue_t *, ConVarUserInfoSet_t *, void (*)(ConVarRefAbstract *, CSplitScreenSlot, const CVValue_t *, const CVValue_t *)), void (*)(ConVarRefAbstract *, CSplitScreenSlot, const CVValue_t *, const CVValue_t *))>`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct std_function_void_void_ConVarRefAbstract_CSplitScreenSlot_const_CVValue_t_const_CVValue_t_ConVarUserInfoSet_t_vo_aefcd564 {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `std::initializer_list<const char *>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct std_initializer_list_const_char_22f3262e {
    _storage: [core::mem::MaybeUninit<u8>; 16],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `string_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct string_t {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

pub const ABSOLUTE_PLAYER_LIMIT: i32 = 64;
pub const ALLOC_CONTEXT_NODELIST_MAX: u32 = 2147483647;
pub const ALLOC_CONTEXT_NODELIST_MIN: u32 = 32;
pub const ALLOC_KV3ARRAY_MAX: u32 = 268435327;
pub const ALLOC_KV3ARRAY_MIN: u32 = 4;
pub const ALLOC_KV3TABLE_MAX: u32 = 102261076;
pub const ALLOC_KV3TABLE_MIN: u32 = 4;
pub const AcceptInputResult_t_ACCEPT_INPUT_HANDLED: u32 = 2;
pub const AcceptInputResult_t_ACCEPT_INPUT_NONE: u32 = 0;
pub const AcceptInputResult_t_ACCEPT_INPUT_UNHANDLED: u32 = 1;
pub const ActivateType_t_ACTIVATE_TYPE_DATAUPDATE_CREATION: u32 = 1;
pub const ActivateType_t_ACTIVATE_TYPE_INITIAL_CREATION: u32 = 0;
pub const ActivateType_t_ACTIVATE_TYPE_ONRESTORE: u32 = 2;
pub const AppSystemTier_t_APP_SYSTEM_TIER0: u32 = 0;
pub const AppSystemTier_t_APP_SYSTEM_TIER1: u32 = 1;
pub const AppSystemTier_t_APP_SYSTEM_TIER2: u32 = 2;
pub const AppSystemTier_t_APP_SYSTEM_TIER3: u32 = 3;
pub const AppSystemTier_t_APP_SYSTEM_TIER4: u32 = 4;
pub const AppSystemTier_t_APP_SYSTEM_TIER5: u32 = 5;
pub const AppSystemTier_t_APP_SYSTEM_TIER_OTHER: u32 = 6;
pub const AsyncRequestPriority_t_ASYNC_REQUEST_PRIORITY_COUNT: i32 = 4;
pub const AsyncRequestPriority_t_ASYNC_REQUEST_PRIORITY_DEFAULT: i32 = 1;
pub const AsyncRequestPriority_t_ASYNC_REQUEST_PRIORITY_HIGH: i32 = 2;
pub const AsyncRequestPriority_t_ASYNC_REQUEST_PRIORITY_IMMEDIATE: i32 = 3;
pub const AsyncRequestPriority_t_ASYNC_REQUEST_PRIORITY_INVALID: i32 = -1;
pub const AsyncRequestPriority_t_ASYNC_REQUEST_PRIORITY_LOW: i32 = 0;
pub const AsyncRequestPriority_t_ASYNC_REQUEST_PRIORITY_MEDIUM: i32 = 1;
pub const BuildType_t_kBuildTypeRelease: u32 = 2;
pub const BuiltInCollisionGroup_t_COLLISION_GROUPS_MAX_ALLOWED: u32 = 64;
pub const BuiltInCollisionGroup_t_COLLISION_GROUP_ALWAYS: u32 = 0;
pub const BuiltInCollisionGroup_t_COLLISION_GROUP_CONDITIONALLY_SOLID: u32 = 3;
pub const BuiltInCollisionGroup_t_COLLISION_GROUP_FIRST_USER: u32 = 4;
pub const BuiltInCollisionGroup_t_COLLISION_GROUP_NONPHYSICAL: u32 = 1;
pub const BuiltInCollisionGroup_t_COLLISION_GROUP_TRIGGER: u32 = 2;
pub const BuiltInInteractionLayer_t_LAYER_INDEX_CONTENTS_HITBOX: i32 = 1;
pub const BuiltInInteractionLayer_t_LAYER_INDEX_CONTENTS_SKY: i32 = 3;
pub const BuiltInInteractionLayer_t_LAYER_INDEX_CONTENTS_SOLID: i32 = 0;
pub const BuiltInInteractionLayer_t_LAYER_INDEX_CONTENTS_TRIGGER: i32 = 2;
pub const BuiltInInteractionLayer_t_LAYER_INDEX_FIRST_USER: i32 = 4;
pub const BuiltInInteractionLayer_t_LAYER_INDEX_MAX_ALLOWED: i32 = 64;
pub const BuiltInInteractionLayer_t_LAYER_INDEX_NOT_FOUND: i32 = -1;
pub const CKeyValues3Table_MEMBER_FLAG_EXTERNAL_NAME: u32 = 1;
pub const CKeyValues3Table_MEMBER_FLAG_LARGE_SYMBOL: u32 = 2;
pub const CUtlBuffer_BufferFlags_t_AUTO_TABS_DISABLED: u32 = 16;
pub const CUtlBuffer_BufferFlags_t_BF_NONE: u32 = 0;
pub const CUtlBuffer_BufferFlags_t_CONTAINS_CRLF: u32 = 4;
pub const CUtlBuffer_BufferFlags_t_EXTERNAL_GROWABLE: u32 = 2;
pub const CUtlBuffer_BufferFlags_t_READ_ONLY: u32 = 8;
pub const CUtlBuffer_BufferFlags_t_TEXT_BUFFER: u32 = 1;
pub const CUtlBuffer_SeekType_t_SEEK_CURRENT: u32 = 1;
pub const CUtlBuffer_SeekType_t_SEEK_HEAD: u32 = 0;
pub const CUtlBuffer_SeekType_t_SEEK_TAIL: u32 = 2;
pub const ChallengeType_t_PROTOCOL_HASHEDCDKEY: i32 = 2;
pub const ChallengeType_t_PROTOCOL_STEAM: i32 = 3;
pub const ClearEntityDatabaseMode_t_CED_NETWORKEDONLY_AND_DONTCLEARSTRINGPOOL: u32 = 1;
pub const ClearEntityDatabaseMode_t_CED_NORMAL: u32 = 0;
pub const ClientSendJobState_t_CLIENT_SEND_JOB_FINISHED: u8 = 2;
pub const ClientSendJobState_t_CLIENT_SEND_JOB_IDLE: u8 = 0;
pub const ClientSendJobState_t_CLIENT_SEND_JOB_RUNNING: u8 = 1;
pub const ClientSlotReservation_t_CLIENT_SLOT_CREATED: i32 = 2;
pub const ClientSlotReservation_t_CLIENT_SLOT_NOT_RECYCLABLE: i32 = 1;
pub const ClientSlotReservation_t_CLIENT_SLOT_RECYCLABLE: i32 = 0;
pub const CommandTarget_t_CT_FIRST_SPLITSCREEN_CLIENT: i32 = 0;
pub const CommandTarget_t_CT_LAST_SPLITSCREEN_CLIENT: i32 = 3;
pub const CommandTarget_t_CT_NO_TARGET: i32 = -1;
pub const DEFAULT_TICK_INTERVAL: f32 = f32::from_bits(1015580809);
pub const DVDMode_t_DVDMODE_DEV: u32 = 2;
pub const DVDMode_t_DVDMODE_DEV_VISTA: u32 = 3;
pub const DVDMode_t_DVDMODE_OFF: u32 = 0;
pub const DVDMode_t_DVDMODE_STRICT: u32 = 1;
pub const EAccountType_k_EAccountTypeAnonGameServer: u32 = 4;
pub const EAccountType_k_EAccountTypeAnonUser: u32 = 10;
pub const EAccountType_k_EAccountTypeChat: u32 = 8;
pub const EAccountType_k_EAccountTypeClan: u32 = 7;
pub const EAccountType_k_EAccountTypeConsoleUser: u32 = 9;
pub const EAccountType_k_EAccountTypeContentServer: u32 = 6;
pub const EAccountType_k_EAccountTypeGameServer: u32 = 3;
pub const EAccountType_k_EAccountTypeIndividual: u32 = 1;
pub const EAccountType_k_EAccountTypeInvalid: u32 = 0;
pub const EAccountType_k_EAccountTypeMax: u32 = 11;
pub const EAccountType_k_EAccountTypeMultiseat: u32 = 2;
pub const EAccountType_k_EAccountTypePending: u32 = 5;
pub const ECacheCRCType_k_eCacheCRCType_Directory: u32 = 1;
pub const ECacheCRCType_k_eCacheCRCType_Directory_Recursive: u32 = 2;
pub const ECacheCRCType_k_eCacheCRCType_SingleFile: u32 = 0;
pub const EConVarType_EConVarType_Bool: i16 = 0;
pub const EConVarType_EConVarType_Color: i16 = 10;
pub const EConVarType_EConVarType_Float32: i16 = 7;
pub const EConVarType_EConVarType_Float64: i16 = 8;
pub const EConVarType_EConVarType_Int16: i16 = 1;
pub const EConVarType_EConVarType_Int32: i16 = 3;
pub const EConVarType_EConVarType_Int64: i16 = 5;
pub const EConVarType_EConVarType_Invalid: i16 = -1;
pub const EConVarType_EConVarType_MAX: i16 = 16;
pub const EConVarType_EConVarType_Qangle: i16 = 14;
pub const EConVarType_EConVarType_String: i16 = 9;
pub const EConVarType_EConVarType_UInt16: i16 = 2;
pub const EConVarType_EConVarType_UInt32: i16 = 4;
pub const EConVarType_EConVarType_UInt64: i16 = 6;
pub const EConVarType_EConVarType_Vector2: i16 = 11;
pub const EConVarType_EConVarType_Vector3: i16 = 12;
pub const EConVarType_EConVarType_Vector4: i16 = 13;
pub const EConVarType_EConVarType_VectorWS: i16 = 15;
pub const EFileCRCStatus_k_eFileCRCStatus_CantOpenFile: u32 = 0;
pub const EFileCRCStatus_k_eFileCRCStatus_GotCRC: u32 = 1;
pub const ENT_ENTRY_MASK: i32 = 131071;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_BADDELTATICK: i32 = 27;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_BADRELAYPASSWORD: i32 = 33;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_BADSPECTATORPASSWORD: i32 = 34;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_BAD_SERVER_PASSWORD: i32 = 49;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_BANADDED: i32 = 40;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_CLIENT_CONSISTENCY_FAIL: i32 = 62;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_CLIENT_DIFFERENT_MAP: i32 = 65;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_CLIENT_NO_MAP: i32 = 64;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_CLIENT_UNABLE_TO_CRC_MAP: i32 = 63;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_CONNECTION_FAILURE: i32 = 51;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_CONNECT_REQUEST_TIMEDOUT: i32 = 72;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_CREATE_SERVER_FAILED: i32 = 58;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_DELTAENTMSG_OVERFLOW: i32 = 21;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_DIFFERENTCLASSTABLES: i32 = 32;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_DIRECT_CONNECT_RESERVATION: i32 = 50;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_DISCONNECTED: i32 = 30;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_DISCONNECT_BY_SERVER: i32 = 3;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_DISCONNECT_BY_USER: i32 = 2;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_EXITING: i32 = 59;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_HLTVDIRECT: i32 = 42;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_HLTVRESTRICTED: i32 = 35;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_HLTVSTOP: i32 = 38;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_HLTVUNAVAILABLE: i32 = 37;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_HOST_ENDGAME: i32 = 56;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_INTERNAL_ERROR: i32 = 85;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_INVALID: i32 = 0;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_INVALID_MESSAGE_ERROR: i32 = 48;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_KICKBANADDED: i32 = 41;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_KICKED: i32 = 39;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_KICKED_COMPETITIVECOOLDOWN: i32 = 154;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_KICKED_CONVICTEDACCOUNT: i32 = 153;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_KICKED_HOSTAGEKILLING: i32 = 156;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_KICKED_IDLE: i32 = 158;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_KICKED_INPUTAUTOMATION: i32 = 162;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_KICKED_INSECURECLIENT: i32 = 164;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_KICKED_NOSTEAMLOGIN: i32 = 160;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_KICKED_NOSTEAMTICKET: i32 = 161;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_KICKED_SUICIDE: i32 = 159;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_KICKED_TEAMHURTING: i32 = 155;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_KICKED_TEAMKILLING: i32 = 150;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_KICKED_TK_START: i32 = 151;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_KICKED_UNTRUSTEDACCOUNT: i32 = 152;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_KICKED_VACNETABNORMALBEHAVIOR: i32 = 163;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_KICKED_VOTEDOFF: i32 = 157;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_LEAVINGSPLIT: i32 = 31;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_LOCALPROBLEM_HOSTEDSERVERPRIMARYRELAY: i32 = 75;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_LOCALPROBLEM_MANYRELAYS: i32 = 74;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_LOCALPROBLEM_NETWORKCONFIG: i32 = 76;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_LOCALPROBLEM_OTHER: i32 = 77;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_LOOPDEACTIVATE: i32 = 55;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_LOOPSHUTDOWN: i32 = 54;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_LOOP_LEVELLOAD_ACTIVATE: i32 = 57;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_LOST: i32 = 4;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_MESSAGE_PARSE_ERROR: i32 = 47;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_NOMORESPLITS: i32 = 28;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_NOSPECTATORS: i32 = 36;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_NO_PEER_GROUP_HANDLERS: i32 = 52;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_OVERFLOW: i32 = 5;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_PURESERVER_CLIENTEXTRA: i32 = 43;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_PURESERVER_MISMATCH: i32 = 44;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_RECONNECTION: i32 = 53;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_REJECTED_BY_GAME: i32 = 46;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_REJECT_BACKGROUND_MAP: i32 = 130;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_REJECT_BADCHALLENGE: i32 = 128;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_REJECT_BADPASSWORD: i32 = 134;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_REJECT_BANNED: i32 = 149;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_REJECT_CONNECT_FROM_LOBBY: i32 = 138;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_REJECT_FAILEDCHANNEL: i32 = 137;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_REJECT_HIDDEN_GAME: i32 = 132;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_REJECT_INVALIDCERTLEN: i32 = 144;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_REJECT_INVALIDCONNECTION: i32 = 143;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_REJECT_INVALIDKEYLENGTH: i32 = 140;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_REJECT_INVALIDRESERVATION: i32 = 136;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_REJECT_INVALIDSTEAMCERTLEN: i32 = 145;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_REJECT_LANRESTRICT: i32 = 133;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_REJECT_NEWPROTOCOL: i32 = 142;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_REJECT_NOLOBBY: i32 = 129;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_REJECT_OLDPROTOCOL: i32 = 141;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_REJECT_RESERVED_FOR_LOBBY: i32 = 139;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_REJECT_SERVERAUTHDISABLED: i32 = 147;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_REJECT_SERVERCDKEYAUTHINVALID: i32 = 148;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_REJECT_SERVERFULL: i32 = 135;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_REJECT_SINGLE_PLAYER: i32 = 131;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_REJECT_STEAM: i32 = 146;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_RELIABLEOVERFLOW: i32 = 26;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_REMOTE_BADCRYPT: i32 = 82;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_REMOTE_CERTNOTTRUSTED: i32 = 83;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_REMOTE_OTHER: i32 = 81;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_REMOTE_TIMEOUT: i32 = 79;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_REMOTE_TIMEOUT_CONNECTING: i32 = 80;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_REPLAY_INCOMPATIBLE: i32 = 71;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_REQUEST_HOSTSTATE_HLTVRELAY: i32 = 61;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_REQUEST_HOSTSTATE_IDLE: i32 = 60;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_SERVERINFO_OVERFLOW: i32 = 18;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_SERVER_INCOMPATIBLE: i32 = 73;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_SERVER_REQUIRES_STEAM: i32 = 66;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_SERVER_SHUTDOWN: i32 = 69;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_SHUTDOWN: i32 = 1;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_SNAPSHOTERROR: i32 = 25;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_SNAPSHOTOVERFLOW: i32 = 24;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_SOUNDSMSG_OVERFLOW: i32 = 23;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_STEAM_AUTHALREADYUSED: i32 = 11;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_STEAM_AUTHCANCELLED: i32 = 10;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_STEAM_AUTHINVALID: i32 = 12;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_STEAM_BANNED: i32 = 6;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_STEAM_DENY_BAD_ANTI_CHEAT: i32 = 68;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_STEAM_DENY_MISC: i32 = 67;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_STEAM_DROPPED: i32 = 16;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_STEAM_INUSE: i32 = 7;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_STEAM_LOGGED_IN_ELSEWHERE: i32 = 14;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_STEAM_LOGON: i32 = 9;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_STEAM_OWNERSHIP: i32 = 17;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_STEAM_TICKET: i32 = 8;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_STEAM_VACBANSTATE: i32 = 13;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_STEAM_VAC_CHECK_TIMEDOUT: i32 = 15;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_STRINGTABLEMSG_OVERFLOW: i32 = 20;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_TEMPENTMSG_OVERFLOW: i32 = 22;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_TICKMSG_OVERFLOW: i32 = 19;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_TIMEDOUT: i32 = 29;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_UNUSUAL: i32 = 84;
pub const ENetworkDisconnectionReason_NETWORK_DISCONNECT_USERCMD: i32 = 45;
pub const ENetworkStringtableFlags_NSF_DICTIONARY_ENABLED: u32 = 1;
pub const ENetworkStringtableFlags_NSF_NONE: u32 = 0;
pub const EResult_K_EResultPhoneNumberIsVOIP: u32 = 127;
pub const EResult_k_EResultAccessDenied: u32 = 15;
pub const EResult_k_EResultAccountActivityLimitExceeded: u32 = 96;
pub const EResult_k_EResultAccountAssociatedToMultiplePartners: u32 = 90;
pub const EResult_k_EResultAccountDeleted: u32 = 114;
pub const EResult_k_EResultAccountDisabled: u32 = 43;
pub const EResult_k_EResultAccountLimitExceeded: u32 = 95;
pub const EResult_k_EResultAccountLockedDown: u32 = 73;
pub const EResult_k_EResultAccountLoginDeniedNeedTwoFactor: u32 = 85;
pub const EResult_k_EResultAccountLoginDeniedThrottle: u32 = 87;
pub const EResult_k_EResultAccountLogonDenied: u32 = 63;
pub const EResult_k_EResultAccountLogonDeniedNoMail: u32 = 66;
pub const EResult_k_EResultAccountLogonDeniedVerifiedEmailRequired: u32 = 74;
pub const EResult_k_EResultAccountNotFeatured: u32 = 45;
pub const EResult_k_EResultAccountNotFound: u32 = 18;
pub const EResult_k_EResultAccountNotFriends: u32 = 111;
pub const EResult_k_EResultAdministratorOK: u32 = 46;
pub const EResult_k_EResultAlreadyLoggedInElsewhere: u32 = 50;
pub const EResult_k_EResultAlreadyOwned: u32 = 30;
pub const EResult_k_EResultAlreadyRedeemed: u32 = 28;
pub const EResult_k_EResultBadResponse: u32 = 76;
pub const EResult_k_EResultBanned: u32 = 17;
pub const EResult_k_EResultBlocked: u32 = 40;
pub const EResult_k_EResultBusy: u32 = 10;
pub const EResult_k_EResultCachedCredentialInvalid: u32 = 126;
pub const EResult_k_EResultCancelled: u32 = 52;
pub const EResult_k_EResultCannotUseOldPassword: u32 = 64;
pub const EResult_k_EResultCantRemoveItem: u32 = 113;
pub const EResult_k_EResultChargerRequired: u32 = 125;
pub const EResult_k_EResultCommunityCooldown: u32 = 116;
pub const EResult_k_EResultConnectFailed: u32 = 35;
pub const EResult_k_EResultContentVersion: u32 = 47;
pub const EResult_k_EResultDataCorruption: u32 = 53;
pub const EResult_k_EResultDisabled: u32 = 80;
pub const EResult_k_EResultDiskFull: u32 = 54;
pub const EResult_k_EResultDuplicateName: u32 = 14;
pub const EResult_k_EResultDuplicateRequest: u32 = 29;
pub const EResult_k_EResultEmailSendFailure: u32 = 99;
pub const EResult_k_EResultEncryptionFailure: u32 = 23;
pub const EResult_k_EResultExistingUserCancelledLicense: u32 = 115;
pub const EResult_k_EResultExpired: u32 = 27;
pub const EResult_k_EResultExpiredLoginAuthCode: u32 = 71;
pub const EResult_k_EResultExternalAccountAlreadyLinked: u32 = 59;
pub const EResult_k_EResultExternalAccountUnlinked: u32 = 57;
pub const EResult_k_EResultFacebookQueryError: u32 = 70;
pub const EResult_k_EResultFail: u32 = 2;
pub const EResult_k_EResultFamilySizeLimitExceeded: u32 = 129;
pub const EResult_k_EResultFileNotFound: u32 = 9;
pub const EResult_k_EResultGSLTDenied: u32 = 102;
pub const EResult_k_EResultGSLTExpired: u32 = 106;
pub const EResult_k_EResultGSOwnerDenied: u32 = 103;
pub const EResult_k_EResultHandshakeFailed: u32 = 36;
pub const EResult_k_EResultHardwareNotCapableOfIPT: u32 = 67;
pub const EResult_k_EResultIOFailure: u32 = 37;
pub const EResult_k_EResultIPBanned: u32 = 105;
pub const EResult_k_EResultIPLoginRestrictionFailed: u32 = 72;
pub const EResult_k_EResultIPNotFound: u32 = 31;
pub const EResult_k_EResultIPTInitError: u32 = 68;
pub const EResult_k_EResultIgnored: u32 = 41;
pub const EResult_k_EResultIllegalPassword: u32 = 61;
pub const EResult_k_EResultInsufficientBattery: u32 = 124;
pub const EResult_k_EResultInsufficientFunds: u32 = 107;
pub const EResult_k_EResultInsufficientPrivilege: u32 = 24;
pub const EResult_k_EResultInvalidCEGSubmission: u32 = 81;
pub const EResult_k_EResultInvalidEmail: u32 = 13;
pub const EResult_k_EResultInvalidItemType: u32 = 104;
pub const EResult_k_EResultInvalidLoginAuthCode: u32 = 65;
pub const EResult_k_EResultInvalidName: u32 = 12;
pub const EResult_k_EResultInvalidParam: u32 = 8;
pub const EResult_k_EResultInvalidPassword: u32 = 5;
pub const EResult_k_EResultInvalidProtocolVer: u32 = 7;
pub const EResult_k_EResultInvalidSignature: u32 = 121;
pub const EResult_k_EResultInvalidState: u32 = 11;
pub const EResult_k_EResultInvalidSteamID: u32 = 19;
pub const EResult_k_EResultItemDeleted: u32 = 86;
pub const EResult_k_EResultLauncherMigrated: u32 = 119;
pub const EResult_k_EResultLimitExceeded: u32 = 25;
pub const EResult_k_EResultLimitedUserAccount: u32 = 112;
pub const EResult_k_EResultLockingFailed: u32 = 33;
pub const EResult_k_EResultLoggedInElsewhere: u32 = 6;
pub const EResult_k_EResultLogonSessionReplaced: u32 = 34;
pub const EResult_k_EResultMustAgreeToSSA: u32 = 118;
pub const EResult_k_EResultNeedCaptcha: u32 = 101;
pub const EResult_k_EResultNoConnection: u32 = 3;
pub const EResult_k_EResultNoLauncherSpecified: u32 = 117;
pub const EResult_k_EResultNoMatch: u32 = 42;
pub const EResult_k_EResultNoMatchingURL: u32 = 75;
pub const EResult_k_EResultNoMobileDevice: u32 = 92;
pub const EResult_k_EResultNoSiteLicensesFound: u32 = 109;
pub const EResult_k_EResultNoVerifiedPhone: u32 = 123;
pub const EResult_k_EResultNone: u32 = 0;
pub const EResult_k_EResultNotLoggedOn: u32 = 21;
pub const EResult_k_EResultNotModified: u32 = 91;
pub const EResult_k_EResultNotSettled: u32 = 100;
pub const EResult_k_EResultNotSupported: u32 = 128;
pub const EResult_k_EResultOK: u32 = 1;
pub const EResult_k_EResultOfflineAppCacheInvalid: u32 = 130;
pub const EResult_k_EResultPSNTicketInvalid: u32 = 58;
pub const EResult_k_EResultParentalControlRestricted: u32 = 69;
pub const EResult_k_EResultParseFailure: u32 = 122;
pub const EResult_k_EResultPasswordRequiredToKickSession: u32 = 49;
pub const EResult_k_EResultPasswordUnset: u32 = 56;
pub const EResult_k_EResultPending: u32 = 22;
pub const EResult_k_EResultPersistFailed: u32 = 32;
pub const EResult_k_EResultPhoneActivityLimitExceeded: u32 = 97;
pub const EResult_k_EResultRateLimitExceeded: u32 = 84;
pub const EResult_k_EResultRefundToWallet: u32 = 98;
pub const EResult_k_EResultRegionLocked: u32 = 83;
pub const EResult_k_EResultRemoteCallFailed: u32 = 55;
pub const EResult_k_EResultRemoteDisconnect: u32 = 38;
pub const EResult_k_EResultRemoteFileConflict: u32 = 60;
pub const EResult_k_EResultRequirePasswordReEntry: u32 = 77;
pub const EResult_k_EResultRestrictedDevice: u32 = 82;
pub const EResult_k_EResultRevoked: u32 = 26;
pub const EResult_k_EResultSameAsPreviousValue: u32 = 62;
pub const EResult_k_EResultServiceReadOnly: u32 = 44;
pub const EResult_k_EResultServiceUnavailable: u32 = 20;
pub const EResult_k_EResultShoppingCartNotFound: u32 = 39;
pub const EResult_k_EResultSmsCodeFailed: u32 = 94;
pub const EResult_k_EResultSteamRealmMismatch: u32 = 120;
pub const EResult_k_EResultSuspended: u32 = 51;
pub const EResult_k_EResultTimeNotSynced: u32 = 93;
pub const EResult_k_EResultTimeout: u32 = 16;
pub const EResult_k_EResultTooManyPending: u32 = 108;
pub const EResult_k_EResultTryAnotherCM: u32 = 48;
pub const EResult_k_EResultTryLater: u32 = 131;
pub const EResult_k_EResultTwoFactorActivationCodeMismatch: u32 = 89;
pub const EResult_k_EResultTwoFactorCodeMismatch: u32 = 88;
pub const EResult_k_EResultUnexpectedError: u32 = 79;
pub const EResult_k_EResultValueOutOfRange: u32 = 78;
pub const EResult_k_EResultWGNetworkSendExceeded: u32 = 110;
pub const ESpawnGroupUnloadOption_kSGUO_MergedIntoOwner: u32 = 2;
pub const ESpawnGroupUnloadOption_kSGUO_None: u32 = 0;
pub const ESpawnGroupUnloadOption_kSGUO_SaveEntities: u32 = 1;
pub const ESteamNetworkingConnectionState_k_ESteamNetworkingConnectionState_ClosedByPeer: i32 = 4;
pub const ESteamNetworkingConnectionState_k_ESteamNetworkingConnectionState_Connected: i32 = 3;
pub const ESteamNetworkingConnectionState_k_ESteamNetworkingConnectionState_Connecting: i32 = 1;
pub const ESteamNetworkingConnectionState_k_ESteamNetworkingConnectionState_Dead: i32 = -3;
pub const ESteamNetworkingConnectionState_k_ESteamNetworkingConnectionState_FinWait: i32 = -1;
pub const ESteamNetworkingConnectionState_k_ESteamNetworkingConnectionState_FindingRoute: i32 = 2;
pub const ESteamNetworkingConnectionState_k_ESteamNetworkingConnectionState_Linger: i32 = -2;
pub const ESteamNetworkingConnectionState_k_ESteamNetworkingConnectionState_None: i32 = 0;
pub const ESteamNetworkingConnectionState_k_ESteamNetworkingConnectionState_ProblemDetectedLocally: i32 = 5;
pub const ESteamNetworkingConnectionState_k_ESteamNetworkingConnectionState__Force32Bit: i32 = 2147483647;
pub const EUniverse_k_EUniverseBeta: u32 = 2;
pub const EUniverse_k_EUniverseDev: u32 = 4;
pub const EUniverse_k_EUniverseInternal: u32 = 3;
pub const EUniverse_k_EUniverseInvalid: u32 = 0;
pub const EUniverse_k_EUniverseMax: u32 = 5;
pub const EUniverse_k_EUniversePublic: u32 = 1;
pub const EngineServiceActivateType_t_ENGINE_SERVICE_ACTIVATE_ALWAYS: u32 = 1;
pub const EngineServiceActivateType_t_ENGINE_SERVICE_ACTIVATE_IF_ADDED_BY_LOOP_MODE: u32 = 2;
pub const EngineServiceActivateType_t_ENGINE_SERVICE_ACTIVATE_NEVER: u32 = 0;
pub const EntityClassFlags_t_ECF_ALIAS: u32 = 2;
pub const EntityClassFlags_t_ECF_ALTERNATE_BASELINES_USE_RECIPIENTS_FILTERS: u32 = 512;
pub const EntityClassFlags_t_ECF_ALWAYS_SPAWN_ON_CLIENT: u32 = 16;
pub const EntityClassFlags_t_ECF_ANONYMOUS_ENTITY: u32 = 64;
pub const EntityClassFlags_t_ECF_BECOME_SUSPENDED_INSTEAD_OF_DORMANT: u32 = 32;
pub const EntityClassFlags_t_ECF_FORCE_WORLDGROUPID: u32 = 1024;
pub const EntityClassFlags_t_ECF_HAS_ALTERNATE_BASELINES: u32 = 256;
pub const EntityClassFlags_t_ECF_HAS_REQUIRED_ENTITY_HANDLE: u32 = 8;
pub const EntityClassFlags_t_ECF_NOT_NETWORKED: u32 = 1;
pub const EntityClassFlags_t_ECF_PRECACHE_NETWORKED_ENTITY_ON_CLIENT: u32 = 128;
pub const EntityClassFlags_t_ECF_SPAWN_GROUP_HANDLE_INVALID: u32 = 4;
pub const EntityClassInfoFlags_t_ECIF_NOT_SPAWNABLE: u32 = 1;
pub const EntityEffects_t_DEPRICATED_EF_NOINTERP: u16 = 8;
pub const EntityEffects_t_EF_MAX_BITS: u16 = 10;
pub const EntityEffects_t_EF_NODRAW: u16 = 32;
pub const EntityEffects_t_EF_NODRAW_BUT_TRANSMIT: u16 = 1024;
pub const EntityEffects_t_EF_NORECEIVESHADOW: u16 = 64;
pub const EntityEffects_t_EF_NOSHADOW: u16 = 16;
pub const EntityEffects_t_EF_PARENT_ANIMATES: u16 = 512;
pub const EntityFlags_t_EF_DELETE_IN_PROGRESS: u32 = 16;
pub const EntityFlags_t_EF_HAS_BEEN_UNSERIALIZED: u32 = 4096;
pub const EntityFlags_t_EF_IN_POST_DATA_UPDATE: u32 = 8;
pub const EntityFlags_t_EF_IN_STAGING_LIST: u32 = 4;
pub const EntityFlags_t_EF_IN_STASIS: u32 = 32;
pub const EntityFlags_t_EF_IS_ANONYMOUS_ALLOCATION: u32 = 16384;
pub const EntityFlags_t_EF_IS_CONSTRUCTION_IN_PROGRESS: u32 = 1024;
pub const EntityFlags_t_EF_IS_DORMANT: u32 = 128;
pub const EntityFlags_t_EF_IS_INVALID_EHANDLE: u32 = 1;
pub const EntityFlags_t_EF_IS_ISOLATED_ALLOCATION: u32 = 2048;
pub const EntityFlags_t_EF_IS_ISOLATED_ALLOCATION_NETWORKABLE: u32 = 64;
pub const EntityFlags_t_EF_IS_PRE_SPAWN: u32 = 256;
pub const EntityFlags_t_EF_IS_SUSPENDED: u32 = 8192;
pub const EntityFlags_t_EF_MARKED_FOR_DELETE: u32 = 512;
pub const EntityFlags_t_EF_SPAWN_IN_PROGRESS: u32 = 2;
pub const EntityFlags_t_EF_SUSPEND_OUTSIDE_PVS: u32 = 32768;
pub const EntityIOTargetType_t_ENTITY_IO_TARGET_CLASSNAME: i32 = 0;
pub const EntityIOTargetType_t_ENTITY_IO_TARGET_CLASSNAME_DERIVES_FROM: i32 = 1;
pub const EntityIOTargetType_t_ENTITY_IO_TARGET_CONTAINS_COMPONENT: i32 = 3;
pub const EntityIOTargetType_t_ENTITY_IO_TARGET_EHANDLE: i32 = 6;
pub const EntityIOTargetType_t_ENTITY_IO_TARGET_ENTITYNAME: i32 = 2;
pub const EntityIOTargetType_t_ENTITY_IO_TARGET_ENTITYNAME_OR_CLASSNAME: i32 = 7;
pub const EntityIOTargetType_t_ENTITY_IO_TARGET_INVALID: i32 = -1;
pub const EntityIOTargetType_t_ENTITY_IO_TARGET_SPECIAL_ACTIVATOR: i32 = 4;
pub const EntityIOTargetType_t_ENTITY_IO_TARGET_SPECIAL_CALLER: i32 = 5;
pub const EntityKVAllocatorType_t_EKV_ALLOCATOR_ENTSYSTEM_1: u8 = 1;
pub const EntityKVAllocatorType_t_EKV_ALLOCATOR_ENTSYSTEM_2: u8 = 2;
pub const EntityKVAllocatorType_t_EKV_ALLOCATOR_EXTERNAL: u8 = 3;
pub const EntityKVAllocatorType_t_EKV_ALLOCATOR_NORMAL: u8 = 0;
pub const EventMapRegistrationType_t_EVENT_MAP_REGISTER: i32 = 0;
pub const EventMapRegistrationType_t_EVENT_MAP_UNREGISTER: i32 = 1;
pub const FCVAR_ARCHIVE: u64 = 128;
pub const FCVAR_CHEAT: u64 = 16384;
pub const FCVAR_CLIENTCMD_CAN_EXECUTE: u64 = 268435456;
pub const FCVAR_CLIENTDLL: u64 = 8;
pub const FCVAR_CLIENT_CAN_EXECUTE: u64 = 33554432;
pub const FCVAR_COMMANDLINE_ENFORCED: u64 = 2097152;
pub const FCVAR_DEFENSIVE: u64 = 4294967296;
pub const FCVAR_DEMO: u64 = 65536;
pub const FCVAR_DEVELOPMENTONLY: u64 = 2;
pub const FCVAR_DONTRECORD: u64 = 131072;
pub const FCVAR_ENUM_VALUE: u64 = 137438953472;
pub const FCVAR_EXECUTE_IMMEDIATELY: u64 = 8589934592;
pub const FCVAR_EXECUTE_PER_TICK: u64 = 536870912;
pub const FCVAR_GAMEDLL: u64 = 4;
pub const FCVAR_GAMEINFO_CANNOT_OVERRIDE: u64 = 17179869184;
pub const FCVAR_HIDDEN: u64 = 16;
pub const FCVAR_INITIAL_SETVALUE: u64 = 4096;
pub const FCVAR_LINKED_CONCOMMAND: u64 = 1;
pub const FCVAR_MENUBAR_ITEM: u64 = 1048576;
pub const FCVAR_NONE: i32 = 0;
pub const FCVAR_NOTIFY: u64 = 256;
pub const FCVAR_NOT_CONNECTED: u64 = 4194304;
pub const FCVAR_PERFORMING_CALLBACKS: u64 = 262144;
pub const FCVAR_PER_USER: u64 = 32768;
pub const FCVAR_PROTECTED: u64 = 32;
pub const FCVAR_REFERENCE: u64 = 1024;
pub const FCVAR_RELEASE: u64 = 524288;
pub const FCVAR_REPLICATED: u64 = 8192;
pub const FCVAR_SERVER_CANNOT_QUERY: u64 = 67108864;
pub const FCVAR_SERVER_CAN_EXECUTE: u64 = 16777216;
pub const FCVAR_SNAPSHOT_IGNORED: u64 = 1073741824;
pub const FCVAR_SPONLY: u64 = 64;
pub const FCVAR_UNLOGGED: u64 = 2048;
pub const FCVAR_USERINFO: u64 = 512;
pub const FCVAR_VCONSOLE_FUZZY_MATCHING: u64 = 8388608;
pub const FCVAR_VCONSOLE_NO_CHANGE_NOTIFY: u64 = 68719476736;
pub const FCVAR_VCONSOLE_SET_FOCUS: u64 = 134217728;
pub const FILESYSTEM_INTERFACE_VERSION: &core::ffi::CStr = c"\x56\x46\x69\x6c\x65\x53\x79\x73\x74\x65\x6d\x30\x31\x37";
pub const FILESYSTEM_INVALID_FIND_HANDLE: i32 = -1;
pub const FILESYSTEM_MAX_SEARCH_PATHS: i32 = 128;
pub const FSAsyncFlags_t_FSASYNC_FLAGS_ALLOCNOFREE: u32 = 1;
pub const FSAsyncFlags_t_FSASYNC_FLAGS_FREEDATAPTR: u32 = 2;
pub const FSAsyncFlags_t_FSASYNC_FLAGS_NULLTERMINATE: u32 = 8;
pub const FSAsyncFlags_t_FSASYNC_FLAGS_SYNC: u32 = 4;
pub const FSAsyncStatus_t_FSASYNC_ERR_ALIGNMENT: i32 = -6;
pub const FSAsyncStatus_t_FSASYNC_ERR_FAILURE: i32 = -5;
pub const FSAsyncStatus_t_FSASYNC_ERR_FILEOPEN: i32 = -1;
pub const FSAsyncStatus_t_FSASYNC_ERR_NOMEMORY: i32 = -3;
pub const FSAsyncStatus_t_FSASYNC_ERR_READING: i32 = -4;
pub const FSAsyncStatus_t_FSASYNC_ERR_UNKNOWNID: i32 = -2;
pub const FSAsyncStatus_t_FSASYNC_OK: i32 = 0;
pub const FSAsyncStatus_t_FSASYNC_STATUS_ABORTED: i32 = 3;
pub const FSAsyncStatus_t_FSASYNC_STATUS_INPROGRESS: i32 = 2;
pub const FSAsyncStatus_t_FSASYNC_STATUS_PENDING: i32 = 1;
pub const FSAsyncStatus_t_FSASYNC_STATUS_UNSERVICED: i32 = 4;
pub const FileSystemSeek_t_FILESYSTEM_SEEK_CURRENT: u32 = 1;
pub const FileSystemSeek_t_FILESYSTEM_SEEK_HEAD: u32 = 0;
pub const FileSystemSeek_t_FILESYSTEM_SEEK_TAIL: u32 = 2;
pub const FileWarningLevel_t_FILESYSTEM_WARNING: i32 = -1;
pub const FileWarningLevel_t_FILESYSTEM_WARNING_QUIET: i32 = 0;
pub const FileWarningLevel_t_FILESYSTEM_WARNING_REPORTALLACCESSES: i32 = 3;
pub const FileWarningLevel_t_FILESYSTEM_WARNING_REPORTALLACCESSES_ASYNC: i32 = 6;
pub const FileWarningLevel_t_FILESYSTEM_WARNING_REPORTALLACCESSES_READ: i32 = 4;
pub const FileWarningLevel_t_FILESYSTEM_WARNING_REPORTALLACCESSES_READWRITE: i32 = 5;
pub const FileWarningLevel_t_FILESYSTEM_WARNING_REPORTUNCLOSED: i32 = 1;
pub const FileWarningLevel_t_FILESYSTEM_WARNING_REPORTUSAGE: i32 = 2;
pub const FilesystemMountRetval_t_FILESYSTEM_MOUNT_FAILED: u32 = 1;
pub const FilesystemMountRetval_t_FILESYSTEM_MOUNT_OK: u32 = 0;
pub const FilesystemOpenExFlags_t_FSOPEN_FORCE_TRACK_CRC: u32 = 2;
pub const FilesystemOpenExFlags_t_FSOPEN_NEVERINPACK: u32 = 4;
pub const FilesystemOpenExFlags_t_FSOPEN_UNBUFFERED: u32 = 1;
pub const Flags_t_FL_AIMTARGET: u32 = 65536;
pub const Flags_t_FL_ATCONTROLS: u32 = 64;
pub const Flags_t_FL_BASEVELOCITY: u32 = 8388608;
pub const Flags_t_FL_BOT: u32 = 16;
pub const Flags_t_FL_CLIENT: u32 = 128;
pub const Flags_t_FL_CONVEYOR: u32 = 16777216;
pub const Flags_t_FL_DISSOLVING: u32 = 268435456;
pub const Flags_t_FL_DONTTOUCH: u32 = 4194304;
pub const Flags_t_FL_DUCKING: u32 = 2;
pub const Flags_t_FL_FAKECLIENT: u32 = 256;
pub const Flags_t_FL_FLY: u32 = 1024;
pub const Flags_t_FL_FROZEN: u32 = 32;
pub const Flags_t_FL_GODMODE: u32 = 16384;
pub const Flags_t_FL_GRENADE: u32 = 1048576;
pub const Flags_t_FL_IN_VEHICLE: u32 = 4096;
pub const Flags_t_FL_IN_VEHICLE_TRANSPORT: u32 = 8192;
pub const Flags_t_FL_NOTARGET: u32 = 32768;
pub const Flags_t_FL_OBJECT: u32 = 33554432;
pub const Flags_t_FL_ONFIRE: u32 = 134217728;
pub const Flags_t_FL_ONGROUND: u32 = 1;
pub const Flags_t_FL_STATICPROP: u32 = 262144;
pub const Flags_t_FL_SUPPRESS_SAVE: u32 = 2048;
pub const Flags_t_FL_TRANSRAGDOLL: u32 = 536870912;
pub const Flags_t_FL_UNBLOCKABLE_BY_PLAYER: u32 = 1073741824;
pub const Flags_t_FL_WATERJUMP: u32 = 4;
pub const GetSearchPathTypes_t_GET_SEARCH_PATH_ALL: u32 = 2;
pub const GetSearchPathTypes_t_GET_SEARCH_PATH_NO_AUTO_MOUNTED: u32 = 1;
pub const GetSearchPathTypes_t_GET_SEARCH_PATH_NO_PACK_FILES: u32 = 0;
pub const GlobalVarsUsageWarning_t_GV_CURTIME_CALLED_DURING_RENDERING: u32 = 1;
pub const GlobalVarsUsageWarning_t_GV_RENDERTIME_CALLED_DURING_SIMULATION: u32 = 0;
pub const IFileSystem_AccesLogWriteResult_t_ACCESS_LOG_WRITE_FAILED: u32 = 1;
pub const IFileSystem_AccesLogWriteResult_t_ACCESS_LOG_WRITE_NO_LOG: u32 = 0;
pub const IFileSystem_AccesLogWriteResult_t_ACCESS_LOG_WRITE_SUCCESS: u32 = 2;
pub const IFileSystem_KeyValuesPreloadType_t_NUM_PRELOAD_TYPES: u32 = 4;
pub const IFileSystem_KeyValuesPreloadType_t_TYPE_SOUNDEMITTER: u32 = 1;
pub const IFileSystem_KeyValuesPreloadType_t_TYPE_SOUNDOPERATORS: u32 = 3;
pub const IFileSystem_KeyValuesPreloadType_t_TYPE_SOUNDSCAPE: u32 = 2;
pub const IFileSystem_KeyValuesPreloadType_t_TYPE_VMT: u32 = 0;
pub const INTERFACENAME_NETWORKSTRINGTABLESERVER: &core::ffi::CStr = c"\x53\x6f\x75\x72\x63\x65\x32\x45\x6e\x67\x69\x6e\x65\x54\x6f\x53\x65\x72\x76\x65\x72\x53\x74\x72\x69\x6e\x67\x54\x61\x62\x6c\x65\x30\x30\x31";
pub const INVALID_EHANDLE_INDEX: u32 = 4294967295;
pub const INVALID_NETWORKED_EHANDLE_VALUE: i32 = 16777215;
pub const INVALID_STRING_INDEX: u32 = 4294967295;
pub const INVALID_STRING_TABLE: i32 = -1;
pub const INetChannelInfo_ENTITIES: u32 = 3;
pub const INetChannelInfo_ENTMESSAGES: u32 = 8;
pub const INetChannelInfo_EVENTS: u32 = 5;
pub const INetChannelInfo_GENERIC: u32 = 0;
pub const INetChannelInfo_LOCALPLAYER: u32 = 1;
pub const INetChannelInfo_MOVE: u32 = 11;
pub const INetChannelInfo_OTHERPLAYERS: u32 = 2;
pub const INetChannelInfo_SIGNON: u32 = 13;
pub const INetChannelInfo_SOUNDS: u32 = 4;
pub const INetChannelInfo_STRINGCMD: u32 = 12;
pub const INetChannelInfo_STRINGTABLE: u32 = 10;
pub const INetChannelInfo_TEMPENTS: u32 = 6;
pub const INetChannelInfo_TOTAL: u32 = 14;
pub const INetChannelInfo_USERMESSAGES: u32 = 7;
pub const INetChannelInfo_VOICE: u32 = 9;
pub const InitReturnVal_t_INIT_FAILED: u32 = 0;
pub const InitReturnVal_t_INIT_LAST_VAL: u32 = 2;
pub const InitReturnVal_t_INIT_OK: u32 = 1;
pub const KV1TextEscapeBehavior_t_KV1_HAS_ESCAPE_SEQUENCES: u32 = 1;
pub const KV1TextEscapeBehavior_t_KV1_NO_ESCAPE_SEQUENCES: u32 = 0;
pub const KV3ArrayAllocType_t_KV3_ARRAY_ALLOC_EXTERN: u32 = 0;
pub const KV3ArrayAllocType_t_KV3_ARRAY_ALLOC_EXTERN_FREE: u32 = 2;
pub const KV3ArrayAllocType_t_KV3_ARRAY_ALLOC_NORMAL: u32 = 1;
pub const KV3LoadTextFlags_t_KV3_LOAD_TEXT_NONE: u32 = 0;
pub const KV3LoadTextFlags_t_KV3_LOAD_TEXT_OBJECT_REFERENCES_AS_STRINGS: u32 = 1;
pub const KV3MetaDataFlags_t_KV3_METADATA_MULTILINE_STRING: u32 = 1;
pub const KV3MetaDataFlags_t_KV3_METADATA_SINGLE_QUOTED_STRING: u32 = 2;
pub const KV3SaveTextFlags_t_KV3_SAVE_TEXT_NONE: u32 = 0;
pub const KV3SaveTextFlags_t_KV3_SAVE_TEXT_TAGGED: u32 = 1;
pub const KV3SubType_t_KV3_SUBTYPE_ARRAY: u8 = 11;
pub const KV3SubType_t_KV3_SUBTYPE_BINARY_BLOB: u8 = 10;
pub const KV3SubType_t_KV3_SUBTYPE_BOOL8: u8 = 13;
pub const KV3SubType_t_KV3_SUBTYPE_CHAR8: u8 = 14;
pub const KV3SubType_t_KV3_SUBTYPE_COLOR32: u8 = 28;
pub const KV3SubType_t_KV3_SUBTYPE_COUNT: u8 = 39;
pub const KV3SubType_t_KV3_SUBTYPE_EHANDLE: u8 = 38;
pub const KV3SubType_t_KV3_SUBTYPE_ENTITY_NAME: u8 = 6;
pub const KV3SubType_t_KV3_SUBTYPE_FLOAT32: u8 = 24;
pub const KV3SubType_t_KV3_SUBTYPE_FLOAT64: u8 = 25;
pub const KV3SubType_t_KV3_SUBTYPE_INT16: u8 = 18;
pub const KV3SubType_t_KV3_SUBTYPE_INT32: u8 = 20;
pub const KV3SubType_t_KV3_SUBTYPE_INT64: u8 = 22;
pub const KV3SubType_t_KV3_SUBTYPE_INT8: u8 = 16;
pub const KV3SubType_t_KV3_SUBTYPE_INVALID: u8 = 0;
pub const KV3SubType_t_KV3_SUBTYPE_LOCALIZE: u8 = 7;
pub const KV3SubType_t_KV3_SUBTYPE_MATRIX3X4: u8 = 35;
pub const KV3SubType_t_KV3_SUBTYPE_NULL: u8 = 9;
pub const KV3SubType_t_KV3_SUBTYPE_PANORAMA: u8 = 3;
pub const KV3SubType_t_KV3_SUBTYPE_POINTER: u8 = 27;
pub const KV3SubType_t_KV3_SUBTYPE_QANGLE: u8 = 34;
pub const KV3SubType_t_KV3_SUBTYPE_QUATERNION: u8 = 33;
pub const KV3SubType_t_KV3_SUBTYPE_RESOURCE: u8 = 1;
pub const KV3SubType_t_KV3_SUBTYPE_RESOURCE_NAME: u8 = 2;
pub const KV3SubType_t_KV3_SUBTYPE_ROTATION_VECTOR: u8 = 32;
pub const KV3SubType_t_KV3_SUBTYPE_SOUNDEVENT: u8 = 4;
pub const KV3SubType_t_KV3_SUBTYPE_STRING: u8 = 26;
pub const KV3SubType_t_KV3_SUBTYPE_STRING_TOKEN: u8 = 37;
pub const KV3SubType_t_KV3_SUBTYPE_SUBCLASS: u8 = 5;
pub const KV3SubType_t_KV3_SUBTYPE_TABLE: u8 = 12;
pub const KV3SubType_t_KV3_SUBTYPE_TRANSFORM: u8 = 36;
pub const KV3SubType_t_KV3_SUBTYPE_UCHAR32: u8 = 15;
pub const KV3SubType_t_KV3_SUBTYPE_UINT16: u8 = 19;
pub const KV3SubType_t_KV3_SUBTYPE_UINT32: u8 = 21;
pub const KV3SubType_t_KV3_SUBTYPE_UINT64: u8 = 23;
pub const KV3SubType_t_KV3_SUBTYPE_UINT8: u8 = 17;
pub const KV3SubType_t_KV3_SUBTYPE_UNSPECIFIED: u8 = 8;
pub const KV3SubType_t_KV3_SUBTYPE_VECTOR: u8 = 29;
pub const KV3SubType_t_KV3_SUBTYPE_VECTOR2D: u8 = 30;
pub const KV3SubType_t_KV3_SUBTYPE_VECTOR4D: u8 = 31;
pub const KV3ToStringFlags_t_KV3_TO_STRING_APPEND_ONLY_NUMERICS: u32 = 4;
pub const KV3ToStringFlags_t_KV3_TO_STRING_DONT_APPEND_STRINGS: u32 = 2;
pub const KV3ToStringFlags_t_KV3_TO_STRING_DONT_CLEAR_BUFF: u32 = 1;
pub const KV3ToStringFlags_t_KV3_TO_STRING_NONE: u32 = 0;
pub const KV3ToStringFlags_t_KV3_TO_STRING_RETURN_NON_NUMERICS: u32 = 8;
pub const KV3TypeEx_t_KV3_TYPEEX_ARRAY: u8 = 8;
pub const KV3TypeEx_t_KV3_TYPEEX_ARRAY_FLOAT32: u8 = 72;
pub const KV3TypeEx_t_KV3_TYPEEX_ARRAY_FLOAT64: u8 = 88;
pub const KV3TypeEx_t_KV3_TYPEEX_ARRAY_INT16: u8 = 104;
pub const KV3TypeEx_t_KV3_TYPEEX_ARRAY_INT16_SHORT: u8 = 152;
pub const KV3TypeEx_t_KV3_TYPEEX_ARRAY_INT32: u8 = 120;
pub const KV3TypeEx_t_KV3_TYPEEX_ARRAY_UINT32: u8 = 184;
pub const KV3TypeEx_t_KV3_TYPEEX_ARRAY_UINT64: u8 = 200;
pub const KV3TypeEx_t_KV3_TYPEEX_ARRAY_UINT8_SHORT: u8 = 136;
pub const KV3TypeEx_t_KV3_TYPEEX_BINARY_BLOB: u8 = 7;
pub const KV3TypeEx_t_KV3_TYPEEX_BINARY_BLOB_EXTERN: u8 = 55;
pub const KV3TypeEx_t_KV3_TYPEEX_BOOL: u8 = 2;
pub const KV3TypeEx_t_KV3_TYPEEX_DOUBLE: u8 = 5;
pub const KV3TypeEx_t_KV3_TYPEEX_INT: u8 = 3;
pub const KV3TypeEx_t_KV3_TYPEEX_INVALID: u8 = 0;
pub const KV3TypeEx_t_KV3_TYPEEX_NULL: u8 = 1;
pub const KV3TypeEx_t_KV3_TYPEEX_STRING: u8 = 6;
pub const KV3TypeEx_t_KV3_TYPEEX_STRING_EXTERN: u8 = 38;
pub const KV3TypeEx_t_KV3_TYPEEX_STRING_SHORT: u8 = 22;
pub const KV3TypeEx_t_KV3_TYPEEX_STRING_SYMBOL: u8 = 166;
pub const KV3TypeEx_t_KV3_TYPEEX_TABLE: u8 = 9;
pub const KV3TypeEx_t_KV3_TYPEEX_UINT: u8 = 4;
pub const KV3TypeOpt_t_KV3_TYPEOPT_ARRAY_FLOAT32: u8 = 4;
pub const KV3TypeOpt_t_KV3_TYPEOPT_ARRAY_FLOAT64: u8 = 5;
pub const KV3TypeOpt_t_KV3_TYPEOPT_ARRAY_INT16: u8 = 6;
pub const KV3TypeOpt_t_KV3_TYPEOPT_ARRAY_INT16_SHORT: u8 = 9;
pub const KV3TypeOpt_t_KV3_TYPEOPT_ARRAY_INT32: u8 = 7;
pub const KV3TypeOpt_t_KV3_TYPEOPT_ARRAY_UINT32: u8 = 11;
pub const KV3TypeOpt_t_KV3_TYPEOPT_ARRAY_UINT64: u8 = 12;
pub const KV3TypeOpt_t_KV3_TYPEOPT_ARRAY_UINT8_SHORT: u8 = 8;
pub const KV3TypeOpt_t_KV3_TYPEOPT_BINARY_BLOB_EXTERN: u8 = 3;
pub const KV3TypeOpt_t_KV3_TYPEOPT_NONE: u8 = 0;
pub const KV3TypeOpt_t_KV3_TYPEOPT_STRING_EXTERN: u8 = 2;
pub const KV3TypeOpt_t_KV3_TYPEOPT_STRING_SHORT: u8 = 1;
pub const KV3TypeOpt_t_KV3_TYPEOPT_STRING_SYMBOL: u8 = 10;
pub const KV3Type_t_KV3_TYPE_ARRAY: u8 = 8;
pub const KV3Type_t_KV3_TYPE_BINARY_BLOB: u8 = 7;
pub const KV3Type_t_KV3_TYPE_BOOL: u8 = 2;
pub const KV3Type_t_KV3_TYPE_COUNT: u8 = 10;
pub const KV3Type_t_KV3_TYPE_DOUBLE: u8 = 5;
pub const KV3Type_t_KV3_TYPE_INT: u8 = 3;
pub const KV3Type_t_KV3_TYPE_INVALID: u8 = 0;
pub const KV3Type_t_KV3_TYPE_NULL: u8 = 1;
pub const KV3Type_t_KV3_TYPE_STRING: u8 = 6;
pub const KV3Type_t_KV3_TYPE_TABLE: u8 = 9;
pub const KV3Type_t_KV3_TYPE_UINT: u8 = 4;
pub const KV3_ARRAY_INIT_SIZE: u32 = 32;
pub const KV3_ARRAY_MAX_FIXED_MEMBERS: u32 = 6;
pub const KV3_CLUSTER_MAX_ELEMENTS: u32 = 253;
pub const KV3_CONTEXT_SIZE: u32 = 4608;
pub const KV3_INVALID_MEMBER: i32 = -1;
pub const KV3_TABLE_INIT_SIZE: u32 = 64;
pub const KV3_TABLE_MAX_FIXED_MEMBERS: u32 = 8;
pub const KeyValues3Flag_t_KEYVALUES3_FLAG_LAST_VALUE: u8 = 4;
pub const KeyValues3Flag_t_KEYVALUES3_FLAG_MULTILINE_STRING: u8 = 2;
pub const KeyValues3Flag_t_KEYVALUES3_FLAG_NONE: u8 = 0;
pub const KeyValues3Flag_t_KEYVALUES3_FLAG_RESOURCE_REFERENCE: u8 = 1;
pub const LIGHT_INDEX_LOW_PRIORITY: u32 = 1677721600;
pub const LIGHT_INDEX_MUZZLEFLASH: u32 = 1073741824;
pub const LIGHT_INDEX_PLAYER_BRIGHT: u32 = 536870912;
pub const LIGHT_INDEX_TE_DYNAMIC: u32 = 268435456;
pub const LifeState_t_LIFE_ALIVE: u32 = 0;
pub const LifeState_t_LIFE_DEAD: u32 = 2;
pub const LifeState_t_LIFE_DYING: u32 = 1;
pub const LifeState_t_LIFE_RESPAWNABLE: u32 = 3;
pub const LifeState_t_LIFE_RESPAWNING: u32 = 4;
pub const LifeState_t_NUM_LIFESTATES: u32 = 5;
pub const MAXIMUM_TICK_INTERVAL: f64 = f64::from_bits(4591870180066957722);
pub const MAX_MAP_NAME: i32 = 32;
pub const MAX_PLAYER_NAME_LENGTH: i32 = 32;
pub const MINIMUM_TICK_INTERVAL: f64 = f64::from_bits(4562254508917369340);
pub const MapLoadType_t_MapLoad_Background: u32 = 3;
pub const MapLoadType_t_MapLoad_LoadGame: u32 = 1;
pub const MapLoadType_t_MapLoad_NewGame: u32 = 0;
pub const MapLoadType_t_MapLoad_Transition: u32 = 2;
pub const MemoryMappedFileFlags_t_MMF_READ: u32 = 1;
pub const MemoryMappedFileFlags_t_MMF_WRITE: u32 = 2;
pub const ModSpecificInteractionLayers_t_LAYER_INDEX_CONTENTS_CSGO_DRONE_CLIP: u32 = 34;
pub const ModSpecificInteractionLayers_t_LAYER_INDEX_CONTENTS_CSGO_GRENADE_CLIP: u32 = 33;
pub const ModSpecificInteractionLayers_t_LAYER_INDEX_CONTENTS_CSGO_MONSTER: u32 = 37;
pub const ModSpecificInteractionLayers_t_LAYER_INDEX_CONTENTS_CSGO_MOVEABLE: u32 = 35;
pub const ModSpecificInteractionLayers_t_LAYER_INDEX_CONTENTS_CSGO_OPAQUE: u32 = 36;
pub const ModSpecificInteractionLayers_t_LAYER_INDEX_CONTENTS_CSGO_TEAM1: u32 = 31;
pub const ModSpecificInteractionLayers_t_LAYER_INDEX_CONTENTS_CSGO_TEAM2: u32 = 32;
pub const ModSpecificInteractionLayers_t_LAYER_INDEX_CONTENTS_CSGO_THROWN_GRENADE: u32 = 39;
pub const ModSpecificInteractionLayers_t_LAYER_INDEX_CONTENTS_CSGO_UNUSED_LAYER: u32 = 38;
pub const MoveCollide_t_MOVECOLLIDE_COUNT: u8 = 4;
pub const MoveCollide_t_MOVECOLLIDE_DEFAULT: u8 = 0;
pub const MoveCollide_t_MOVECOLLIDE_FLY_BOUNCE: u8 = 1;
pub const MoveCollide_t_MOVECOLLIDE_FLY_CUSTOM: u8 = 2;
pub const MoveCollide_t_MOVECOLLIDE_FLY_SLIDE: u8 = 3;
pub const MoveCollide_t_MOVECOLLIDE_MAX_BITS: u8 = 3;
pub const MoveType_t_MOVETYPE_CUSTOM: u8 = 10;
pub const MoveType_t_MOVETYPE_FLY: u8 = 3;
pub const MoveType_t_MOVETYPE_FLYGRAVITY: u8 = 4;
pub const MoveType_t_MOVETYPE_INVALID: u8 = 11;
pub const MoveType_t_MOVETYPE_LADDER: u8 = 9;
pub const MoveType_t_MOVETYPE_LAST: u8 = 11;
pub const MoveType_t_MOVETYPE_MAX_BITS: u8 = 5;
pub const MoveType_t_MOVETYPE_NOCLIP: u8 = 7;
pub const MoveType_t_MOVETYPE_NONE: u8 = 0;
pub const MoveType_t_MOVETYPE_OBSERVER: u8 = 8;
pub const MoveType_t_MOVETYPE_OBSOLETE: u8 = 1;
pub const MoveType_t_MOVETYPE_PUSH: u8 = 6;
pub const MoveType_t_MOVETYPE_VPHYSICS: u8 = 5;
pub const MoveType_t_MOVETYPE_WALK: u8 = 2;
pub const NUM_ENT_ENTRIES: i32 = 65536;
pub const NetChannelBufType_t_BUF_DEFAULT: i8 = -1;
pub const NetChannelBufType_t_BUF_RELIABLE: i8 = 1;
pub const NetChannelBufType_t_BUF_UNRELIABLE: i8 = 0;
pub const NetChannelBufType_t_BUF_VOICE: i8 = 2;
pub const NetworkClassKind_t_ClassKind_Abstract: u32 = 4;
pub const NetworkClassKind_t_ClassKind_Polymorphic: u32 = 2;
pub const NetworkClassKind_t_ClassKind_PolymorphicWithStaticClassInfo: u32 = 3;
pub const NetworkClassKind_t_ClassKind_Struct: u32 = 1;
pub const NetworkFieldChangeCallbackPerformType_t_NETWORK_FIELD_CHANGE_CALLBACK_PERFORM_ON_CHANGE: u32 = 0;
pub const NetworkFieldChangeCallbackPerformType_t_NETWORK_FIELD_CHANGE_CALLBACK_PERFORM_ON_CHANGE_OR_CREATE: u32 = 1;
pub const NetworkFieldChangedDelegateType_t_NETWORK_FIELD_CHANGED_ARRAY_NO_VALUE: u32 = 5;
pub const NetworkFieldChangedDelegateType_t_NETWORK_FIELD_CHANGED_ARRAY_WITH_VALUE: u32 = 4;
pub const NetworkFieldChangedDelegateType_t_NETWORK_FIELD_CHANGED_COUNT_TYPE: u32 = 8;
pub const NetworkFieldChangedDelegateType_t_NETWORK_FIELD_CHANGED_NO_VALUE: u32 = 1;
pub const NetworkFieldChangedDelegateType_t_NETWORK_FIELD_CHANGED_NO_VALUE_NO_CONTEXT: u32 = 3;
pub const NetworkFieldChangedDelegateType_t_NETWORK_FIELD_CHANGED_REPLAY_COMPAT: u32 = 6;
pub const NetworkFieldChangedDelegateType_t_NETWORK_FIELD_CHANGED_TAG: u32 = 7;
pub const NetworkFieldChangedDelegateType_t_NETWORK_FIELD_CHANGED_TYPE_NONE: u32 = 0;
pub const NetworkFieldChangedDelegateType_t_NETWORK_FIELD_CHANGED_WITH_VALUE: u32 = 2;
pub const NetworkSerializationMode_t_NET_SERIALIZATION_MODE_0: u32 = 0;
pub const NetworkSerializationMode_t_NET_SERIALIZATION_MODE_1: u32 = 1;
pub const NetworkSerializationMode_t_NET_SERIALIZATION_MODE_CLIENT: u32 = 1;
pub const NetworkSerializationMode_t_NET_SERIALIZATION_MODE_COUNT: u32 = 2;
pub const NetworkSerializationMode_t_NET_SERIALIZATION_MODE_DEFAULT: u32 = 0;
pub const NetworkSerializationMode_t_NET_SERIALIZATION_MODE_SERVER: u32 = 0;
pub const OOPVSUpdates_t_OOPVSUpdates_Default: u32 = 2;
pub const OOPVSUpdates_t_OOPVSUpdates_OptIn: u32 = 1;
pub const OOPVSUpdates_t_OOPVSUpdates_OptOut: u32 = 0;
pub const PATH_IS_DVDDEV: u32 = 4;
pub const PATH_IS_MAPPACKFILE: u32 = 2;
pub const PATH_IS_NORMAL: u32 = 0;
pub const PATH_IS_PACKFILE: u32 = 1;
pub const PathTypeFilter_t_FILTER_CULLLOCALIZED: u32 = 1;
pub const PathTypeFilter_t_FILTER_CULLNONPACK: u32 = 3;
pub const PathTypeFilter_t_FILTER_CULLPACK: u32 = 2;
pub const PathTypeFilter_t_FILTER_NONE: u32 = 0;
pub const ProceduralResourceType_t_PROCEDURAL_RESOURCE_ANONYMOUS: u32 = 0;
pub const ProceduralResourceType_t_PROCEDURAL_RESOURCE_NAMED: u32 = 1;
pub const RESOURCESYSTEM_INTERFACE_VERSION: &core::ffi::CStr = c"\x52\x65\x73\x6f\x75\x72\x63\x65\x53\x79\x73\x74\x65\x6d\x30\x31\x33";
pub const RenderFx_t_kRenderFxFadeFast: u8 = 6;
pub const RenderFx_t_kRenderFxFadeIn: u8 = 15;
pub const RenderFx_t_kRenderFxFadeOut: u8 = 14;
pub const RenderFx_t_kRenderFxFadeSlow: u8 = 5;
pub const RenderFx_t_kRenderFxFlickerFast: u8 = 13;
pub const RenderFx_t_kRenderFxFlickerSlow: u8 = 12;
pub const RenderFx_t_kRenderFxMax: u8 = 17;
pub const RenderFx_t_kRenderFxNone: u8 = 0;
pub const RenderFx_t_kRenderFxPulseFast: u8 = 2;
pub const RenderFx_t_kRenderFxPulseFastWide: u8 = 4;
pub const RenderFx_t_kRenderFxPulseFastWider: u8 = 16;
pub const RenderFx_t_kRenderFxPulseSlow: u8 = 1;
pub const RenderFx_t_kRenderFxPulseSlowWide: u8 = 3;
pub const RenderFx_t_kRenderFxSolidFast: u8 = 8;
pub const RenderFx_t_kRenderFxSolidSlow: u8 = 7;
pub const RenderFx_t_kRenderFxStrobeFast: u8 = 10;
pub const RenderFx_t_kRenderFxStrobeFaster: u8 = 11;
pub const RenderFx_t_kRenderFxStrobeSlow: u8 = 9;
pub const RenderMode_t_kRenderModeCount: u8 = 3;
pub const RenderMode_t_kRenderNone: u8 = 2;
pub const RenderMode_t_kRenderNormal: u8 = 0;
pub const RenderMode_t_kRenderTransAlpha: u8 = 1;
pub const ResourceBindingFlags_t_RESOURCE_BINDING_ANONYMOUS: u32 = 256;
pub const ResourceBindingFlags_t_RESOURCE_BINDING_ERROR: u32 = 2;
pub const ResourceBindingFlags_t_RESOURCE_BINDING_FIRST_UNUSED_FLAG: u32 = 512;
pub const ResourceBindingFlags_t_RESOURCE_BINDING_HAS_EVER_BEEN_LOADED: u32 = 128;
pub const ResourceBindingFlags_t_RESOURCE_BINDING_IS_ERROR_BINDING_FOR_TYPE: u32 = 64;
pub const ResourceBindingFlags_t_RESOURCE_BINDING_LOADED: u32 = 1;
pub const ResourceBindingFlags_t_RESOURCE_BINDING_PROCEDURAL: u32 = 8;
pub const ResourceBindingFlags_t_RESOURCE_BINDING_TRACKLEAKS: u32 = 32;
pub const ResourceBindingFlags_t_RESOURCE_BINDING_UNLOADABLE: u32 = 4;
pub const ResourceEvent_t_RESOURCE_EVENT_DATA_LOADED: u32 = 0;
pub const ResourceEvent_t_RESOURCE_EVENT_DEALLOCATING: u32 = 3;
pub const ResourceEvent_t_RESOURCE_EVENT_LOADED: u32 = 2;
pub const ResourceEvent_t_RESOURCE_EVENT_MANIFEST_LOADED: u32 = 5;
pub const ResourceEvent_t_RESOURCE_EVENT_MANIFEST_LOAD_STARTED: u32 = 4;
pub const ResourceEvent_t_RESOURCE_EVENT_MANIFEST_PRIORITY_RAISED: u32 = 6;
pub const ResourceEvent_t_RESOURCE_EVENT_STREAMING_DATA_REQUESTED: u32 = 1;
pub const ResourceLeakTrackingGroup_t_RLTG_GENERAL_REFERENCE: u32 = 0;
pub const ResourceLeakTrackingGroup_t_RLTG_MANIFEST_REFERENCE: u32 = 1;
pub const ResourceLeakTrackingGroup_t_RLTG_SCHEMA_REFERENCE: u32 = 3;
pub const ResourceLeakTrackingGroup_t_RLTG_STRONGHANDLE: u32 = 2;
pub const ResourceLoadType_t_RESOURCE_LOAD_FAIL: i32 = 1;
pub const ResourceLoadType_t_RESOURCE_LOAD_INVALID: i32 = -1;
pub const ResourceLoadType_t_RESOURCE_LOAD_PRE_RELOAD: i32 = 3;
pub const ResourceLoadType_t_RESOURCE_LOAD_RELOAD: i32 = 2;
pub const ResourceLoadType_t_RESOURCE_LOAD_SUCCESS: i32 = 0;
pub const ResourceManifestLoadBehavior_t_RESOURCE_MANIFEST_INITIALLY_USE_FALLBACKS: i8 = 1;
pub const ResourceManifestLoadBehavior_t_RESOURCE_MANIFEST_LOAD_DEFAULT: i8 = -1;
pub const ResourceManifestLoadBehavior_t_RESOURCE_MANIFEST_LOAD_STREAMING_DATA: i8 = 0;
pub const ResourceManifestLoadPriority_t_RESOURCE_MANIFEST_LOAD_PRIORITY_COUNT: i8 = 4;
pub const ResourceManifestLoadPriority_t_RESOURCE_MANIFEST_LOAD_PRIORITY_DEFAULT: i8 = -1;
pub const ResourceManifestLoadPriority_t_RESOURCE_MANIFEST_LOAD_PRIORITY_HIGH: i8 = 2;
pub const ResourceManifestLoadPriority_t_RESOURCE_MANIFEST_LOAD_PRIORITY_IMMEDIATE: i8 = 3;
pub const ResourceManifestLoadPriority_t_RESOURCE_MANIFEST_LOAD_PRIORITY_LOW: i8 = 0;
pub const ResourceManifestLoadPriority_t_RESOURCE_MANIFEST_LOAD_PRIORITY_MEDIUM: i8 = 1;
pub const ResourceManifestPriority_t_RESOURCE_TYPE_MANIFEST_PRIORITY_DEFAULT: i32 = 0;
pub const ResourceManifestPriority_t_RESOURCE_TYPE_MANIFEST_PRIORITY_LOAD_FIRST: i32 = -1;
pub const ResourceManifestPriority_t_RESOURCE_TYPE_MANIFEST_PRIORITY_LOAD_LAST: i32 = 1;
pub const ResourceManifestType_t_RESOURCE_MANIFEST_TYPE_BLOCKING_LOAD: i8 = 1;
pub const ResourceManifestType_t_RESOURCE_MANIFEST_TYPE_BLOCKING_RELOAD: i8 = 2;
pub const ResourceManifestType_t_RESOURCE_MANIFEST_TYPE_DEFAULT: i8 = 0;
pub const ResourceStatus_t_RESOURCE_STATUS_KNOWN_BUT_NOT_RESIDENT: u32 = 1;
pub const ResourceStatus_t_RESOURCE_STATUS_PARTIALLY_RESIDENT: u32 = 2;
pub const ResourceStatus_t_RESOURCE_STATUS_RESIDENT: u32 = 3;
pub const ResourceStatus_t_RESOURCE_STATUS_UNKNOWN: u32 = 0;
pub const ResourceStreamingType_t_RESOURCE_STREAMING_TYPE_HAS_DATA: u8 = 1;
pub const ResourceStreamingType_t_RESOURCE_STREAMING_TYPE_HAS_DATA_ALWAYS_LOAD: u8 = 2;
pub const ResourceStreamingType_t_RESOURCE_STREAMING_TYPE_NO_DATA: u8 = 0;
pub const ResourceStreamingType_t_RESOURCE_STREAMING_TYPE_STREAM_DATA_FROM_ALLOCATE: u8 = 3;
pub const ResourceSystemDebugMode_t_RESOURCE_SYSTEM_DEBUG_MODE_COUNT: u32 = 3;
pub const ResourceSystemDebugMode_t_RESOURCE_SYSTEM_DEBUG_MODE_DEFER_MANIFEST_FINALIZATION: u32 = 0;
pub const ResourceSystemDebugMode_t_RESOURCE_SYSTEM_DEBUG_MODE_IGNORE_DUPLICATE_TYPE_MANAGERS: u32 = 2;
pub const ResourceSystemDebugMode_t_RESOURCE_SYSTEM_DEBUG_MODE_SKIP_EXTREF_DEPTH_ASSERTIONS: u32 = 1;
pub const ResourceSystemGetResourcesFlags_t_RESOURCE_SYSTEM_INCLUDE_ALL_RESOURCES: u32 = 7;
pub const ResourceSystemGetResourcesFlags_t_RESOURCE_SYSTEM_INCLUDE_ANONYMOUS_RESOURCES: u32 = 4;
pub const ResourceSystemGetResourcesFlags_t_RESOURCE_SYSTEM_INCLUDE_NAMED_AND_ANONYMOUS_RESOURCES: u32 = 6;
pub const ResourceSystemGetResourcesFlags_t_RESOURCE_SYSTEM_INCLUDE_NAMED_RESOURCES: u32 = 2;
pub const ResourceSystemGetResourcesFlags_t_RESOURCE_SYSTEM_INCLUDE_PENDING_RESOURCES: u32 = 1;
pub const ResourceSystemUpdateMode_t_RESOURCE_SYSTEM_UPDATE_RETURN_QUICKLY: u32 = 0;
pub const ResourceSystemUpdateMode_t_RESOURCE_SYSTEM_UPDATE_SYNCHRONOUSLY_LOADING: u32 = 3;
pub const ResourceSystemUpdateMode_t_RESOURCE_SYSTEM_UPDATE_USE_ALL_TIME: u32 = 1;
pub const ResourceSystemUpdateMode_t_RESOURCE_SYSTEM_UPDATE_USE_ALL_TIME_EXACT: u32 = 2;
pub const SchemaAtomicCategory_t_SCHEMA_ATOMIC_COLLECTION_OF_T: u8 = 2;
pub const SchemaAtomicCategory_t_SCHEMA_ATOMIC_I: u8 = 4;
pub const SchemaAtomicCategory_t_SCHEMA_ATOMIC_INVALID: u8 = 5;
pub const SchemaAtomicCategory_t_SCHEMA_ATOMIC_PLAIN: u8 = 0;
pub const SchemaAtomicCategory_t_SCHEMA_ATOMIC_T: u8 = 1;
pub const SchemaAtomicCategory_t_SCHEMA_ATOMIC_TT: u8 = 3;
pub const SchemaBuiltinType_t_SCHEMA_BUILTIN_TYPE_BOOL: u32 = 13;
pub const SchemaBuiltinType_t_SCHEMA_BUILTIN_TYPE_CHAR: u32 = 2;
pub const SchemaBuiltinType_t_SCHEMA_BUILTIN_TYPE_COUNT: u32 = 14;
pub const SchemaBuiltinType_t_SCHEMA_BUILTIN_TYPE_FLOAT32: u32 = 11;
pub const SchemaBuiltinType_t_SCHEMA_BUILTIN_TYPE_FLOAT64: u32 = 12;
pub const SchemaBuiltinType_t_SCHEMA_BUILTIN_TYPE_INT16: u32 = 5;
pub const SchemaBuiltinType_t_SCHEMA_BUILTIN_TYPE_INT32: u32 = 7;
pub const SchemaBuiltinType_t_SCHEMA_BUILTIN_TYPE_INT64: u32 = 9;
pub const SchemaBuiltinType_t_SCHEMA_BUILTIN_TYPE_INT8: u32 = 3;
pub const SchemaBuiltinType_t_SCHEMA_BUILTIN_TYPE_INVALID: u32 = 0;
pub const SchemaBuiltinType_t_SCHEMA_BUILTIN_TYPE_UINT16: u32 = 6;
pub const SchemaBuiltinType_t_SCHEMA_BUILTIN_TYPE_UINT32: u32 = 8;
pub const SchemaBuiltinType_t_SCHEMA_BUILTIN_TYPE_UINT64: u32 = 10;
pub const SchemaBuiltinType_t_SCHEMA_BUILTIN_TYPE_UINT8: u32 = 4;
pub const SchemaBuiltinType_t_SCHEMA_BUILTIN_TYPE_VOID: u32 = 1;
pub const SchemaClassFlags1_t_SCHEMA_CF1_CONSTRUCT_ALLOWED: u32 = 256;
pub const SchemaClassFlags1_t_SCHEMA_CF1_CONSTRUCT_DISALLOWED: u32 = 512;
pub const SchemaClassFlags1_t_SCHEMA_CF1_GLOBAL_TYPE_SCOPE: u32 = 128;
pub const SchemaClassFlags1_t_SCHEMA_CF1_HAS_TRIVIAL_CONSTRUCTOR: u32 = 4;
pub const SchemaClassFlags1_t_SCHEMA_CF1_HAS_TRIVIAL_DESTRUCTOR: u32 = 8;
pub const SchemaClassFlags1_t_SCHEMA_CF1_HAS_VIRTUAL_MEMBERS: u32 = 1;
pub const SchemaClassFlags1_t_SCHEMA_CF1_INFO_IS_INITIALIZED: u32 = 32;
pub const SchemaClassFlags1_t_SCHEMA_CF1_INFO_TAG_MClassHasCustomAlignedNewDelete: u32 = 32768;
pub const SchemaClassFlags1_t_SCHEMA_CF1_INFO_TAG_MClassHasEntityLimitedDataDesc: u32 = 16384;
pub const SchemaClassFlags1_t_SCHEMA_CF1_INFO_TAG_MConstructibleClassBase: u32 = 131072;
pub const SchemaClassFlags1_t_SCHEMA_CF1_INFO_TAG_MDisableDataDescValidation: u32 = 8192;
pub const SchemaClassFlags1_t_SCHEMA_CF1_INFO_TAG_MHasKV3TransferPolymorphicClassname: u32 = 262144;
pub const SchemaClassFlags1_t_SCHEMA_CF1_INFO_TAG_MIgnoreTypeScopeMetaChecks: u32 = 4096;
pub const SchemaClassFlags1_t_SCHEMA_CF1_INFO_TAG_MNetworkAssumeNotNetworkable: u32 = 1024;
pub const SchemaClassFlags1_t_SCHEMA_CF1_INFO_TAG_MNetworkNoBase: u32 = 2048;
pub const SchemaClassFlags1_t_SCHEMA_CF1_INFO_TAG_MNonConstructibleClassBase: u32 = 65536;
pub const SchemaClassFlags1_t_SCHEMA_CF1_IS_ABSTRACT: u32 = 2;
pub const SchemaClassFlags1_t_SCHEMA_CF1_LIMITED_METADATA: u32 = 16;
pub const SchemaClassFlags1_t_SCHEMA_CF1_MODULE_LOCAL_TYPE_SCOPE: u32 = 64;
pub const SchemaClassManipulatorAction_t_SCHEMA_CLASS_MANIPULATOR_ACTION_ALLOCATE: u32 = 2;
pub const SchemaClassManipulatorAction_t_SCHEMA_CLASS_MANIPULATOR_ACTION_CONSTRUCT_IN_PLACE: u32 = 4;
pub const SchemaClassManipulatorAction_t_SCHEMA_CLASS_MANIPULATOR_ACTION_DEALLOCATE: u32 = 3;
pub const SchemaClassManipulatorAction_t_SCHEMA_CLASS_MANIPULATOR_ACTION_DESCTRUCT_IN_PLACE: u32 = 5;
pub const SchemaClassManipulatorAction_t_SCHEMA_CLASS_MANIPULATOR_ACTION_GET_SCHEMA_BINDING: u32 = 6;
pub const SchemaClassManipulatorAction_t_SCHEMA_CLASS_MANIPULATOR_ACTION_REGISTER: u32 = 0;
pub const SchemaClassManipulatorAction_t_SCHEMA_CLASS_MANIPULATOR_ACTION_REGISTER_PRE: u32 = 1;
pub const SchemaCollectionManipulatorAction_t_SCHEMA_COLLECTION_MANIPULATOR_ACTION_GET_COUNT: u32 = 0;
pub const SchemaCollectionManipulatorAction_t_SCHEMA_COLLECTION_MANIPULATOR_ACTION_GET_ELEMENT: u32 = 2;
pub const SchemaCollectionManipulatorAction_t_SCHEMA_COLLECTION_MANIPULATOR_ACTION_GET_ELEMENT_CONST: u32 = 1;
pub const SchemaCollectionManipulatorAction_t_SCHEMA_COLLECTION_MANIPULATOR_ACTION_INSERT_BEFORE: u32 = 4;
pub const SchemaCollectionManipulatorAction_t_SCHEMA_COLLECTION_MANIPULATOR_ACTION_REMOVE_MULTIPLE: u32 = 5;
pub const SchemaCollectionManipulatorAction_t_SCHEMA_COLLECTION_MANIPULATOR_ACTION_SET_COUNT: u32 = 6;
pub const SchemaCollectionManipulatorAction_t_SCHEMA_COLLECTION_MANIPULATOR_ACTION_SWAP_ELEMENTS: u32 = 3;
pub const SchemaHierarchyIteration_t_SCHEMA_ITER_MULTI_PARENT: u32 = 2;
pub const SchemaHierarchyIteration_t_SCHEMA_ITER_NONE: u32 = 0;
pub const SchemaHierarchyIteration_t_SCHEMA_ITER_SINGLE_PARENT: u32 = 1;
pub const SchemaSubclassTraversalDepth_t_TRAVERSE_DEEP_NO_ABSTRACT: u32 = 2;
pub const SchemaSubclassTraversalDepth_t_TRAVERSE_DEEP_WITH_ABSTRACT: u32 = 3;
pub const SchemaSubclassTraversalDepth_t_TRAVERSE_SHALLOW_NO_ABSTRACT: u32 = 0;
pub const SchemaSubclassTraversalDepth_t_TRAVERSE_SHALLOW_WITH_ABSTRACT: u32 = 1;
pub const SchemaTypeCategory_t_SCHEMA_TYPE_ATOMIC: u8 = 4;
pub const SchemaTypeCategory_t_SCHEMA_TYPE_BITFIELD: u8 = 2;
pub const SchemaTypeCategory_t_SCHEMA_TYPE_BUILTIN: u8 = 0;
pub const SchemaTypeCategory_t_SCHEMA_TYPE_DECLARED_CLASS: u8 = 5;
pub const SchemaTypeCategory_t_SCHEMA_TYPE_DECLARED_ENUM: u8 = 6;
pub const SchemaTypeCategory_t_SCHEMA_TYPE_FIXED_ARRAY: u8 = 3;
pub const SchemaTypeCategory_t_SCHEMA_TYPE_INVALID: u8 = 7;
pub const SchemaTypeCategory_t_SCHEMA_TYPE_POINTER: u8 = 1;
pub const SchemaTypeScope_t_SCHEMA_DEFAULT_TYPE_SCOPE: u8 = 2;
pub const SchemaTypeScope_t_SCHEMA_GLOBAL_TYPE_SCOPE: u8 = 0;
pub const SchemaTypeScope_t_SCHEMA_MODULE_LOCAL_TYPE_SCOPE: u8 = 1;
pub const SearchPathAdd_t_PATH_ADD_TO_HEAD: u32 = 0;
pub const SearchPathAdd_t_PATH_ADD_TO_TAIL: u32 = 1;
pub const SearchPathAdd_t_PATH_ADD_TO_TAIL_ATINDEX: u32 = 2;
pub const SearchPathPriority_t_SEARCH_PATH_PRIORITY_DEFAULT: u32 = 0;
pub const SearchPathPriority_t_SEARCH_PATH_PRIORITY_LOOSE_FILES: u32 = 1;
pub const SearchPathPriority_t_SEARCH_PATH_PRIORITY_VPK: u32 = 2;
pub const SignonState_t_SIGNONSTATE_CHALLENGE: i32 = 1;
pub const SignonState_t_SIGNONSTATE_CHANGELEVEL: i32 = 7;
pub const SignonState_t_SIGNONSTATE_CONNECTED: i32 = 2;
pub const SignonState_t_SIGNONSTATE_FULL: i32 = 6;
pub const SignonState_t_SIGNONSTATE_NEW: i32 = 3;
pub const SignonState_t_SIGNONSTATE_NONE: i32 = 0;
pub const SignonState_t_SIGNONSTATE_PRESPAWN: i32 = 4;
pub const SignonState_t_SIGNONSTATE_SPAWN: i32 = 5;
pub const SolidFlags_t_FSOLID_MAX_BITS: u32 = 3;
pub const SolidFlags_t_FSOLID_NOT_SOLID: u32 = 4;
pub const SolidFlags_t_FSOLID_NOT_STANDABLE: u32 = 1;
pub const SolidFlags_t_FSOLID_USE_TRIGGER_BOUNDS: u32 = 2;
pub const SolidType_t_SOLID_BBOX: u8 = 2;
pub const SolidType_t_SOLID_BSP: u8 = 1;
pub const SolidType_t_SOLID_CAPSULE: u8 = 7;
pub const SolidType_t_SOLID_CYLINDER: u8 = 8;
pub const SolidType_t_SOLID_LAST: u8 = 9;
pub const SolidType_t_SOLID_NONE: u8 = 0;
pub const SolidType_t_SOLID_OBB: u8 = 3;
pub const SolidType_t_SOLID_POINT: u8 = 5;
pub const SolidType_t_SOLID_SPHERE: u8 = 4;
pub const SolidType_t_SOLID_VPHYSICS: u8 = 6;
pub const StandardCollisionGroups_t_COLLISION_GROUP_BREAKABLE_GLASS: u32 = 9;
pub const StandardCollisionGroups_t_COLLISION_GROUP_DEBRIS: u32 = 5;
pub const StandardCollisionGroups_t_COLLISION_GROUP_DEFAULT: u32 = 4;
pub const StandardCollisionGroups_t_COLLISION_GROUP_DISSOLVING: u32 = 19;
pub const StandardCollisionGroups_t_COLLISION_GROUP_DOOR_BLOCKER: u32 = 17;
pub const StandardCollisionGroups_t_COLLISION_GROUP_INTERACTIVE: u32 = 7;
pub const StandardCollisionGroups_t_COLLISION_GROUP_INTERACTIVE_DEBRIS: u32 = 6;
pub const StandardCollisionGroups_t_COLLISION_GROUP_IN_VEHICLE: u32 = 13;
pub const StandardCollisionGroups_t_COLLISION_GROUP_NPC: u32 = 12;
pub const StandardCollisionGroups_t_COLLISION_GROUP_NPC_ACTOR: u32 = 21;
pub const StandardCollisionGroups_t_COLLISION_GROUP_NPC_SCRIPTED: u32 = 22;
pub const StandardCollisionGroups_t_COLLISION_GROUP_PASSABLE_DOOR: u32 = 18;
pub const StandardCollisionGroups_t_COLLISION_GROUP_PLAYER: u32 = 8;
pub const StandardCollisionGroups_t_COLLISION_GROUP_PLAYER_MOVEMENT: u32 = 11;
pub const StandardCollisionGroups_t_COLLISION_GROUP_PROJECTILE: u32 = 16;
pub const StandardCollisionGroups_t_COLLISION_GROUP_PROPS: u32 = 24;
pub const StandardCollisionGroups_t_COLLISION_GROUP_PUSHAWAY: u32 = 20;
pub const StandardCollisionGroups_t_COLLISION_GROUP_PZ_CLIP: u32 = 23;
pub const StandardCollisionGroups_t_COLLISION_GROUP_VEHICLE: u32 = 10;
pub const StandardCollisionGroups_t_COLLISION_GROUP_VEHICLE_CLIP: u32 = 15;
pub const StandardCollisionGroups_t_COLLISION_GROUP_WEAPON: u32 = 14;
pub const StandardCollisionGroups_t_LAST_SHARED_COLLISION_GROUP: u32 = 25;
pub const StandardInteractionLayers_t_LAYER_INDEX_CONTENTS_BLOCK_LIGHT: u32 = 7;
pub const StandardInteractionLayers_t_LAYER_INDEX_CONTENTS_BLOCK_LOS: u32 = 6;
pub const StandardInteractionLayers_t_LAYER_INDEX_CONTENTS_BLOCK_SOUND: u32 = 10;
pub const StandardInteractionLayers_t_LAYER_INDEX_CONTENTS_CARRIED_OBJECT: u32 = 26;
pub const StandardInteractionLayers_t_LAYER_INDEX_CONTENTS_CARRIED_WEAPON: u32 = 29;
pub const StandardInteractionLayers_t_LAYER_INDEX_CONTENTS_DEBRIS: u32 = 20;
pub const StandardInteractionLayers_t_LAYER_INDEX_CONTENTS_LADDER: u32 = 8;
pub const StandardInteractionLayers_t_LAYER_INDEX_CONTENTS_NAV_IGNORE: u32 = 22;
pub const StandardInteractionLayers_t_LAYER_INDEX_CONTENTS_NAV_LOCAL_IGNORE: u32 = 23;
pub const StandardInteractionLayers_t_LAYER_INDEX_CONTENTS_NODRAW: u32 = 11;
pub const StandardInteractionLayers_t_LAYER_INDEX_CONTENTS_NPC: u32 = 19;
pub const StandardInteractionLayers_t_LAYER_INDEX_CONTENTS_NPC_CLIP: u32 = 5;
pub const StandardInteractionLayers_t_LAYER_INDEX_CONTENTS_PASS_BULLETS: u32 = 13;
pub const StandardInteractionLayers_t_LAYER_INDEX_CONTENTS_PHYSICS_PROP: u32 = 21;
pub const StandardInteractionLayers_t_LAYER_INDEX_CONTENTS_PICKUP: u32 = 9;
pub const StandardInteractionLayers_t_LAYER_INDEX_CONTENTS_PLAYER: u32 = 18;
pub const StandardInteractionLayers_t_LAYER_INDEX_CONTENTS_PLAYER_CLIP: u32 = 4;
pub const StandardInteractionLayers_t_LAYER_INDEX_CONTENTS_POST_PROCESSING_VOLUME: u32 = 24;
pub const StandardInteractionLayers_t_LAYER_INDEX_CONTENTS_PUSHAWAY: u32 = 27;
pub const StandardInteractionLayers_t_LAYER_INDEX_CONTENTS_SERVER_ENTITY_ON_CLIENT: u32 = 28;
pub const StandardInteractionLayers_t_LAYER_INDEX_CONTENTS_SLIME: u32 = 16;
pub const StandardInteractionLayers_t_LAYER_INDEX_CONTENTS_STATIC_LEVEL: u32 = 30;
pub const StandardInteractionLayers_t_LAYER_INDEX_CONTENTS_TOUCH_ALL: u32 = 17;
pub const StandardInteractionLayers_t_LAYER_INDEX_CONTENTS_VEHICLE_CLIP: u32 = 25;
pub const StandardInteractionLayers_t_LAYER_INDEX_CONTENTS_WATER: u32 = 15;
pub const StandardInteractionLayers_t_LAYER_INDEX_CONTENTS_WINDOW: u32 = 12;
pub const StandardInteractionLayers_t_LAYER_INDEX_CONTENTS_WORLD_GEOMETRY: u32 = 14;
pub const StandardInteractionLayers_t_LAYER_INDEX_FIRST_MOD_SPECIFIC: u32 = 31;
pub const USE_OFF: u32 = 0;
pub const USE_ON: u32 = 1;
pub const USE_SET: u32 = 2;
pub const USE_TOGGLE: u32 = 3;
pub const UTL_INVAL_SYMBOL_LARGE: u32 = 4294967295;
pub const base_vector_t_IsUtlVector: u32 = 1;
pub const server_state_t_SS_Active: i32 = 3;
pub const server_state_t_SS_Dead: i32 = 0;
pub const server_state_t_SS_Loading: i32 = 2;
pub const server_state_t_SS_Paused: i32 = 4;
pub const server_state_t_SS_WaitingForGameSessionManifest: i32 = 1;
