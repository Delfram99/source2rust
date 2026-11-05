//! Native storage types, constants and aliases.

/// C++: `AABBWS_t`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct AABBWS_t {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `AABB_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct AABB_t {
    _storage: [core::mem::MaybeUninit<u8>; 24],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ActiveLoop_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct ActiveLoop_t {
    _storage: [core::mem::MaybeUninit<u8>; 40],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `AddAppDependencyResult_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct AddAppDependencyResult_t {
    _storage: [core::mem::MaybeUninit<u8>; 16],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `AddUGCDependencyResult_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct AddUGCDependencyResult_t {
    _storage: [core::mem::MaybeUninit<u8>; 20],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `AppResumingFromSuspend_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(1))]
pub struct AppResumingFromSuspend_t {
    _storage: [core::mem::MaybeUninit<u8>; 1],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `AppSystemInfo_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct AppSystemInfo_t {
    _storage: [core::mem::MaybeUninit<u8>; 16],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `AssociateWithClanResult_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct AssociateWithClanResult_t {
    _storage: [core::mem::MaybeUninit<u8>; 4],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `BuildFlattenedSerializerInfo_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct BuildFlattenedSerializerInfo_t {
    _storage: [core::mem::MaybeUninit<u8>; 48],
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

/// C++: `CAutoGameSystem`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CAutoGameSystem {
    _storage: [core::mem::MaybeUninit<u8>; 16],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CBaseCmdKeyValues<CSVCMsg_GameSessionConfiguration>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CBaseCmdKeyValues_CSVCMsg_GameSessionConfiguration_5b15c269 {
    _storage: [core::mem::MaybeUninit<u8>; 152],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CBaseSpawnGroup`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(16))]
pub struct CBaseSpawnGroup {
    _storage: [core::mem::MaybeUninit<u8>; 624],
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

/// C++: `CBitVec<4096>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct CBitVec_4096_1e2efb91 {
    _storage: [core::mem::MaybeUninit<u8>; 512],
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

/// C++: `CCLCMsg_Diagnostic`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CCLCMsg_Diagnostic {
    _storage: [core::mem::MaybeUninit<u8>; 80],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CCheckTransmitInfo`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CCheckTransmitInfo {
    _storage: [core::mem::MaybeUninit<u8>; 584],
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

/// C++: `CClientFrameManager`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(16))]
pub struct CClientFrameManager {
    _storage: [core::mem::MaybeUninit<u8>; 176],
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

/// C++: `CCompressedResourceManifest`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CCompressedResourceManifest {
    _storage: [core::mem::MaybeUninit<u8>; 312],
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

/// C++: `CConCommandMemberAccessor<CSpawnGroupMgrGameSystem>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CConCommandMemberAccessor_CSpawnGroupMgrGameSystem_409c5ed6 {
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

/// C++: `CFormatStringElement`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(2))]
pub struct CFormatStringElement {
    _storage: [core::mem::MaybeUninit<u8>; 14],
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

/// C++: `CFrustum`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CFrustum {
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

/// C++: `CGameResourceManifestLock`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CGameResourceManifestLock {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CGameResourceManifestPrerequisite`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CGameResourceManifestPrerequisite {
    _storage: [core::mem::MaybeUninit<u8>; 48],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CGameTrace`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(16))]
pub struct CGameTrace {
    _storage: [core::mem::MaybeUninit<u8>; 192],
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

/// C++: `CHLTVServer`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CHLTVServer {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CHitBox`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(16))]
pub struct CHitBox {
    _storage: [core::mem::MaybeUninit<u8>; 112],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CHostStateMgr`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CHostStateMgr {
    _storage: [core::mem::MaybeUninit<u8>; 176],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CHostStateMgr::LoopModeInfo_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CHostStateMgr_LoopModeInfo_t {
    _storage: [core::mem::MaybeUninit<u8>; 16],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CHostStateRequest`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CHostStateRequest {
    _storage: [core::mem::MaybeUninit<u8>; 104],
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

/// C++: `CKeyValues_Data`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(1))]
pub struct CKeyValues_Data {
    _storage: [core::mem::MaybeUninit<u8>; 20],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CLoggingSystem`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CLoggingSystem {
    _storage: [core::mem::MaybeUninit<u8>; 55000],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CLoggingSystem::LoggingChannel_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CLoggingSystem_LoggingChannel_t {
    _storage: [core::mem::MaybeUninit<u8>; 80],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CMapSpawnGroup`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CMapSpawnGroup {
    _storage: [core::mem::MaybeUninit<u8>; 48],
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

/// C++: `CNavData`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CNavData {
    _opaque: [u8; 0],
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

/// C++: `CNetMessagePB<CBaseCmdKeyValues<CCLCMsg_CmdKeyValues>>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CNetMessagePB_CBaseCmdKeyValues_CCLCMsg_CmdKeyValues_a86eba1d {
    _storage: [core::mem::MaybeUninit<u8>; 88],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CNetMessagePB<CCLCMsg_BaselineAck>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CNetMessagePB_CCLCMsg_BaselineAck_dc3eeaaa {
    _storage: [core::mem::MaybeUninit<u8>; 80],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CNetMessagePB<CCLCMsg_ClientInfo>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CNetMessagePB_CCLCMsg_ClientInfo_09055ebd {
    _storage: [core::mem::MaybeUninit<u8>; 96],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CNetMessagePB<CCLCMsg_Diagnostic>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CNetMessagePB_CCLCMsg_Diagnostic_d5c5fbc1 {
    _storage: [core::mem::MaybeUninit<u8>; 128],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CNetMessagePB<CCLCMsg_HltvFixupOperatorTick>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CNetMessagePB_CCLCMsg_HltvFixupOperatorTick_b01ff7de {
    _storage: [core::mem::MaybeUninit<u8>; 120],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CNetMessagePB<CCLCMsg_HltvReplay>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CNetMessagePB_CCLCMsg_HltvReplay_25cac860 {
    _storage: [core::mem::MaybeUninit<u8>; 96],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CNetMessagePB<CCLCMsg_LoadingProgress>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CNetMessagePB_CCLCMsg_LoadingProgress_748b0bb5 {
    _storage: [core::mem::MaybeUninit<u8>; 80],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CNetMessagePB<CCLCMsg_Move>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CNetMessagePB_CCLCMsg_Move_115f2b3d {
    _storage: [core::mem::MaybeUninit<u8>; 88],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CNetMessagePB<CCLCMsg_RconServerDetails>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CNetMessagePB_CCLCMsg_RconServerDetails_48f79831 {
    _storage: [core::mem::MaybeUninit<u8>; 80],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CNetMessagePB<CCLCMsg_RespondCvarValue>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CNetMessagePB_CCLCMsg_RespondCvarValue_231b4b51 {
    _storage: [core::mem::MaybeUninit<u8>; 96],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CNetMessagePB<CCLCMsg_SplitPlayerConnect>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CNetMessagePB_CCLCMsg_SplitPlayerConnect_f409acd8 {
    _storage: [core::mem::MaybeUninit<u8>; 80],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CNetMessagePB<CCLCMsg_SplitPlayerDisconnect>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CNetMessagePB_CCLCMsg_SplitPlayerDisconnect_757589ce {
    _storage: [core::mem::MaybeUninit<u8>; 80],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CNetMessagePB<CCLCMsg_VoiceData>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CNetMessagePB_CCLCMsg_VoiceData_8eb88921 {
    _storage: [core::mem::MaybeUninit<u8>; 96],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CNetMessagePB<CMsgSource1LegacyGameEvent>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CNetMessagePB_CMsgSource1LegacyGameEvent_5dfec2ab {
    _storage: [core::mem::MaybeUninit<u8>; 120],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CNetMessagePB<CNETMsg_SetConVar>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CNetMessagePB_CNETMsg_SetConVar_c036ddbd {
    _storage: [core::mem::MaybeUninit<u8>; 80],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CNetMessagePB<CNETMsg_SignonState>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CNetMessagePB_CNETMsg_SignonState_de860349 {
    _storage: [core::mem::MaybeUninit<u8>; 128],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CNetMessagePB<CNETMsg_SpawnGroup_LoadCompleted>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CNetMessagePB_CNETMsg_SpawnGroup_LoadCompleted_9fe82fd4 {
    _storage: [core::mem::MaybeUninit<u8>; 80],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CNetMessagePB<CNETMsg_StringCmd>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CNetMessagePB_CNETMsg_StringCmd_0a59812a {
    _storage: [core::mem::MaybeUninit<u8>; 88],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CNetMessagePB<CNETMsg_Tick>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CNetMessagePB_CNETMsg_Tick_e6c29609 {
    _storage: [core::mem::MaybeUninit<u8>; 120],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CNetMessagePB<CSVCMsg_UserCommands>`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CNetMessagePB_CSVCMsg_UserCommands_276e8fce {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CNetMessagePB<CSVCMsg_UserMessage>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CNetMessagePB_CSVCMsg_UserMessage_56f14ba7 {
    _storage: [core::mem::MaybeUninit<u8>; 88],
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

/// C++: `CNetworkServerSpawnGroup`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CNetworkServerSpawnGroup {
    _opaque: [u8; 0],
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

/// C++: `CPhysSurfaceProperties`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CPhysSurfaceProperties {
    _storage: [core::mem::MaybeUninit<u8>; 200],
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

/// C++: `CRecipientFilter`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CRecipientFilter {
    _storage: [core::mem::MaybeUninit<u8>; 24],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CReliableSingleUserRecipientFilter`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CReliableSingleUserRecipientFilter {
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

/// C++: `CSVCMsg_FlattenedSerializer`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CSVCMsg_FlattenedSerializer {
    _storage: [core::mem::MaybeUninit<u8>; 104],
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

/// C++: `CSendProxyDataList`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CSendProxyDataList {
    _storage: [core::mem::MaybeUninit<u8>; 40],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CSerializedEntity`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CSerializedEntity {
    _opaque: [u8; 0],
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

/// C++: `CServerSideClient`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(16))]
pub struct CServerSideClient {
    _storage: [core::mem::MaybeUninit<u8>; 3952],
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

/// C++: `CSingleUserRecipientFilter`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CSingleUserRecipientFilter {
    _storage: [core::mem::MaybeUninit<u8>; 24],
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

/// C++: `CSpawnGroupMgrGameSystem`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CSpawnGroupMgrGameSystem {
    _storage: [core::mem::MaybeUninit<u8>; 728],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CSpawnGroupMgrGameSystem::YouForgot`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(1))]
pub struct CSpawnGroupMgrGameSystem_YouForgot {
    _storage: [core::mem::MaybeUninit<u8>; 1],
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

/// C++: `CStrongHandleVoid`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CStrongHandleVoid {
    _opaque: [u8; 0],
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

/// C++: `CTemporaryKeyValues`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CTemporaryKeyValues {
    _storage: [core::mem::MaybeUninit<u8>; 16],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CThreadRWLock_FastRead`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CThreadRWLock_FastRead {
    _storage: [core::mem::MaybeUninit<u8>; 408],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CThreadedJobWithDependencies`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CThreadedJobWithDependencies {
    _storage: [core::mem::MaybeUninit<u8>; 200],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CTier4AppSystem<IHostStateMgr, 0>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CTier4AppSystem_IHostStateMgr_0_7ef7a66a {
    _storage: [core::mem::MaybeUninit<u8>; 40],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CTraceFilter`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CTraceFilter {
    _storage: [core::mem::MaybeUninit<u8>; 64],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CTransform`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(16))]
pub struct CTransform {
    _storage: [core::mem::MaybeUninit<u8>; 32],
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

/// C++: `CUtlCharConversion`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CUtlCharConversion {
    _storage: [core::mem::MaybeUninit<u8>; 4376],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlDelegate<CUtlString (int, const char *, int)>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CUtlDelegate_CUtlString_int_const_char_int_386a4891 {
    _storage: [core::mem::MaybeUninit<u8>; 24],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlDelegate<bool (const char *, const SetStringUserDataRequest_t *, CUtlVector<CUtlString, int, CUtlVectorMemory_Growable<CUtlString, int, 0>> *)>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CUtlDelegate_bool_const_char_const_SetStringUserDataRequest_t_CUtlVector_CUtlString_int_CUtlVectorMemory_Growabl_142a8015 {
    _storage: [core::mem::MaybeUninit<u8>; 24],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlDelegate<void (INetworkStringTable *, int, const char *, const SetStringUserDataRequest_t *)>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CUtlDelegate_void_INetworkStringTable_int_const_char_const_SetStringUserDataRequest_t_363f197f {
    _storage: [core::mem::MaybeUninit<u8>; 24],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlDelegate<void (const CUtlStringToken &, const char *)>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CUtlDelegate_void_const_CUtlStringToken_const_char_40eac240 {
    _storage: [core::mem::MaybeUninit<u8>; 24],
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

/// C++: `CUtlLeanVectorFixedGrowable<unsigned int, 3>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CUtlLeanVectorFixedGrowable_unsigned_int_3_84a90ea3 {
    _storage: [core::mem::MaybeUninit<u8>; 24],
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

/// C++: `CUtlOrderedMap<int, Entity2Networkable_t, CDefLess<int>, unsigned short>`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CUtlOrderedMap_int_Entity2Networkable_t_CDefLess_int_unsigned_short_5d924e14 {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlOrderedMap<unsigned int, CMapSpawnGroup *, CDefLess<unsigned int>, unsigned short>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CUtlOrderedMap_unsigned_int_CMapSpawnGroup_CDefLess_unsigned_int_unsigned_short_83423f42 {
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

/// C++: `CUtlVectorAutoPurge<char *>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CUtlVectorAutoPurge_char_3ed01500 {
    _storage: [core::mem::MaybeUninit<u8>; 24],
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

/// C++: `CUtlVector<CCreateGameServerLoadInfo>`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CUtlVector_CCreateGameServerLoadInfo_46db4377 {
    _opaque: [u8; 0],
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

/// C++: `CUtlVector<CFieldPath>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CUtlVector_CFieldPath_843157a6 {
    _storage: [core::mem::MaybeUninit<u8>; 24],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlVector<CHostStateRequest *>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CUtlVector_CHostStateRequest_c58721e3 {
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

/// C++: `CUtlVector<EntComponentNameEntry_t>`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CUtlVector_EntComponentNameEntry_t_7d8de16b {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlVector<Entity2Networkable_t *>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CUtlVector_Entity2Networkable_t_1354ee33 {
    _storage: [core::mem::MaybeUninit<u8>; 24],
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

/// C++: `CUtlVector<SerializerMatchInfo_t>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CUtlVector_SerializerMatchInfo_t_52d32960 {
    _storage: [core::mem::MaybeUninit<u8>; 24],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlVector<ServerClass *>`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CUtlVector_ServerClass_5342ceaa {
    _opaque: [u8; 0],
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

/// C++: `CUtlVector<const ResourceBindingBase_t *>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct CUtlVector_const_ResourceBindingBase_t_f4150040 {
    _storage: [core::mem::MaybeUninit<u8>; 24],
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

/// C++: `CVoxelVisibility`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct CVoxelVisibility {
    _opaque: [u8; 0],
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

/// C++: `CheckFileSignature_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct CheckFileSignature_t {
    _storage: [core::mem::MaybeUninit<u8>; 4],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ClientReplayEventParams_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct ClientReplayEventParams_t {
    _storage: [core::mem::MaybeUninit<u8>; 24],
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

/// C++: `ComputeNewPlayerCompatibilityResult_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct ComputeNewPlayerCompatibilityResult_t {
    _storage: [core::mem::MaybeUninit<u8>; 24],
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

/// C++: `CreateItemResult_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct CreateItemResult_t {
    _storage: [core::mem::MaybeUninit<u8>; 16],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `DeleteItemResult_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct DeleteItemResult_t {
    _storage: [core::mem::MaybeUninit<u8>; 12],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `DownloadItemResult_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct DownloadItemResult_t {
    _storage: [core::mem::MaybeUninit<u8>; 16],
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

/// C++: `Entity2Networkable_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct Entity2Networkable_t {
    _storage: [core::mem::MaybeUninit<u8>; 96],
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

/// C++: `CUtlVector<CEntityHandle>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct EntityHandleVector {
    _storage: [core::mem::MaybeUninit<u8>; 24],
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

/// C++: `EventActiveSpawnGroupChanged_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct EventActiveSpawnGroupChanged_t {
    _storage: [core::mem::MaybeUninit<u8>; 24],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EventBuildGameSessionManifest_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct EventBuildGameSessionManifest_t {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EventClientAdvanceNonRenderedFrame_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(1))]
pub struct EventClientAdvanceNonRenderedFrame_t {
    _storage: [core::mem::MaybeUninit<u8>; 1],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EventClientAdvanceTick_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct EventClientAdvanceTick_t {
    _storage: [core::mem::MaybeUninit<u8>; 64],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EventClientDisconnect_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct EventClientDisconnect_t {
    _storage: [core::mem::MaybeUninit<u8>; 4],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EventClientFrameSimulate_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct EventClientFrameSimulate_t {
    _storage: [core::mem::MaybeUninit<u8>; 56],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EventClientFullySignedOn_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(1))]
pub struct EventClientFullySignedOn_t {
    _storage: [core::mem::MaybeUninit<u8>; 1],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EventClientGamePostSimulate_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct EventClientGamePostSimulate_t {
    _storage: [core::mem::MaybeUninit<u8>; 48],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EventClientOutput_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct EventClientOutput_t {
    _storage: [core::mem::MaybeUninit<u8>; 56],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EventClientPauseSimulate_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct EventClientPauseSimulate_t {
    _storage: [core::mem::MaybeUninit<u8>; 48],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EventClientPollNetworking_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct EventClientPollNetworking_t {
    _storage: [core::mem::MaybeUninit<u8>; 4],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EventClientPostAdvanceTick_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct EventClientPostAdvanceTick_t {
    _storage: [core::mem::MaybeUninit<u8>; 64],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EventClientPostDataUpdate_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(1))]
pub struct EventClientPostDataUpdate_t {
    _storage: [core::mem::MaybeUninit<u8>; 1],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EventClientPostOutputParallelWithServer_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(1))]
pub struct EventClientPostOutputParallelWithServer_t {
    _storage: [core::mem::MaybeUninit<u8>; 1],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EventClientPostRender_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(1))]
pub struct EventClientPostRender_t {
    _storage: [core::mem::MaybeUninit<u8>; 1],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EventClientPostUpdate_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct EventClientPostUpdate_t {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EventClientPreEntityThink_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct EventClientPreEntityThink_t {
    _storage: [core::mem::MaybeUninit<u8>; 4],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EventClientPreOutputParallelWithServer_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(1))]
pub struct EventClientPreOutputParallelWithServer_t {
    _storage: [core::mem::MaybeUninit<u8>; 1],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EventClientPreRenderAlt_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct EventClientPreRenderAlt_t {
    _storage: [core::mem::MaybeUninit<u8>; 4],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EventClientPreRender_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct EventClientPreRender_t {
    _storage: [core::mem::MaybeUninit<u8>; 4],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EventClientPreUpdate_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(1))]
pub struct EventClientPreUpdate_t {
    _storage: [core::mem::MaybeUninit<u8>; 2],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EventClientRestoreServerState_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(1))]
pub struct EventClientRestoreServerState_t {
    _storage: [core::mem::MaybeUninit<u8>; 1],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EventDemoSkip_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct EventDemoSkip_t {
    _storage: [core::mem::MaybeUninit<u8>; 12],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EventGameActivate_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct EventGameActivate_t {
    _storage: [core::mem::MaybeUninit<u8>; 16],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EventGameDeactivate_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct EventGameDeactivate_t {
    _storage: [core::mem::MaybeUninit<u8>; 16],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EventGameFrameBoundary_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct EventGameFrameBoundary_t {
    _storage: [core::mem::MaybeUninit<u8>; 4],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EventGameInit_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct EventGameInit_t {
    _storage: [core::mem::MaybeUninit<u8>; 16],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EventGamePostInit_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct EventGamePostInit_t {
    _storage: [core::mem::MaybeUninit<u8>; 16],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EventGamePreShutdown_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(1))]
pub struct EventGamePreShutdown_t {
    _storage: [core::mem::MaybeUninit<u8>; 1],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EventGameShutdown_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(1))]
pub struct EventGameShutdown_t {
    _storage: [core::mem::MaybeUninit<u8>; 1],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EventNewLevelPlayerConnect_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct EventNewLevelPlayerConnect_t {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EventOutOfGameFrameBoundary_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct EventOutOfGameFrameBoundary_t {
    _storage: [core::mem::MaybeUninit<u8>; 4],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EventPostSpawnGroupLoad_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct EventPostSpawnGroupLoad_t {
    _storage: [core::mem::MaybeUninit<u8>; 48],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EventPostSpawnGroupUnload_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct EventPostSpawnGroupUnload_t {
    _storage: [core::mem::MaybeUninit<u8>; 24],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EventPreSpawnGroupLoad_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct EventPreSpawnGroupLoad_t {
    _storage: [core::mem::MaybeUninit<u8>; 24],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EventPreSpawnGroupUnload_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct EventPreSpawnGroupUnload_t {
    _storage: [core::mem::MaybeUninit<u8>; 48],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EventRestoreGame_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct EventRestoreGame_t {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EventSaveGame_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct EventSaveGame_t {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EventServerAdvanceTick_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct EventServerAdvanceTick_t {
    _storage: [core::mem::MaybeUninit<u8>; 64],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EventServerBeginAsyncPostTickWork_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(1))]
pub struct EventServerBeginAsyncPostTickWork_t {
    _storage: [core::mem::MaybeUninit<u8>; 1],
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

/// C++: `EventServerGameBeginAsyncPostTickWork_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(1))]
pub struct EventServerGameBeginAsyncPostTickWork_t {
    _storage: [core::mem::MaybeUninit<u8>; 1],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EventServerGamePostSimulate_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct EventServerGamePostSimulate_t {
    _storage: [core::mem::MaybeUninit<u8>; 48],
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

/// C++: `EventServerPostAdvanceTick_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct EventServerPostAdvanceTick_t {
    _storage: [core::mem::MaybeUninit<u8>; 64],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EventServerPostEndAsyncPostTickWork_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(1))]
pub struct EventServerPostEndAsyncPostTickWork_t {
    _storage: [core::mem::MaybeUninit<u8>; 1],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EventServerPostEntityThink_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(1))]
pub struct EventServerPostEntityThink_t {
    _storage: [core::mem::MaybeUninit<u8>; 2],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EventServerPostPhysicsSimulate_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(1))]
pub struct EventServerPostPhysicsSimulate_t {
    _storage: [core::mem::MaybeUninit<u8>; 1],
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

/// C++: `EventServerPreClientUpdate_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(1))]
pub struct EventServerPreClientUpdate_t {
    _storage: [core::mem::MaybeUninit<u8>; 1],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EventServerPreEndAsyncPostTickWork_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(1))]
pub struct EventServerPreEndAsyncPostTickWork_t {
    _storage: [core::mem::MaybeUninit<u8>; 1],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EventServerPreEntityThink_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(1))]
pub struct EventServerPreEntityThink_t {
    _storage: [core::mem::MaybeUninit<u8>; 2],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EventServerPrePackEntities_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct EventServerPrePackEntities_t {
    _storage: [core::mem::MaybeUninit<u8>; 8],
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

/// C++: `EventSpawnGroupPrecache_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct EventSpawnGroupPrecache_t {
    _storage: [core::mem::MaybeUninit<u8>; 64],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EventSpawnGroupUncache_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct EventSpawnGroupUncache_t {
    _storage: [core::mem::MaybeUninit<u8>; 24],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EventWorldGroupCreated_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct EventWorldGroupCreated_t {
    _storage: [core::mem::MaybeUninit<u8>; 4],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `EventWorldGroupDestroyed_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct EventWorldGroupDestroyed_t {
    _storage: [core::mem::MaybeUninit<u8>; 4],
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

/// C++: `FilterTextDictionaryChanged_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct FilterTextDictionaryChanged_t {
    _storage: [core::mem::MaybeUninit<u8>; 4],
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

/// C++: `FlattenedSerializerSpewField_t`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct FlattenedSerializerSpewField_t {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `FloatingGamepadTextInputDismissed_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(1))]
pub struct FloatingGamepadTextInputDismissed_t {
    _storage: [core::mem::MaybeUninit<u8>; 1],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `GSClientAchievementStatus_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct GSClientAchievementStatus_t {
    _storage: [core::mem::MaybeUninit<u8>; 140],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `GSClientApprove_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(1))]
pub struct GSClientApprove_t {
    _storage: [core::mem::MaybeUninit<u8>; 16],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `GSClientDeny_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct GSClientDeny_t {
    _storage: [core::mem::MaybeUninit<u8>; 140],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `GSClientGroupStatus_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(1))]
pub struct GSClientGroupStatus_t {
    _storage: [core::mem::MaybeUninit<u8>; 18],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `GSClientKick_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct GSClientKick_t {
    _storage: [core::mem::MaybeUninit<u8>; 12],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `GSGameplayStats_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct GSGameplayStats_t {
    _storage: [core::mem::MaybeUninit<u8>; 16],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `GSPolicyResponse_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(1))]
pub struct GSPolicyResponse_t {
    _storage: [core::mem::MaybeUninit<u8>; 1],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `GSReputation_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct GSReputation_t {
    _storage: [core::mem::MaybeUninit<u8>; 32],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `GSStatsReceived_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct GSStatsReceived_t {
    _storage: [core::mem::MaybeUninit<u8>; 12],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `GSStatsStored_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct GSStatsStored_t {
    _storage: [core::mem::MaybeUninit<u8>; 12],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `GSStatsUnloaded_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(1))]
pub struct GSStatsUnloaded_t {
    _storage: [core::mem::MaybeUninit<u8>; 8],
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

/// C++: `GamepadTextInputDismissed_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct GamepadTextInputDismissed_t {
    _storage: [core::mem::MaybeUninit<u8>; 12],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `GetAppDependenciesResult_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct GetAppDependenciesResult_t {
    _storage: [core::mem::MaybeUninit<u8>; 148],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `GetAuthSessionTicketResponse_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct GetAuthSessionTicketResponse_t {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `GetUserItemVoteResult_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct GetUserItemVoteResult_t {
    _storage: [core::mem::MaybeUninit<u8>; 16],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `HKeySymbol`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct HKeySymbol {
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

/// C++: `HSCRIPT__`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct HSCRIPT {
    _storage: [core::mem::MaybeUninit<u8>; 4],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `HTTPRequestCompleted_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct HTTPRequestCompleted_t {
    _storage: [core::mem::MaybeUninit<u8>; 24],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `HTTPRequestDataReceived_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct HTTPRequestDataReceived_t {
    _storage: [core::mem::MaybeUninit<u8>; 20],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `HTTPRequestHeadersReceived_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct HTTPRequestHeadersReceived_t {
    _storage: [core::mem::MaybeUninit<u8>; 12],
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

/// C++: `HltvReplayStats_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct HltvReplayStats_t {
    _storage: [core::mem::MaybeUninit<u8>; 56],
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

/// C++: `IAddonListChangeNotify`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct IAddonListChangeNotify {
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

/// C++: `IAsyncResourceDataRequest`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct IAsyncResourceDataRequest {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IBaseInterface`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct IBaseInterface {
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

/// C++: `IComputeWorldOriginCallback`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct IComputeWorldOriginCallback {
    _storage: [core::mem::MaybeUninit<u8>; 8],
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

/// C++: `IEngineServiceMgr`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct IEngineServiceMgr {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IEntity2Networkables`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct IEntity2Networkables {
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

/// C++: `IEntityKeyComplex`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct IEntityKeyComplex {
    _storage: [core::mem::MaybeUninit<u8>; 16],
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

/// C++: `IErrorListener`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct IErrorListener {
    _opaque: [u8; 0],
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

/// C++: `IFlattenedSerializerSpewFunc`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct IFlattenedSerializerSpewFunc {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IFlattenedSerializerSpewListener`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct IFlattenedSerializerSpewListener {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IFlattenedSerializers`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct IFlattenedSerializers {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IFormatOutputStream`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct IFormatOutputStream {
    _storage: [core::mem::MaybeUninit<u8>; 32],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IGameEvent`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct IGameEvent {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IGameEventListener2`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct IGameEventListener2 {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IGameEventManager2`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct IGameEventManager2 {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IGameEventSystem`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct IGameEventSystem {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IGameResourceManifestLoadCompletionCallback`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct IGameResourceManifestLoadCompletionCallback {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IGameResourceService`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct IGameResourceService {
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

/// C++: `IGameSystem`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct IGameSystem {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IGameTypes`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct IGameTypes {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IGameTypes::WeaponProgression`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct IGameTypes_WeaponProgression {
    _storage: [core::mem::MaybeUninit<u8>; 16],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IHLTVDirector`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct IHLTVDirector {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IHLTVServer`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct IHLTVServer {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IHostStateMgr`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct IHostStateMgr {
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

/// C++: `IKeyValuesDumpContext`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct IKeyValuesDumpContext {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IKeyValuesErrorSpew`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct IKeyValuesErrorSpew {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IKeyValuesSystem`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct IKeyValuesSystem {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ILoadingSpawnGroup`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct ILoadingSpawnGroup {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ILocVariableSource`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct ILocVariableSource {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ILocalizationChangeCallback`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct ILocalizationChangeCallback {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ILocalize`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct ILocalize {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ILocalizeCompiledString`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct ILocalizeCompiledString {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ILocalizeTextQuery`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct ILocalizeTextQuery {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ILocalize_EconProvider`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct ILocalize_EconProvider {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ILoggingListener`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct ILoggingListener {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ILoopModeFactory`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct ILoopModeFactory {
    _storage: [core::mem::MaybeUninit<u8>; 8],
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

/// C++: `INavListener`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct INavListener {
    _opaque: [u8; 0],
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

/// C++: `IPCountry_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(1))]
pub struct IPCountry_t {
    _storage: [core::mem::MaybeUninit<u8>; 1],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IPVS`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct IPVS {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IPhysicsBody`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct IPhysicsBody {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IPhysicsShape`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct IPhysicsShape {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IPolymorphicMetadataHelper`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct IPolymorphicMetadataHelper {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IPrerequisite`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct IPrerequisite {
    _storage: [core::mem::MaybeUninit<u8>; 16],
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

/// C++: `IRD_RegisterResourceDataUtils`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct IRD_RegisterResourceDataUtils {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IRecipientFilter`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct IRecipientFilter {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IResourceDeallocatorUtils`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct IResourceDeallocatorUtils {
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

/// C++: `IResourceHandleUtils`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct IResourceHandleUtils {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IResourceManifestRegistry`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct IResourceManifestRegistry {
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

/// C++: `IResourceSystemUtils`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct IResourceSystemUtils {
    _storage: [core::mem::MaybeUninit<u8>; 8],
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

/// C++: `IScriptDebugger`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct IScriptDebugger {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IScriptManager`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct IScriptManager {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IScriptVM`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct IScriptVM {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IServerGCLobby`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct IServerGCLobby {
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

/// C++: `ISource2GameClients`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct ISource2GameClients {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ISource2GameEntities`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct ISource2GameEntities {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ISource2Server`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct ISource2Server {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ISource2ServerConfig`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct ISource2ServerConfig {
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

/// C++: `ISpawnGroup`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct ISpawnGroup {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ISpawnGroupPrerequisiteRegistry`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct ISpawnGroupPrerequisiteRegistry {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ISteamGameServer`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct ISteamGameServer {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ISteamGameServerStats`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct ISteamGameServerStats {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ISteamHTTP`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct ISteamHTTP {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ISteamInventory`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct ISteamInventory {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ISteamNetworkingConnectionSignaling`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct ISteamNetworkingConnectionSignaling {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ISteamNetworkingFakeUDPPort`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct ISteamNetworkingFakeUDPPort {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ISteamNetworkingMessages`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct ISteamNetworkingMessages {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ISteamNetworkingSignalingRecvContext`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct ISteamNetworkingSignalingRecvContext {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ISteamNetworkingSockets`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct ISteamNetworkingSockets {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ISteamNetworkingUtils`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct ISteamNetworkingUtils {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ISteamUGC`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct ISteamUGC {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ISteamUtils`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct ISteamUtils {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ISwitchLoopModeStatusNotify`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct ISwitchLoopModeStatusNotify {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IToolGameSimulationAPI`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct IToolGameSimulationAPI {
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

/// C++: `ITraceListData`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct ITraceListData {
    _storage: [core::mem::MaybeUninit<u8>; 8],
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

/// C++: `IWorld`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct IWorld {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `IWorldReference`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct IWorldReference {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `InputContextHandle_t__`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct InputContextHandle_t {
    _opaque: [u8; 0],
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

/// C++: `ItemInstalled_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct ItemInstalled_t {
    _storage: [core::mem::MaybeUninit<u8>; 28],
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

/// C++: `KeyValuesUnpackStructure`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct KeyValuesUnpackStructure {
    _storage: [core::mem::MaybeUninit<u8>; 40],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `LocalizeInstanceIndex_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct LocalizeInstanceIndex_t {
    _storage: [core::mem::MaybeUninit<u8>; 4],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `LocalizeStringIndex_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct LocalizeStringIndex_t {
    _storage: [core::mem::MaybeUninit<u8>; 4],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `LoggingContext_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct LoggingContext_t {
    _storage: [core::mem::MaybeUninit<u8>; 24],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `LoggingMetaData_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct LoggingMetaData_t {
    _storage: [core::mem::MaybeUninit<u8>; 40],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `LowBatteryPower_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(1))]
pub struct LowBatteryPower_t {
    _storage: [core::mem::MaybeUninit<u8>; 1],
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

/// C++: `OBB_t`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct OBB_t {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `OffsetIgnore_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct OffsetIgnore_t {
    _storage: [core::mem::MaybeUninit<u8>; 40],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `PlatWindow_t__`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct PlatWindow_t {
    _storage: [core::mem::MaybeUninit<u8>; 4],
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

/// C++: `PolymorphicMetadata_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct PolymorphicMetadata_t {
    _storage: [core::mem::MaybeUninit<u8>; 24],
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

/// C++: `RadianEuler`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct RadianEuler {
    _storage: [core::mem::MaybeUninit<u8>; 12],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `Ray_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct Ray_t {
    _storage: [core::mem::MaybeUninit<u8>; 48],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `RemoveAppDependencyResult_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct RemoveAppDependencyResult_t {
    _storage: [core::mem::MaybeUninit<u8>; 16],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `RemoveUGCDependencyResult_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct RemoveUGCDependencyResult_t {
    _storage: [core::mem::MaybeUninit<u8>; 20],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `RenderDeviceInfo_t`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct RenderDeviceInfo_t {
    _opaque: [u8; 0],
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

/// C++: `ResourceManifestDesc_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct ResourceManifestDesc_t {
    _storage: [core::mem::MaybeUninit<u8>; 40],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ResourceManifestEntry_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct ResourceManifestEntry_t {
    _storage: [core::mem::MaybeUninit<u8>; 40],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ResourceSerialHandle_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct ResourceSerialHandle_t {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `RnCollisionAttr_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct RnCollisionAttr_t {
    _storage: [core::mem::MaybeUninit<u8>; 40],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `RnQueryAttr_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct RnQueryAttr_t {
    _storage: [core::mem::MaybeUninit<u8>; 56],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `RnQueryShapeAttr_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct RnQueryShapeAttr_t {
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

/// C++: `SaveGameParams_t`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct SaveGameParams_t {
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

/// C++: `ScriptFunctionBinding_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct ScriptFunctionBinding_t {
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

/// C++: `SendProxyRecipientsDelta_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct SendProxyRecipientsDelta_t {
    _storage: [core::mem::MaybeUninit<u8>; 72],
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

/// C++: `SetUserItemVoteResult_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct SetUserItemVoteResult_t {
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

/// C++: `StartPlaytimeTrackingResult_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct StartPlaytimeTrackingResult_t {
    _storage: [core::mem::MaybeUninit<u8>; 4],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SteamAPICallCompleted_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct SteamAPICallCompleted_t {
    _storage: [core::mem::MaybeUninit<u8>; 16],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SteamDatagramGameCoordinatorServerLogin`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct SteamDatagramGameCoordinatorServerLogin {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SteamDatagramHostedAddress`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct SteamDatagramHostedAddress {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SteamDatagramRelayAuthTicket`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct SteamDatagramRelayAuthTicket {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SteamIPAddress_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(1))]
pub struct SteamIPAddress_t {
    _storage: [core::mem::MaybeUninit<u8>; 20],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SteamInventoryDefinitionUpdate_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(1))]
pub struct SteamInventoryDefinitionUpdate_t {
    _storage: [core::mem::MaybeUninit<u8>; 1],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SteamInventoryEligiblePromoItemDefIDs_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct SteamInventoryEligiblePromoItemDefIDs_t {
    _storage: [core::mem::MaybeUninit<u8>; 20],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SteamInventoryFullUpdate_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct SteamInventoryFullUpdate_t {
    _storage: [core::mem::MaybeUninit<u8>; 4],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SteamInventoryRequestPricesResult_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct SteamInventoryRequestPricesResult_t {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SteamInventoryResultReady_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct SteamInventoryResultReady_t {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SteamInventoryStartPurchaseResult_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct SteamInventoryStartPurchaseResult_t {
    _storage: [core::mem::MaybeUninit<u8>; 20],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SteamItemDetails_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct SteamItemDetails_t {
    _storage: [core::mem::MaybeUninit<u8>; 16],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SteamNetAuthenticationStatus_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct SteamNetAuthenticationStatus_t {
    _storage: [core::mem::MaybeUninit<u8>; 260],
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

/// C++: `SteamNetConnectionRealTimeLaneStatus_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct SteamNetConnectionRealTimeLaneStatus_t {
    _storage: [core::mem::MaybeUninit<u8>; 64],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SteamNetConnectionRealTimeStatus_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct SteamNetConnectionRealTimeStatus_t {
    _storage: [core::mem::MaybeUninit<u8>; 120],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SteamNetConnectionStatusChangedCallback_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct SteamNetConnectionStatusChangedCallback_t {
    _storage: [core::mem::MaybeUninit<u8>; 704],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SteamNetworkPingLocation_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(1))]
pub struct SteamNetworkPingLocation_t {
    _storage: [core::mem::MaybeUninit<u8>; 512],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SteamNetworkingConfigValue_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct SteamNetworkingConfigValue_t {
    _storage: [core::mem::MaybeUninit<u8>; 16],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `std::remove_reference_t<decltype(std::declval<SteamNetworkingConfigValue_t>().m_val)>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct SteamNetworkingConfigValue_t_m_val_type {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SteamNetworkingFakeIPResult_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct SteamNetworkingFakeIPResult_t {
    _storage: [core::mem::MaybeUninit<u8>; 160],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SteamNetworkingIPAddr`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(1))]
pub struct SteamNetworkingIPAddr {
    _storage: [core::mem::MaybeUninit<u8>; 18],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SteamNetworkingIPAddrRender`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(1))]
pub struct SteamNetworkingIPAddrRender {
    _storage: [core::mem::MaybeUninit<u8>; 48],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SteamNetworkingIPAddr::IPv4MappedAddress`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(1))]
pub struct SteamNetworkingIPAddr_IPv4MappedAddress {
    _storage: [core::mem::MaybeUninit<u8>; 16],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SteamNetworkingIdentity`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(1))]
pub struct SteamNetworkingIdentity {
    _storage: [core::mem::MaybeUninit<u8>; 136],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SteamNetworkingIdentityRender`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(1))]
pub struct SteamNetworkingIdentityRender {
    _storage: [core::mem::MaybeUninit<u8>; 128],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SteamNetworkingMessage_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct SteamNetworkingMessage_t {
    _storage: [core::mem::MaybeUninit<u8>; 216],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SteamNetworkingMessagesSessionFailed_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(1))]
pub struct SteamNetworkingMessagesSessionFailed_t {
    _storage: [core::mem::MaybeUninit<u8>; 696],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SteamNetworkingMessagesSessionRequest_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(1))]
pub struct SteamNetworkingMessagesSessionRequest_t {
    _storage: [core::mem::MaybeUninit<u8>; 136],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SteamNetworkingPOPIDRender`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(1))]
pub struct SteamNetworkingPOPIDRender {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SteamParamStringArray_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct SteamParamStringArray_t {
    _storage: [core::mem::MaybeUninit<u8>; 12],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SteamRelayNetworkStatus_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct SteamRelayNetworkStatus_t {
    _storage: [core::mem::MaybeUninit<u8>; 272],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SteamServerConnectFailure_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct SteamServerConnectFailure_t {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SteamServersConnected_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(1))]
pub struct SteamServersConnected_t {
    _storage: [core::mem::MaybeUninit<u8>; 1],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SteamServersDisconnected_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct SteamServersDisconnected_t {
    _storage: [core::mem::MaybeUninit<u8>; 4],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SteamShutdown_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(1))]
pub struct SteamShutdown_t {
    _storage: [core::mem::MaybeUninit<u8>; 1],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SteamUGCDetails_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct SteamUGCDetails_t {
    _storage: [core::mem::MaybeUninit<u8>; 9772],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SteamUGCQueryCompleted_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct SteamUGCQueryCompleted_t {
    _storage: [core::mem::MaybeUninit<u8>; 280],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SteamUGCRequestUGCDetailsResult_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct SteamUGCRequestUGCDetailsResult_t {
    _storage: [core::mem::MaybeUninit<u8>; 9776],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `StopPlaytimeTrackingResult_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct StopPlaytimeTrackingResult_t {
    _storage: [core::mem::MaybeUninit<u8>; 4],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlStringList`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct StringList {
    _storage: [core::mem::MaybeUninit<u8>; 24],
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

/// C++: `CUtlVector<CUtlString, int, CUtlVectorMemory_Growable<CUtlString, int, 0>>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct StringVector {
    _storage: [core::mem::MaybeUninit<u8>; 24],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SubmitItemUpdateResult_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct SubmitItemUpdateResult_t {
    _storage: [core::mem::MaybeUninit<u8>; 16],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `SwapChainHandle_t__`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct SwapChainHandle_t {
    _storage: [core::mem::MaybeUninit<u8>; 4],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `UserFavoriteItemsListChanged_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct UserFavoriteItemsListChanged_t {
    _storage: [core::mem::MaybeUninit<u8>; 16],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `UserSubscribedItemsListChanged_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct UserSubscribedItemsListChanged_t {
    _storage: [core::mem::MaybeUninit<u8>; 4],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `ValidateAuthTicketResponse_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct ValidateAuthTicketResponse_t {
    _storage: [core::mem::MaybeUninit<u8>; 20],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `VarChangeList_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct VarChangeList_t {
    _storage: [core::mem::MaybeUninit<u8>; 776],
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

/// C++: `VideoModeChange_t`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct VideoModeChange_t {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `VisClusterWord_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct VisClusterWord_t {
    _storage: [core::mem::MaybeUninit<u8>; 8],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `CUtlVector<IGameTypes::WeaponProgression>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct WeaponProgressionVector {
    _storage: [core::mem::MaybeUninit<u8>; 24],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `WorkshopEULAStatus_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct WorkshopEULAStatus_t {
    _storage: [core::mem::MaybeUninit<u8>; 20],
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

/// C++: `google::protobuf::Descriptor`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct google_protobuf_Descriptor {
    _storage: [core::mem::MaybeUninit<u8>; 136],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `google::protobuf::EnumDescriptor`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct google_protobuf_EnumDescriptor {
    _storage: [core::mem::MaybeUninit<u8>; 72],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `google::protobuf::EnumValueDescriptor`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct google_protobuf_EnumValueDescriptor {
    _storage: [core::mem::MaybeUninit<u8>; 32],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `google::protobuf::FieldDescriptor`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct google_protobuf_FieldDescriptor {
    _storage: [core::mem::MaybeUninit<u8>; 72],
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

/// C++: `source2rust::sdk_adapters::LoggingRegistry`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(1))]
pub struct source2rust_sdk_adapters_LoggingRegistry {
    _storage: [core::mem::MaybeUninit<u8>; 1],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `std::function<void (void (*)(ConVarRefAbstract *, CSplitScreenSlot, const CVValue_t *, const CVValue_t *, ConVarUserInfoSet_t *, void (*)(ConVarRefAbstract *, CSplitScreenSlot, const CVValue_t *, const CVValue_t *)), void (*)(ConVarRefAbstract *, CSplitScreenSlot, const CVValue_t *, const CVValue_t *))>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct std_function_void_void_ConVarRefAbstract_CSplitScreenSlot_const_CVValue_t_const_CVValue_t_ConVarUserInfoSet_t_vo_aefcd564 {
    _storage: [core::mem::MaybeUninit<u8>; 32],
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

/// C++: `std::initializer_list<std::initializer_list<ResourceManifestEntry_t>>`. Incomplete native type; use only behind a pointer.
#[repr(C)]
pub struct std_initializer_list_std_initializer_list_ResourceManifestEntry_t_6c1a2796 {
    _opaque: [u8; 0],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `std::shared_ptr<IAsyncResourceDataRequest>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct std_shared_ptr_IAsyncResourceDataRequest_b6f9fa47 {
    _storage: [core::mem::MaybeUninit<u8>; 16],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `std::unique_ptr<IAsyncProcessedDataResult>`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct std_unique_ptr_IAsyncProcessedDataResult_05be7d16 {
    _storage: [core::mem::MaybeUninit<u8>; 8],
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

/// C++: `tm`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(8))]
pub struct tm {
    _storage: [core::mem::MaybeUninit<u8>; 56],
    _pin: core::marker::PhantomPinned,
    _thread: core::marker::PhantomData<*mut ()>,
}

/// C++: `vis_info_t`. Opaque storage; initialize and destroy through native operations.
#[repr(C, align(4))]
pub struct vis_info_t {
    _storage: [core::mem::MaybeUninit<u8>; 520],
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
pub const AddAppDependencyResult_t_k_iCallback: u32 = 3414;
pub const AddUGCDependencyResult_t_k_iCallback: u32 = 3412;
pub const AppResumingFromSuspend_t_k_iCallback: u32 = 736;
pub const AppSystemTier_t_APP_SYSTEM_TIER0: u32 = 0;
pub const AppSystemTier_t_APP_SYSTEM_TIER1: u32 = 1;
pub const AppSystemTier_t_APP_SYSTEM_TIER2: u32 = 2;
pub const AppSystemTier_t_APP_SYSTEM_TIER3: u32 = 3;
pub const AppSystemTier_t_APP_SYSTEM_TIER4: u32 = 4;
pub const AppSystemTier_t_APP_SYSTEM_TIER5: u32 = 5;
pub const AppSystemTier_t_APP_SYSTEM_TIER_OTHER: u32 = 6;
pub const AssociateWithClanResult_t_k_iCallback: u32 = 210;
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
pub const CBufferString_EAllocationFlags_t_ALLOW_HEAP_ALLOCATION: i32 = -2147483648;
pub const CBufferString_EAllocationFlags_t_FLAGS_MASK: i32 = -1073741824;
pub const CBufferString_EAllocationFlags_t_FREE_HEAP_MARKER: i32 = -2147483648;
pub const CBufferString_EAllocationFlags_t_LENGTH_MASK: i32 = 1073741823;
pub const CBufferString_EAllocationFlags_t_OVERFLOWED_MARKER: i32 = 1073741824;
pub const CBufferString_EAllocationFlags_t_STACK_ALLOCATED_MARKER: i32 = 1073741824;
pub const CBufferString_EAllocationOption_t_UNK1: i32 = -1;
pub const CBufferString_EAllocationOption_t_UNK2: i32 = 0;
pub const CBufferString_EAllocationOption_t_UNK3: i32 = 2;
pub const CBufferString_EAllocationOption_t_UNK4: i32 = 256;
pub const CBufferString_EAllocationOption_t_UNK5: i32 = 512;
pub const CGameID_EGameIDType_k_EGameIDTypeApp: u32 = 0;
pub const CGameID_EGameIDType_k_EGameIDTypeGameMod: u32 = 1;
pub const CGameID_EGameIDType_k_EGameIDTypeP2P: u32 = 3;
pub const CGameID_EGameIDType_k_EGameIDTypeShortcut: u32 = 2;
pub const CHAN_AUTO: i32 = 0;
pub const CHAN_BODY: i32 = 4;
pub const CHAN_ITEM: i32 = 3;
pub const CHAN_REPLACE: i32 = -1;
pub const CHAN_STATIC: i32 = 6;
pub const CHAN_STREAM: i32 = 5;
pub const CHAN_USER_BASE: u32 = 135;
pub const CHAN_VOICE: i32 = 2;
pub const CHAN_VOICE_BASE: i32 = 7;
pub const CHAN_WEAPON: i32 = 1;
pub const CKeyValues3Table_MEMBER_FLAG_EXTERNAL_NAME: u32 = 1;
pub const CKeyValues3Table_MEMBER_FLAG_LARGE_SYMBOL: u32 = 2;
pub const CKeyValues_Data_types_t_TYPE_COLOR: u32 = 6;
pub const CKeyValues_Data_types_t_TYPE_COMPILED_INT_0: u32 = 9;
pub const CKeyValues_Data_types_t_TYPE_COMPILED_INT_1: u32 = 10;
pub const CKeyValues_Data_types_t_TYPE_COMPILED_INT_BYTE: u32 = 8;
pub const CKeyValues_Data_types_t_TYPE_FLOAT: u32 = 3;
pub const CKeyValues_Data_types_t_TYPE_INT: u32 = 2;
pub const CKeyValues_Data_types_t_TYPE_NONE: u32 = 0;
pub const CKeyValues_Data_types_t_TYPE_NUMTYPES: u32 = 11;
pub const CKeyValues_Data_types_t_TYPE_PTR: u32 = 4;
pub const CKeyValues_Data_types_t_TYPE_STRING: u32 = 1;
pub const CKeyValues_Data_types_t_TYPE_UINT64: u32 = 7;
pub const CKeyValues_Data_types_t_TYPE_WSTRING: u32 = 5;
pub const CUtlBuffer_BufferFlags_t_AUTO_TABS_DISABLED: u32 = 16;
pub const CUtlBuffer_BufferFlags_t_BF_NONE: u32 = 0;
pub const CUtlBuffer_BufferFlags_t_CONTAINS_CRLF: u32 = 4;
pub const CUtlBuffer_BufferFlags_t_EXTERNAL_GROWABLE: u32 = 2;
pub const CUtlBuffer_BufferFlags_t_READ_ONLY: u32 = 8;
pub const CUtlBuffer_BufferFlags_t_TEXT_BUFFER: u32 = 1;
pub const CUtlBuffer_SeekType_t_SEEK_CURRENT: u32 = 1;
pub const CUtlBuffer_SeekType_t_SEEK_HEAD: u32 = 0;
pub const CUtlBuffer_SeekType_t_SEEK_TAIL: u32 = 2;
pub const CUtlString_PATTERN_DIRECTORY: u32 = 1;
pub const CUtlString_PATTERN_NONE: u32 = 0;
pub const ChallengeType_t_PROTOCOL_HASHEDCDKEY: i32 = 2;
pub const ChallengeType_t_PROTOCOL_STEAM: i32 = 3;
pub const CheckFileSignature_t_k_iCallback: u32 = 705;
pub const ClearEntityDatabaseMode_t_CED_NETWORKEDONLY_AND_DONTCLEARSTRINGPOOL: u32 = 1;
pub const ClearEntityDatabaseMode_t_CED_NORMAL: u32 = 0;
pub const ClientPutInServerType_t_CLIENT_PUT_IN_SERVER_FAKE_PLAYER: u32 = 1;
pub const ClientPutInServerType_t_CLIENT_PUT_IN_SERVER_HLTV: u32 = 2;
pub const ClientPutInServerType_t_CLIENT_PUT_IN_SERVER_PLAYER: u32 = 0;
pub const ClientSendJobState_t_CLIENT_SEND_JOB_FINISHED: u8 = 2;
pub const ClientSendJobState_t_CLIENT_SEND_JOB_IDLE: u8 = 0;
pub const ClientSendJobState_t_CLIENT_SEND_JOB_RUNNING: u8 = 1;
pub const ClientServerMode_t_CLIENTSERVERMODE_CLIENT: i32 = 2;
pub const ClientServerMode_t_CLIENTSERVERMODE_LISTENSERVER: i32 = 3;
pub const ClientServerMode_t_CLIENTSERVERMODE_NONE: i32 = 0;
pub const ClientServerMode_t_CLIENTSERVERMODE_SERVER: i32 = 1;
pub const ClientSlotReservation_t_CLIENT_SLOT_CREATED: i32 = 2;
pub const ClientSlotReservation_t_CLIENT_SLOT_NOT_RECYCLABLE: i32 = 1;
pub const ClientSlotReservation_t_CLIENT_SLOT_RECYCLABLE: i32 = 0;
pub const CollisionFunctionMask_t_FCOLLISION_FUNC_ENABLE_SELF_COLLISIONS: u32 = 8;
pub const CollisionFunctionMask_t_FCOLLISION_FUNC_ENABLE_SOLID_CONTACT: u32 = 1;
pub const CollisionFunctionMask_t_FCOLLISION_FUNC_ENABLE_TOUCH_EVENT: u32 = 4;
pub const CollisionFunctionMask_t_FCOLLISION_FUNC_ENABLE_TOUCH_PERSISTS: u32 = 32;
pub const CollisionFunctionMask_t_FCOLLISION_FUNC_ENABLE_TRACE_QUERY: u32 = 2;
pub const CollisionFunctionMask_t_FCOLLISION_FUNC_IGNORE_FOR_HITBOX_TEST: u32 = 16;
pub const CommandTarget_t_CT_FIRST_SPLITSCREEN_CLIENT: i32 = 0;
pub const CommandTarget_t_CT_LAST_SPLITSCREEN_CLIENT: i32 = 3;
pub const CommandTarget_t_CT_NO_TARGET: i32 = -1;
pub const ComputeNewPlayerCompatibilityResult_t_k_iCallback: u32 = 211;
pub const CreateItemResult_t_k_iCallback: u32 = 3403;
pub const DEFAULT_TICK_INTERVAL: f32 = f32::from_bits(1015580809);
pub const DVDMode_t_DVDMODE_DEV: u32 = 2;
pub const DVDMode_t_DVDMODE_DEV_VISTA: u32 = 3;
pub const DVDMode_t_DVDMODE_OFF: u32 = 0;
pub const DVDMode_t_DVDMODE_STRICT: u32 = 1;
pub const DeleteItemResult_t_k_iCallback: u32 = 3417;
pub const DownloadItemResult_t_k_iCallback: u32 = 3406;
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
pub const EAuthSessionResponse_k_EAuthSessionResponseAuthTicketCanceled: u32 = 6;
pub const EAuthSessionResponse_k_EAuthSessionResponseAuthTicketInvalid: u32 = 8;
pub const EAuthSessionResponse_k_EAuthSessionResponseAuthTicketInvalidAlreadyUsed: u32 = 7;
pub const EAuthSessionResponse_k_EAuthSessionResponseAuthTicketNetworkIdentityFailure: u32 = 10;
pub const EAuthSessionResponse_k_EAuthSessionResponseLoggedInElseWhere: u32 = 4;
pub const EAuthSessionResponse_k_EAuthSessionResponseNoLicenseOrExpired: u32 = 2;
pub const EAuthSessionResponse_k_EAuthSessionResponseOK: u32 = 0;
pub const EAuthSessionResponse_k_EAuthSessionResponsePublisherIssuedBan: u32 = 9;
pub const EAuthSessionResponse_k_EAuthSessionResponseUserNotConnectedToSteam: u32 = 1;
pub const EAuthSessionResponse_k_EAuthSessionResponseVACBanned: u32 = 3;
pub const EAuthSessionResponse_k_EAuthSessionResponseVACCheckTimedOut: u32 = 5;
pub const EBeginAuthSessionResult_k_EBeginAuthSessionResultDuplicateRequest: u32 = 2;
pub const EBeginAuthSessionResult_k_EBeginAuthSessionResultExpiredTicket: u32 = 5;
pub const EBeginAuthSessionResult_k_EBeginAuthSessionResultGameMismatch: u32 = 4;
pub const EBeginAuthSessionResult_k_EBeginAuthSessionResultInvalidTicket: u32 = 1;
pub const EBeginAuthSessionResult_k_EBeginAuthSessionResultInvalidVersion: u32 = 3;
pub const EBeginAuthSessionResult_k_EBeginAuthSessionResultOK: u32 = 0;
pub const EBetaBranchFlags_k_EBetaBranch_Available: u32 = 2;
pub const EBetaBranchFlags_k_EBetaBranch_Default: u32 = 1;
pub const EBetaBranchFlags_k_EBetaBranch_Installed: u32 = 16;
pub const EBetaBranchFlags_k_EBetaBranch_None: u32 = 0;
pub const EBetaBranchFlags_k_EBetaBranch_Private: u32 = 4;
pub const EBetaBranchFlags_k_EBetaBranch_Selected: u32 = 8;
pub const EBroadcastUploadResult_k_EBroadcastUploadResultAlreadyActive: u32 = 17;
pub const EBroadcastUploadResult_k_EBroadcastUploadResultAudioBehind: u32 = 19;
pub const EBroadcastUploadResult_k_EBroadcastUploadResultAudioInitFailed: u32 = 23;
pub const EBroadcastUploadResult_k_EBroadcastUploadResultBandwidthExceeded: u32 = 5;
pub const EBroadcastUploadResult_k_EBroadcastUploadResultBanned: u32 = 16;
pub const EBroadcastUploadResult_k_EBroadcastUploadResultBusy: u32 = 15;
pub const EBroadcastUploadResult_k_EBroadcastUploadResultDisconnect: u32 = 21;
pub const EBroadcastUploadResult_k_EBroadcastUploadResultForcedOff: u32 = 18;
pub const EBroadcastUploadResult_k_EBroadcastUploadResultFrameFailed: u32 = 3;
pub const EBroadcastUploadResult_k_EBroadcastUploadResultInitFailed: u32 = 2;
pub const EBroadcastUploadResult_k_EBroadcastUploadResultLowFPS: u32 = 6;
pub const EBroadcastUploadResult_k_EBroadcastUploadResultMissingAudio: u32 = 11;
pub const EBroadcastUploadResult_k_EBroadcastUploadResultMissingKeyFrames: u32 = 7;
pub const EBroadcastUploadResult_k_EBroadcastUploadResultNoConnection: u32 = 8;
pub const EBroadcastUploadResult_k_EBroadcastUploadResultNone: u32 = 0;
pub const EBroadcastUploadResult_k_EBroadcastUploadResultNotAllowedToPlay: u32 = 14;
pub const EBroadcastUploadResult_k_EBroadcastUploadResultOK: u32 = 1;
pub const EBroadcastUploadResult_k_EBroadcastUploadResultRelayFailed: u32 = 9;
pub const EBroadcastUploadResult_k_EBroadcastUploadResultSettingsChanged: u32 = 10;
pub const EBroadcastUploadResult_k_EBroadcastUploadResultShutdown: u32 = 20;
pub const EBroadcastUploadResult_k_EBroadcastUploadResultTimeout: u32 = 4;
pub const EBroadcastUploadResult_k_EBroadcastUploadResultTooFarBehind: u32 = 12;
pub const EBroadcastUploadResult_k_EBroadcastUploadResultTranscodeBehind: u32 = 13;
pub const EBroadcastUploadResult_k_EBroadcastUploadResultVideoInitFailed: u32 = 22;
pub const ECacheCRCType_k_eCacheCRCType_Directory: u32 = 1;
pub const ECacheCRCType_k_eCacheCRCType_Directory_Recursive: u32 = 2;
pub const ECacheCRCType_k_eCacheCRCType_SingleFile: u32 = 0;
pub const EChatEntryType_k_EChatEntryTypeChatMsg: u32 = 1;
pub const EChatEntryType_k_EChatEntryTypeDisconnected: u32 = 10;
pub const EChatEntryType_k_EChatEntryTypeEmote: u32 = 4;
pub const EChatEntryType_k_EChatEntryTypeEntered: u32 = 7;
pub const EChatEntryType_k_EChatEntryTypeHistoricalChat: u32 = 11;
pub const EChatEntryType_k_EChatEntryTypeInvalid: u32 = 0;
pub const EChatEntryType_k_EChatEntryTypeInviteGame: u32 = 3;
pub const EChatEntryType_k_EChatEntryTypeLeftConversation: u32 = 6;
pub const EChatEntryType_k_EChatEntryTypeLinkBlocked: u32 = 14;
pub const EChatEntryType_k_EChatEntryTypeTyping: u32 = 2;
pub const EChatEntryType_k_EChatEntryTypeWasBanned: u32 = 9;
pub const EChatEntryType_k_EChatEntryTypeWasKicked: u32 = 8;
pub const EChatRoomEnterResponse_k_EChatRoomEnterResponseBanned: u32 = 6;
pub const EChatRoomEnterResponse_k_EChatRoomEnterResponseClanDisabled: u32 = 8;
pub const EChatRoomEnterResponse_k_EChatRoomEnterResponseCommunityBan: u32 = 9;
pub const EChatRoomEnterResponse_k_EChatRoomEnterResponseDoesntExist: u32 = 2;
pub const EChatRoomEnterResponse_k_EChatRoomEnterResponseError: u32 = 5;
pub const EChatRoomEnterResponse_k_EChatRoomEnterResponseFull: u32 = 4;
pub const EChatRoomEnterResponse_k_EChatRoomEnterResponseLimited: u32 = 7;
pub const EChatRoomEnterResponse_k_EChatRoomEnterResponseMemberBlockedYou: u32 = 10;
pub const EChatRoomEnterResponse_k_EChatRoomEnterResponseNotAllowed: u32 = 3;
pub const EChatRoomEnterResponse_k_EChatRoomEnterResponseRatelimitExceeded: u32 = 15;
pub const EChatRoomEnterResponse_k_EChatRoomEnterResponseSuccess: u32 = 1;
pub const EChatRoomEnterResponse_k_EChatRoomEnterResponseYouBlockedMember: u32 = 11;
pub const EChatSteamIDInstanceFlags_k_EChatAccountInstanceMask: u32 = 4095;
pub const EChatSteamIDInstanceFlags_k_EChatInstanceFlagClan: u32 = 524288;
pub const EChatSteamIDInstanceFlags_k_EChatInstanceFlagLobby: u32 = 262144;
pub const EChatSteamIDInstanceFlags_k_EChatInstanceFlagMMSLobby: u32 = 131072;
pub const ECheckFileSignature_k_ECheckFileSignatureFileNotFound: u32 = 2;
pub const ECheckFileSignature_k_ECheckFileSignatureInvalidSignature: u32 = 0;
pub const ECheckFileSignature_k_ECheckFileSignatureNoSignaturesFoundForThisApp: u32 = 3;
pub const ECheckFileSignature_k_ECheckFileSignatureNoSignaturesFoundForThisFile: u32 = 4;
pub const ECheckFileSignature_k_ECheckFileSignatureValidSignature: u32 = 1;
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
pub const EDenyReason_k_EDenyCheater: u32 = 5;
pub const EDenyReason_k_EDenyGeneric: u32 = 2;
pub const EDenyReason_k_EDenyIncompatibleAnticheat: u32 = 8;
pub const EDenyReason_k_EDenyIncompatibleSoftware: u32 = 10;
pub const EDenyReason_k_EDenyInvalid: u32 = 0;
pub const EDenyReason_k_EDenyInvalidVersion: u32 = 1;
pub const EDenyReason_k_EDenyLoggedInElseWhere: u32 = 6;
pub const EDenyReason_k_EDenyMemoryCorruption: u32 = 9;
pub const EDenyReason_k_EDenyNoLicense: u32 = 4;
pub const EDenyReason_k_EDenyNotLoggedOn: u32 = 3;
pub const EDenyReason_k_EDenySteamConnectionError: u32 = 12;
pub const EDenyReason_k_EDenySteamConnectionLost: u32 = 11;
pub const EDenyReason_k_EDenySteamOwnerLeftGuestUser: u32 = 15;
pub const EDenyReason_k_EDenySteamResponseTimedOut: u32 = 13;
pub const EDenyReason_k_EDenySteamValidationStalled: u32 = 14;
pub const EDenyReason_k_EDenyUnknownText: u32 = 7;
pub const EDurationControlNotification_k_EDurationControlNotification_1Hour: u32 = 1;
pub const EDurationControlNotification_k_EDurationControlNotification_3Hours: u32 = 2;
pub const EDurationControlNotification_k_EDurationControlNotification_ExitSoon_3h: u32 = 5;
pub const EDurationControlNotification_k_EDurationControlNotification_ExitSoon_5h: u32 = 6;
pub const EDurationControlNotification_k_EDurationControlNotification_ExitSoon_Night: u32 = 7;
pub const EDurationControlNotification_k_EDurationControlNotification_HalfProgress: u32 = 3;
pub const EDurationControlNotification_k_EDurationControlNotification_NoProgress: u32 = 4;
pub const EDurationControlNotification_k_EDurationControlNotification_None: u32 = 0;
pub const EDurationControlOnlineState_k_EDurationControlOnlineState_Invalid: u32 = 0;
pub const EDurationControlOnlineState_k_EDurationControlOnlineState_Offline: u32 = 1;
pub const EDurationControlOnlineState_k_EDurationControlOnlineState_Online: u32 = 2;
pub const EDurationControlOnlineState_k_EDurationControlOnlineState_OnlineHighPri: u32 = 3;
pub const EDurationControlProgress_k_EDurationControlProgress_Full: u32 = 0;
pub const EDurationControlProgress_k_EDurationControlProgress_Half: u32 = 1;
pub const EDurationControlProgress_k_EDurationControlProgress_None: u32 = 2;
pub const EDurationControlProgress_k_EDurationControl_ExitSoon_3h: u32 = 3;
pub const EDurationControlProgress_k_EDurationControl_ExitSoon_5h: u32 = 4;
pub const EDurationControlProgress_k_EDurationControl_ExitSoon_Night: u32 = 5;
pub const EFileCRCStatus_k_eFileCRCStatus_CantOpenFile: u32 = 0;
pub const EFileCRCStatus_k_eFileCRCStatus_GotCRC: u32 = 1;
pub const EFloatingGamepadTextInputMode_k_EFloatingGamepadTextInputModeModeEmail: u32 = 2;
pub const EFloatingGamepadTextInputMode_k_EFloatingGamepadTextInputModeModeMultipleLines: u32 = 1;
pub const EFloatingGamepadTextInputMode_k_EFloatingGamepadTextInputModeModeNumeric: u32 = 3;
pub const EFloatingGamepadTextInputMode_k_EFloatingGamepadTextInputModeModeSingleLine: u32 = 0;
pub const EGamepadTextInputLineMode_k_EGamepadTextInputLineModeMultipleLines: u32 = 1;
pub const EGamepadTextInputLineMode_k_EGamepadTextInputLineModeSingleLine: u32 = 0;
pub const EGamepadTextInputMode_k_EGamepadTextInputModeNormal: u32 = 0;
pub const EGamepadTextInputMode_k_EGamepadTextInputModePassword: u32 = 1;
pub const EHTTPMethod_k_EHTTPMethodDELETE: u32 = 5;
pub const EHTTPMethod_k_EHTTPMethodGET: u32 = 1;
pub const EHTTPMethod_k_EHTTPMethodHEAD: u32 = 2;
pub const EHTTPMethod_k_EHTTPMethodInvalid: u32 = 0;
pub const EHTTPMethod_k_EHTTPMethodOPTIONS: u32 = 6;
pub const EHTTPMethod_k_EHTTPMethodPATCH: u32 = 7;
pub const EHTTPMethod_k_EHTTPMethodPOST: u32 = 3;
pub const EHTTPMethod_k_EHTTPMethodPUT: u32 = 4;
pub const EHTTPStatusCode_k_EHTTPStatusCode100Continue: u32 = 100;
pub const EHTTPStatusCode_k_EHTTPStatusCode101SwitchingProtocols: u32 = 101;
pub const EHTTPStatusCode_k_EHTTPStatusCode200OK: u32 = 200;
pub const EHTTPStatusCode_k_EHTTPStatusCode201Created: u32 = 201;
pub const EHTTPStatusCode_k_EHTTPStatusCode202Accepted: u32 = 202;
pub const EHTTPStatusCode_k_EHTTPStatusCode203NonAuthoritative: u32 = 203;
pub const EHTTPStatusCode_k_EHTTPStatusCode204NoContent: u32 = 204;
pub const EHTTPStatusCode_k_EHTTPStatusCode205ResetContent: u32 = 205;
pub const EHTTPStatusCode_k_EHTTPStatusCode206PartialContent: u32 = 206;
pub const EHTTPStatusCode_k_EHTTPStatusCode300MultipleChoices: u32 = 300;
pub const EHTTPStatusCode_k_EHTTPStatusCode301MovedPermanently: u32 = 301;
pub const EHTTPStatusCode_k_EHTTPStatusCode302Found: u32 = 302;
pub const EHTTPStatusCode_k_EHTTPStatusCode303SeeOther: u32 = 303;
pub const EHTTPStatusCode_k_EHTTPStatusCode304NotModified: u32 = 304;
pub const EHTTPStatusCode_k_EHTTPStatusCode305UseProxy: u32 = 305;
pub const EHTTPStatusCode_k_EHTTPStatusCode307TemporaryRedirect: u32 = 307;
pub const EHTTPStatusCode_k_EHTTPStatusCode308PermanentRedirect: u32 = 308;
pub const EHTTPStatusCode_k_EHTTPStatusCode400BadRequest: u32 = 400;
pub const EHTTPStatusCode_k_EHTTPStatusCode401Unauthorized: u32 = 401;
pub const EHTTPStatusCode_k_EHTTPStatusCode402PaymentRequired: u32 = 402;
pub const EHTTPStatusCode_k_EHTTPStatusCode403Forbidden: u32 = 403;
pub const EHTTPStatusCode_k_EHTTPStatusCode404NotFound: u32 = 404;
pub const EHTTPStatusCode_k_EHTTPStatusCode405MethodNotAllowed: u32 = 405;
pub const EHTTPStatusCode_k_EHTTPStatusCode406NotAcceptable: u32 = 406;
pub const EHTTPStatusCode_k_EHTTPStatusCode407ProxyAuthRequired: u32 = 407;
pub const EHTTPStatusCode_k_EHTTPStatusCode408RequestTimeout: u32 = 408;
pub const EHTTPStatusCode_k_EHTTPStatusCode409Conflict: u32 = 409;
pub const EHTTPStatusCode_k_EHTTPStatusCode410Gone: u32 = 410;
pub const EHTTPStatusCode_k_EHTTPStatusCode411LengthRequired: u32 = 411;
pub const EHTTPStatusCode_k_EHTTPStatusCode412PreconditionFailed: u32 = 412;
pub const EHTTPStatusCode_k_EHTTPStatusCode413RequestEntityTooLarge: u32 = 413;
pub const EHTTPStatusCode_k_EHTTPStatusCode414RequestURITooLong: u32 = 414;
pub const EHTTPStatusCode_k_EHTTPStatusCode415UnsupportedMediaType: u32 = 415;
pub const EHTTPStatusCode_k_EHTTPStatusCode416RequestedRangeNotSatisfiable: u32 = 416;
pub const EHTTPStatusCode_k_EHTTPStatusCode417ExpectationFailed: u32 = 417;
pub const EHTTPStatusCode_k_EHTTPStatusCode421MisdirectedRequest: u32 = 421;
pub const EHTTPStatusCode_k_EHTTPStatusCode422UnprocessableContent: u32 = 422;
pub const EHTTPStatusCode_k_EHTTPStatusCode423Locked: u32 = 423;
pub const EHTTPStatusCode_k_EHTTPStatusCode424FailedDependency: u32 = 424;
pub const EHTTPStatusCode_k_EHTTPStatusCode425TooEarly: u32 = 425;
pub const EHTTPStatusCode_k_EHTTPStatusCode426UpgradeRequired: u32 = 426;
pub const EHTTPStatusCode_k_EHTTPStatusCode428PreconditionRequired: u32 = 428;
pub const EHTTPStatusCode_k_EHTTPStatusCode429TooManyRequests: u32 = 429;
pub const EHTTPStatusCode_k_EHTTPStatusCode431RequestHeaderFieldsTooLarge: u32 = 431;
pub const EHTTPStatusCode_k_EHTTPStatusCode444ConnectionClosed: u32 = 444;
pub const EHTTPStatusCode_k_EHTTPStatusCode451UnavailableForLegalReasons: u32 = 451;
pub const EHTTPStatusCode_k_EHTTPStatusCode4xxUnknown: u32 = 418;
pub const EHTTPStatusCode_k_EHTTPStatusCode500InternalServerError: u32 = 500;
pub const EHTTPStatusCode_k_EHTTPStatusCode501NotImplemented: u32 = 501;
pub const EHTTPStatusCode_k_EHTTPStatusCode502BadGateway: u32 = 502;
pub const EHTTPStatusCode_k_EHTTPStatusCode503ServiceUnavailable: u32 = 503;
pub const EHTTPStatusCode_k_EHTTPStatusCode504GatewayTimeout: u32 = 504;
pub const EHTTPStatusCode_k_EHTTPStatusCode505HTTPVersionNotSupported: u32 = 505;
pub const EHTTPStatusCode_k_EHTTPStatusCode506VariantAlsoNegotiates: u32 = 506;
pub const EHTTPStatusCode_k_EHTTPStatusCode507InsufficientStorage: u32 = 507;
pub const EHTTPStatusCode_k_EHTTPStatusCode508LoopDetected: u32 = 508;
pub const EHTTPStatusCode_k_EHTTPStatusCode510NotExtended: u32 = 510;
pub const EHTTPStatusCode_k_EHTTPStatusCode511NetworkAuthenticationRequired: u32 = 511;
pub const EHTTPStatusCode_k_EHTTPStatusCode5xxUnknown: u32 = 599;
pub const EHTTPStatusCode_k_EHTTPStatusCodeInvalid: u32 = 0;
pub const EItemPreviewType_k_EItemPreviewType_Clip: u32 = 5;
pub const EItemPreviewType_k_EItemPreviewType_EnvironmentMap_HorizontalCross: u32 = 3;
pub const EItemPreviewType_k_EItemPreviewType_EnvironmentMap_LatLong: u32 = 4;
pub const EItemPreviewType_k_EItemPreviewType_Image: u32 = 0;
pub const EItemPreviewType_k_EItemPreviewType_ReservedMax: u32 = 255;
pub const EItemPreviewType_k_EItemPreviewType_Sketchfab: u32 = 2;
pub const EItemPreviewType_k_EItemPreviewType_YouTubeVideo: u32 = 1;
pub const EItemStatistic_k_EItemStatistic_NumComments: u32 = 10;
pub const EItemStatistic_k_EItemStatistic_NumFavorites: u32 = 1;
pub const EItemStatistic_k_EItemStatistic_NumFollowers: u32 = 2;
pub const EItemStatistic_k_EItemStatistic_NumPlaytimeSessions: u32 = 9;
pub const EItemStatistic_k_EItemStatistic_NumPlaytimeSessionsDuringTimePeriod: u32 = 12;
pub const EItemStatistic_k_EItemStatistic_NumSecondsPlayed: u32 = 8;
pub const EItemStatistic_k_EItemStatistic_NumSecondsPlayedDuringTimePeriod: u32 = 11;
pub const EItemStatistic_k_EItemStatistic_NumSubscriptions: u32 = 0;
pub const EItemStatistic_k_EItemStatistic_NumUniqueFavorites: u32 = 4;
pub const EItemStatistic_k_EItemStatistic_NumUniqueFollowers: u32 = 5;
pub const EItemStatistic_k_EItemStatistic_NumUniqueSubscriptions: u32 = 3;
pub const EItemStatistic_k_EItemStatistic_NumUniqueWebsiteViews: u32 = 6;
pub const EItemStatistic_k_EItemStatistic_ReportScore: u32 = 7;
pub const EItemUpdateStatus_k_EItemUpdateStatusCommittingChanges: u32 = 5;
pub const EItemUpdateStatus_k_EItemUpdateStatusInvalid: u32 = 0;
pub const EItemUpdateStatus_k_EItemUpdateStatusPreparingConfig: u32 = 1;
pub const EItemUpdateStatus_k_EItemUpdateStatusPreparingContent: u32 = 2;
pub const EItemUpdateStatus_k_EItemUpdateStatusUploadingContent: u32 = 3;
pub const EItemUpdateStatus_k_EItemUpdateStatusUploadingPreviewFile: u32 = 4;
pub const ELanguage_k_Lang_Brazilian: i32 = 22;
pub const ELanguage_k_Lang_Bulgarian: i32 = 23;
pub const ELanguage_k_Lang_Czech: i32 = 19;
pub const ELanguage_k_Lang_Danish: i32 = 13;
pub const ELanguage_k_Lang_Dutch: i32 = 14;
pub const ELanguage_k_Lang_English: i32 = 0;
pub const ELanguage_k_Lang_Finnish: i32 = 15;
pub const ELanguage_k_Lang_First: i32 = 0;
pub const ELanguage_k_Lang_French: i32 = 2;
pub const ELanguage_k_Lang_German: i32 = 1;
pub const ELanguage_k_Lang_Greek: i32 = 24;
pub const ELanguage_k_Lang_Hungarian: i32 = 18;
pub const ELanguage_k_Lang_Indonesian: i32 = 28;
pub const ELanguage_k_Lang_Italian: i32 = 3;
pub const ELanguage_k_Lang_Japanese: i32 = 10;
pub const ELanguage_k_Lang_Korean: i32 = 4;
pub const ELanguage_k_Lang_Latam_Spanish: i32 = 26;
pub const ELanguage_k_Lang_MAX: i32 = 29;
pub const ELanguage_k_Lang_None: i32 = -1;
pub const ELanguage_k_Lang_Norwegian: i32 = 16;
pub const ELanguage_k_Lang_Polish: i32 = 12;
pub const ELanguage_k_Lang_Portuguese: i32 = 11;
pub const ELanguage_k_Lang_Romanian: i32 = 20;
pub const ELanguage_k_Lang_Russian: i32 = 8;
pub const ELanguage_k_Lang_Simplified_Chinese: i32 = 6;
pub const ELanguage_k_Lang_Spanish: i32 = 5;
pub const ELanguage_k_Lang_Swedish: i32 = 17;
pub const ELanguage_k_Lang_Thai: i32 = 9;
pub const ELanguage_k_Lang_Traditional_Chinese: i32 = 7;
pub const ELanguage_k_Lang_Turkish: i32 = 21;
pub const ELanguage_k_Lang_Ukrainian: i32 = 25;
pub const ELanguage_k_Lang_Vietnamese: i32 = 27;
pub const EMarketNotAllowedReasonFlags_k_EMarketNotAllowedReason_AcceptedWalletGift: u32 = 32768;
pub const EMarketNotAllowedReasonFlags_k_EMarketNotAllowedReason_AccountDisabled: u32 = 2;
pub const EMarketNotAllowedReasonFlags_k_EMarketNotAllowedReason_AccountLimited: u32 = 8;
pub const EMarketNotAllowedReasonFlags_k_EMarketNotAllowedReason_AccountLockedDown: u32 = 4;
pub const EMarketNotAllowedReasonFlags_k_EMarketNotAllowedReason_AccountNotTrusted: u32 = 32;
pub const EMarketNotAllowedReasonFlags_k_EMarketNotAllowedReason_InvalidCookie: u32 = 1024;
pub const EMarketNotAllowedReasonFlags_k_EMarketNotAllowedReason_NewPaymentMethod: u32 = 512;
pub const EMarketNotAllowedReasonFlags_k_EMarketNotAllowedReason_NewPaymentMethodCannotBeVerified: u32 = 8192;
pub const EMarketNotAllowedReasonFlags_k_EMarketNotAllowedReason_NoRecentPurchases: u32 = 16384;
pub const EMarketNotAllowedReasonFlags_k_EMarketNotAllowedReason_None: u32 = 0;
pub const EMarketNotAllowedReasonFlags_k_EMarketNotAllowedReason_RecentPasswordReset: u32 = 256;
pub const EMarketNotAllowedReasonFlags_k_EMarketNotAllowedReason_RecentSelfRefund: u32 = 4096;
pub const EMarketNotAllowedReasonFlags_k_EMarketNotAllowedReason_SteamGuardNotEnabled: u32 = 64;
pub const EMarketNotAllowedReasonFlags_k_EMarketNotAllowedReason_SteamGuardOnlyRecentlyEnabled: u32 = 128;
pub const EMarketNotAllowedReasonFlags_k_EMarketNotAllowedReason_TemporaryFailure: u32 = 1;
pub const EMarketNotAllowedReasonFlags_k_EMarketNotAllowedReason_TradeBanned: u32 = 16;
pub const EMarketNotAllowedReasonFlags_k_EMarketNotAllowedReason_TradeCooldown: u32 = 65536;
pub const EMarketNotAllowedReasonFlags_k_EMarketNotAllowedReason_UsingNewDevice: u32 = 2048;
pub const ENGINESERVICEMGR_INTERFACE_VERSION: &core::ffi::CStr =
    c"\x45\x6e\x67\x69\x6e\x65\x53\x65\x72\x76\x69\x63\x65\x4d\x67\x72\x30\x30\x31";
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
pub const ENotificationPosition_k_EPositionBottomLeft: i32 = 2;
pub const ENotificationPosition_k_EPositionBottomRight: i32 = 3;
pub const ENotificationPosition_k_EPositionInvalid: i32 = -1;
pub const ENotificationPosition_k_EPositionTopLeft: i32 = 0;
pub const ENotificationPosition_k_EPositionTopRight: i32 = 1;
pub const ERemoteStoragePublishedFileVisibility_k_ERemoteStoragePublishedFileVisibilityFriendsOnly: u32 = 1;
pub const ERemoteStoragePublishedFileVisibility_k_ERemoteStoragePublishedFileVisibilityPrivate: u32 = 2;
pub const ERemoteStoragePublishedFileVisibility_k_ERemoteStoragePublishedFileVisibilityPublic: u32 = 0;
pub const ERemoteStoragePublishedFileVisibility_k_ERemoteStoragePublishedFileVisibilityUnlisted: u32 = 3;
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
pub const EServerMode_eServerModeAuthentication: u32 = 2;
pub const EServerMode_eServerModeAuthenticationAndSecure: u32 = 3;
pub const EServerMode_eServerModeInvalid: u32 = 0;
pub const EServerMode_eServerModeNoAuthentication: u32 = 1;
pub const ESpawnGroupUnloadOption_kSGUO_MergedIntoOwner: u32 = 2;
pub const ESpawnGroupUnloadOption_kSGUO_None: u32 = 0;
pub const ESpawnGroupUnloadOption_kSGUO_SaveEntities: u32 = 1;
pub const ESteamAPICallFailure_k_ESteamAPICallFailureInvalidHandle: i32 = 2;
pub const ESteamAPICallFailure_k_ESteamAPICallFailureMismatchedCallback: i32 = 3;
pub const ESteamAPICallFailure_k_ESteamAPICallFailureNetworkFailure: i32 = 1;
pub const ESteamAPICallFailure_k_ESteamAPICallFailureNone: i32 = -1;
pub const ESteamAPICallFailure_k_ESteamAPICallFailureSteamGone: i32 = 0;
pub const ESteamIPv6ConnectivityProtocol_k_ESteamIPv6ConnectivityProtocol_HTTP: u32 = 1;
pub const ESteamIPv6ConnectivityProtocol_k_ESteamIPv6ConnectivityProtocol_Invalid: u32 = 0;
pub const ESteamIPv6ConnectivityProtocol_k_ESteamIPv6ConnectivityProtocol_UDP: u32 = 2;
pub const ESteamIPv6ConnectivityState_k_ESteamIPv6ConnectivityState_Bad: u32 = 2;
pub const ESteamIPv6ConnectivityState_k_ESteamIPv6ConnectivityState_Good: u32 = 1;
pub const ESteamIPv6ConnectivityState_k_ESteamIPv6ConnectivityState_Unknown: u32 = 0;
pub const ESteamItemFlags_k_ESteamItemConsumed: u32 = 512;
pub const ESteamItemFlags_k_ESteamItemNoTrade: u32 = 1;
pub const ESteamItemFlags_k_ESteamItemRemoved: u32 = 256;
pub const ESteamNetConnectionEnd_k_ESteamNetConnectionEnd_AppException_Generic: u32 = 2000;
pub const ESteamNetConnectionEnd_k_ESteamNetConnectionEnd_AppException_Max: u32 = 2999;
pub const ESteamNetConnectionEnd_k_ESteamNetConnectionEnd_AppException_Min: u32 = 2000;
pub const ESteamNetConnectionEnd_k_ESteamNetConnectionEnd_App_Generic: u32 = 1000;
pub const ESteamNetConnectionEnd_k_ESteamNetConnectionEnd_App_Max: u32 = 1999;
pub const ESteamNetConnectionEnd_k_ESteamNetConnectionEnd_App_Min: u32 = 1000;
pub const ESteamNetConnectionEnd_k_ESteamNetConnectionEnd_Invalid: u32 = 0;
pub const ESteamNetConnectionEnd_k_ESteamNetConnectionEnd_Local_HostedServerPrimaryRelay: u32 = 3003;
pub const ESteamNetConnectionEnd_k_ESteamNetConnectionEnd_Local_ManyRelayConnectivity: u32 = 3002;
pub const ESteamNetConnectionEnd_k_ESteamNetConnectionEnd_Local_Max: u32 = 3999;
pub const ESteamNetConnectionEnd_k_ESteamNetConnectionEnd_Local_Min: u32 = 3000;
pub const ESteamNetConnectionEnd_k_ESteamNetConnectionEnd_Local_NetworkConfig: u32 = 3004;
pub const ESteamNetConnectionEnd_k_ESteamNetConnectionEnd_Local_OfflineMode: u32 = 3001;
pub const ESteamNetConnectionEnd_k_ESteamNetConnectionEnd_Local_P2P_ICE_NoPublicAddresses: u32 = 3006;
pub const ESteamNetConnectionEnd_k_ESteamNetConnectionEnd_Local_Rights: u32 = 3005;
pub const ESteamNetConnectionEnd_k_ESteamNetConnectionEnd_Misc_Generic: u32 = 5001;
pub const ESteamNetConnectionEnd_k_ESteamNetConnectionEnd_Misc_InternalError: u32 = 5002;
pub const ESteamNetConnectionEnd_k_ESteamNetConnectionEnd_Misc_Max: u32 = 5999;
pub const ESteamNetConnectionEnd_k_ESteamNetConnectionEnd_Misc_Min: u32 = 5000;
pub const ESteamNetConnectionEnd_k_ESteamNetConnectionEnd_Misc_NoRelaySessionsToClient: u32 = 5006;
pub const ESteamNetConnectionEnd_k_ESteamNetConnectionEnd_Misc_P2P_NAT_Firewall: u32 = 5009;
pub const ESteamNetConnectionEnd_k_ESteamNetConnectionEnd_Misc_P2P_Rendezvous: u32 = 5008;
pub const ESteamNetConnectionEnd_k_ESteamNetConnectionEnd_Misc_PeerSentNoConnection: u32 = 5010;
pub const ESteamNetConnectionEnd_k_ESteamNetConnectionEnd_Misc_SteamConnectivity: u32 = 5005;
pub const ESteamNetConnectionEnd_k_ESteamNetConnectionEnd_Misc_Timeout: u32 = 5003;
pub const ESteamNetConnectionEnd_k_ESteamNetConnectionEnd_Remote_BadCert: u32 = 4003;
pub const ESteamNetConnectionEnd_k_ESteamNetConnectionEnd_Remote_BadCrypt: u32 = 4002;
pub const ESteamNetConnectionEnd_k_ESteamNetConnectionEnd_Remote_BadProtocolVersion: u32 = 4006;
pub const ESteamNetConnectionEnd_k_ESteamNetConnectionEnd_Remote_Max: u32 = 4999;
pub const ESteamNetConnectionEnd_k_ESteamNetConnectionEnd_Remote_Min: u32 = 4000;
pub const ESteamNetConnectionEnd_k_ESteamNetConnectionEnd_Remote_P2P_ICE_NoPublicAddresses: u32 = 4007;
pub const ESteamNetConnectionEnd_k_ESteamNetConnectionEnd_Remote_Timeout: u32 = 4001;
pub const ESteamNetConnectionEnd_k_ESteamNetConnectionEnd__Force32Bit: u32 = 2147483647;
pub const ESteamNetworkingAvailability_k_ESteamNetworkingAvailability_Attempting: i32 = 3;
pub const ESteamNetworkingAvailability_k_ESteamNetworkingAvailability_CannotTry: i32 = -102;
pub const ESteamNetworkingAvailability_k_ESteamNetworkingAvailability_Current: i32 = 100;
pub const ESteamNetworkingAvailability_k_ESteamNetworkingAvailability_Failed: i32 = -101;
pub const ESteamNetworkingAvailability_k_ESteamNetworkingAvailability_NeverTried: i32 = 1;
pub const ESteamNetworkingAvailability_k_ESteamNetworkingAvailability_Previously: i32 = -100;
pub const ESteamNetworkingAvailability_k_ESteamNetworkingAvailability_Retrying: i32 = -10;
pub const ESteamNetworkingAvailability_k_ESteamNetworkingAvailability_Unknown: i32 = 0;
pub const ESteamNetworkingAvailability_k_ESteamNetworkingAvailability_Waiting: i32 = 2;
pub const ESteamNetworkingAvailability_k_ESteamNetworkingAvailability__Force32bit: i32 = 2147483647;
pub const ESteamNetworkingConfigDataType_k_ESteamNetworkingConfigDataType__Force32Bit: u32 = 2147483647;
pub const ESteamNetworkingConfigDataType_k_ESteamNetworkingConfig_Float: u32 = 3;
pub const ESteamNetworkingConfigDataType_k_ESteamNetworkingConfig_Int32: u32 = 1;
pub const ESteamNetworkingConfigDataType_k_ESteamNetworkingConfig_Int64: u32 = 2;
pub const ESteamNetworkingConfigDataType_k_ESteamNetworkingConfig_Ptr: u32 = 5;
pub const ESteamNetworkingConfigDataType_k_ESteamNetworkingConfig_String: u32 = 4;
pub const ESteamNetworkingConfigScope_k_ESteamNetworkingConfigScope__Force32Bit: u32 = 2147483647;
pub const ESteamNetworkingConfigScope_k_ESteamNetworkingConfig_Connection: u32 = 4;
pub const ESteamNetworkingConfigScope_k_ESteamNetworkingConfig_Global: u32 = 1;
pub const ESteamNetworkingConfigScope_k_ESteamNetworkingConfig_ListenSocket: u32 = 3;
pub const ESteamNetworkingConfigScope_k_ESteamNetworkingConfig_SocketsInterface: u32 = 2;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfigValue__Force32Bit: u32 = 2147483647;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_Callback_AuthStatusChanged: u32 = 202;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_Callback_ConnectionStatusChanged: u32 = 201;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_Callback_CreateConnectionSignaling: u32 = 206;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_Callback_FakeIPResult: u32 = 207;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_Callback_MessagesSessionFailed: u32 = 205;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_Callback_MessagesSessionRequest: u32 = 204;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_Callback_RelayNetworkStatusChanged: u32 = 203;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_ConnectionUserData: u32 = 40;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_DELETED_EnumerateDevVars: u32 = 35;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_DualWifi_Enable: u32 = 39;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_ECN: u32 = 999;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_EnableDiagnosticsUI: u32 = 46;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_FakePacketDup_Recv: u32 = 27;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_FakePacketDup_Send: u32 = 26;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_FakePacketDup_TimeMax: u32 = 28;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_FakePacketJitter_Recv_Avg: u32 = 56;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_FakePacketJitter_Recv_Max: u32 = 57;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_FakePacketJitter_Recv_Pct: u32 = 58;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_FakePacketJitter_Send_Avg: u32 = 53;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_FakePacketJitter_Send_Max: u32 = 54;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_FakePacketJitter_Send_Pct: u32 = 55;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_FakePacketLag_Recv: u32 = 5;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_FakePacketLag_Send: u32 = 4;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_FakePacketLoss_Recv: u32 = 3;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_FakePacketLoss_Send: u32 = 2;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_FakePacketReorder_Recv: u32 = 7;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_FakePacketReorder_Send: u32 = 6;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_FakePacketReorder_Time: u32 = 8;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_FakeRateLimit_Recv_Burst: u32 = 45;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_FakeRateLimit_Recv_Rate: u32 = 44;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_FakeRateLimit_Send_Burst: u32 = 43;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_FakeRateLimit_Send_Rate: u32 = 42;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_IPLocalHost_AllowWithoutAuth: u32 = 52;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_IP_AllowWithoutAuth: u32 = 23;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_Invalid: u32 = 0;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_LocalVirtualPort: u32 = 38;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_LogLevel_AckRTT: u32 = 13;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_LogLevel_Message: u32 = 15;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_LogLevel_P2PRendezvous: u32 = 17;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_LogLevel_PacketDecode: u32 = 14;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_LogLevel_PacketGaps: u32 = 16;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_LogLevel_SDRRelayPings: u32 = 18;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_MTU_DataSize: u32 = 33;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_MTU_PacketSize: u32 = 32;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_NagleTime: u32 = 12;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_OutOfOrderCorrectionWindowMicroseconds: u32 = 51;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_P2P_STUN_ServerList: u32 = 103;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_P2P_TURN_PassList: u32 = 109;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_P2P_TURN_ServerList: u32 = 107;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_P2P_TURN_UserList: u32 = 108;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_P2P_Transport_ICE_Enable: u32 = 104;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_P2P_Transport_ICE_Implementation: u32 = 110;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_P2P_Transport_ICE_Penalty: u32 = 105;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_P2P_Transport_SDR_Penalty: u32 = 106;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_PacketTraceMaxBytes: u32 = 41;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_RecvBufferMessages: u32 = 48;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_RecvBufferSize: u32 = 47;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_RecvMaxMessageSize: u32 = 49;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_RecvMaxSegmentsPerPacket: u32 = 50;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_SDRClient_ConsecutitivePingTimeoutsFail: u32 = 20;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_SDRClient_ConsecutitivePingTimeoutsFailInitial: u32 = 19;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_SDRClient_DevTicket: u32 = 30;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_SDRClient_FakeClusterPing: u32 = 36;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_SDRClient_ForceProxyAddr: u32 = 31;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_SDRClient_ForceRelayCluster: u32 = 29;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_SDRClient_LimitPingProbesToNearestN: u32 = 60;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_SDRClient_MinPingsBeforePingAccurate: u32 = 21;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_SDRClient_SingleSocket: u32 = 22;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_SendBufferSize: u32 = 9;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_SendRateMax: u32 = 11;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_SendRateMin: u32 = 10;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_SendTimeSincePreviousPacket: u32 = 59;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_SymmetricConnect: u32 = 37;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_TimeoutConnected: u32 = 25;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_TimeoutInitial: u32 = 24;
pub const ESteamNetworkingConfigValue_k_ESteamNetworkingConfig_Unencrypted: u32 = 34;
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
pub const ESteamNetworkingFakeIPType_k_ESteamNetworkingFakeIPType_GlobalIPv4: u32 = 2;
pub const ESteamNetworkingFakeIPType_k_ESteamNetworkingFakeIPType_Invalid: u32 = 0;
pub const ESteamNetworkingFakeIPType_k_ESteamNetworkingFakeIPType_LocalIPv4: u32 = 3;
pub const ESteamNetworkingFakeIPType_k_ESteamNetworkingFakeIPType_NotFake: u32 = 1;
pub const ESteamNetworkingFakeIPType_k_ESteamNetworkingFakeIPType__Force32Bit: u32 = 2147483647;
pub const ESteamNetworkingGetConfigValueResult_k_ESteamNetworkingGetConfigValueResult__Force32Bit: i32 = 2147483647;
pub const ESteamNetworkingGetConfigValueResult_k_ESteamNetworkingGetConfigValue_BadScopeObj: i32 = -2;
pub const ESteamNetworkingGetConfigValueResult_k_ESteamNetworkingGetConfigValue_BadValue: i32 = -1;
pub const ESteamNetworkingGetConfigValueResult_k_ESteamNetworkingGetConfigValue_BufferTooSmall: i32 = -3;
pub const ESteamNetworkingGetConfigValueResult_k_ESteamNetworkingGetConfigValue_OK: i32 = 1;
pub const ESteamNetworkingGetConfigValueResult_k_ESteamNetworkingGetConfigValue_OKInherited: i32 = 2;
pub const ESteamNetworkingIdentityType_k_ESteamNetworkingIdentityType_GenericBytes: u32 = 3;
pub const ESteamNetworkingIdentityType_k_ESteamNetworkingIdentityType_GenericString: u32 = 2;
pub const ESteamNetworkingIdentityType_k_ESteamNetworkingIdentityType_IPAddress: u32 = 1;
pub const ESteamNetworkingIdentityType_k_ESteamNetworkingIdentityType_Invalid: u32 = 0;
pub const ESteamNetworkingIdentityType_k_ESteamNetworkingIdentityType_SonyPSN: u32 = 18;
pub const ESteamNetworkingIdentityType_k_ESteamNetworkingIdentityType_SteamID: u32 = 16;
pub const ESteamNetworkingIdentityType_k_ESteamNetworkingIdentityType_UnknownType: u32 = 4;
pub const ESteamNetworkingIdentityType_k_ESteamNetworkingIdentityType_XboxPairwiseID: u32 = 17;
pub const ESteamNetworkingIdentityType_k_ESteamNetworkingIdentityType__Force32bit: u32 = 2147483647;
pub const ESteamNetworkingSocketsDebugOutputType_k_ESteamNetworkingSocketsDebugOutputType_Bug: u32 = 1;
pub const ESteamNetworkingSocketsDebugOutputType_k_ESteamNetworkingSocketsDebugOutputType_Debug: u32 = 7;
pub const ESteamNetworkingSocketsDebugOutputType_k_ESteamNetworkingSocketsDebugOutputType_Error: u32 = 2;
pub const ESteamNetworkingSocketsDebugOutputType_k_ESteamNetworkingSocketsDebugOutputType_Everything: u32 = 8;
pub const ESteamNetworkingSocketsDebugOutputType_k_ESteamNetworkingSocketsDebugOutputType_Important: u32 = 3;
pub const ESteamNetworkingSocketsDebugOutputType_k_ESteamNetworkingSocketsDebugOutputType_Msg: u32 = 5;
pub const ESteamNetworkingSocketsDebugOutputType_k_ESteamNetworkingSocketsDebugOutputType_None: u32 = 0;
pub const ESteamNetworkingSocketsDebugOutputType_k_ESteamNetworkingSocketsDebugOutputType_Verbose: u32 = 6;
pub const ESteamNetworkingSocketsDebugOutputType_k_ESteamNetworkingSocketsDebugOutputType_Warning: u32 = 4;
pub const ESteamNetworkingSocketsDebugOutputType_k_ESteamNetworkingSocketsDebugOutputType__Force32Bit: u32 = 2147483647;
pub const EStringConvertErrorPolicy_STRINGCONVERT_ASSERT_FAIL: u32 = 6;
pub const EStringConvertErrorPolicy_STRINGCONVERT_ASSERT_REPLACE: u32 = 4;
pub const EStringConvertErrorPolicy_STRINGCONVERT_ASSERT_SKIP: u32 = 5;
pub const EStringConvertErrorPolicy_STRINGCONVERT_FAIL: u32 = 2;
pub const EStringConvertErrorPolicy_STRINGCONVERT_REPLACE: u32 = 0;
pub const EStringConvertErrorPolicy_STRINGCONVERT_SKIP: u32 = 1;
pub const EStringConvertErrorPolicy__STRINGCONVERTFLAG_ASSERT: u32 = 4;
pub const EStringConvertErrorPolicy__STRINGCONVERTFLAG_FAIL: u32 = 2;
pub const EStringConvertErrorPolicy__STRINGCONVERTFLAG_SKIP: u32 = 1;
pub const EStringConvertErrorPolicy__STRINGCONVERTFLAG_TOTALSIZE: u32 = 8;
pub const ETextFilteringContext_k_ETextFilteringContextChat: u32 = 2;
pub const ETextFilteringContext_k_ETextFilteringContextGameContent: u32 = 1;
pub const ETextFilteringContext_k_ETextFilteringContextName: u32 = 3;
pub const ETextFilteringContext_k_ETextFilteringContextUnknown: u32 = 0;
pub const EUGCContentDescriptorID_k_EUGCContentDescriptor_AdultOnlySexualContent: u32 = 3;
pub const EUGCContentDescriptorID_k_EUGCContentDescriptor_AnyMatureContent: u32 = 5;
pub const EUGCContentDescriptorID_k_EUGCContentDescriptor_FrequentViolenceOrGore: u32 = 2;
pub const EUGCContentDescriptorID_k_EUGCContentDescriptor_GratuitousSexualContent: u32 = 4;
pub const EUGCContentDescriptorID_k_EUGCContentDescriptor_NudityOrSexualContent: u32 = 1;
pub const EUGCMatchingUGCType_k_EUGCMatchingUGCType_All: i32 = -1;
pub const EUGCMatchingUGCType_k_EUGCMatchingUGCType_AllGuides: i32 = 7;
pub const EUGCMatchingUGCType_k_EUGCMatchingUGCType_Artwork: i32 = 4;
pub const EUGCMatchingUGCType_k_EUGCMatchingUGCType_Collections: i32 = 3;
pub const EUGCMatchingUGCType_k_EUGCMatchingUGCType_ControllerBindings: i32 = 11;
pub const EUGCMatchingUGCType_k_EUGCMatchingUGCType_GameManagedItems: i32 = 12;
pub const EUGCMatchingUGCType_k_EUGCMatchingUGCType_IntegratedGuides: i32 = 9;
pub const EUGCMatchingUGCType_k_EUGCMatchingUGCType_Items: i32 = 0;
pub const EUGCMatchingUGCType_k_EUGCMatchingUGCType_Items_Mtx: i32 = 1;
pub const EUGCMatchingUGCType_k_EUGCMatchingUGCType_Items_ReadyToUse: i32 = 2;
pub const EUGCMatchingUGCType_k_EUGCMatchingUGCType_Screenshots: i32 = 6;
pub const EUGCMatchingUGCType_k_EUGCMatchingUGCType_UsableInGame: i32 = 10;
pub const EUGCMatchingUGCType_k_EUGCMatchingUGCType_Videos: i32 = 5;
pub const EUGCMatchingUGCType_k_EUGCMatchingUGCType_WebGuides: i32 = 8;
pub const EUGCQuery_k_EUGCQuery_AcceptedForGameRankedByAcceptanceDate: u32 = 2;
pub const EUGCQuery_k_EUGCQuery_CreatedByFollowedUsersRankedByPublicationDate: u32 = 7;
pub const EUGCQuery_k_EUGCQuery_CreatedByFriendsRankedByPublicationDate: u32 = 5;
pub const EUGCQuery_k_EUGCQuery_FavoritedByFriendsRankedByPublicationDate: u32 = 4;
pub const EUGCQuery_k_EUGCQuery_NotYetRated: u32 = 8;
pub const EUGCQuery_k_EUGCQuery_RankedByAveragePlaytimeTrend: u32 = 15;
pub const EUGCQuery_k_EUGCQuery_RankedByLastUpdatedDate: u32 = 19;
pub const EUGCQuery_k_EUGCQuery_RankedByLifetimeAveragePlaytime: u32 = 16;
pub const EUGCQuery_k_EUGCQuery_RankedByLifetimePlaytimeSessions: u32 = 18;
pub const EUGCQuery_k_EUGCQuery_RankedByNumTimesReported: u32 = 6;
pub const EUGCQuery_k_EUGCQuery_RankedByPlaytimeSessionsTrend: u32 = 17;
pub const EUGCQuery_k_EUGCQuery_RankedByPlaytimeTrend: u32 = 13;
pub const EUGCQuery_k_EUGCQuery_RankedByPublicationDate: u32 = 1;
pub const EUGCQuery_k_EUGCQuery_RankedByTextSearch: u32 = 11;
pub const EUGCQuery_k_EUGCQuery_RankedByTotalPlaytime: u32 = 14;
pub const EUGCQuery_k_EUGCQuery_RankedByTotalUniqueSubscriptions: u32 = 12;
pub const EUGCQuery_k_EUGCQuery_RankedByTotalVotesAsc: u32 = 9;
pub const EUGCQuery_k_EUGCQuery_RankedByTrend: u32 = 3;
pub const EUGCQuery_k_EUGCQuery_RankedByVote: u32 = 0;
pub const EUGCQuery_k_EUGCQuery_RankedByVotesUp: u32 = 10;
pub const EUniverse_k_EUniverseBeta: u32 = 2;
pub const EUniverse_k_EUniverseDev: u32 = 4;
pub const EUniverse_k_EUniverseInternal: u32 = 3;
pub const EUniverse_k_EUniverseInvalid: u32 = 0;
pub const EUniverse_k_EUniverseMax: u32 = 5;
pub const EUniverse_k_EUniversePublic: u32 = 1;
pub const EUserHasLicenseForAppResult_k_EUserHasLicenseResultDoesNotHaveLicense: u32 = 1;
pub const EUserHasLicenseForAppResult_k_EUserHasLicenseResultHasLicense: u32 = 0;
pub const EUserHasLicenseForAppResult_k_EUserHasLicenseResultNoAuth: u32 = 2;
pub const EUserUGCListSortOrder_k_EUserUGCListSortOrder_CreationOrderAsc: u32 = 1;
pub const EUserUGCListSortOrder_k_EUserUGCListSortOrder_CreationOrderDesc: u32 = 0;
pub const EUserUGCListSortOrder_k_EUserUGCListSortOrder_ForModeration: u32 = 6;
pub const EUserUGCListSortOrder_k_EUserUGCListSortOrder_LastUpdatedDesc: u32 = 3;
pub const EUserUGCListSortOrder_k_EUserUGCListSortOrder_SubscriptionDateDesc: u32 = 4;
pub const EUserUGCListSortOrder_k_EUserUGCListSortOrder_TitleAsc: u32 = 2;
pub const EUserUGCListSortOrder_k_EUserUGCListSortOrder_VoteScoreDesc: u32 = 5;
pub const EUserUGCList_k_EUserUGCList_Favorited: u32 = 5;
pub const EUserUGCList_k_EUserUGCList_Followed: u32 = 8;
pub const EUserUGCList_k_EUserUGCList_Published: u32 = 0;
pub const EUserUGCList_k_EUserUGCList_Subscribed: u32 = 6;
pub const EUserUGCList_k_EUserUGCList_UsedOrPlayed: u32 = 7;
pub const EUserUGCList_k_EUserUGCList_VotedDown: u32 = 3;
pub const EUserUGCList_k_EUserUGCList_VotedOn: u32 = 1;
pub const EUserUGCList_k_EUserUGCList_VotedUp: u32 = 2;
pub const EUserUGCList_k_EUserUGCList_WillVoteLater: u32 = 4;
pub const EVoiceResult_k_EVoiceResultBufferTooSmall: u32 = 4;
pub const EVoiceResult_k_EVoiceResultDataCorrupted: u32 = 5;
pub const EVoiceResult_k_EVoiceResultNoData: u32 = 3;
pub const EVoiceResult_k_EVoiceResultNotInitialized: u32 = 1;
pub const EVoiceResult_k_EVoiceResultNotRecording: u32 = 2;
pub const EVoiceResult_k_EVoiceResultOK: u32 = 0;
pub const EVoiceResult_k_EVoiceResultReceiverDidNotAnswer: u32 = 9;
pub const EVoiceResult_k_EVoiceResultReceiverOutOfDate: u32 = 8;
pub const EVoiceResult_k_EVoiceResultRestricted: u32 = 6;
pub const EVoiceResult_k_EVoiceResultUnsupportedCodec: u32 = 7;
pub const EWorkshopFileType_k_EWorkshopFileTypeArt: u32 = 3;
pub const EWorkshopFileType_k_EWorkshopFileTypeClip: u32 = 16;
pub const EWorkshopFileType_k_EWorkshopFileTypeCollection: u32 = 2;
pub const EWorkshopFileType_k_EWorkshopFileTypeCommunity: u32 = 0;
pub const EWorkshopFileType_k_EWorkshopFileTypeConcept: u32 = 8;
pub const EWorkshopFileType_k_EWorkshopFileTypeControllerBinding: u32 = 12;
pub const EWorkshopFileType_k_EWorkshopFileTypeFirst: u32 = 0;
pub const EWorkshopFileType_k_EWorkshopFileTypeGame: u32 = 6;
pub const EWorkshopFileType_k_EWorkshopFileTypeGameManagedItem: u32 = 15;
pub const EWorkshopFileType_k_EWorkshopFileTypeIntegratedGuide: u32 = 10;
pub const EWorkshopFileType_k_EWorkshopFileTypeMax: u32 = 17;
pub const EWorkshopFileType_k_EWorkshopFileTypeMerch: u32 = 11;
pub const EWorkshopFileType_k_EWorkshopFileTypeMicrotransaction: u32 = 1;
pub const EWorkshopFileType_k_EWorkshopFileTypeScreenshot: u32 = 5;
pub const EWorkshopFileType_k_EWorkshopFileTypeSoftware: u32 = 7;
pub const EWorkshopFileType_k_EWorkshopFileTypeSteamVideo: u32 = 14;
pub const EWorkshopFileType_k_EWorkshopFileTypeSteamworksAccessInvite: u32 = 13;
pub const EWorkshopFileType_k_EWorkshopFileTypeVideo: u32 = 4;
pub const EWorkshopFileType_k_EWorkshopFileTypeWebGuide: u32 = 9;
pub const EncryptedMessageKeyType_t_kEncryptedMessageKeyType_None: u32 = 0;
pub const EncryptedMessageKeyType_t_kEncryptedMessageKeyType_Private: u32 = 1;
pub const EncryptedMessageKeyType_t_kEncryptedMessageKeyType_Public: u32 = 2;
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
pub const FLATTENEDSERIALIZERS_INTERFACE_VERSION: &core::ffi::CStr =
    c"\x46\x6c\x61\x74\x74\x65\x6e\x65\x64\x53\x65\x72\x69\x61\x6c\x69\x7a\x65\x72\x73\x56\x65\x72\x73\x69\x6f\x6e\x30\x30\x31";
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
pub const FilterTextDictionaryChanged_t_k_iCallback: u32 = 739;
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
pub const FloatingGamepadTextInputDismissed_t_k_iCallback: u32 = 738;
pub const GAMETYPES_INTERFACE_VERSION: &core::ffi::CStr = c"\x47\x61\x6d\x65\x54\x79\x70\x65\x73\x30\x30\x31";
pub const GSClientAchievementStatus_t_k_iCallback: u32 = 206;
pub const GSClientApprove_t_k_iCallback: u32 = 201;
pub const GSClientDeny_t_k_iCallback: u32 = 202;
pub const GSClientGroupStatus_t_k_iCallback: u32 = 208;
pub const GSClientKick_t_k_iCallback: u32 = 203;
pub const GSGameplayStats_t_k_iCallback: u32 = 207;
pub const GSPolicyResponse_t_k_iCallback: u32 = 115;
pub const GSReputation_t_k_iCallback: u32 = 209;
pub const GSStatsReceived_t_k_iCallback: u32 = 1800;
pub const GSStatsStored_t_k_iCallback: u32 = 1801;
pub const GSStatsUnloaded_t_k_iCallback: u32 = 1108;
pub const GamepadTextInputDismissed_t_k_iCallback: u32 = 714;
pub const GetAppDependenciesResult_t_k_iCallback: u32 = 3416;
pub const GetAuthSessionTicketResponse_t_k_iCallback: u32 = 163;
pub const GetSearchPathTypes_t_GET_SEARCH_PATH_ALL: u32 = 2;
pub const GetSearchPathTypes_t_GET_SEARCH_PATH_NO_AUTO_MOUNTED: u32 = 1;
pub const GetSearchPathTypes_t_GET_SEARCH_PATH_NO_PACK_FILES: u32 = 0;
pub const GetUserItemVoteResult_t_k_iCallback: u32 = 3409;
pub const GlobalVarsUsageWarning_t_GV_CURTIME_CALLED_DURING_RENDERING: u32 = 1;
pub const GlobalVarsUsageWarning_t_GV_RENDERTIME_CALLED_DURING_SIMULATION: u32 = 0;
pub const HOSTSTATEMGR_INTERFACE_VERSION: &core::ffi::CStr = c"\x48\x6f\x73\x74\x53\x74\x61\x74\x65\x4d\x67\x72\x30\x30\x31";
pub const HTTPRequestCompleted_t_k_iCallback: u32 = 2101;
pub const HTTPRequestDataReceived_t_k_iCallback: u32 = 2103;
pub const HTTPRequestHeadersReceived_t_k_iCallback: u32 = 2102;
pub const HitGroup_t_HITGROUP_CHEST: i32 = 2;
pub const HitGroup_t_HITGROUP_COUNT: i32 = 12;
pub const HitGroup_t_HITGROUP_GEAR: i32 = 10;
pub const HitGroup_t_HITGROUP_GENERIC: i32 = 0;
pub const HitGroup_t_HITGROUP_HEAD: i32 = 1;
pub const HitGroup_t_HITGROUP_INVALID: i32 = -1;
pub const HitGroup_t_HITGROUP_LEFTARM: i32 = 4;
pub const HitGroup_t_HITGROUP_LEFTLEG: i32 = 6;
pub const HitGroup_t_HITGROUP_NECK: i32 = 8;
pub const HitGroup_t_HITGROUP_RIGHTARM: i32 = 5;
pub const HitGroup_t_HITGROUP_RIGHTLEG: i32 = 7;
pub const HitGroup_t_HITGROUP_SPECIAL: i32 = 11;
pub const HitGroup_t_HITGROUP_STOMACH: i32 = 3;
pub const HitGroup_t_HITGROUP_UNUSED: i32 = 9;
pub const HitboxShapeType_t_HITBOX_SHAPE_CAPSULE: u32 = 2;
pub const HitboxShapeType_t_HITBOX_SHAPE_HULL: u32 = 0;
pub const HitboxShapeType_t_HITBOX_SHAPE_SPHERE: u32 = 1;
pub const HostStateLoopModeType_t_HOST_STATE_LOOP_MODE_COUNT: u32 = 3;
pub const HostStateLoopModeType_t_HOST_STATE_LOOP_MODE_GAME: u32 = 1;
pub const HostStateLoopModeType_t_HOST_STATE_LOOP_MODE_IDLE: u32 = 0;
pub const HostStateLoopModeType_t_HOST_STATE_LOOP_MODE_SOURCETV_RELAY: u32 = 2;
pub const HostStateRequestMode_t_HM_ADDON_DOWNLOAD: u32 = 8;
pub const HostStateRequestMode_t_HM_CHANGE_LEVEL: u32 = 3;
pub const HostStateRequestMode_t_HM_CONNECT: u32 = 2;
pub const HostStateRequestMode_t_HM_LEVEL_LOAD_LISTEN: u32 = 4;
pub const HostStateRequestMode_t_HM_LEVEL_LOAD_SERVER: u32 = 1;
pub const HostStateRequestMode_t_HM_LOAD_SAVE: u32 = 5;
pub const HostStateRequestMode_t_HM_PLAY_DEMO: u32 = 6;
pub const HostStateRequestMode_t_HM_SOURCETV_RELAY: u32 = 7;
pub const HostStateRequestType_t_HSR_GAME: u32 = 2;
pub const HostStateRequestType_t_HSR_IDLE: u32 = 1;
pub const HostStateRequestType_t_HSR_QUIT: u32 = 4;
pub const HostStateRequestType_t_HSR_SOURCETV_RELAY: u32 = 3;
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
pub const IPCountry_t_k_iCallback: u32 = 701;
pub const InitReturnVal_t_INIT_FAILED: u32 = 0;
pub const InitReturnVal_t_INIT_LAST_VAL: u32 = 2;
pub const InitReturnVal_t_INIT_OK: u32 = 1;
pub const InputHandlerResult_t_IHR_INPUT_CONSUMED: i32 = 1;
pub const InputHandlerResult_t_IHR_INPUT_IGNORED: i32 = 0;
pub const ItemInstalled_t_k_iCallback: u32 = 3405;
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
pub const KeyValuesUnpackDestinationTypes_t_UNPACK_TYPE_FLOAT: u32 = 0;
pub const KeyValuesUnpackDestinationTypes_t_UNPACK_TYPE_FOUR_FLOATS: u32 = 5;
pub const KeyValuesUnpackDestinationTypes_t_UNPACK_TYPE_INT: u32 = 4;
pub const KeyValuesUnpackDestinationTypes_t_UNPACK_TYPE_STRING: u32 = 3;
pub const KeyValuesUnpackDestinationTypes_t_UNPACK_TYPE_TWO_FLOATS: u32 = 6;
pub const KeyValuesUnpackDestinationTypes_t_UNPACK_TYPE_VECTOR: u32 = 1;
pub const KeyValuesUnpackDestinationTypes_t_UNPACK_TYPE_VECTOR_COLOR: u32 = 2;
pub const KeyValues_MergeKeyValuesOp_t_MERGE_KV_ADD_ONLY: u32 = 4;
pub const KeyValues_MergeKeyValuesOp_t_MERGE_KV_ALL: u32 = 0;
pub const KeyValues_MergeKeyValuesOp_t_MERGE_KV_BORROW: u32 = 3;
pub const KeyValues_MergeKeyValuesOp_t_MERGE_KV_DELETE: u32 = 2;
pub const KeyValues_MergeKeyValuesOp_t_MERGE_KV_UPDATE: u32 = 1;
pub const LIGHT_INDEX_LOW_PRIORITY: u32 = 1677721600;
pub const LIGHT_INDEX_MUZZLEFLASH: u32 = 1073741824;
pub const LIGHT_INDEX_PLAYER_BRIGHT: u32 = 536870912;
pub const LIGHT_INDEX_TE_DYNAMIC: u32 = 268435456;
pub const LOCALIZE_INTERFACE_VERSION: &core::ffi::CStr = c"\x4c\x6f\x63\x61\x6c\x69\x7a\x65\x5f\x30\x30\x31";
pub const LOC_DATE_FORMAT_LOC_DATE_DAY_MONTH: u32 = 7;
pub const LOC_DATE_FORMAT_LOC_DATE_DAY_MONTH_NUMERIC: u32 = 1;
pub const LOC_DATE_FORMAT_LOC_DATE_DAY_MONTH_SHORT: u32 = 14;
pub const LOC_DATE_FORMAT_LOC_DATE_DAY_MONTH_YEAR: u32 = 8;
pub const LOC_DATE_FORMAT_LOC_DATE_DAY_MONTH_YEAR_HOUR_MINUTE: u32 = 9;
pub const LOC_DATE_FORMAT_LOC_DATE_DAY_MONTH_YEAR_HOUR_MINUTE_SECOND: u32 = 10;
pub const LOC_DATE_FORMAT_LOC_DATE_DAY_MONTH_YEAR_NUMERIC: u32 = 0;
pub const LOC_DATE_FORMAT_LOC_DATE_DAY_OF_WEEK: u32 = 12;
pub const LOC_DATE_FORMAT_LOC_DATE_DAY_OF_WEEK_DAY_MONTH_HOUR_MINUTE: u32 = 13;
pub const LOC_DATE_FORMAT_LOC_DATE_DAY_OF_WEEK_MONTH_DAY_YEAR: u32 = 3;
pub const LOC_DATE_FORMAT_LOC_DATE_DAY_OF_WEEK_MONTH_DAY_YEAR_HOUR_MINUTE_SECOND: u32 = 6;
pub const LOC_DATE_FORMAT_LOC_DATE_DAY_OF_WEEK_SHORT_MONTH_SHORT_DAY_HOUR_MINUTE_SECOND: u32 = 11;
pub const LOC_DATE_FORMAT_LOC_DATE_ECON_MONTH_SHORT_DAY_YEAR_HOUR_MINUTE_SECOND: u32 = 15;
pub const LOC_DATE_FORMAT_LOC_DATE_ECON_MONTH_SHORT_DAY_YEAR_HOUR_MINUTE_SECOND_GMT: u32 = 16;
pub const LOC_DATE_FORMAT_LOC_DATE_HOUR_MINUTE: u32 = 4;
pub const LOC_DATE_FORMAT_LOC_DATE_HOUR_MINUTE_SECOND: u32 = 5;
pub const LOC_DATE_FORMAT_LOC_DATE_MONTH_DAY_YEAR: u32 = 2;
pub const LOC_DATE_FORMAT_LOC_DATE_NEUTRAL_TIMESTAMP: u32 = 17;
pub const LOC_DURATION_FORMAT_LOC_DURATION_DAYS: u32 = 5;
pub const LOC_DURATION_FORMAT_LOC_DURATION_DAYS_HOURS_MINUTES_SECONDS: u32 = 1;
pub const LOC_DURATION_FORMAT_LOC_DURATION_DAYS_SHORTEST_OPT_HOURS_MINUTES_SECONDS: u32 = 0;
pub const LOC_DURATION_FORMAT_LOC_DURATION_HOURS_MINUTES_SECONDS: u32 = 2;
pub const LOC_DURATION_FORMAT_LOC_DURATION_HOURS_OPT_MINUTES_SECONDS: u32 = 3;
pub const LOC_DURATION_FORMAT_LOC_DURATION_LARGEST_NEEDED_DAYS_HOURS_MINUTES_SECONDS_SUFFIXED: u32 = 6;
pub const LOC_DURATION_FORMAT_LOC_DURATION_LARGEST_NEEDED_DAYS_HOURS_MINUTES_SUFFIXED: u32 = 7;
pub const LOC_DURATION_FORMAT_LOC_DURATION_LARGEST_NEEDED_HOURS_MINUTES_SECONDS_SUFFIXED: u32 = 8;
pub const LOC_DURATION_FORMAT_LOC_DURATION_LARGEST_NEEDED_HOURS_MINUTES_SUFFIXED: u32 = 9;
pub const LOC_DURATION_FORMAT_LOC_DURATION_MINUTES_SECONDS: u32 = 4;
pub const LOC_DURATION_FORMAT_LOC_DURATION_NONZERO_DAYS_HOURS_MINUTES: u32 = 13;
pub const LOC_DURATION_FORMAT_LOC_DURATION_NONZERO_DAYS_HOURS_MINUTES_SECONDS: u32 = 14;
pub const LOC_DURATION_FORMAT_LOC_DURATION_NONZERO_DAYS_HOURS_MINUTES_SECONDS_EXTRA: u32 = 15;
pub const LOC_DURATION_FORMAT_LOC_DURATION_NONZERO_HOURS_MINUTES: u32 = 10;
pub const LOC_DURATION_FORMAT_LOC_DURATION_NONZERO_HOURS_MINUTES_SECONDS: u32 = 11;
pub const LOC_DURATION_FORMAT_LOC_DURATION_NONZERO_HOURS_MINUTES_SECONDS_EXTRA: u32 = 12;
pub const LOC_NUMBER_FORMAT_LOC_NUMBER_MONEY: u32 = 3;
pub const LOC_NUMBER_FORMAT_LOC_NUMBER_SIGNED: u32 = 0;
pub const LOC_NUMBER_FORMAT_LOC_NUMBER_SIGNED_PREFER_INTEGRAL: u32 = 2;
pub const LOC_NUMBER_FORMAT_LOC_NUMBER_UNSIGNED: u32 = 1;
pub const LifeState_t_LIFE_ALIVE: u32 = 0;
pub const LifeState_t_LIFE_DEAD: u32 = 2;
pub const LifeState_t_LIFE_DYING: u32 = 1;
pub const LifeState_t_LIFE_RESPAWNABLE: u32 = 3;
pub const LifeState_t_LIFE_RESPAWNING: u32 = 4;
pub const LifeState_t_NUM_LIFESTATES: u32 = 5;
pub const LoggingChannelFlags_t_LCF_CONSOLE_ONLY: u32 = 1;
pub const LoggingChannelFlags_t_LCF_DO_NOT_ECHO: u32 = 2;
pub const LoggingResponse_t_LR_ABORT: u32 = 2;
pub const LoggingResponse_t_LR_CONTINUE: u32 = 0;
pub const LoggingResponse_t_LR_DEBUGGER: u32 = 1;
pub const LoggingSeverity_t_LS_ASSERT: u32 = 4;
pub const LoggingSeverity_t_LS_DETAILED: u32 = 1;
pub const LoggingSeverity_t_LS_ERROR: u32 = 5;
pub const LoggingSeverity_t_LS_HIGHEST_SEVERITY: u32 = 6;
pub const LoggingSeverity_t_LS_MESSAGE: u32 = 2;
pub const LoggingSeverity_t_LS_MORE_DETAILED: u32 = 0;
pub const LoggingSeverity_t_LS_WARNING: u32 = 3;
pub const LoggingVerbosity_t_LV_DEFAULT: u32 = 2;
pub const LoggingVerbosity_t_LV_DETAILED: u32 = 3;
pub const LoggingVerbosity_t_LV_ESSENTIAL: u32 = 1;
pub const LoggingVerbosity_t_LV_MAX: u32 = 4;
pub const LoggingVerbosity_t_LV_OFF: u32 = 0;
pub const LoopModeType_t_LOOP_MODE_TYPE_CLIENT: i32 = 1;
pub const LoopModeType_t_LOOP_MODE_TYPE_COUNT: i32 = 4;
pub const LoopModeType_t_LOOP_MODE_TYPE_HOST: i32 = 3;
pub const LoopModeType_t_LOOP_MODE_TYPE_INVALID: i32 = -1;
pub const LoopModeType_t_LOOP_MODE_TYPE_SERVER: i32 = 2;
pub const LoopModeType_t_LOOP_MODE_TYPE_SIMPLE: i32 = 0;
pub const LowBatteryPower_t_k_iCallback: u32 = 702;
pub const MAXIMUM_TICK_INTERVAL: f64 = f64::from_bits(4591870180066957722);
pub const MAX_MAP_NAME: i32 = 32;
pub const MAX_PLAYER_NAME_LENGTH: i32 = 32;
pub const MINIMUM_TICK_INTERVAL: f64 = f64::from_bits(4562254508917369340);
pub const MapLoadType_t_MapLoad_Background: u32 = 3;
pub const MapLoadType_t_MapLoad_LoadGame: u32 = 1;
pub const MapLoadType_t_MapLoad_NewGame: u32 = 0;
pub const MapLoadType_t_MapLoad_Transition: u32 = 2;
pub const MatrixAxisType_t_FORWARD_AXIS: u32 = 0;
pub const MatrixAxisType_t_LEFT_AXIS: u32 = 1;
pub const MatrixAxisType_t_ORIGIN: u32 = 3;
pub const MatrixAxisType_t_PROJECTIVE: u32 = 3;
pub const MatrixAxisType_t_UP_AXIS: u32 = 2;
pub const MatrixAxisType_t_X_AXIS: u32 = 0;
pub const MatrixAxisType_t_Y_AXIS: u32 = 1;
pub const MatrixAxisType_t_Z_AXIS: u32 = 2;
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
pub const RESOURCEHANDLEUTILS_INTERFACE_VERSION: &core::ffi::CStr =
    c"\x52\x65\x73\x6f\x75\x72\x63\x65\x48\x61\x6e\x64\x6c\x65\x55\x74\x69\x6c\x73\x30\x30\x31";
pub const RESOURCEMANIFESTREGISTRY_INTERFACE_VERSION: &core::ffi::CStr =
    c"\x52\x65\x73\x6f\x75\x72\x63\x65\x4d\x61\x6e\x69\x66\x65\x73\x74\x52\x65\x67\x69\x73\x74\x72\x79\x30\x30\x31";
pub const RESOURCESYSTEM_INTERFACE_VERSION: &core::ffi::CStr = c"\x52\x65\x73\x6f\x75\x72\x63\x65\x53\x79\x73\x74\x65\x6d\x30\x31\x33";
pub const RayType_t_RAY_TYPE_CAPSULE: u8 = 3;
pub const RayType_t_RAY_TYPE_HULL: u8 = 2;
pub const RayType_t_RAY_TYPE_LINE: u8 = 0;
pub const RayType_t_RAY_TYPE_MESH: u8 = 4;
pub const RayType_t_RAY_TYPE_SPHERE: u8 = 1;
pub const RemoveAppDependencyResult_t_k_iCallback: u32 = 3415;
pub const RemoveUGCDependencyResult_t_k_iCallback: u32 = 3413;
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
pub const RnQueryObjectSet_RNQUERY_OBJECTS_ALL: u32 = 15;
pub const RnQueryObjectSet_RNQUERY_OBJECTS_ALL_GAME_ENTITIES: u32 = 14;
pub const RnQueryObjectSet_RNQUERY_OBJECTS_DYNAMIC: u32 = 4;
pub const RnQueryObjectSet_RNQUERY_OBJECTS_KEYFRAMED: u32 = 2;
pub const RnQueryObjectSet_RNQUERY_OBJECTS_LOCATABLE: u32 = 8;
pub const RnQueryObjectSet_RNQUERY_OBJECTS_STATIC: u32 = 1;
pub const SCRIPTMANAGER_INTERFACE_VERSION: &core::ffi::CStr = c"\x56\x53\x63\x72\x69\x70\x74\x4d\x61\x6e\x61\x67\x65\x72\x30\x31\x30";
pub const SOURCE2GAMECLIENTS_INTERFACE_VERSION: &core::ffi::CStr =
    c"\x53\x6f\x75\x72\x63\x65\x32\x47\x61\x6d\x65\x43\x6c\x69\x65\x6e\x74\x73\x30\x30\x31";
pub const SOURCE2GAMEENTITIES_INTERFACE_VERSION: &core::ffi::CStr =
    c"\x53\x6f\x75\x72\x63\x65\x32\x47\x61\x6d\x65\x45\x6e\x74\x69\x74\x69\x65\x73\x30\x30\x31";
pub const SOURCE2SERVERCONFIG_INTERFACE_VERSION: &core::ffi::CStr =
    c"\x53\x6f\x75\x72\x63\x65\x32\x53\x65\x72\x76\x65\x72\x43\x6f\x6e\x66\x69\x67\x30\x30\x31";
pub const SOURCE2SERVER_INTERFACE_VERSION: &core::ffi::CStr = c"\x53\x6f\x75\x72\x63\x65\x32\x53\x65\x72\x76\x65\x72\x30\x30\x31";
pub const STEAMGAMESERVERSTATS_INTERFACE_VERSION: &core::ffi::CStr =
    c"\x53\x74\x65\x61\x6d\x47\x61\x6d\x65\x53\x65\x72\x76\x65\x72\x53\x74\x61\x74\x73\x30\x30\x31";
pub const STEAMGAMESERVER_INTERFACE_VERSION: &core::ffi::CStr = c"\x53\x74\x65\x61\x6d\x47\x61\x6d\x65\x53\x65\x72\x76\x65\x72\x30\x31\x35";
pub const STEAMHTTP_INTERFACE_VERSION: &core::ffi::CStr =
    c"\x53\x54\x45\x41\x4d\x48\x54\x54\x50\x5f\x49\x4e\x54\x45\x52\x46\x41\x43\x45\x5f\x56\x45\x52\x53\x49\x4f\x4e\x30\x30\x33";
pub const STEAMINVENTORY_INTERFACE_VERSION: &core::ffi::CStr =
    c"\x53\x54\x45\x41\x4d\x49\x4e\x56\x45\x4e\x54\x4f\x52\x59\x5f\x49\x4e\x54\x45\x52\x46\x41\x43\x45\x5f\x56\x30\x30\x33";
pub const STEAMNETWORKINGMESSAGES_INTERFACE_VERSION: &core::ffi::CStr =
    c"\x53\x74\x65\x61\x6d\x4e\x65\x74\x77\x6f\x72\x6b\x69\x6e\x67\x4d\x65\x73\x73\x61\x67\x65\x73\x30\x30\x32";
pub const STEAMNETWORKINGSOCKETS_INTERFACE_VERSION: &core::ffi::CStr =
    c"\x53\x74\x65\x61\x6d\x4e\x65\x74\x77\x6f\x72\x6b\x69\x6e\x67\x53\x6f\x63\x6b\x65\x74\x73\x30\x31\x32";
pub const STEAMNETWORKINGUTILS_INTERFACE_VERSION: &core::ffi::CStr =
    c"\x53\x74\x65\x61\x6d\x4e\x65\x74\x77\x6f\x72\x6b\x69\x6e\x67\x55\x74\x69\x6c\x73\x30\x30\x34";
pub const STEAMUGC_INTERFACE_VERSION: &core::ffi::CStr =
    c"\x53\x54\x45\x41\x4d\x55\x47\x43\x5f\x49\x4e\x54\x45\x52\x46\x41\x43\x45\x5f\x56\x45\x52\x53\x49\x4f\x4e\x30\x32\x31";
pub const STEAMUTILS_INTERFACE_VERSION: &core::ffi::CStr = c"\x53\x74\x65\x61\x6d\x55\x74\x69\x6c\x73\x30\x31\x30";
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
pub const ScriptDeducer_HSCRIPT_FIELD_TYPE: u32 = 31;
pub const ScriptDeducer_ScriptVariant_t_FIELD_TYPE: u32 = 32;
pub const ScriptDeducer_Vector_FIELD_TYPE: u32 = 3;
pub const ScriptDeducer_bool_FIELD_TYPE: u32 = 6;
pub const ScriptDeducer_char_FIELD_TYPE: u32 = 8;
pub const ScriptDeducer_char_ptr_FIELD_TYPE: u32 = 30;
pub const ScriptDeducer_const_Vector_ref_FIELD_TYPE: u32 = 3;
pub const ScriptDeducer_const_char_ptr_FIELD_TYPE: u32 = 30;
pub const ScriptDeducer_float32_FIELD_TYPE: u32 = 1;
pub const ScriptDeducer_int32_FIELD_TYPE: u32 = 5;
pub const ScriptDeducer_void_FIELD_TYPE: u32 = 0;
pub const ScriptErrorLevel_t_SCRIPT_LEVEL_ERROR: u32 = 1;
pub const ScriptErrorLevel_t_SCRIPT_LEVEL_WARNING: u32 = 0;
pub const ScriptFuncBindingFlags_t_SF_MEMBER_FUNC: u32 = 1;
pub const ScriptLanguage_t_SL_DEFAULT: u32 = 1;
pub const ScriptLanguage_t_SL_LUA: u32 = 1;
pub const ScriptLanguage_t_SL_NONE: u32 = 0;
pub const ScriptLanguage_t_SL_NOP: u32 = 2;
pub const ScriptStatus_t_SCRIPT_DONE: i32 = 0;
pub const ScriptStatus_t_SCRIPT_ERROR: i32 = -1;
pub const ScriptStatus_t_SCRIPT_RUNNING: i32 = 1;
pub const SearchPathAdd_t_PATH_ADD_TO_HEAD: u32 = 0;
pub const SearchPathAdd_t_PATH_ADD_TO_TAIL: u32 = 1;
pub const SearchPathAdd_t_PATH_ADD_TO_TAIL_ATINDEX: u32 = 2;
pub const SearchPathPriority_t_SEARCH_PATH_PRIORITY_DEFAULT: u32 = 0;
pub const SearchPathPriority_t_SEARCH_PATH_PRIORITY_LOOSE_FILES: u32 = 1;
pub const SearchPathPriority_t_SEARCH_PATH_PRIORITY_VPK: u32 = 2;
pub const SetUserItemVoteResult_t_k_iCallback: u32 = 3408;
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
pub const SoundFlags_t_SOUND_FLAGS_NONE: u16 = 0;
pub const SoundFlags_t_SOUND_FLAG_ALLIES_ONLY: u16 = 64;
pub const SoundFlags_t_SOUND_FLAG_COMBINE_ONLY: u16 = 2;
pub const SoundFlags_t_SOUND_FLAG_DANGER_APPROACH: u16 = 32;
pub const SoundFlags_t_SOUND_FLAG_EXCLUDE_COMBINE: u16 = 16;
pub const SoundFlags_t_SOUND_FLAG_EXPLOSION: u16 = 8;
pub const SoundFlags_t_SOUND_FLAG_GUNFIRE: u16 = 1;
pub const SoundFlags_t_SOUND_FLAG_PANIC_NPCS: u16 = 128;
pub const SoundFlags_t_SOUND_FLAG_REACT_TO_SOURCE: u16 = 4;
pub const SoundFlags_t_SOUND_FLAG_SQUAD_ONLY: u16 = 256;
pub const SpawnGroupState_t_SPAWN_GROUP_ALLOCATED: u32 = 0;
pub const SpawnGroupState_t_SPAWN_GROUP_ENTITIES_ALLOCATED: u32 = 2;
pub const SpawnGroupState_t_SPAWN_GROUP_ENTITIES_SPAWNED: u32 = 8;
pub const SpawnGroupState_t_SPAWN_GROUP_ENTITY_PRECACHE_END: u32 = 6;
pub const SpawnGroupState_t_SPAWN_GROUP_ENTITY_PRECACHE_START: u32 = 5;
pub const SpawnGroupState_t_SPAWN_GROUP_GAMESYSTEMS_PRECACHE_END: u32 = 4;
pub const SpawnGroupState_t_SPAWN_GROUP_GAMESYSTEMS_PRECACHE_START: u32 = 3;
pub const SpawnGroupState_t_SPAWN_GROUP_READY_TO_SPAWN_ENTITIES: u32 = 7;
pub const SpawnGroupState_t_SPAWN_GROUP_WORLD_LOADED: u32 = 1;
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
pub const StartPlaytimeTrackingResult_t_k_iCallback: u32 = 3410;
pub const SteamAPICallCompleted_t_k_iCallback: u32 = 703;
pub const SteamInventoryDefinitionUpdate_t_k_iCallback: u32 = 4702;
pub const SteamInventoryEligiblePromoItemDefIDs_t_k_iCallback: u32 = 4703;
pub const SteamInventoryFullUpdate_t_k_iCallback: u32 = 4701;
pub const SteamInventoryRequestPricesResult_t_k_iCallback: u32 = 4705;
pub const SteamInventoryResultReady_t_k_iCallback: u32 = 4700;
pub const SteamInventoryStartPurchaseResult_t_k_iCallback: u32 = 4704;
pub const SteamNetAuthenticationStatus_t_k_iCallback: u32 = 1222;
pub const SteamNetConnectionStatusChangedCallback_t_k_iCallback: u32 = 1221;
pub const SteamNetworkingFakeIPResult_t_k_iCallback: u32 = 1223;
pub const SteamNetworkingFakeIPResult_t_k_nMaxReturnPorts: u32 = 8;
pub const SteamNetworkingIPAddr_k_cchMaxString: u32 = 48;
pub const SteamNetworkingIdentity_k_cbMaxGenericBytes: u32 = 32;
pub const SteamNetworkingIdentity_k_cchMaxGenericString: u32 = 32;
pub const SteamNetworkingIdentity_k_cchMaxString: u32 = 128;
pub const SteamNetworkingIdentity_k_cchMaxXboxPairwiseID: u32 = 33;
pub const SteamNetworkingMessagesSessionFailed_t_k_iCallback: u32 = 1252;
pub const SteamNetworkingMessagesSessionRequest_t_k_iCallback: u32 = 1251;
pub const SteamRelayNetworkStatus_t_k_iCallback: u32 = 1281;
pub const SteamServerConnectFailure_t_k_iCallback: u32 = 102;
pub const SteamServersConnected_t_k_iCallback: u32 = 101;
pub const SteamServersDisconnected_t_k_iCallback: u32 = 103;
pub const SteamShutdown_t_k_iCallback: u32 = 704;
pub const SteamUGCQueryCompleted_t_k_iCallback: u32 = 3401;
pub const SteamUGCRequestUGCDetailsResult_t_k_iCallback: u32 = 3402;
pub const StopPlaytimeTrackingResult_t_k_iCallback: u32 = 3411;
pub const SubmitItemUpdateResult_t_k_iCallback: u32 = 3404;
pub const USE_OFF: u32 = 0;
pub const USE_ON: u32 = 1;
pub const USE_SET: u32 = 2;
pub const USE_TOGGLE: u32 = 3;
pub const UTL_INVAL_SYMBOL_LARGE: u32 = 4294967295;
pub const UserFavoriteItemsListChanged_t_k_iCallback: u32 = 3407;
pub const UserSubscribedItemsListChanged_t_k_iCallback: u32 = 3418;
pub const ValidateAuthTicketResponse_t_k_iCallback: u32 = 143;
pub const WorkshopEULAStatus_t_k_iCallback: u32 = 3420;
pub const base_vector_t_IsUtlVector: u32 = 1;
pub const k_HSteamListenSocket_Invalid: u32 = 0;
pub const k_HSteamNetConnection_Invalid: u32 = 0;
pub const k_HSteamNetPollGroup_Invalid: u32 = 0;
pub const k_SteamInventoryResultInvalid: i32 = -1;
pub const k_SteamInventoryUpdateHandleInvalid: u64 = 18446744073709551615;
pub const k_SteamItemInstanceIDInvalid: u64 = 18446744073709551615;
pub const k_cbSteamNetworkingSocketsFakeUDPPortMaxMessageSize: i32 = 4096;
pub const k_cbSteamNetworkingSocketsFakeUDPPortRecommendedMTU: i32 = 1200;
pub const k_cchSteamNetworkingMaxConnectionAppName: i32 = 32;
pub const k_cchSteamNetworkingMaxConnectionCloseReason: i32 = 128;
pub const k_cchSteamNetworkingMaxConnectionDescription: i32 = 128;
pub const k_nSteamNetworkingConfig_P2P_Transport_ICE_Enable_All: i32 = 2147483647;
pub const k_nSteamNetworkingConfig_P2P_Transport_ICE_Enable_Default: i32 = -1;
pub const k_nSteamNetworkingConfig_P2P_Transport_ICE_Enable_Disable: i32 = 0;
pub const k_nSteamNetworkingConfig_P2P_Transport_ICE_Enable_Private: i32 = 2;
pub const k_nSteamNetworkingConfig_P2P_Transport_ICE_Enable_Public: i32 = 4;
pub const k_nSteamNetworkingConfig_P2P_Transport_ICE_Enable_Relay: i32 = 1;
pub const k_nSteamNetworkingPing_Failed: i32 = -1;
pub const k_nSteamNetworkingPing_Unknown: i32 = -2;
pub const k_nSteamNetworkingSend_AutoRestartBrokenSession: i32 = 32;
pub const k_nSteamNetworkingSend_NoDelay: i32 = 4;
pub const k_nSteamNetworkingSend_NoNagle: i32 = 1;
pub const k_nSteamNetworkingSend_Reliable: i32 = 8;
pub const k_nSteamNetworkingSend_ReliableNoNagle: i32 = 9;
pub const k_nSteamNetworkingSend_Unreliable: i32 = 0;
pub const k_nSteamNetworkingSend_UnreliableNoDelay: i32 = 5;
pub const k_nSteamNetworkingSend_UnreliableNoNagle: i32 = 1;
pub const k_nSteamNetworkingSend_UseCurrentThread: i32 = 16;
pub const k_uAPICallInvalid: u64 = 0;
pub const server_state_t_SS_Active: i32 = 3;
pub const server_state_t_SS_Dead: i32 = 0;
pub const server_state_t_SS_Loading: i32 = 2;
pub const server_state_t_SS_Paused: i32 = 4;
pub const server_state_t_SS_WaitingForGameSessionManifest: i32 = 1;
pub const soundlevel_t_SNDLVL_100dB: u32 = 100;
pub const soundlevel_t_SNDLVL_105dB: u32 = 105;
pub const soundlevel_t_SNDLVL_110dB: u32 = 110;
pub const soundlevel_t_SNDLVL_120dB: u32 = 120;
pub const soundlevel_t_SNDLVL_130dB: u32 = 130;
pub const soundlevel_t_SNDLVL_140dB: u32 = 140;
pub const soundlevel_t_SNDLVL_150dB: u32 = 150;
pub const soundlevel_t_SNDLVL_180dB: u32 = 180;
pub const soundlevel_t_SNDLVL_20dB: u32 = 20;
pub const soundlevel_t_SNDLVL_25dB: u32 = 25;
pub const soundlevel_t_SNDLVL_30dB: u32 = 30;
pub const soundlevel_t_SNDLVL_35dB: u32 = 35;
pub const soundlevel_t_SNDLVL_40dB: u32 = 40;
pub const soundlevel_t_SNDLVL_45dB: u32 = 45;
pub const soundlevel_t_SNDLVL_50dB: u32 = 50;
pub const soundlevel_t_SNDLVL_55dB: u32 = 55;
pub const soundlevel_t_SNDLVL_60dB: u32 = 60;
pub const soundlevel_t_SNDLVL_65dB: u32 = 65;
pub const soundlevel_t_SNDLVL_70dB: u32 = 70;
pub const soundlevel_t_SNDLVL_75dB: u32 = 75;
pub const soundlevel_t_SNDLVL_80dB: u32 = 80;
pub const soundlevel_t_SNDLVL_85dB: u32 = 85;
pub const soundlevel_t_SNDLVL_90dB: u32 = 90;
pub const soundlevel_t_SNDLVL_95dB: u32 = 95;
pub const soundlevel_t_SNDLVL_GUNFIRE: u32 = 140;
pub const soundlevel_t_SNDLVL_IDLE: u32 = 60;
pub const soundlevel_t_SNDLVL_NONE: u32 = 0;
pub const soundlevel_t_SNDLVL_NORM: u32 = 75;
pub const soundlevel_t_SNDLVL_STATIC: u32 = 66;
pub const soundlevel_t_SNDLVL_TALKING: u32 = 80;
