use super::*;

const TARGET: &str = if cfg!(windows) {
    "x86_64-pc-windows-msvc"
} else {
    "x86_64-unknown-linux-gnu"
};

#[test]
fn shared_provider_id_tracks_nested_native_sources() -> Result<()> {
    let workspace = tempfile::tempdir()?;
    let root = workspace.path();
    let native = root.join("extensions/sdk-cs2/native");
    let header = native.join("adapters/fixture.hpp");
    let stock_table = native.join("generated/linux.inc");
    for path in [
        &header,
        &stock_table,
        &root.join("generated/sdk_abi.hpp"),
        &root.join("generated/rust_abi.hpp"),
        &root.join("generated/rust_abi_layout.inl"),
        &root.join("crates/source2rust-mm/build_config.json"),
    ] {
        fs::create_dir_all(path.parent().unwrap())?;
        fs::write(path, "original\n")?;
    }

    let id = || provider::shared_id(root, root, "plugin operations", "revision", &[]);
    let original = id()?;
    fs::write(&stock_table, "updated bundled operations\n")?;
    fs::write(&header, "original\r\n")?;
    assert_eq!(id()?, original);

    fs::write(&header, "updated adapter body\n")?;
    assert_ne!(id()?, original);
    Ok(())
}

fn fixture_args(extra: &[&str]) -> Vec<String> {
    let mut args = vec!["-x".into(), "c++".into(), "-std=c++20".into()];
    if let Some(resource) = clang_resource_directory() {
        args.push(format!("-resource-dir={}", resource.display()));
    }
    args.extend(extra.iter().map(|arg| (*arg).to_owned()));
    args
}

fn field_accessor_names(index: &Index<'_>, directory: &Path) -> Result<()> {
    let fixture = r#"
        struct Vector { float x, y, z; };
        struct HandleTag {};
        struct Handler { int value; };
        using HBody = HandleTag*;
        enum RayType { Line, Sphere };
        struct Fields {
            bool m_bVisible;
            float m_flFraction, m_fWeight, m_flower;
            int m_nCount, m_iIndex, m_bMask, m_fFlags;
            unsigned m_unBits;
            RayType m_eRayType;
            void* m_pEnt;
            void** m_ppItems;
            const char* m_pszName;
            HBody m_hBody;
            HBody m_pHandle;
            Handler m_hCallback;
            Vector m_vHitPoint;
            int m_nIds[2];
            static int m_nTotal;
            float m_flValue;
            int m_nValue, m_nMFlValue;
            int m_nLimit, m_nSetLimit;
            int m_nType, m_nSelf, m_nAsPtr;
            int m_nReadFunction;
            int GetCount() const { return m_nCount; }
            virtual int Read() const { return 0; }
        };
    "#;
    let input = directory.join("field-names.cpp");
    let unit = index
        .parser(&input)
        .arguments(&fixture_args(&[]))
        .unsaved(&[Unsaved::new(&input, fixture)])
        .parse()?;
    check_diagnostics(&unit)?;
    let config: Config = serde_json::from_value(serde_json::json!({
        "headers": [], "types": ["Fields"], "virtual_hooks": true,
        "ergonomic": {"method_names": {"Fields_m_bVisible_set": "write_visible"}}
    }))?;
    let mut model = model::extract(unit.get_entity(), &config)?;
    let api = ergonomic::generate(&model)?;

    for name in [
        "visible",
        "write_visible",
        "fraction",
        "set_fraction",
        "weight",
        "flower",
        "index",
        "b_mask",
        "f_flags",
        "bits",
        "ray_type",
        "ent",
        "items",
        "name",
        "body",
        "handle",
        "h_callback",
        "h_callback_mut",
        "hit_point",
        "hit_point_mut",
        "ids",
        "ids_mut",
        "total",
        "r#type",
        "set_type",
        "count",
        "m_n_count",
        "set_m_n_count",
        "m_fl_value",
        "set_m_fl_value",
        "m_n_value",
        "m_n_m_fl_value",
        "m_n_limit",
        "m_n_set_limit",
        "m_n_self",
        "m_n_as_ptr",
        "m_n_read_function",
    ] {
        assert!(api.snapshot.contains_key(&format!("Fields::{name}")), "missing accessor {name}");
    }

    assert!(api.code.contains("#[doc(alias = \"m_flFraction\")]"));
    assert!(api.code.contains("pub unsafe fn fraction("));
    assert!(api.snapshot.contains_key("Fields (const)::fraction"));

    model.functions.reverse();
    assert_eq!(
        api.snapshot,
        ergonomic::generate(&model)?.snapshot,
        "naming must not depend on traversal order"
    );

    let contracts = emit::contracts(&model, TARGET)?;
    let (normalized, cpp) = emit::generate(&model, fixture, TARGET)?;
    model.field_names.clear();
    let (original, original_cpp) = emit::generate(&model, fixture, TARGET)?;

    assert_eq!(contracts, emit::contracts(&model, TARGET)?);
    assert_eq!(cpp, original_cpp);
    assert_eq!(normalized.public_api, original.public_api);

    let config = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../rustfmt.toml");
    let normalized: BTreeMap<_, _> = normalized.files("test", "test", "cs2", &config)?.into_iter().collect();

    for (file, contents) in original.files("test", "test", "cs2", &config)? {
        if !file.ends_with("/api.rs") {
            assert_eq!(normalized[&file], contents, "field normalization changed {file}");
        }
    }

    Ok(())
}

fn enum_constant_modules(index: &Index<'_>, directory: &Path) -> Result<()> {
    let fixture = r#"
        enum HitGroup_t : int { HITGROUP_INVALID = -1, HITGROUP_HEAD = 1, HITGROUP_ALIAS = 1 };
        enum class HitboxShapeType_t : unsigned char { HITBOX_SHAPE_HULL = 0, HITBOX_SHAPE_CAPSULE = 255 };
        enum class Flags : unsigned long long { FLAGS_LOW = 1, FLAGS_HIGH = 0x8000000000000000ULL };
        enum class Case { Case_Value = 1, VALUE = 2, Value = 3 };
        enum class Merge { A = 1, A_ = 1 };
        enum class Mode_t { FIRST }; enum class Mode { SECOND };
        enum class type { ITEM }; enum class Self { ITEM }; enum class Types { ITEM };
        namespace one { enum class Mode { ITEM }; }
        namespace two { enum class Mode { ITEM }; }
        enum { ANONYMOUS_VALUE = 7 };
    "#;
    let input = directory.join("enum-names.cpp");
    let parse = |source: &str| {
        index
            .parser(&input)
            .arguments(&fixture_args(&[]))
            .unsaved(&[Unsaved::new(&input, source)])
            .parse()
    };
    let unit = parse(fixture)?;
    check_diagnostics(&unit)?;
    let config: Config = serde_json::from_value(serde_json::json!({
        "headers": [], "types": [], "enum_headers": ["enum-names.cpp"]
    }))?;
    let mut model = model::extract(unit.get_entity(), &config)?;
    let api = ergonomic::generate(&model)?;

    assert_eq!(api.snapshot["const hit_group::INVALID"], "i32 = -1");
    assert_eq!(api.snapshot["const hit_group::HEAD"], "i32 = 1");
    assert_eq!(api.snapshot["const hit_group::ALIAS"], "i32 = 1");
    assert_eq!(api.snapshot["const hitbox_shape_type::CAPSULE"], "u8 = 255");
    assert_eq!(api.snapshot["const flags::HIGH"], "u64 = 9223372036854775808");
    assert!(model.constants.contains_key("ANONYMOUS_VALUE"));
    assert!(!api.code.contains("ANONYMOUS_VALUE"));

    for name in [
        "case::Case_Case_Value",
        "case::Case_VALUE",
        "case::Case_Value",
        "mode::SECOND",
        "mode_t::FIRST",
        "r#type::ITEM",
        "self_enum::ITEM",
        "types_enum::ITEM",
        "one_mode::ITEM",
        "two_mode::ITEM",
    ] {
        assert!(api.snapshot.contains_key(&format!("const {name}")), "missing constant {name}");
    }

    assert!(api.code.contains("/// C++: `HitGroup_t::HITGROUP_HEAD`."));
    assert_eq!(api.code.matches("pub const Merge_A:").count(), 1);
    assert!(api.code.contains("/// C++: `Merge::A`."));
    assert!(api.code.contains("/// C++: `Merge::A_`."));

    let contracts = emit::contracts(&model, TARGET)?;
    let (normalized, cpp) = emit::generate(&model, fixture, TARGET)?;
    model.enum_values.clear();
    let (original, original_cpp) = emit::generate(&model, fixture, TARGET)?;

    assert_eq!(contracts, emit::contracts(&model, TARGET)?);
    assert_eq!(cpp, original_cpp);
    assert_eq!(normalized.public_api, original.public_api);

    let rustfmt = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../rustfmt.toml");
    let normalized: BTreeMap<_, _> = normalized.files("test", "test", "cs2", &rustfmt)?.into_iter().collect();

    for (file, contents) in original.files("test", "test", "cs2", &rustfmt)? {
        if !file.ends_with("/api.rs") {
            assert_eq!(normalized[&file], contents, "enum modules changed {file}");
        }
    }

    let harness = directory.join("enum-harness.rs");
    fs::write(
        &harness,
        format!(
            r#"
#![allow(dead_code, unused_imports, non_upper_case_globals)]
mod types {{}}
mod api {{
{}
}}
fn main() {{
    assert_eq!(api::hit_group::HEAD, api::hit_group::ALIAS);
    let value: i32 = api::hit_group::INVALID;
    assert_eq!(value, -1);
    assert_eq!(api::hitbox_shape_type::CAPSULE, u8::MAX);
    let flags: u64 = api::flags::LOW | api::flags::HIGH;
    assert_eq!(flags, (1u64 << 63) | 1);
    let unknown: i32 = 123456;
    assert!(matches!(unknown, api::hit_group::HEAD | api::hit_group::INVALID) == false);
}}
"#,
            api.code
        ),
    )?;
    let executable = directory.join(if cfg!(windows) { "enum-harness.exe" } else { "enum-harness" });
    successful(
        Command::new("rustc")
            .args(["--edition=2024", "--crate-name=enum_fixture"])
            .arg(harness)
            .arg("-o")
            .arg(&executable),
    )?;
    successful(&mut Command::new(executable))?;

    let collision = parse("enum class FooBar { FIRST }; enum class Foo_Bar { SECOND };")?;
    let mut model = model::extract(collision.get_entity(), &config)?;
    assert!(
        ergonomic::generate(&model)
            .unwrap_err()
            .to_string()
            .contains("enum module collision")
    );
    model.ergonomic.enum_modules.insert("FooBar".into(), "first_mode".into());

    assert!(ergonomic::generate(&model)?.snapshot.contains_key("const first_mode::FIRST"));
    model.ergonomic.enum_modules.insert("FooBar".into(), "types".into());

    assert!(
        ergonomic::generate(&model)
            .unwrap_err()
            .to_string()
            .contains("enum module collision")
    );
    model.ergonomic.enum_modules.insert("Missing".into(), "missing".into());

    assert!(
        ergonomic::generate(&model)
            .unwrap_err()
            .to_string()
            .contains("unknown ergonomic enum")
    );
    Ok(())
}

#[test]
fn game_selection() -> Result<()> {
    let config: Config = serde_json::from_str(r#"{"headers": [], "types": []}"#)?;
    assert_eq!(config.game, "cs2");
    config.validate_game()?;

    for game in ["deadlock", "dota2", "cs2,deadlock", ""] {
        let config: Config = serde_json::from_value(serde_json::json!({"headers": [], "types": [], "game": game}))?;
        assert!(config.validate_game().is_err());
    }

    Ok(())
}

#[test]
fn native_hooks_preserve_dispatch_and_cleanup() -> Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let directory = tempfile::tempdir()?;
    let executable = directory
        .path()
        .join(if cfg!(windows) { "native-hooks.exe" } else { "native-hooks" });
    let compiler = cc::Build::new()
        .cpp(true)
        .target(TARGET)
        .host(TARGET)
        .opt_level(0)
        .cargo_metadata(false)
        .include(root.join("extensions/sdk-cs2/native"))
        .include(root.join("crates/source2rust-mm/cpp/core"))
        .include(root.join("external/metamod-source/third_party/khook/include"))
        .get_compiler();
    let mut command = compiler.to_command();
    command.current_dir(directory.path());
    let source = root.join("tools/generate-sdk/tests/native_hooks.cpp");
    if compiler.is_like_msvc() {
        command
            .args(["/nologo", "/std:c++20", "/EHsc", "/MD"])
            .arg(source)
            .arg(format!("/Fe:{}", executable.display()));
    } else {
        command.args(["-std=c++20", "-pthread"]).arg(source).arg("-o").arg(&executable);
    }
    successful(&mut command)?;
    successful(&mut Command::new(executable))
}

#[test]
fn configured_sdk_libraries_select_only_target_files_in_link_order() -> Result<()> {
    let sdk = tempfile::tempdir()?;
    let sdk = sdk.path();
    let linux = sdk.join("lib/linux64");
    let windows = sdk.join("lib/public/win64");
    fs::create_dir_all(linux.join("release"))?;
    fs::create_dir_all(&windows)?;
    fs::write(windows.join("steam_api64.lib"), [])?;
    fs::write(linux.join("libsteam_api.so.1.2"), [])?;
    fs::write(linux.join("release/libextra.a"), [])?;

    let config: libraries::SdkLibraries = serde_json::from_value(serde_json::json!({
        "linux": ["release/libextra.a", "libsteam_api.so.1.2"],
        "windows": ["steam_api64.lib"]
    }))?;

    assert_eq!(config.resolve(sdk, "windows")?, [windows.join("steam_api64.lib")]);
    assert_eq!(
        config.resolve(sdk, "linux")?,
        [linux.join("release/libextra.a"), linux.join("libsteam_api.so.1.2")]
    );
    assert!(libraries::SdkLibraries::default().resolve(sdk, "linux")?.is_empty());
    assert!(serde_json::from_str::<libraries::SdkLibraries>(r#"{"linx":[]}"#).is_err());

    let one = |name: &str| serde_json::from_value::<libraries::SdkLibraries>(serde_json::json!({"linux": [name]})).unwrap();
    for name in [
        "../outside.so",
        "release/../libsteam_api.so.1.2",
        "/etc/x.so",
        "C:/x.so",
        "sub\\x.so",
        "-lsteam_api",
        "x\n.so",
        "x.lib",
        "missing.so",
    ] {
        assert!(one(name).resolve(sdk, "linux").is_err(), "{name:?}");
    }

    fs::write(linux.join("release/libsteam_api.so.1.2"), [])?;
    assert!(
        one("release/libsteam_api.so.1.2")
            .resolve(sdk, "linux")
            .unwrap_err()
            .to_string()
            .contains("ambiguous")
    );
    #[cfg(unix)]
    {
        fs::write(sdk.join("outside.so"), [])?;
        std::os::unix::fs::symlink(sdk.join("outside.so"), linux.join("escape.so"))?;
        assert!(one("escape.so").resolve(sdk, "linux").unwrap_err().to_string().contains("outside"));
    }
    Ok(())
}

const FIXTURE: &str = r#"
#define DEMO_HIGH (1ull << 63)
#define DEMO_TEXT "quoted\"\n"
#define DEMO_CALL(x) (x)
#define DEMO_NUL "a\0b"

namespace source2rust::sdk_adapters { inline int Probe_Read(int value) { return value; } }
inline int Read(int n) { return n; }
inline int slot = 1;
namespace other {
#define DEMO_EXPORT extern "C++"
DEMO_EXPORT { inline int Read(int n) { return n + 10; } inline int slot = 2; }
}
namespace demo {
inline int Read(int n) { return n + 20; }
template<class T> struct Deducer;
template<> struct Deducer<int> { enum { Kind = 1 }; };
template<> struct Deducer<double> { enum { Kind = 2 }; };
template<> struct Deducer<int*> { enum { Kind = 3 }; };
inline int slot = 3;
using Pair = int[2];
inline int Buffers(const Pair input, int output[], int rows[][2], Pair& fixed) {
    output[1] = input[0]; rows[0][1] = fixed[0]; return input[1];
}
inline int CallBuffer(int callback(const int[2]), const Pair& value) { return callback(value); }
inline constexpr bool Enabled = true;
inline constexpr float NegativeZero = -0.0f;
inline constexpr double Fraction = 0.125;
inline constexpr unsigned long NativeLong = 42;
inline constexpr int Negative = -7;
extern "C++" { enum { Anonymous = 31 }; }
inline int destroyed = 0;
inline int living = 0;
struct Lifetime {
    int value;
    Lifetime(int v) : value(v) { if (v < 0) throw 1; ++living; }
    Lifetime(const Lifetime& other) : value(other.value) { if (value == 13) throw 2; ++living; }
    ~Lifetime() { --living; }
};
struct Implicit {
    Lifetime member;
    Implicit(int v) : member(v) {}
};
template<class T> struct ImplicitBox {
    Lifetime member;
    T value;
    ImplicitBox(T v) : member(v), value(v) {}
};
struct PrivateDestructor {
    PrivateDestructor() {}
private:
    ~PrivateDestructor() {}
};
inline Implicit MakeImplicit(int value) { return Implicit(value); }
inline Implicit CopyImplicit(Implicit value) { return Implicit(value.member.value); }
enum class Mode : unsigned short { First = 3, Second = 9 };
struct Value { int value; };
inline int movable_constructed = 0;
struct Movable {
    int value;
    int* pointer;
    Movable(int v) : value(v), pointer(nullptr) { ++movable_constructed; }
    int Read() const { return pointer ? *pointer : value; }
};
inline Movable MakeMovable(int value) { return Movable(value); }
template<class T> struct Shadow { int Value() const; };
template<class T> int Shadow<T>::Value() const { return 1; }
struct Left { int left = 5; virtual int ReadLeft() const { return left; } virtual ~Left() {} };
struct Right { int right = 7; virtual int ReadRight() const { return right; } virtual ~Right() {} };
struct Object : Left, Right {
private:
    struct Hidden { int value = 43; };
public:
    Hidden public_field;
    struct { int value; } anonymous_field;
    int value;
    Mode mode = Mode::First;
    int values[3] = {1, 2, 3};
    Object(int v) : value(v) {}
    Object(const Object&) = delete;
    ~Object() { ++destroyed; }
    int Add(int v) const { return value + v; }
    double Add(double v) const { return value + v; }
    int& Ref() { return value; }
    const int& Ref() const { return value; }
    Object Make(int v) const { return Object(v); }
    int Fail() { throw 42; }
    int Callback(int (*callback)(int)) { return callback(value); }
    int ByValue(const Value v) { return v.value; }
    Value ValueResult(int v) { return Value{v}; }
    int Unlinked();
    int Linked();
private:
    int hidden = 0;
};
inline Object* global = nullptr;
extern "C" { inline wchar_t Wide(wchar_t v) { return v; } }
inline int Overload(int v) { return v + 1; }
inline double Overload(double v) { return v + 0.5; }
inline void Variadic(int, ...) {}
inline int NeedsService() { return 1; }
inline void AlsoNeedsService() {}
template<class T> struct Box {
    T value;
    Box(T v) : value(v) {}
    Box(const Box&) = delete;
    ~Box() {}
    T Read() const { return value; }
    template<class U> void Write(U v) { value = v; }
};
}
using IntBox = demo::Box<int>;
using OwnedIntBox = demo::ImplicitBox<int>;
static_assert(sizeof(IntBox) > 0);
static_assert(sizeof(OwnedIntBox) > 0);
namespace demo {
inline void WriteIntBox(IntBox* self, int value) { self->Write(value); }
inline int HiddenValue(const Object* self) { return self->public_field.value; }
template<class T> struct NestedTemplate { T value; };
template<class T> using DeepTemplate = NestedTemplate<NestedTemplate<NestedTemplate<NestedTemplate<NestedTemplate<T>>>>>;
inline DeepTemplate<int>* ReadNestedInt() { return nullptr; }
inline DeepTemplate<double>* ReadNestedDouble() { return nullptr; }
}
"#;

#[test]
fn generated_bridge_round_trip() -> Result<()> {
    let clang = Clang::new()?;
    #[cfg(windows)]
    std::mem::forget(clang_sys::get_library());
    let index = Index::new(&clang, false, false);
    let directory = tempfile::tempdir()?;
    field_accessor_names(&index, directory.path())?;
    enum_constant_modules(&index, directory.path())?;
    abi_lifecycle(&index, directory.path())?;
    general_adapters(&index, directory.path())?;
    extended_adapters(&index, directory.path())?;
    manual_subscriptions(&index, directory.path())?;
    let input = directory.path().join("fixture-input.cpp");
    let mut config: Config = serde_json::from_value(serde_json::json!({
        "requirements": {
            "demo::NeedsService": ["absent_service"],
            "demo_NeedsService": ["other_service"],
            "demo::AlsoNeedsService": ["other_service", "absent_service", "absent_service"]
        },
        "headers": [], "types": ["demo::Object", "demo::Implicit", "demo::PrivateDestructor", "demo::Value", "demo::Movable"],
        "aliases": {"IntBox": "demo::Box<int>", "OwnedIntBox": "demo::ImplicitBox<int>"},
        "functions": ["source2rust::sdk_adapters::Probe_Read", "Read", "other::Read", "demo::Read", "demo::Buffers", "demo::CallBuffer", "demo::Wide", "demo::Overload", "demo::Variadic", "demo::NeedsService", "demo::AlsoNeedsService", "demo::HiddenValue", "demo::MakeImplicit", "demo::CopyImplicit", "demo::MakeMovable", "demo::ReadNestedInt", "demo::ReadNestedDouble"],
        "globals": ["slot", "other::slot", "demo::slot", "demo::destroyed", "demo::living", "demo::global", "demo::movable_constructed"],
        "ergonomic": {"inline_values": ["demo::Movable"]},
        "enum_headers": ["fixture-input.cpp"],
        "constants": ["DEMO_HIGH", "DEMO_TEXT", "demo::Enabled", "demo::NegativeZero", "demo::Fraction", "demo::NativeLong", "demo::Negative"],
        "linked": ["demo::Object::Linked"],
        "adapters": {"demo::Box<int>::Write": ["demo::WriteIntBox"]}
    }))?;
    let parse = |source: &str| {
        index
            .parser(&input)
            .arguments(&fixture_args(&[]))
            .detailed_preprocessing_record(true)
            .unsaved(&[Unsaved::new(&input, source)])
            .parse()
    };
    let unit = parse(FIXTURE)?;
    check_diagnostics(&unit)?;
    let probes = format!(
        "{}{}",
        model::constant_probes(unit.get_entity(), &mut config)?,
        model::template_probes(unit.get_entity(), &config)?
    );
    let unit = parse(&format!("{FIXTURE}\n{probes}"))?;
    check_diagnostics(&unit)?;
    let probes = format!("{probes}{}", model::constant_bytes(unit.get_entity(), &config)?);
    let unit = parse(&format!("{FIXTURE}\n{probes}"))?;
    check_diagnostics(&unit)?;
    let mut model = model::extract(unit.get_entity(), &config)?;
    let ownership = parse(&format!("{FIXTURE}\n{probes}\n{}", crate::ergonomic::ownership_probes(&model)))?;
    check_diagnostics(&ownership)?;
    crate::ergonomic::read_ownership(&mut model, ownership.get_entity())?;
    let contracts = emit::contracts(&model, TARGET)?;
    check_frozen_contracts("operations", &contracts)?;
    let layout = ergonomic::generate(&model)?;
    let ergonomic_snapshot = &layout.snapshot;
    let overloaded_adapter = parse(&format!(
        "{FIXTURE}\n{probes}\nnamespace demo {{ inline void WriteIntBox(IntBox* self, short value) {{ self->Write(value); }} }}"
    ))?;
    check_diagnostics(&overloaded_adapter)?;
    let adapted = model::extract(overloaded_adapter.get_entity(), &config)?;
    let adapters = adapted
        .functions
        .iter()
        .filter(|function| function.name.starts_with("demo_WriteIntBox_"));
    assert_eq!(adapters.clone().count(), 2);

    for function in adapters {
        assert_eq!(adapted.native_origins[&function.name], ["demo::Box<int>::Write"]);
    }

    let nested_names = ergonomic_snapshot
        .keys()
        .filter(|name| name.starts_with("type DemoNestedTemplate"))
        .collect::<Vec<_>>();

    assert_eq!(nested_names.len(), 2);
    assert!(nested_names.iter().any(|name| name.ends_with("Int")));
    assert!(nested_names.iter().any(|name| name.ends_with("Double")));
    model
        .ergonomic
        .method_names
        .insert("demo_Object_Fail".into(), "try_operation".into());
    let renamed = ergonomic::generate(&model)?;

    assert!(renamed.code.contains("pub unsafe fn try_operation("));
    assert_ne!(ergonomic_snapshot, &renamed.snapshot);
    assert_eq!(contracts, emit::contracts(&model, TARGET)?);
    model.ergonomic.method_names.insert("demo_Object_Fail".into(), "type".into());

    assert!(ergonomic::generate(&model)?.code.contains("pub unsafe fn r#type("));
    model.ergonomic.method_names.insert("demo_Object_Fail".into(), "from_raw".into());

    assert!(ergonomic::generate(&model).unwrap_err().to_string().contains("collision"));
    model.ergonomic.method_names.clear();
    model.ergonomic.method_names.insert("demo_Object_Add*".into(), "add_value".into());

    assert!(
        ergonomic::generate(&model)
            .unwrap_err()
            .to_string()
            .contains("matches multiple declarations")
    );
    model.ergonomic.method_names.clear();
    model.ergonomic.type_names.insert("demo_Object".into(), "type".into());

    assert!(ergonomic::generate(&model).unwrap_err().to_string().contains("keyword"));
    model.ergonomic.type_names.insert("demo_Object".into(), "A".repeat(121));

    assert!(ergonomic::generate(&model).unwrap_err().to_string().contains("too long"));
    model.ergonomic.type_names.clear();
    model
        .ergonomic
        .type_names
        .insert("demo_PrivateDestr*".into(), "PrivateObject".into());

    assert!(ergonomic::generate(&model)?.snapshot.contains_key("type PrivateObject"));
    model
        .ergonomic
        .type_names
        .insert("demo_PrivateDestructor".into(), "PrivateObject".into());

    assert!(ergonomic::generate(&model).unwrap_err().to_string().contains("multiple"));
    model.ergonomic.type_names.clear();
    let relocated = directory.path().join("relocated/fixture-input.cpp");
    let relocated_unit = index
        .parser(&relocated)
        .arguments(&fixture_args(&[]))
        .unsaved(&[Unsaved::new(&relocated, format!("{FIXTURE}\n{probes}"))])
        .parse()?;
    check_diagnostics(&relocated_unit)?;
    let mut relocated_model = model::extract(relocated_unit.get_entity(), &config)?;
    relocated_model.destruction = model.destruction.clone();
    relocated_model.movable = model.movable.clone();

    assert_eq!(emit::contracts(&model, TARGET)?, emit::contracts(&relocated_model, TARGET)?);
    assert_eq!(
        model
            .functions
            .iter()
            .find(|f| f.name == "demo_Wide")
            .unwrap()
            .result
            .as_ref()
            .unwrap()
            .rust,
        if cfg!(windows) { "u16" } else { "i32" }
    );
    assert_eq!(model.constants["DEMO_HIGH"], ("u64".into(), "9223372036854775808".into()));
    assert_eq!(model.constants["demo_Enabled"], ("bool".into(), "true".into()));
    assert_eq!(model.constants["demo_NegativeZero"].1, "f32::from_bits(2147483648)");
    assert_eq!(model.constants["demo_NativeLong"].0, "core::ffi::c_ulong");
    assert_eq!(model.constants["demo_Anonymous"].1, "31");
    assert_eq!(model.constants["demo_Deducer_int_Kind"].1, "1");
    assert_eq!(model.constants["demo_Deducer_double_Kind"].1, "2");
    assert_eq!(model.constants["demo_Deducer_int_ptr_Kind"].1, "3");
    assert!(model.constants["DEMO_TEXT"].1.contains("\\x22\\x0a"));

    for (source, names) in [
        (
            "inline constexpr char clash_Value[] = \"first\"; namespace clash { inline constexpr char Value[] = \"second\"; }",
            vec!["clash_Value", "clash::Value"],
        ),
        (
            "enum class Clash { Value = 7 }; inline constexpr char Clash_Value[] = \"text\";",
            vec!["Clash_Value"],
        ),
        (
            "enum class Clash_Value { Item = 1 }; namespace Clash { enum class Value { Item = 2 }; }",
            vec![],
        ),
    ] {
        let mut collision: Config = serde_json::from_value(serde_json::json!({
            "headers": [], "types": [], "enum_headers": ["fixture-input.cpp"], "constants": names,
        }))?;
        let result = (|| -> Result<()> {
            let unit = parse(source)?;
            check_diagnostics(&unit)?;
            let probes = model::constant_probes(unit.get_entity(), &mut collision)?;
            let unit = parse(&format!("{source}\n{probes}"))?;
            check_diagnostics(&unit)?;
            let bytes = model::constant_bytes(unit.get_entity(), &collision)?;
            let unit = parse(&format!("{source}\n{probes}\n{bytes}"))?;
            check_diagnostics(&unit)?;
            model::extract(unit.get_entity(), &collision).map(|_| ())
        })();
        assert!(result.is_err_and(|e| e.to_string().contains("constant name collision")));
    }

    for (name, expected) in [
        ("DEMO_CALL", "function-like"),
        ("MISSING_CONSTANT", "matched nothing"),
        ("DEMO_NUL", "interior nul"),
    ] {
        let mut bad: Config = serde_json::from_value(serde_json::json!({"headers": [], "types": [], "constants": [name]}))?;
        let result = model::constant_probes(unit.get_entity(), &mut bad).and_then(|probes| {
            let unit = parse(&format!("{FIXTURE}\n{probes}"))?;
            check_diagnostics(&unit)?;
            let bytes = model::constant_bytes(unit.get_entity(), &bad)?;
            let unit = parse(&format!("{FIXTURE}\n{probes}\n{bytes}"))?;
            model::extract(unit.get_entity(), &bad).map(|_| ())
        });
        assert!(result.unwrap_err().to_string().contains(expected));
    }

    let nested = model
        .types
        .keys()
        .filter(|name| name.starts_with("demo_NestedTemplate"))
        .collect::<Vec<_>>();

    assert_eq!(nested.len(), 2);
    assert!(nested.iter().all(|name| name.len() <= 121));

    let report = |model: &model::Model| -> Result<String> {
        let api = ergonomic::generate(model)?;
        Ok(serde_json::json!({
            "declarations": model.coverage,
            "public_api": model.public_api(&api.raw),
            "operation_contracts": {},
            "ergonomic_api": {},
        })
        .to_string())
    };
    let original_report = report(&model)?;

    assert!(!coverage_changes(&original_report, &original_report)?.breaking);
    assert!(model.public_api(&layout.raw)["fn demo_object::make"].ends_with("*mut types::demo_Object) -> ()"));

    let changed_fixture = FIXTURE
        .replace("int values[3] = {1, 2, 3};", "long long values[4] = {1, 2, 3, 4};")
        .replace("First = 3", "First = 4");
    let changed_unit = parse(&format!("{changed_fixture}\n{probes}"))?;
    check_diagnostics(&changed_unit)?;
    let changed = model::extract(changed_unit.get_entity(), &config)?;
    let changes = coverage_changes(&original_report, &report(&changed)?)?;
    assert!(changes.breaking);

    for name in ["fn demo_object::values_mut:", "type demo_Object:", "const demo_Mode_First:"] {
        assert!(
            changes.messages.iter().any(|message| message.contains(name)),
            "missing change: {name}"
        );
    }

    let incomplete = serde_json::json!({"declarations": model.coverage}).to_string();
    assert!(coverage_changes(&incomplete, &original_report).is_err());
    assert!(coverage_changes(&original_report, &incomplete).is_err());

    let coverage = serde_json::to_value(&model.coverage)?.to_string();
    assert!(coverage.contains("deleted C++ function"));
    assert!(coverage.contains("adapted"));
    assert!(coverage.contains("out-of-line implementation"));
    assert!(coverage.contains("variadic function"));
    assert!(model.functions.iter().any(|f| f.name == "demo_Implicit_destroy"));
    assert!(model.functions.iter().any(|f| f.name == "OwnedIntBox_destroy"));
    assert!(!model.functions.iter().any(|f| f.name == "demo_PrivateDestructor_destroy"));

    let excluded: Config = serde_json::from_value(serde_json::json!({
        "headers": [], "types": ["demo::Implicit"],
        "globals": ["slot", "other::slot", "demo::global", "demo::destroyed"],
        "exclude": {"demo::Implicit::~Implicit": "explicit exclusion", "slot": "all slots", "demo::global": "qualified exclusion"}
    }))?;
    let excluded = model::extract(unit.get_entity(), &excluded)?;

    assert!(!excluded.functions.iter().any(|f| f.name == "demo_Implicit_destroy"));
    assert!(
        !excluded
            .functions
            .iter()
            .any(|f| matches!(f.name.as_str(), "slot_get" | "other_slot_get" | "demo_global_get"))
    );
    assert!(excluded.functions.iter().any(|f| f.name == "demo_destroyed_get"));
    assert!(serde_json::to_value(&excluded.coverage)?.to_string().contains("explicit exclusion"));
    assert!(
        !model
            .functions
            .iter()
            .any(|f| f.name.contains("hidden") || f.name.contains("Unlinked"))
    );
    assert_eq!(model.functions.iter().filter(|f| f.name.starts_with("demo_Overload_")).count(), 2);
    assert_eq!(
        model.functions.iter().filter(|f| f.name.starts_with("IntBox_construct_")).count(),
        1
    );

    for target in ["demo::MissingAdapter", "demo::Variadic"] {
        let invalid: Config = serde_json::from_value(serde_json::json!({
            "headers": [], "types": [],
            "adapters": {"demo::Box<int>::Write": [target]}
        }))?;
        assert!(model::extract(unit.get_entity(), &invalid).is_err());
    }

    let (rust, cpp) = emit::generate(&model, FIXTURE, TARGET)?;
    assert_eq!(model.requirements["demo_NeedsService"], model.requirements["demo_AlsoNeedsService"]);
    assert_eq!(
        cpp.matches(r#"return Available("absent_service") && Available("other_service");"#)
            .count(),
        1
    );
    let format_config = directory.path().join("rustfmt.toml");
    fs::write(&format_config, "hard_tabs = true\n")?;

    let generated = directory.path().join("generated");
    for (path, contents) in rust.files(std::env::consts::OS, "test", "cs2", &format_config)? {
        let path = generated.join(path);
        fs::create_dir_all(path.parent().unwrap())?;
        fs::write(path, contents)?;
    }

    let raw = fs::read_to_string(generated.join(std::env::consts::OS).join("raw.rs"))?;
    assert!(
        raw.lines().any(|line| line.starts_with("\tpub unsafe fn ")),
        "expected the supplied rustfmt configuration"
    );

    let bridge = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../extensions/sdk-cs2/native/bridge.hpp");
    let cpp = format!(
        "#include \"{}\"\n{cpp}\nnamespace source2rust::raw_sdk {{ bool Available(const char*) noexcept {{ return false; }} }}\nint demo::Object::Linked() {{ return 19; }}\n#ifdef _WIN32\n#define EXPORT __declspec(dllexport)\n#else\n#define EXPORT\n#endif\nextern \"C\" EXPORT const void* fixture_interface(const char* name) {{ return source2rust::raw_sdk::GetInterface(name); }}\nextern \"C\" EXPORT bool fixture_dispatching() {{ return source2rust::raw_sdk::Dispatching(); }}\n",
        bridge.display().to_string().replace('\\', "/")
    );
    let cpp_path = directory.path().join("fixture.cpp");
    fs::write(
        &cpp_path,
        format!("{cpp}\nnamespace source2rust::raw_sdk {{ thread_local unsigned call_depth = 0; }}\n"),
    )?;
    let compiler = cc::Build::new()
        .cpp(true)
        .target(TARGET)
        .host(TARGET)
        .opt_level(0)
        .cargo_metadata(false)
        .get_compiler();
    let mut command = compiler.to_command();
    command.current_dir(directory.path());
    if compiler.is_like_msvc() {
        command.args(["/nologo", "/std:c++20", "/EHsc", "/MD", "/LD"]).arg(&cpp_path).args([
            "/link",
            "/OUT:fixture.dll",
            "/IMPLIB:fixture.lib",
        ]);
    } else {
        command
            .args(["-std=c++20", "-shared", "-fPIC"])
            .arg(&cpp_path)
            .args(["-o", "libfixture.so"]);
    }
    successful(&mut command)?;

    let harness = r#"
use std::mem::MaybeUninit;
extern crate self as source2rust_host;
pub type ApiError = std::io::Error;
pub fn host_epoch() -> u64 { 0 }
pub fn query_host_interface(name: &core::ffi::CStr) -> Result<Option<core::ptr::NonNull<core::ffi::c_void>>, ()> {
    Ok(core::ptr::NonNull::new(unsafe { fixture_interface(name.as_ptr()) }))
}

unsafe extern "C" {
    fn fixture_interface(name: *const core::ffi::c_char) -> *mut core::ffi::c_void;
    fn fixture_dispatching() -> bool;
}
unsafe extern "C" fn callback(value: i32) -> i32 {
    assert!(unsafe { fixture_dispatching() });
    let sdk = Sdk::connect().unwrap();
    assert_eq!(unsafe { raw::demo::overload_with_i32(&sdk, value).unwrap() }, value + 1);
    assert!(unsafe { fixture_dispatching() });
    value * 2
}
#[unsafe(no_mangle)]
pub extern "C" fn run_sdk_client(updated: bool, missing_destructor: bool) -> bool {
    std::panic::catch_unwind(|| check_sdk(updated, missing_destructor)).is_ok()
}
fn check_sdk(updated: bool, missing_destructor: bool) { unsafe {
    assert!(fixture_interface(c"RS.Sdk.cs2.Api002".as_ptr()).is_null());
    assert!(fixture_interface(c"RS.Sdk.deadlock.Api001".as_ptr()).is_null());
    assert!(fixture_interface(c"RS.Sdk.dota2.Api001".as_ptr()).is_null());
    assert_eq!(SDK_GAME, "cs2");
    assert!(!fixture_dispatching());
    let sdk = Sdk::connect().unwrap();
    assert!(matches!(sdk.check("demo::needs_service"), Err(CallError::Unavailable { reason: UnavailableReason::MissingService, .. })));
    assert!(matches!(raw::demo::needs_service(&sdk), Err(CallError::Unavailable { reason: UnavailableReason::MissingService, .. })));
    assert!(matches!(raw::demo::also_needs_service(&sdk), Err(CallError::Unavailable { reason: UnavailableReason::MissingService, .. })));
    if updated && !missing_destructor {
        assert!(matches!(sdk.check("probe::read"), Err(CallError::Unavailable {
            operation: "probe::read", reason: UnavailableReason::IncompatibleAbi,
        })));
    } else {
        assert_eq!(raw::probe::read(&sdk, 17).unwrap(), 17);
    }
    if missing_destructor {
        assert!(matches!(api::DemoImplicit::new(&sdk, 1), Err(CallError::Unavailable { .. })));
        assert_eq!(raw::demo::living(&sdk).unwrap(), 0);
        return;
    }
    if updated {
        assert!(matches!(api::DemoMovable::new(&sdk, 5), Err(CallError::Unavailable { reason: UnavailableReason::IncompatibleAbi, .. })));
        assert!(matches!(api::demo::make_movable(&sdk, 5), Err(CallError::Unavailable { reason: UnavailableReason::IncompatibleAbi, .. })));
        assert_eq!(raw::demo::movable_constructed(&sdk).unwrap(), 0);
    } else {
        let value = api::DemoMovable::new(&sdk, 5).unwrap();
        let moved = [value];
        assert_eq!(moved[0].read().unwrap(), 5);
        assert_eq!(api::demo::make_movable(&sdk, 7).unwrap().read().unwrap(), 7);
        assert_eq!(raw::demo::movable_constructed(&sdk).unwrap(), 2);
    }
    let mut object = Box::pin(MaybeUninit::<types::demo_Object>::uninit());
    let pointer = object.as_mut().get_unchecked_mut().as_mut_ptr();
    raw::demo_object::new(&sdk, 11, pointer).unwrap();
    assert_eq!(raw::demo_object::value(&sdk, pointer).unwrap(), 11);
    let field = raw::demo_object::public_field_mut(&sdk, pointer).unwrap();
    assert!(!field.is_null());
    assert_eq!(field.cast_const(), raw::demo_object::public_field(&sdk, pointer).unwrap());
    assert_eq!(core::mem::size_of::<types::demo_Object_public_field_type>(), 4);
    assert_eq!(raw::demo::hidden_value(&sdk, pointer).unwrap(), 43);
    let input = [7, 9];
    let mut output = [0, 0];
    let mut rows = [[0, 0]];
    let mut fixed = [13, 0];
    assert_eq!(raw::demo::buffers(&sdk, input.as_ptr(), output.as_mut_ptr(), rows.as_mut_ptr(), &mut fixed).unwrap(), 9);
    assert_eq!(output, [0, 7]);
    assert_eq!(rows, [[0, 13]]);
    unsafe extern "C" fn read_pair(ptr: *const i32) -> i32 { unsafe { *ptr.add(1) } }
    assert_eq!(raw::demo::call_buffer(&sdk, Some(read_pair), &input).unwrap(), 9);
    assert_eq!(raw::functions::read(&sdk, 5).unwrap(), 5);
    assert_eq!(raw::other::read(&sdk, 5).unwrap(), 15);
    assert_eq!(raw::functions::slot(&sdk).unwrap(), 1);
    assert_eq!(raw::other::slot(&sdk).unwrap(), 2);
    if updated {
        assert!(matches!(raw::demo::read(&sdk, 5), Err(CallError::Unavailable { reason: UnavailableReason::MissingOperation, .. })));
        assert!(raw::demo::slot(&sdk).is_err());
        assert!(raw::demo::set_slot(&sdk, 19).is_err());
    } else {
        assert_eq!(raw::demo::read(&sdk, 5).unwrap(), 25);
        assert_eq!(raw::demo::slot(&sdk).unwrap(), 3);
        raw::demo::set_slot(&sdk, 19).unwrap();
    }
    assert_eq!(raw::functions::slot(&sdk).unwrap(), 1);
    assert_eq!(raw::other::slot(&sdk).unwrap(), 2);
    raw::demo_object::set_value(&sdk, pointer, 12).unwrap();
    assert_eq!(raw::demo_object::add_with_i32(&sdk, pointer, 5).unwrap(), 17);
    assert_eq!(raw::demo_object::add_with_f64(&sdk, pointer, 0.5).unwrap(), 12.5);
    *raw::demo_object::ref_mut(&sdk, pointer).unwrap() = 16;
    assert_eq!(*raw::demo_object::r#ref(&sdk, pointer).unwrap(), 16);
    let left = raw::demo_object::as_demo_left_mut(&sdk, pointer).unwrap();
    let right = raw::demo_object::as_demo_right_mut(&sdk, pointer).unwrap();
    assert_ne!(left.cast::<u8>(), right.cast::<u8>());
    assert_eq!(raw::demo_left::read_left(&sdk, left).unwrap(), 5);
    assert_eq!(raw::demo_right::read_right(&sdk, right).unwrap(), 7);
    if updated {
        assert!(matches!(raw::demo_object::mode(&sdk, pointer), Err(CallError::Unavailable { reason: UnavailableReason::IncompatibleAbi, .. })));
        assert!(matches!(raw::demo_object::set_mode(&sdk, pointer, 9), Err(CallError::Unavailable { reason: UnavailableReason::IncompatibleAbi, .. })));
    } else {
        assert_eq!(raw::demo_object::mode(&sdk, pointer).unwrap(), 3);
        raw::demo_object::set_mode(&sdk, pointer, 9).unwrap();
        assert_eq!(raw::demo_object::mode(&sdk, pointer).unwrap(), 9);
    }
    let values = raw::demo_object::values_mut(&sdk, pointer).unwrap();
    (*values)[1] = 23;
    assert_eq!((*raw::demo_object::values(&sdk, pointer).unwrap())[1], 23);
    if updated {
        assert!(matches!(raw::demo_object::callback(&sdk, pointer, Some(callback)), Err(CallError::Unavailable { reason: UnavailableReason::IncompatibleAbi, .. })));
    } else {
        assert_eq!(raw::demo_object::callback(&sdk, pointer, Some(callback)).unwrap(), 32);
    }
    let mut value = Box::pin(MaybeUninit::<types::demo_Value>::uninit());
    let value_pointer = value.as_mut().get_unchecked_mut().as_mut_ptr();
    if updated {
        std::ptr::write_bytes(value_pointer.cast::<u8>(), 0xa5, std::mem::size_of::<types::demo_Value>());
        assert!(matches!(raw::demo_object::value_result(&sdk, pointer, 73, value_pointer), Err(CallError::Unavailable { reason: UnavailableReason::IncompatibleAbi, .. })));
        assert!(std::slice::from_raw_parts(value_pointer.cast::<u8>(), std::mem::size_of::<types::demo_Value>()).iter().all(|b| *b == 0xa5));
        assert!(matches!(raw::demo_object::by_value(&sdk, pointer, value_pointer), Err(CallError::Unavailable { reason: UnavailableReason::IncompatibleAbi, .. })));
        // Adding an overload changed the generated Rust name, but not this existing operation's ABI.
        assert!(matches!(raw::demo_object::fail(&sdk, pointer), Err(CallError::NativeException)));
    } else {
        raw::demo_object::value_result(&sdk, pointer, 73, value_pointer).unwrap();
        assert_eq!(raw::demo_object::by_value(&sdk, pointer, value_pointer).unwrap(), 73);
        assert!(matches!(raw::demo_object::fail(&sdk, pointer), Err(CallError::NativeException)));
    }
    assert!(!fixture_dispatching());
    if updated {
        assert!(matches!(raw::demo_object::linked(&sdk, pointer), Err(CallError::Unavailable { reason: UnavailableReason::IncompatibleAbi, .. })));
    } else {
        assert_eq!(raw::demo_object::linked(&sdk, pointer).unwrap(), 19);
    }
    assert_eq!(raw::demo::overload_with_i32(&sdk, 8).unwrap(), 9);
    if updated {
        assert!(matches!(raw::demo::overload_with_f64(&sdk, 8.0), Err(CallError::Unavailable { reason: UnavailableReason::MissingOperation, .. })));
    } else {
        assert_eq!(raw::demo::overload_with_f64(&sdk, 8.0).unwrap(), 8.5);
    }
    let mut copy = Box::pin(MaybeUninit::<types::demo_Object>::uninit());
    let copy_pointer = copy.as_mut().get_unchecked_mut().as_mut_ptr();
    raw::demo_object::make(&sdk, pointer, 31, copy_pointer).unwrap();
    assert_eq!(raw::demo_object::value(&sdk, copy_pointer).unwrap(), 31);
    raw::demo_object::destroy(&sdk, copy_pointer).unwrap();
    raw::demo_object::destroy(&sdk, pointer).unwrap();
    assert_eq!(raw::demo::destroyed(&sdk).unwrap(), 2);
    let mut boxed = Box::pin(MaybeUninit::<types::IntBox>::uninit());
    let boxed_pointer = boxed.as_mut().get_unchecked_mut().as_mut_ptr();
    raw::int_box::new(&sdk, 97, boxed_pointer).unwrap();
    assert_eq!(raw::int_box::read(&sdk, boxed_pointer).unwrap(), 97);
    raw::demo::write_int_box(&sdk, boxed_pointer, 101).unwrap();
    assert_eq!(raw::int_box::read(&sdk, boxed_pointer).unwrap(), 101);
    raw::int_box::destroy(&sdk, boxed_pointer).unwrap();
    let mut owned = Box::pin(MaybeUninit::<types::demo_Implicit>::uninit());
    let owned_pointer = owned.as_mut().get_unchecked_mut().as_mut_ptr();
    assert!(raw::demo_implicit::new(&sdk, -1, owned_pointer).is_err());
    assert_eq!(raw::demo::living(&sdk).unwrap(), 0);
    assert!(raw::demo::make_implicit(&sdk, -1, owned_pointer).is_err());
    assert_eq!(raw::demo::living(&sdk).unwrap(), 0);
    raw::demo::make_implicit(&sdk, 13, owned_pointer).unwrap();
    assert_eq!(raw::demo::living(&sdk).unwrap(), 1);
    let mut failed_copy = Box::pin(MaybeUninit::<types::demo_Implicit>::uninit());
    let failed_pointer = failed_copy.as_mut().get_unchecked_mut().as_mut_ptr();
    assert!(raw::demo::copy_implicit(&sdk, owned_pointer, failed_pointer).is_err());
    assert_eq!(raw::demo::living(&sdk).unwrap(), 1);
    raw::demo_implicit::destroy(&sdk, owned_pointer).unwrap();
    assert_eq!(raw::demo::living(&sdk).unwrap(), 0);
    let mut owned_box = Box::pin(MaybeUninit::<types::OwnedIntBox>::uninit());
    let owned_box_pointer = owned_box.as_mut().get_unchecked_mut().as_mut_ptr();
    raw::owned_int_box::new(&sdk, 11, owned_box_pointer).unwrap();
    assert_eq!(raw::demo::living(&sdk).unwrap(), 1);
    raw::owned_int_box::destroy(&sdk, owned_box_pointer).unwrap();
    assert_eq!(raw::demo::living(&sdk).unwrap(), 0);
    assert!(Object::<types::demo_Object>::from_raw(&sdk, std::ptr::null_mut()).is_none());
    assert!(matches!(api::DemoObject::get(&sdk), Err(CallError::NullPointer { .. })));
    assert!(api::demo::read_nested_int(&sdk).unwrap().is_none());
    {
        let object = api::DemoObject::new(&sdk, 14).unwrap();
        let address = object.as_ptr();
        let moved = [object];
        assert_eq!(moved[0].as_ptr(), address);
        raw::demo::set_global(&sdk, address).unwrap();
        assert_eq!(api::DemoObject::get(&sdk).unwrap().value().unwrap(), 14);
        raw::demo::set_global(&sdk, std::ptr::null_mut()).unwrap();
        assert_eq!(moved[0].value().unwrap(), 14);
        assert_eq!(moved[0].add_with_i32(2).unwrap(), 16);
        assert_eq!(moved[0].add_with_f64(0.5).unwrap(), 14.5);
        moved[0].set_value(15).unwrap();
        assert_eq!(moved[0].as_const().value().unwrap(), 15);
        let right = moved[0].as_demo_right().unwrap();
        assert_ne!(right.as_ptr().cast::<u8>(), address.cast::<u8>());
        assert_eq!(right.read_right().unwrap(), 7);
        let copy = moved[0].make(27).unwrap();
        assert_eq!(copy.value().unwrap(), 27);
        assert!(matches!(moved[0].fail(), Err(CallError::NativeException)));
    }
    assert_eq!(raw::demo::destroyed(&sdk).unwrap(), 4);
    {
        let value = api::DemoImplicit::new(&sdk, 4).unwrap();
        assert_eq!(raw::demo::living(&sdk).unwrap(), 1);
        let copied = api::demo::copy_implicit(&sdk, &value).unwrap();
        assert_eq!(raw::demo::living(&sdk).unwrap(), 2);
        drop(copied);
        assert_eq!(raw::demo::living(&sdk).unwrap(), 1);
    }
    assert_eq!(raw::demo::living(&sdk).unwrap(), 0);
    assert!(api::DemoImplicit::new(&sdk, -1).is_err());
    assert_eq!(raw::demo::living(&sdk).unwrap(), 0);
} }
"#;
    let runtime_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../crates/source2rust-sys/src");
    let runtime = fs::read_to_string(runtime_dir.join("client.rs"))?;

    for file in ["error.rs", "object.rs", "subscription.rs"] {
        fs::copy(runtime_dir.join(file), directory.path().join(file))?;
    }

    let harness = format!("{runtime}\n{harness}");
    let harness_path = directory.path().join("harness.rs");
    fs::write(&harness_path, &harness)?;
    successful(
        Command::new("rustc")
            .args(["--edition=2024", "--crate-name=sdk_fixture_client", "--crate-type=cdylib"])
            .arg(&harness_path)
            .arg("-L")
            .arg(format!("native={}", directory.path().display()))
            .args(["-l", "dylib=fixture", "--out-dir"])
            .arg(directory.path()),
    )?;
    let host = directory.path().join("host.rs");
    fs::write(
        &host,
        r#"
#[cfg_attr(windows, link(name = "sdk_fixture_client", kind = "raw-dylib"))]
#[cfg_attr(not(windows), link(name = "sdk_fixture_client"))]
unsafe extern "C" { fn run_sdk_client(updated: bool, missing_destructor: bool) -> bool; }
fn main() {
    let mode = std::env::args().nth(1);
    assert!(unsafe { run_sdk_client(mode.as_deref() == Some("updated"), mode.as_deref() == Some("missing-destructor")) });
}
"#,
    )?;
    let executable = directory.path().join(if cfg!(windows) { "host.exe" } else { "host" });
    successful(
        Command::new("rustc")
            .arg("--edition=2024")
            .arg(host)
            .arg("-L")
            .arg(format!("native={}", directory.path().display()))
            .arg("-o")
            .arg(&executable),
    )?;
    successful(
        Command::new(&executable)
            .current_dir(directory.path())
            .env("LD_LIBRARY_PATH", directory.path()),
    )?;

    for (name, invalid, diagnostic) in [
        (
            "unsafe",
            "fn invalid(object: &Object<'_, types::demo_Object>) { object.value().unwrap(); }",
            "E0133",
        ),
        (
            "const",
            "fn invalid(object: &ConstObject<'_, types::demo_Object>) { unsafe { object.set_value(2).unwrap(); } }",
            "E0599",
        ),
        (
            "lifetime",
            "fn invalid(sdk: &Sdk) -> ConstObject<'_, types::demo_Right> { let owner = unsafe { api::DemoObject::new(sdk, 3).unwrap() }; unsafe { owner.as_demo_right().unwrap() } }",
            "E0515",
        ),
        (
            "thread",
            "fn invalid(object: Object<'static, types::demo_Object>) { std::thread::spawn(move || drop(object)); }",
            "E0277",
        ),
        (
            "subscription_send",
            "fn invalid() { fn check<T: Send>() {} check::<Subscription>(); }",
            "E0277",
        ),
        (
            "subscription_sync",
            "fn invalid() { fn check<T: Sync>() {} check::<Subscription>(); }",
            "E0277",
        ),
    ] {
        let path = directory.path().join(format!("invalid_{name}.rs"));
        fs::write(&path, format!("{harness}\n{invalid}"))?;
        let result = Command::new("rustc")
            .args(["--edition=2024", "--crate-type=lib", "--emit=metadata"])
            .arg(&path)
            .arg("--out-dir")
            .arg(directory.path())
            .output()?;
        assert!(
            !result.status.success() && String::from_utf8_lossy(&result.stderr).contains(diagnostic),
            "{name}: {}",
            String::from_utf8_lossy(&result.stderr)
        );
    }

    let updated_fixture = FIXTURE
        .replace("pointer(nullptr)", "pointer(&value)")
        .replace(
            "int Read() const { return pointer",
            "Movable(const Movable& other) : value(other.value), pointer(&value) {} int Read() const { return pointer",
        )
        .replace("Probe_Read(int value)", "Probe_Read(short value)")
        .replace("struct Value { int value; };", "struct Value { int value; int extra; };")
        .replace("First = 3", "First = 4")
        .replace("inline double Overload(double v) { return v + 0.5; }", "")
        .replace(
            "int Callback(int (*callback)(int))",
            "int Callback(long long (*callback)(long long))",
        )
        .replace(
            "int Fail() { throw 42; }",
            "int Fail() { throw 42; } int Fail(double) { return 99; } int Added() { return 7; }",
        );
    config.abi_revisions.insert("demo_Object_Linked".into(), 1);
    config.functions.retain(|function| function != "demo::Read");
    config.globals.retain(|global| global != "demo::slot");
    config.ergonomic.inline_values.clear();
    let unit = parse(&format!("{updated_fixture}\n{probes}"))?;
    check_diagnostics(&unit)?;
    let mut updated = model::extract(unit.get_entity(), &config)?;
    let ownership = parse(&format!("{updated_fixture}\n{probes}\n{}", ergonomic::ownership_probes(&updated)))?;
    ergonomic::read_ownership(&mut updated, ownership.get_entity())?;
    let old_contracts = emit::contracts(&model, TARGET)?;
    let new_contracts = emit::contracts(&updated, TARGET)?;

    assert_eq!(model.types["demo_Movable"].size, updated.types["demo_Movable"].size);
    assert_eq!(model.types["demo_Movable"].align, updated.types["demo_Movable"].align);
    assert_eq!(model.destruction["demo_Movable"], updated.destruction["demo_Movable"]);
    assert!(model.movable["demo_Movable"]);
    assert!(!updated.movable["demo_Movable"]);
    assert_ne!(old_contracts["demo_MakeMovable"], new_contracts["demo_MakeMovable"]);
    assert_eq!(old_contracts["demo_Movable_Read"], new_contracts["demo_Movable_Read"]);
    assert_eq!(old_contracts["demo_Object_value_get"], new_contracts["demo_Object_value_get"]);
    assert_ne!(old_contracts["demo_Object_ValueResult"], new_contracts["demo_Object_ValueResult"]);
    assert_ne!(old_contracts["demo_Object_mode_get"], new_contracts["demo_Object_mode_get"]);
    assert_ne!(old_contracts["demo_Object_Callback"], new_contracts["demo_Object_Callback"]);
    assert_ne!(old_contracts["demo_Object_Linked"], new_contracts["demo_Object_Linked"]);
    assert!(new_contracts.values().any(|key| key == &old_contracts["demo_Object_Fail"]));

    let old_cpp = emit::generate(&model, FIXTURE, TARGET)?.1;
    let new_cpp = emit::generate(&updated, &updated_fixture, TARGET)?.1;
    fs::write(
        &cpp_path,
        format!(
            "{}\nnamespace source2rust::raw_sdk {{ thread_local unsigned call_depth = 0; }}\n",
            cpp.replace(&old_cpp, &new_cpp)
        ),
    )?;
    successful(&mut command)?;
    successful(
        Command::new(&executable)
            .arg("updated")
            .current_dir(directory.path())
            .env("LD_LIBRARY_PATH", directory.path()),
    )?;
    config.abi_revisions.insert("demo_Implicit_destroy".into(), 1);
    let unit = parse(&format!("{FIXTURE}\n{probes}"))?;
    let mut missing_destructor = model::extract(unit.get_entity(), &config)?;
    let ownership = parse(&format!(
        "{FIXTURE}\n{probes}\n{}",
        ergonomic::ownership_probes(&missing_destructor)
    ))?;
    ergonomic::read_ownership(&mut missing_destructor, ownership.get_entity())?;
    let missing_cpp = emit::generate(&missing_destructor, FIXTURE, TARGET)?.1;
    fs::write(
        &cpp_path,
        format!(
            "{}\nnamespace source2rust::raw_sdk {{ thread_local unsigned call_depth = 0; }}\n",
            cpp.replace(&old_cpp, &missing_cpp)
        ),
    )?;
    successful(&mut command)?;
    successful(
        Command::new(&executable)
            .arg("missing-destructor")
            .current_dir(directory.path())
            .env("LD_LIBRARY_PATH", directory.path()),
    )?;

    Ok(())
}

fn check_frozen_contracts(group: &str, contracts: &BTreeMap<String, String>) -> Result<()> {
    let reference: BTreeMap<String, BTreeMap<String, BTreeMap<String, String>>> =
        serde_json::from_str(include_str!("../tests/operation-contracts-v1.json"))?;

    for (operation, expected) in &reference[TARGET][group] {
        assert_eq!(
            contracts
                .iter()
                .find_map(|(native, hash)| (native.replace("::", "_") == *operation).then_some(hash)),
            Some(expected),
            "frozen v1 contract: {operation} ({TARGET})"
        );
    }

    for retired in reference[TARGET]["retired_unqualified"].values() {
        assert!(
            !contracts.values().any(|id| id == retired),
            "ambiguous legacy ID was reused: {retired}"
        );
    }

    Ok(())
}

fn successful(command: &mut Command) -> Result<()> {
    let output = command.output()?;
    if !output.status.success() {
        return Err(format!(
            "{:?} {:?}: {}\n{}\n{}",
            command.get_program(),
            command.get_args().collect::<Vec<_>>(),
            output.status,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }

    Ok(())
}

fn manual_subscriptions(index: &Index<'_>, directory: &Path) -> Result<()> {
    let input = directory.join("subscriptions.cpp");
    let fixture = "#include <cstdint>\ninline uint64_t Begin() { return 1; }\ninline bool End(uint64_t) { return true; }";
    let parse = |source: &str| {
        index
            .parser(&input)
            .arguments(&fixture_args(&[]))
            .unsaved(&[Unsaved::new(&input, source)])
            .parse()
    };
    let mut config: Config = serde_json::from_value(serde_json::json!({
        "headers": [], "types": [], "functions": ["Begin", "End"], "subscriptions": {"Begin": "End"}
    }))?;
    let unit = parse(fixture)?;
    check_diagnostics(&unit)?;
    let model = model::extract(unit.get_entity(), &config)?;
    assert_eq!(model.subscriptions.get("Begin").map(String::as_str), Some("End"));

    let invalid = parse(&fixture.replace("End(uint64_t)", "End(int)"))?;
    assert!(
        model::extract(invalid.get_entity(), &config)
            .err()
            .unwrap()
            .to_string()
            .contains("requires a u64 token")
    );

    let invalid = parse(&fixture.replace("uint64_t Begin", "bool Begin"))?;
    assert!(model::extract(invalid.get_entity(), &config).is_err());
    config.subscriptions.insert("Begin".into(), "Missing".into());

    assert!(
        model::extract(unit.get_entity(), &config)
            .err()
            .unwrap()
            .to_string()
            .contains("unknown operation Missing")
    );
    Ok(())
}

fn general_adapters(index: &Index<'_>, directory: &Path) -> Result<()> {
    let input = directory.join("adapters-input.cpp");
    let fixture = r#"
#include <cassert>
#include <vector>
struct Value { int number; };
class Hidden { struct Private {}; public: struct Public { int field; }; };
struct AnonymousMembers { union { int number; float fraction; }; struct { int number; } nested; };
struct ListenerBase;
struct ListenerBase { virtual void Changed(const Value&, int&) = 0; };
struct Listener : ListenerBase { virtual bool Filter(Value) const = 0; };
enum class Width : unsigned char { First, Second };
struct Virtual {
    virtual Width Read(Width) = 0;
    virtual int Stable() = 0;
};
struct Owner {
    Listener* listener = nullptr;
    void Add(Listener* value) { listener = value; }
    void Remove(Listener* value) { assert(listener == value); listener = nullptr; }
};
struct Values {
    std::vector<int> values;
    int Count() const { return int(values.size()); }
    bool IsValidIndex(int index) const { return index >= 0 && index < Count(); }
    const int& operator[](int index) const { return values[index]; }
    int& operator[](int index) { return values[index]; }
    int AddToTail(int value) { values.push_back(value); return Count() - 1; }
    void Remove(int index) { values.erase(values.begin() + index); }
    void RemoveAll() { values.clear(); }
};
"#;
    let callback_header = r#"
#pragma once
#include <cstdint>
#include <memory>
namespace source2rust::raw_sdk {
struct Callback {
    void* data; void (*release)(void*);
    Callback(void* data, void (*release)(void*)) : data(data), release(release) {}
    virtual ~Callback() = default;
    virtual void Attach() = 0;
    virtual void Detach() noexcept = 0;
    void* Data() const { return data; }
    template<class F> void Dispatch(F&& f) const { f(); }
};
inline std::shared_ptr<Callback> registration;
inline uint64_t Subscribe(std::shared_ptr<Callback> value) { registration = value; value->Attach(); return 1; }
inline bool Unsubscribe(uint64_t) { auto value = std::move(registration); value->Detach(); value->release(value->data); return true; }
}

"#;
    fs::write(directory.join("callbacks.hpp"), callback_header)?;
    let parse = |source: &str| {
        index
            .parser(&input)
            .arguments(&fixture_args(&[]))
            .unsaved(&[Unsaved::new(&input, source)])
            .parse()
    };
    let mut config: Config = serde_json::from_value(serde_json::json!({
        "headers": [], "types": [], "type_headers": ["adapters-input.cpp"],
        "collections": {"TestVector": {"cpp": "Values", "kind": "vector"}},
        "callbacks": {"Listener": {"owner": "Owner", "register": "Add", "unregister": "Remove"}},
        "virtual_hooks": true
    }))?;
    let unit = parse(fixture)?;
    check_diagnostics(&unit)?;
    let derived_only: Config = serde_json::from_value(serde_json::json!({
        "headers": [], "types": ["Listener"], "virtual_hooks": true
    }))?;
    let inherited = model::extract(unit.get_entity(), &derived_only)?;
    assert!(inherited.virtual_hooks.contains_key("ListenerBase_Changed"));

    model::discover_types(unit.get_entity(), &mut config)?;

    assert!(config.types.contains(&"Hidden::Public".into()));
    assert!(!config.types.contains(&"Hidden::Private".into()));
    assert!(config.types.contains(&"AnonymousMembers".into()));
    assert!(
        !config
            .types
            .iter()
            .any(|name| name.contains("(anonymous") || name.contains("(unnamed"))
    );

    let collections = adapters::collections(&mut config)?;
    let callbacks = adapters::callbacks(unit.get_entity(), &mut config)?;
    let combined = format!("{fixture}\n{collections}\n{callbacks}");
    let array_listener = fixture.replace("Changed(const Value&, int&)", "Changed(const int input[2], int rows[][2])");
    let array_unit = parse(&array_listener)?;
    let mut array_config: Config = serde_json::from_value(serde_json::json!({
        "headers": [], "types": [],
        "callbacks": {"Listener": {"owner": "Owner", "register": "Add", "unregister": "Remove"}}
    }))?;
    let adapter = adapters::callbacks(array_unit.get_entity(), &mut array_config)?;
    let array_unit = parse(&format!("{array_listener}\n{adapter}"))?;
    check_diagnostics(&array_unit)?;
    let array_model = model::extract(array_unit.get_entity(), &array_config)?;
    assert!(
        array_model
            .functions
            .iter()
            .find(|f| f.name.ends_with("Listener_Subscribe"))
            .unwrap()
            .parameters[2]
            .1
            .rust
            .contains("*const i32, *mut [i32; 2]")
    );

    let unit = parse(&combined)?;
    check_diagnostics(&unit)?;
    let model = model::extract(unit.get_entity(), &config)?;

    // Scalar/reference callbacks can be hooked directly; record arguments require the proxy.
    assert!(model.virtual_hooks.contains_key("ListenerBase_Changed"));
    assert!(!model.virtual_hooks.contains_key("Listener_Filter"));

    let subscribe = model.functions.iter().find(|f| f.name.ends_with("Listener_Subscribe")).unwrap();
    assert!(subscribe.parameters[2].1.rust.contains("*const types::Value, *mut i32"));
    assert!(subscribe.parameters[3].1.rust.contains("*const types::Value"));
    assert!(subscribe.declaration.contains("source2rust::sdk_adapters::Listener_Callback0"));

    let old_contracts = emit::contracts(&model, TARGET)?;
    let widened = parse(&combined.replace("Width : unsigned char", "Width : unsigned long long"))?;
    check_diagnostics(&widened)?;
    let widened_model = model::extract(widened.get_entity(), &config)?;
    check_frozen_contracts("listeners", &old_contracts)?;
    let widened_contracts = emit::contracts(&widened_model, TARGET)?;
    assert_ne!(
        old_contracts["Virtual_Read_virtual_index"],
        widened_contracts["Virtual_Read_virtual_index"]
    );
    assert_eq!(
        old_contracts["Virtual_Stable_virtual_index"],
        widened_contracts["Virtual_Stable_virtual_index"]
    );
    config.abi_revisions.insert("Virtual_Read".into(), 1);
    let revised_model = model::extract(unit.get_entity(), &config)?;
    let revised_contracts = emit::contracts(&revised_model, TARGET)?;
    assert_ne!(
        old_contracts["Virtual_Read_virtual_index"],
        revised_contracts["Virtual_Read_virtual_index"]
    );
    assert_eq!(
        old_contracts["Virtual_Stable_virtual_index"],
        revised_contracts["Virtual_Stable_virtual_index"]
    );

    let renamed_fixture = fixture.replace("void Changed(", "void ChangedAgain(");
    let renamed_unit = parse(&renamed_fixture)?;
    let mut renamed: Config = serde_json::from_value(serde_json::json!({
        "headers": [], "types": [],
        "callbacks": {"Listener": {"owner": "Owner", "register": "Add", "unregister": "Remove"}}
    }))?;
    let renamed_callbacks = adapters::callbacks(renamed_unit.get_entity(), &mut renamed)?;
    let renamed_unit = parse(&format!("{renamed_fixture}\n{renamed_callbacks}"))?;
    check_diagnostics(&renamed_unit)?;
    let renamed_model = model::extract(renamed_unit.get_entity(), &renamed)?;
    let renamed_contracts = emit::contracts(&renamed_model, TARGET)?;

    // Identical C function-pointer types must not hide a different native callback mapping.
    assert_ne!(old_contracts[&subscribe.name], renamed_contracts[&subscribe.name]);
    assert_eq!(
        old_contracts["source2rust::sdk_adapters::Listener_Unsubscribe"],
        renamed_contracts["source2rust::sdk_adapters::Listener_Unsubscribe"]
    );

    let mut bad = config;
    let invalid = parse(&fixture.replace("bool Filter(Value)", "Value Filter(Value)"))?;
    assert!(
        adapters::callbacks(invalid.get_entity(), &mut bad)
            .unwrap_err()
            .to_string()
            .contains("callback results")
    );

    let invalid = parse(&fixture.replace("void Remove(Listener*", "void Remove(const Listener*"))?;
    assert!(
        adapters::callbacks(invalid.get_entity(), &mut bad)
            .unwrap_err()
            .to_string()
            .contains("registration method")
    );
    bad.callbacks.insert(
        "Listener".into(),
        serde_json::from_value(serde_json::json!({"owner": "Owner", "register": "Add", "unregister": "Add"}))?,
    );

    assert!(
        adapters::callbacks(unit.get_entity(), &mut bad)
            .unwrap_err()
            .to_string()
            .contains("register and unregister must be distinct")
    );

    let cpp = directory.join("adapters.cpp");
    fs::write(
        &cpp,
        format!(
            "{combined}\n{}",
            r#"
int main() {
    using namespace source2rust::sdk_adapters;
    Values values;
    const int number = 17;
    assert(TestVector_Add(&values, &number) == 0);
    assert(*TestVector_At(&values, 0) == 17);
    bool rejected = false;
    try { TestVector_At(&values, -1); } catch (const std::out_of_range&) { rejected = true; }
    assert(rejected);
    *TestVector_AtMut(&values, 0) = 23;
    assert(TestVector_Count(&values) == 1);
    TestVector_Remove(&values, 0);
    assert(TestVector_Count(&values) == 0);
    Owner owner;
    int calls = 0;
    auto token = Listener_Subscribe(&owner, &calls,
        [](void* data, const Value* value, int* output) { ++*static_cast<int*>(data); *output = value->number; },
        [](void* data, const Value* value) { ++*static_cast<int*>(data); return value->number == 42; },
        [](void* data) { ++*static_cast<int*>(data); });
    int output = 0;
    owner.listener->Changed(Value{31}, output);
    assert(output == 31);
    assert(owner.listener->Filter(Value{42}));
    assert(Listener_Unsubscribe(token));
    assert(owner.listener == nullptr && calls == 3);
}
"#
        ),
    )?;
    let compiler = cc::Build::new()
        .cpp(true)
        .target(TARGET)
        .host(TARGET)
        .opt_level(0)
        .cargo_metadata(false)
        .get_compiler();
    let executable = directory.join(if cfg!(windows) { "adapters.exe" } else { "adapters" });
    let mut command = compiler.to_command();
    command.current_dir(directory);
    if compiler.is_like_msvc() {
        command
            .args(["/nologo", "/std:c++20", "/EHsc", "/MD"])
            .arg(&cpp)
            .arg(format!("/Fe:{}", executable.display()));
    } else {
        command.arg("-std=c++20").arg(&cpp).arg("-o").arg(&executable);
    }
    successful(&mut command)?;
    successful(&mut Command::new(executable))?;

    Ok(())
}

#[test]
fn coverage_changes_require_review_for_losses_and_new_unsupported_declarations() -> Result<()> {
    let report = |entries: &[(&str, &str, &str)]| {
        serde_json::json!({
            "public_api": {}, "operation_contracts": {}, "ergonomic_api": {},
            "declarations": entries.iter().map(|(declaration, status, reason)| serde_json::json!({
                "declaration": declaration, "status": status, "reason": reason,
            })).collect::<Vec<_>>()
        })
        .to_string()
    };
    let original = report(&[
        ("Read int ()", "generated", "Read"),
        ("Write void (...) ", "unsupported", "variadic"),
    ]);
    let identical = coverage_changes(&original, &original)?;

    assert!(!identical.breaking);
    assert!(identical.messages.is_empty());

    let mut before: serde_json::Value = serde_json::from_str(&original)?;
    before["operation_contracts"] = serde_json::json!({"old_name": "same_key"});
    let mut after = before.clone();
    after["operation_contracts"] = serde_json::json!({"new_name": "same_key"});

    assert!(!coverage_changes(&before.to_string(), &after.to_string())?.breaking);
    after["operation_contracts"] = serde_json::json!({"new_name": "different_key"});

    assert!(coverage_changes(&before.to_string(), &after.to_string())?.breaking);
    let additions = report(&[
        ("Read int ()", "generated", "Read"),
        ("Write void (...) ", "adapted", "WriteText"),
        ("New int ()", "generated", "New"),
    ]);

    assert!(!coverage_changes(&original, &additions)?.breaking);
    assert!(coverage_changes(&original, &report(&[]))?.breaking);
    assert!(coverage_changes(&original, &report(&[("Read int ()", "generated", "Read_new_suffix")]))?.breaking);
    assert!(coverage_changes(&original, &report(&[("Read int ()", "unsupported", "ABI changed")]))?.breaking);
    assert!(coverage_changes(&report(&[]), &report(&[("New void (...) ", "unsupported", "variadic")]))?.breaking);

    let with_api = |api: serde_json::Value| {
        serde_json::json!({
            "declarations": [], "public_api": {}, "operation_contracts": {}, "ergonomic_api": api
        })
        .to_string()
    };
    let original = with_api(serde_json::json!({"Object::read": "(&self) -> i32"}));

    assert!(!coverage_changes(&original, &original)?.breaking);
    assert!(coverage_changes(&original, &with_api(serde_json::json!({})))?.breaking);
    assert!(coverage_changes(&original, &with_api(serde_json::json!({"Object::read": "(&self) -> i64"})))?.breaking);
    assert!(coverage_changes(&original, &report(&[]))?.breaking);

    let additions = with_api(serde_json::json!({"Object::read": "(&self) -> i32", "Object::write": "(&self, i32) -> ()"}));
    assert!(!coverage_changes(&original, &additions)?.breaking);
    assert!(!coverage_changes(&report(&[]), &original)?.breaking);
    Ok(())
}

fn abi_lifecycle(index: &Index<'_>, directory: &Path) -> Result<()> {
    let input = directory.join("ownership.cpp");
    let config: Config = serde_json::from_value(serde_json::json!({
        "headers": [], "types": ["Value"], "functions": ["Fill"]
    }))?;
    let base = "#include <type_traits>\nstruct Value { long long value; Value(int x): value(x) {} int Read() const { return int(value); } }; inline void Fill(Value* output) { output->value = 1; }";
    let parse = |source: &str| {
        index
            .parser(&input)
            .arguments(&fixture_args(&[]))
            .unsaved(&[Unsaved::new(&input, source)])
            .parse()
    };
    let extract = |source: &str| -> Result<model::Model> {
        let unit = parse(source)?;
        check_diagnostics(&unit)?;
        let mut model = model::extract(unit.get_entity(), &config)?;
        let ownership = parse(&format!("{source}\n{}", ergonomic::ownership_probes(&model)))?;
        check_diagnostics(&ownership)?;
        ergonomic::read_ownership(&mut model, ownership.get_entity())?;

        Ok(model)
    };
    let mut old = extract(base)?;
    let changed = extract(&base.replace("int Read()", "~Value() noexcept {} int Read()"))?;
    let grown = extract(&base.replace("long long value;", "long long value; long long extra;"))?;
    let copy_source = base.replace("int Read()", "Value(const Value& other) : value(other.value) {} int Read()");
    let mut copied = extract(&copy_source)?;
    let before = emit::contracts(&old, TARGET)?;
    let after = emit::contracts(&changed, TARGET)?;
    let larger = emit::contracts(&grown, TARGET)?;
    let ctor = old.functions.iter().find(|f| f.record_result).unwrap().name.clone();
    let copy_contracts = emit::contracts(&copied, TARGET)?;

    assert_eq!(old.types["Value"].size, copied.types["Value"].size);
    assert_eq!(old.types["Value"].align, copied.types["Value"].align);
    assert_eq!(old.destruction, copied.destruction);
    assert_ne!(
        before[&ctor], copy_contracts[&ctor],
        "loss of bytewise relocation must invalidate construction"
    );
    assert_eq!(before["Value_Read"], copy_contracts["Value_Read"]);
    assert_eq!(before["Fill"], copy_contracts["Fill"]);
    assert_ne!(
        before[&ctor], after[&ctor],
        "new destruction requirements must invalidate construction"
    );
    assert_ne!(before[&ctor], larger[&ctor], "caller storage must retain its size contract");
    assert_ne!(
        before["Fill"], larger["Fill"],
        "writable pointer arguments can point to caller storage"
    );
    assert_eq!(
        before["Value_Read"], larger["Value_Read"],
        "opaque receivers use current C++ layout"
    );
    old.functions.iter_mut().find(|f| f.name == "Value_Read").unwrap().body.push('\n');

    assert_eq!(before, emit::contracts(&old, TARGET)?, "adapter formatting is not ABI");
    old.ergonomic.inline_values.insert("Value".into());
    let ownership = parse(&format!("{base}\n{}", ergonomic::ownership_probes(&old)))?;
    ergonomic::read_ownership(&mut old, ownership.get_entity())?;
    let api = ergonomic::generate(&old)?;

    assert!(api.code.contains("crate::Value::construct"));
    assert!(api.code.contains("impl<'sdk> crate::Value<'sdk, types::Value>"));
    assert_eq!(before, emit::contracts(&old, TARGET)?, "Rust storage must not change native ABI");
    copied.ergonomic.inline_values.insert("Value".into());
    let ownership = parse(&format!("{copy_source}\n{}", ergonomic::ownership_probes(&copied)))?;
    check_diagnostics(&ownership)?;

    assert!(ergonomic::read_ownership(&mut copied, ownership.get_entity()).is_err());
    let mut nontrivial = changed;
    nontrivial.ergonomic.inline_values.insert("Value".into());
    let ownership = parse(&format!(
        "{}\n{}",
        base.replace("int Read()", "~Value() noexcept {} int Read()"),
        ergonomic::ownership_probes(&nontrivial)
    ))?;
    assert!(ergonomic::read_ownership(&mut nontrivial, ownership.get_entity()).is_err());
    Ok(())
}

fn extended_adapters(index: &Index<'_>, directory: &Path) -> Result<()> {
    let input = directory.join("extended-input.cpp");
    let parse = |source: &str| {
        index
            .parser(&input)
            .arguments(&fixture_args(&["-DRS_BINDINGS_PARSE"]))
            .unsaved(&[Unsaved::new(&input, source)])
            .parse()
    };
    let fixture = r#"
#include <type_traits>
struct Value { int number; };
using CallbackFunction = int (*)(int);
struct Interface {
    virtual Value Transform(const Value) = 0;
    virtual int Read() const = 0;
    virtual CallbackFunction GetCallback() = 0;
    virtual int& Reference() = 0;
    virtual void Nested(void (*)(Value)) = 0;
};
struct Reply { enum { k_iCallback = 1001 }; int number; };
"#;
    let unit = parse(fixture)?;
    check_diagnostics(&unit)?;
    let mut config: Config = serde_json::from_value(serde_json::json!({
        "headers": [], "types": ["Interface", "Reply"], "typed_virtual_hooks": true, "steam_callbacks": true,
        "ergonomic": {"method_names": {"source2rust::sdk_adapters::Interface_HookTransform*": "hook_transform_value"}}
    }))?;
    fs::write(directory.join("hooks.hpp"), "#pragma once\n#include \"callbacks.hpp\"\n")?;
    let probes = adapters::native_hook_probes(unit.get_entity(), &config)?;
    let prepared = format!("{fixture}\n{probes}");
    let unit = parse(&prepared)?;
    check_diagnostics(&unit)?;
    let hooks = adapters::native_hooks(unit.get_entity(), &mut config)?;
    assert_eq!(config.unsupported_adapters.len(), 2);

    let combined = format!("{prepared}\n{hooks}");
    let hooked = parse(&combined)?;
    check_diagnostics(&hooked)?;
    let mut model = model::extract(hooked.get_entity(), &config)?;
    let ownership = parse(&format!("{combined}\n{}", ergonomic::ownership_probes(&model)))?;
    ergonomic::read_ownership(&mut model, ownership.get_entity())?;
    let hook = model.functions.iter().find(|f| f.name.contains("HookTransform")).unwrap();

    assert!(hook.parameters[4].1.rust.contains("*mut types::Value, *mut types::Value"));
    assert!(model.subscriptions.contains_key(&hook.name));
    assert!(model.native_origins[&hook.name].contains(&"Interface::Transform".into()));
    assert!(ergonomic::generate(&model)?.code.contains("fn hook_transform_value("));
    assert!(ergonomic::generate(&model)?.code.contains("fn hook_get_callback("));

    let changed = parse(&combined.replace("int number;", "long long number;"))?;
    check_diagnostics(&changed)?;
    let mut changed = model::extract(changed.get_entity(), &config)?;
    let ownership = parse(&format!(
        "{}\n{}",
        combined.replace("int number;", "long long number;"),
        ergonomic::ownership_probes(&changed)
    ))?;
    ergonomic::read_ownership(&mut changed, ownership.get_entity())?;

    assert_ne!(
        emit::contracts(&model, TARGET)?[&hook.name],
        emit::contracts(&changed, TARGET)?[&hook.name]
    );

    let mut original: Config = serde_json::from_value(serde_json::json!({
        "headers": [], "types": ["Reply"], "steam_callbacks": true,
        "requirements": {"source2rust::sdk_adapters::Reply_Subscribe": ["other_service"]}
    }))?;
    let source = adapters::steam_callbacks(unit.get_entity(), &mut original)?;

    assert!(source.contains("CCallbackManual<Reply_SteamProxy, Reply, true>"));
    assert!(source.contains("result.SetGameserverFlag()"));
    assert_eq!(original.subscriptions.len(), 2);
    assert_eq!(
        original.requirements["source2rust::sdk_adapters::Reply_Subscribe"],
        BTreeSet::from(["callbacks".into(), "other_service".into()])
    );

    let changed = parse(&fixture.replace("1001", "1002"))?;
    let mut replacement: Config = serde_json::from_value(serde_json::json!({
        "headers": [], "types": ["Reply"], "steam_callbacks": true
    }))?;
    adapters::steam_callbacks(changed.get_entity(), &mut replacement)?;

    assert_ne!(original.generated_adapters, replacement.generated_adapters);
    Ok(())
}
