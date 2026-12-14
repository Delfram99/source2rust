// Unit tests for the private core and its public SDK/ABI contract.
mod cache {
    use crate::admin::*;
    use source2rust_abi::ADMIN_FLAG_ROOT;

    const KICK: u32 = 1 << 2;
    const BAN: u32 = 1 << 3;

    fn player(slot: i32, id: u64) {
        connect(slot, false);
        assert!(set_player_admin(slot, id, false));
    }

    #[test]
    fn shared_admin_records_and_temporary_assignments() {
        shutdown();
        let shared = create_admin("operator");
        player(0, shared);
        player(1, shared);
        assert!(set_admin_flags(shared, KICK, false));
        assert_eq!(player_flags(0, true), KICK);
        assert_eq!(player_flags(1, true), KICK);

        disconnect(0);
        assert_eq!(player_flags(1, true), KICK);
        assert!(remove_admin(shared));
        assert_eq!(get_player_admin(1), 0);

        assert!(set_player_flags(1, BAN));

        let temporary = get_player_admin(1);
        assert_ne!(temporary, 0);
        assert_eq!(player_flags(1, false), 0);
        assert!(set_player_admin(1, temporary, true)); // Same assignment must not delete the record.
        assert_eq!(player_flags(1, true), BAN);

        disconnect(1);
        assert!(!remove_admin(temporary));
        assert!(!set_player_admin(1, shared, false));
    }

    #[test]
    fn identity_binding_normalization_and_verified_authentication() {
        shutdown();
        let id = create_admin("operator");
        assert!(bind_identity(id, "steam", "STEAM_1:1:123"));
        assert_eq!(find_admin("steam", "[U:1:247]"), id);
        assert_eq!(find_admin("steam", "76561197960265975"), id);
        assert!(!bind_identity(create_admin("duplicate"), "steam", "[U:1:247]"));
        assert_eq!(find_admin("steam", "STEAM_1:0:0"), 0);
        assert_eq!(find_admin("steam", "76561197960265975junk"), 0);
        assert_eq!(find_admin("steam", "STEAM_1:1:4294967295"), 0);

        connect(1, false);
        assert!(!recheck_player(1));
        authenticate(1, 76561197960265975);
        assert_eq!(get_player_admin(1), id);

        disconnect(1);
        connect(1, true);
        authenticate(1, 76561197960265975);
        assert_eq!(get_player_admin(1), 0);

        assert!(create_auth_method("external"));
        assert!(bind_identity(id, "external", "account"));
        assert!(remove_admin(id));
        assert_eq!(find_admin("external", "account"), 0);
        assert_eq!(find_admin("steam", "[U:1:247]"), 0);
    }

    #[test]
    fn passwords_require_provider_verification() {
        shutdown();
        let id = create_admin("protected");
        assert!(bind_identity(id, "steam", "[U:1:123]"));
        assert!(set_admin_password(id, Some("password")));

        connect(0, false);
        authenticate(0, 76561197960265851);
        assert_eq!(get_player_admin(0), 0);
        assert!(set_admin_password(id, Some("")));
        assert!(admin_password(id).is_null());
        assert!(recheck_player(0));
        assert_eq!(get_player_admin(0), id);
    }

    #[test]
    fn groups_copy_inherited_flags_and_immunity_like_sourcemod() {
        shutdown();
        let group = create_group("moderators");
        assert_eq!(create_group("moderators"), 0);
        assert_eq!(find_group("Moderators"), 0);
        assert!(change_group_flags(group, KICK, true));
        assert_eq!(set_group_immunity(group, 20), 0);

        let id = create_admin("operator");
        assert!(set_admin_flags(id, BAN, false));
        assert_eq!(set_admin_immunity(id, 5), 0);
        assert!(inherit_group(id, group));
        assert!(!inherit_group(id, group));
        assert_eq!(admin_flags(id, false), BAN);
        assert_eq!(admin_flags(id, true), BAN | KICK);
        assert_eq!(admin_immunity(id), 20);
        assert_eq!(admin_group_count(id), 1);
        assert_eq!(admin_group(id, 0), group);
        assert_eq!(admin_group(id, 1), 0);
        assert!(change_group_flags(group, ADMIN_FLAG_ROOT, true));
        set_group_immunity(group, 100);
        assert_eq!(admin_flags(id, true), BAN | KICK);
        assert_eq!(admin_immunity(id), 20);
        assert!(change_admin_flags(id, KICK, false));
        assert_eq!(admin_flags(id, true), BAN);
        assert!(set_admin_flags(id, ADMIN_FLAG_ROOT, true));
        assert_eq!(admin_flags(id, false), BAN);
        assert!(set_admin_flags(id, KICK, false));
        assert_eq!(admin_flags(id, true), KICK);
    }

    #[test]
    fn command_group_overrides_match_only_the_registered_group() {
        shutdown();
        let moderators = create_group("moderators");
        let id = create_admin("operator");
        player(0, id);
        assert!(inherit_group(id, moderators));

        assert!(set_group_override(moderators, "tools", 2, true));
        assert!(check_access(0, "kick", Some("tools"), KICK));
        assert!(!check_access(0, "tools", Some("other"), KICK));
        assert!(!check_access(0, "tools", None, KICK));

        assert!(set_admin_flags(id, KICK, false));
        assert!(set_group_override(moderators, "tools", 2, false));
        assert!(!check_access(0, "kick", Some("tools"), KICK));
        assert!(check_access(0, "tools", Some("other"), KICK));
    }

    #[test]
    fn command_overrides_follow_sourcemod_precedence() {
        shutdown();
        let first = create_group("first");
        let second = create_group("second");
        let id = create_admin("operator");
        player(0, id);
        assert!(inherit_group(id, first));
        assert!(inherit_group(id, second));
        assert!(!check_access(0, "kick", Some("tools"), KICK));
        assert!(set_override("tools", 2, 0));
        assert!(check_access(0, "kick", Some("tools"), KICK));
        assert!(set_override("kick", 1, BAN));
        assert!(!check_access(0, "kick", Some("tools"), KICK));
        assert!(set_group_override(first, "tools", 2, false));
        assert!(set_group_override(first, "kick", 1, true));
        assert!(check_access(0, "kick", Some("tools"), KICK));
        assert!(set_group_override(first, "kick", 1, false));
        assert!(set_group_override(second, "kick", 1, true));
        assert!(!check_access(0, "kick", Some("tools"), KICK));
        assert!(set_admin_flags(id, ADMIN_FLAG_ROOT, false));
        assert!(check_access(0, "kick", Some("tools"), KICK));
        assert!(check_access(-1, "kick", Some("tools"), KICK));
        assert!(!check_access(99, "kick", Some("tools"), KICK));
        assert!(set_override("kick", 1, 0));
        assert!(check_access(99, "kick", Some("tools"), KICK)); // Public commands bypass group rules.
        assert_eq!(get_override("Kick", 1), None); // Override names are case-sensitive.
        assert!(unset_override("kick", 1));
        assert_eq!(get_override("kick", 1), None);
    }

    #[test]
    fn targeting_modes_root_and_group_immunity() {
        shutdown();
        let source = create_admin("source");
        let target = create_admin("target");
        assert!(!can_admin_target(0, target));
        assert!(can_admin_target(source, 0));

        for mode in 0..4 {
            assert!(set_immunity_mode(mode));

            for (a, b) in [(0, 0), (0, 1), (1, 0), (2, 2), (2, 3), (3, 2)] {
                set_admin_immunity(source, a);
                set_admin_immunity(target, b);
                let expected = match mode {
                    0 => true,
                    1 => a >= b,
                    2 => a > b,
                    _ => (a == 0 && b == 0) || a > b,
                };
                assert_eq!(can_admin_target(source, target), expected, "mode={mode}, source={a}, target={b}");
                assert!(can_admin_target(source, source));
            }
        }
        assert!(!set_immunity_mode(4));

        let source_group = create_group("source");
        let target_group = create_group("target");
        inherit_group(source, source_group);
        inherit_group(target, target_group);
        assert!(add_group_immunity(target_group, source_group));
        assert!(add_group_immunity(target_group, source_group));
        assert_eq!(group_immunity_count(target_group), 1);
        set_immunity_mode(0);
        assert!(!can_admin_target(source, target));
        set_admin_flags(source, ADMIN_FLAG_ROOT, false);
        assert!(can_admin_target(source, target));
        assert!(!can_admin_target(source, u64::MAX));
        assert!(can_target(-1, 99));
        player(0, source);
        assert!(!can_target(0, 99));
    }

    #[test]
    fn clearing_parts_invalidates_ids_and_keeps_other_caches() {
        shutdown();
        let id = create_admin("old");
        let group = create_group("group");
        bind_identity(id, "steam", "[U:1:123]");
        player(0, id);
        set_override("kick", 1, KICK);
        assert!(clear_cache(2));
        assert_eq!(get_player_admin(0), 0);
        assert_eq!(find_admin("steam", "[U:1:123]"), 0);
        assert_eq!(find_group("group"), group);
        assert_eq!(get_override("kick", 1), Some(KICK));

        let next = create_admin("new");
        assert_ne!(next, id);
        assert!(!set_player_admin(0, id, false));
        assert!(clear_cache(1));
        assert_eq!(find_group("group"), 0);
        assert!(clear_cache(0));
        assert_eq!(get_override("kick", 1), None);
        assert!(!clear_cache(3));
    }

    #[test]
    fn flag_letters_use_prefix_parsing_and_can_be_remapped() {
        shutdown();
        assert_eq!(read_flags("cz"), (KICK | ADMIN_FLAG_ROOT, 2));
        assert_eq!(read_flags("c?z"), (KICK, 1));
        assert_eq!(read_flags(""), (0, 0));
        assert_eq!(find_flag(b'z'), 14);
        assert_eq!(flag_char(14), b'z');
        assert!(set_flag_char(2, b'u'));
        assert_eq!(find_flag(b'c'), -1);
        assert_eq!(read_flags("uz"), (KICK | ADMIN_FLAG_ROOT, 2));
        assert!(!set_flag_char(21, b'a'));
        assert!(!set_flag_char(2, b'A'));

        let id = create_admin("invalid flags");
        assert!(!set_admin_flags(id, 1 << 31, true));
    }
}

mod api {
    use crate::exports::admin::*;
    use crate::{admin, dispatch::listener_dispatch};
    use source2rust_abi::*;
    use source2rust_runtime::panic_guard;
    use source2rust_sdk::admin::{self as sdk, AccessMode, AdminFlag, AdminFlags, AdminId, GroupId, OverrideRule, OverrideType};
    use std::cell::RefCell;
    use std::ffi::c_void;
    use std::ffi::{CStr, c_char};
    use std::sync::LazyLock;

    thread_local! {
        static REBUILDS: RefCell<Vec<RSAdminCachePart>> = const { RefCell::new(Vec::new()) };
    }

    unsafe extern "C" fn check_access(slot: i32, name: *const c_char, flags: u32, _: bool) -> bool {
        unsafe { rs_admin_check_access(slot, name, std::ptr::null(), flags) }
    }

    unsafe extern "C" fn log(_: u32, _: *const c_char) {}

    unsafe extern "C" fn interface(name: *const c_char, _: i32) -> *const c_void {
        let name = unsafe { CStr::from_ptr(name) }.to_bytes();
        if name == b"RSAdminApi" {
            static API: RSAdminApi = RSAdminApi {
                create_admin: Some(rs_admin_create_admin),
                remove_admin: Some(rs_admin_remove_admin),
                create_auth_method: Some(rs_admin_create_auth_method),
                bind_identity: Some(rs_admin_bind_identity),
                find_admin: Some(rs_admin_find_admin),
                admin_name: Some(rs_admin_admin_name),
                admin_password: Some(rs_admin_admin_password),
                set_admin_password: Some(rs_admin_set_admin_password),
                admin_flags: Some(rs_admin_admin_flags),
                set_admin_flags: Some(rs_admin_set_admin_flags),
                change_admin_flags: Some(rs_admin_change_admin_flags),
                admin_immunity: Some(rs_admin_admin_immunity),
                set_admin_immunity: Some(rs_admin_set_admin_immunity),
                inherit_group: Some(rs_admin_inherit_group),
                admin_group_count: Some(rs_admin_admin_group_count),
                admin_group: Some(rs_admin_admin_group),
                create_group: Some(rs_admin_create_group),
                find_group: Some(rs_admin_find_group),
                group_name: Some(rs_admin_group_name),
                group_flags: Some(rs_admin_group_flags),
                change_group_flags: Some(rs_admin_change_group_flags),
                group_immunity: Some(rs_admin_group_immunity),
                set_group_immunity: Some(rs_admin_set_group_immunity),
                add_group_immunity: Some(rs_admin_add_group_immunity),
                group_immunity_count: Some(rs_admin_group_immunity_count),
                group_immunity_at: Some(rs_admin_group_immunity_at),
                set_group_override: Some(rs_admin_set_group_override),
                group_override: Some(rs_admin_group_override),
                set_override: Some(rs_admin_set_override),
                get_override: Some(rs_admin_get_override),
                unset_override: Some(rs_admin_unset_override),
                get_player_admin: Some(rs_admin_get_player_admin),
                set_player_admin: Some(rs_admin_set_player_admin),
                player_flags: Some(rs_admin_player_flags),
                set_player_flags: Some(rs_admin_set_player_flags),
                change_player_flags: Some(rs_admin_change_player_flags),
                recheck_player: Some(rs_admin_recheck_player),
                recheck_players: Some(rs_admin_recheck_players),
                dump_cache: Some(rs_admin_dump_cache),
                immunity_mode: Some(rs_admin_immunity_mode),
                set_immunity_mode: Some(rs_admin_set_immunity_mode),
                set_flag_char: Some(rs_admin_set_flag_char),
                find_flag: Some(rs_admin_find_flag),
                flag_char: Some(rs_admin_flag_char),
                read_flags: Some(rs_admin_read_flags),
                check_access: Some(check_access),
                can_admin_target: Some(rs_admin_can_admin_target),
                can_target: Some(rs_admin_can_target),
            };
            return std::ptr::from_ref(&API).cast();
        }

        if name == b"RSListenerApi" {
            static API: RSListenerApi = RSListenerApi {
                register_listener_with_priority: None,
                unregister_listener: None,
            };
            return std::ptr::from_ref(&API).cast();
        }

        macro_rules! tables {
            ($($api:ident),*) => { $(if name == stringify!($api).as_bytes() {
                static API: LazyLock<$api> = LazyLock::new($api::default);
                return std::ptr::from_ref(&*API).cast();
            })* };
        }

        tables!(
            RSPlayerApi,
            RSSchemaApi,
            RSEventApi,
            RSCommandApi,
            RSConsoleApi,
            RSLogApi,
            RSGameDataApi,
            RSInterfaceApi,
            RSNativeFunctionApi,
            RSTypedHookApi,
            RSTimerApi,
            RSConVarApi,
            RSEntityApi,
            RSTransmitApi,
            RSUserMessageApi,
            RSEngineApi,
            RSKeyValuesApi,
            RSCustomHudApi,
            RSTraceApi,
            RSNavMeshApi,
            RSTranslationApi
        );

        std::ptr::null()
    }

    unsafe extern "C" fn provider(part: RSAdminCachePart) {
        panic_guard::catch_or_default("test provider", || {
            assert_eq!(crate::plugins::active_plugin(), 555);
            REBUILDS.with_borrow_mut(|events| events.push(part));
            match part {
                RSAdminCachePart::Overrides => sdk::set_override("permission", OverrideType::Command, AdminFlags::KICK),
                RSAdminCachePart::Groups => {
                    let group = GroupId::create("moderators").unwrap();
                    group.add_flags(AdminFlags::KICK);
                    group.set_immunity(10);
                }
                RSAdminCachePart::Admins => {
                    let admin = AdminId::create("operator");
                    assert!(admin.bind_identity("steam", "[U:1:123]"));
                    assert!(admin.inherit_group(GroupId::find("moderators").unwrap()));
                }
            }
        });
    }

    #[test]
    fn sdk_ffi_and_rebuild_forward_share_the_core_cache() {
        admin::shutdown();
        let host = RSHostApi {
            version: API_VERSION as i32,
            get_interface: interface,
            log,
        };
        assert!(unsafe { source2rust_host::init_host(&host) });

        admin::connect(1, false);
        admin::authenticate(1, 76561197960265851);
        {
            let mut listeners = listener_dispatch::LISTENER_DISPATCHER.write().unwrap();
            assert!(listeners.register(LISTENER_ON_REBUILD_ADMIN_CACHE, provider as *const () as usize, 0, 555));
        }

        // The native host requests the first rebuild at map startup or on a late load.
        let server = tempfile::tempdir().unwrap();
        crate::plugins::prepare(&host, server.path(), false).unwrap();
        assert!(crate::exports::rs_core_activate_plugins());
        assert!(REBUILDS.with_borrow(Vec::is_empty));

        rs_admin_rebuild_cache();
        REBUILDS.with_borrow(|parts| {
            assert_eq!(
                parts,
                &[RSAdminCachePart::Overrides, RSAdminCachePart::Groups, RSAdminCachePart::Admins]
            )
        });
        let id = AdminId::find("steam", "STEAM_1:1:61").unwrap();
        assert_eq!(admin::player_flags(1, true), AdminFlags::KICK.bits());
        assert_eq!(id.name().as_deref(), Some("operator"));
        assert_eq!(id.flags(AccessMode::Effective), AdminFlags::KICK);
        assert_eq!(id.flags(AccessMode::Real), AdminFlags::empty());
        assert_eq!(id.immunity(), 10);

        let junior = AdminId::create("junior");
        assert!(id.can_target(Some(junior)));
        assert!(!junior.can_target(Some(id)));
        assert!(junior.can_target(None));

        // Custom permissions do not belong to the default (empty) command group.
        sdk::set_override("", OverrideType::CommandGroup, AdminFlags::empty());
        assert!(!source2rust_host::admin::check_access(1, "custom_permission", AdminFlags::BAN.bits(), true).unwrap());
        assert!(unsafe { rs_admin_check_access(1, c"registered".as_ptr(), c"".as_ptr(), AdminFlags::BAN.bits()) });
        sdk::set_override("custom_permission", OverrideType::Command, AdminFlags::KICK);
        assert!(source2rust_host::admin::check_access(1, "custom_permission", AdminFlags::BAN.bits(), true).unwrap());
        sdk::unset_override("custom_permission", OverrideType::Command);
        assert!(!source2rust_host::admin::check_access(1, "custom_permission", AdminFlags::BAN.bits(), true).unwrap());
        sdk::unset_override("", OverrideType::CommandGroup);
        assert!(!unsafe { rs_admin_check_access(1, c"registered".as_ptr(), c"".as_ptr(), AdminFlags::BAN.bits()) });
        assert!(admin::check_access(1, "permission", None, 0));

        let group = id.group(0).unwrap();
        assert_eq!(group.name().as_deref(), Some("moderators"));
        group.set_override("permission", OverrideType::Command, OverrideRule::Deny);
        assert_eq!(group.get_override("permission", OverrideType::Command), Some(OverrideRule::Deny));
        assert!(!admin::check_access(1, "permission", None, 0));
        id.set_flag(AdminFlag::Root, true);
        assert!(id.has_flag(AdminFlag::Ban, AccessMode::Effective));
        assert!(!id.has_flag(AdminFlag::Ban, AccessMode::Real));
        assert!(admin::check_access(1, "permission", None, 0));
        id.set_password(Some("secret"));
        assert_eq!(id.password().as_deref(), Some("secret"));
        id.set_password(None);
        assert_eq!(id.password(), None);
        assert_eq!(sdk::read_flags_with_length("cz?"), (AdminFlags::KICK | AdminFlags::ROOT, 2));
        sdk::dump_cache(RSAdminCachePart::Admins, false);
        assert_eq!(id.name(), None);
        assert_eq!(admin::get_player_admin(1), 0);

        listener_dispatch::clear_plugin(555);
        assert_eq!(GroupId::find("moderators"), Some(group));
        rs_admin_rebuild_cache(); // Unloaded providers must never be invoked again.
        assert_eq!(GroupId::find("moderators"), None);
        REBUILDS.with_borrow(|parts| assert_eq!(parts.len(), 3));
        assert_eq!(crate::plugins::active_plugin(), 0);

        assert!(crate::plugins::try_unload());
        admin::shutdown();
        source2rust_host::clear_host();
    }
}
