use super::*;

const FIXTURE: &str = r#"
#define DEMO_HIGH (1ull << 63)
#define DEMO_TEXT "quoted\"\n"
#define DEMO_CALL(x) (x)
#define DEMO_NUL "a\0b"

namespace demo {
inline constexpr bool Enabled = true;
inline constexpr float NegativeZero = -0.0f;
inline constexpr double Fraction = 0.125;
inline constexpr unsigned long NativeLong = 42;
inline constexpr int Negative = -7;
enum { Anonymous = 31 };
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
inline wchar_t Wide(wchar_t v) { return v; }
inline int Overload(int v) { return v + 1; }
inline double Overload(double v) { return v + 0.5; }
inline void Variadic(int, ...) {}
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
    let input = directory.path().join("fixture-input.cpp");
    let mut config: Config = serde_json::from_value(serde_json::json!({
        "headers": [], "types": ["demo::Object", "demo::Implicit", "demo::PrivateDestructor", "demo::Value"],
        "aliases": {"IntBox": "demo::Box<int>", "OwnedIntBox": "demo::ImplicitBox<int>"},
        "functions": ["demo::Wide", "demo::Overload", "demo::Variadic", "demo::HiddenValue", "demo::MakeImplicit", "demo::CopyImplicit", "demo::ReadNestedInt", "demo::ReadNestedDouble"],
        "globals": ["demo::destroyed", "demo::living", "demo::global"],
        "enum_headers": ["fixture-input.cpp"],
        "constants": ["DEMO_HIGH", "DEMO_TEXT", "demo::Enabled", "demo::NegativeZero", "demo::Fraction", "demo::NativeLong", "demo::Negative"],
        "linked": ["demo::Object::Linked"],
        "adapters": {"demo::Box<int>::Write": ["demo::WriteIntBox"]}
    }))?;
    let parse = |source: &str| {
        index
            .parser(&input)
            .arguments(&["-x", "c++", "-std=c++20"])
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
    let contracts = emit::contracts(&model, std::env::consts::OS)?;
    let (_, ergonomic_snapshot) = ergonomic::generate(&model, &contracts)?;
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
    let (renamed, renamed_snapshot) = ergonomic::generate(&model, &contracts)?;
    assert!(renamed.contains("pub unsafe fn try_operation("));
    assert_ne!(ergonomic_snapshot, renamed_snapshot);
    assert_eq!(contracts, emit::contracts(&model, std::env::consts::OS)?);
    model.ergonomic.method_names.insert("demo_Object_Fail".into(), "type".into());
    assert!(ergonomic::generate(&model, &contracts)?.0.contains("pub unsafe fn r#type("));
    model.ergonomic.method_names.insert("demo_Object_Fail".into(), "from_raw".into());
    assert!(
        ergonomic::generate(&model, &contracts)
            .unwrap_err()
            .to_string()
            .contains("collision")
    );
    model.ergonomic.method_names.clear();
    model.ergonomic.type_names.insert("demo_Object".into(), "type".into());
    assert!(ergonomic::generate(&model, &contracts).unwrap_err().to_string().contains("keyword"));
    model.ergonomic.type_names.insert("demo_Object".into(), "A".repeat(121));
    assert!(
        ergonomic::generate(&model, &contracts)
            .unwrap_err()
            .to_string()
            .contains("too long")
    );
    model.ergonomic.type_names.clear();
    model
        .ergonomic
        .type_names
        .insert("demo_PrivateDestr*".into(), "PrivateObject".into());
    assert!(ergonomic::generate(&model, &contracts)?.1.contains_key("type PrivateObject"));
    model
        .ergonomic
        .type_names
        .insert("demo_PrivateDestructor".into(), "PrivateObject".into());
    assert!(
        ergonomic::generate(&model, &contracts)
            .unwrap_err()
            .to_string()
            .contains("multiple")
    );
    model.ergonomic.type_names.clear();
    let relocated = directory.path().join("relocated/fixture-input.cpp");
    let relocated_unit = index
        .parser(&relocated)
        .arguments(&["-x", "c++", "-std=c++20"])
        .unsaved(&[Unsaved::new(&relocated, format!("{FIXTURE}\n{probes}"))])
        .parse()?;
    check_diagnostics(&relocated_unit)?;
    let relocated_model = model::extract(relocated_unit.get_entity(), &config)?;
    assert_eq!(
        emit::contracts(&model, std::env::consts::OS)?,
        emit::contracts(&relocated_model, std::env::consts::OS)?
    );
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
    let report = |model: &model::Model| {
        serde_json::json!({
            "declarations": model.coverage,
            "public_api": model.public_api(),
            "operation_contracts": {},
            "ergonomic_api": {},
        })
        .to_string()
    };
    let original_report = report(&model);
    assert!(!coverage_changes(&original_report, &original_report)?.breaking);
    assert!(model.public_api()["fn demo_Object_Make"].ends_with("*mut types::demo_Object) -> ()"));
    let changed_fixture = FIXTURE
        .replace("int values[3] = {1, 2, 3};", "long long values[4] = {1, 2, 3, 4};")
        .replace("First = 3", "First = 4");
    let changed_unit = parse(&format!("{changed_fixture}\n{probes}"))?;
    check_diagnostics(&changed_unit)?;
    let changed = model::extract(changed_unit.get_entity(), &config)?;
    let changes = coverage_changes(&original_report, &report(&changed))?;
    assert!(changes.breaking);
    for name in ["fn demo_Object_values_get:", "type demo_Object:", "const demo_Mode_First:"] {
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
        "exclude": {"demo::Implicit::~Implicit": "explicit exclusion"}
    }))?;
    let excluded = model::extract(unit.get_entity(), &excluded)?;
    assert!(!excluded.functions.iter().any(|f| f.name == "demo_Implicit_destroy"));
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

    let (rust, cpp) = emit::generate(&model, FIXTURE, std::env::consts::OS)?;
    fs::write(directory.path().join("generated.rs"), rust.replace("@REVISION@", "test"))?;
    let bridge = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../crates/source2rust-sys/native/bridge.hpp");
    let cpp = format!(
        "#include \"{}\"\n{cpp}\nint demo::Object::Linked() {{ return 19; }}\n#ifdef _WIN32\n#define EXPORT __declspec(dllexport)\n#else\n#define EXPORT\n#endif\nextern \"C\" EXPORT const void* fixture_interface(const char* name) {{ return source2rust::raw_sdk::GetInterface(name); }}\nextern \"C\" EXPORT bool fixture_dispatching() {{ return source2rust::raw_sdk::Dispatching(); }}\n",
        bridge.display().to_string().replace('\\', "/")
    );
    let cpp_path = directory.path().join("fixture.cpp");
    fs::write(
        &cpp_path,
        format!("{cpp}\nnamespace source2rust::raw_sdk {{ thread_local unsigned call_depth = 0; }}\n"),
    )?;
    let target = if cfg!(windows) {
        "x86_64-pc-windows-msvc"
    } else {
        "x86_64-unknown-linux-gnu"
    };
    let compiler = cc::Build::new()
        .cpp(true)
        .target(target)
        .host(target)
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

    let name = |prefix: &str, argument: Option<&str>| -> String {
        let candidates = model
            .functions
            .iter()
            .filter(|f| f.name.starts_with(prefix) && argument.is_none_or(|ty| f.parameters.last().is_some_and(|(_, p)| p.rust == ty)))
            .collect::<Vec<_>>();
        assert_eq!(candidates.len(), 1, "ambiguous test operation {prefix}");
        candidates[0].name.clone()
    };
    let harness = r#"
use std::mem::MaybeUninit;
mod source2rust_host {
    pub fn query_host_interface(name: &core::ffi::CStr) -> Result<Option<core::ptr::NonNull<core::ffi::c_void>>, ()> {
        Ok(core::ptr::NonNull::new(unsafe { super::fixture_interface(name.as_ptr()) }))
    }
}
unsafe extern "C" {
    fn fixture_interface(name: *const core::ffi::c_char) -> *mut core::ffi::c_void;
    fn fixture_dispatching() -> bool;
}
unsafe extern "C" fn callback(value: i32) -> i32 {
    assert!(unsafe { fixture_dispatching() });
    let sdk = Sdk::connect().unwrap();
    assert_eq!(unsafe { sdk.raw().@FREE_INT@(value).unwrap() }, value + 1);
    assert!(unsafe { fixture_dispatching() });
    value * 2
}
fn main() { unsafe {
    let updated = std::env::args().nth(1).as_deref() == Some("updated");
    assert!(fixture_interface(c"S2RSdkApi002".as_ptr()).is_null());
    assert!(!fixture_dispatching());
    let sdk = Sdk::connect().unwrap();
    if std::env::args().nth(1).as_deref() == Some("missing-destructor") {
        assert!(matches!(api::DemoImplicit::new(&sdk, 1), Err(CallError::Unavailable { .. })));
        assert_eq!(sdk.raw().demo_living_get().unwrap(), 0);
        return;
    }
    let mut object = Box::pin(MaybeUninit::<types::demo_Object>::uninit());
    let pointer = object.as_mut().get_unchecked_mut().as_mut_ptr();
    sdk.raw().@OBJECT_CONSTRUCT@(11, pointer).unwrap();
    assert_eq!(sdk.raw().demo_Object_value_get(pointer).unwrap(), 11);
    let field = sdk.raw().demo_Object_public_field_get(pointer).unwrap();
    assert!(!field.is_null());
    assert_eq!(field.cast_const(), sdk.raw().demo_Object_public_field_get_const(pointer).unwrap());
    assert_eq!(core::mem::size_of::<types::demo_Object_public_field_type>(), 4);
    assert_eq!(sdk.raw().demo_HiddenValue(pointer).unwrap(), 43);
    sdk.raw().demo_Object_value_set(pointer, 12).unwrap();
    assert_eq!(sdk.raw().@ADD_INT@(pointer, 5).unwrap(), 17);
    assert_eq!(sdk.raw().@ADD_DOUBLE@(pointer, 0.5).unwrap(), 12.5);
    *sdk.raw().@MUT_REF@(pointer).unwrap() = 16;
    assert_eq!(*sdk.raw().@CONST_REF@(pointer).unwrap(), 16);
    let left = sdk.raw().demo_Object_as_demo_Left(pointer).unwrap();
    let right = sdk.raw().demo_Object_as_demo_Right(pointer).unwrap();
    assert_ne!(left.cast::<u8>(), right.cast::<u8>());
    assert_eq!(sdk.raw().demo_Left_ReadLeft(left).unwrap(), 5);
    assert_eq!(sdk.raw().demo_Right_ReadRight(right).unwrap(), 7);
    if updated {
        assert!(matches!(sdk.raw().demo_Object_mode_get(pointer), Err(CallError::Unavailable { .. })));
        assert!(matches!(sdk.raw().demo_Object_mode_set(pointer, 9), Err(CallError::Unavailable { .. })));
    } else {
        assert_eq!(sdk.raw().demo_Object_mode_get(pointer).unwrap(), 3);
        sdk.raw().demo_Object_mode_set(pointer, 9).unwrap();
        assert_eq!(sdk.raw().demo_Object_mode_get(pointer).unwrap(), 9);
    }
    let values = sdk.raw().demo_Object_values_get(pointer).unwrap();
    (*values)[1] = 23;
    assert_eq!((*sdk.raw().demo_Object_values_get_const(pointer).unwrap())[1], 23);
    if updated {
        assert!(matches!(sdk.raw().demo_Object_Callback(pointer, Some(callback)), Err(CallError::Unavailable { .. })));
    } else {
        assert_eq!(sdk.raw().demo_Object_Callback(pointer, Some(callback)).unwrap(), 32);
    }
    let mut value = Box::pin(MaybeUninit::<types::demo_Value>::uninit());
    let value_pointer = value.as_mut().get_unchecked_mut().as_mut_ptr();
    if updated {
        std::ptr::write_bytes(value_pointer.cast::<u8>(), 0xa5, std::mem::size_of::<types::demo_Value>());
        assert!(matches!(sdk.raw().demo_Object_ValueResult(pointer, 73, value_pointer), Err(CallError::Unavailable { .. })));
        assert!(std::slice::from_raw_parts(value_pointer.cast::<u8>(), std::mem::size_of::<types::demo_Value>()).iter().all(|b| *b == 0xa5));
        assert!(matches!(sdk.raw().demo_Object_ByValue(pointer, value_pointer), Err(CallError::Unavailable { .. })));
        // Adding an overload changed the generated Rust name, but not this existing operation's ABI.
        assert!(matches!(sdk.raw().demo_Object_Fail(pointer), Err(CallError::NativeException)));
    } else {
        sdk.raw().demo_Object_ValueResult(pointer, 73, value_pointer).unwrap();
        assert_eq!(sdk.raw().demo_Object_ByValue(pointer, value_pointer).unwrap(), 73);
        assert!(matches!(sdk.raw().demo_Object_Fail(pointer), Err(CallError::NativeException)));
    }
    assert!(!fixture_dispatching());
    if updated {
        assert!(matches!(sdk.raw().demo_Object_Linked(pointer), Err(CallError::Unavailable { .. })));
    } else {
        assert_eq!(sdk.raw().demo_Object_Linked(pointer).unwrap(), 19);
    }
    assert_eq!(sdk.raw().@FREE_INT@(8).unwrap(), 9);
    if updated {
        assert!(matches!(sdk.raw().@FREE_DOUBLE@(8.0), Err(CallError::Unavailable { .. })));
    } else {
        assert_eq!(sdk.raw().@FREE_DOUBLE@(8.0).unwrap(), 8.5);
    }
    let mut copy = Box::pin(MaybeUninit::<types::demo_Object>::uninit());
    let copy_pointer = copy.as_mut().get_unchecked_mut().as_mut_ptr();
    sdk.raw().demo_Object_Make(pointer, 31, copy_pointer).unwrap();
    assert_eq!(sdk.raw().demo_Object_value_get(copy_pointer).unwrap(), 31);
    sdk.raw().demo_Object_destroy(copy_pointer).unwrap();
    sdk.raw().demo_Object_destroy(pointer).unwrap();
    assert_eq!(sdk.raw().demo_destroyed_get().unwrap(), 2);
    let mut boxed = Box::pin(MaybeUninit::<types::IntBox>::uninit());
    let boxed_pointer = boxed.as_mut().get_unchecked_mut().as_mut_ptr();
    sdk.raw().@BOX_CONSTRUCT@(97, boxed_pointer).unwrap();
    assert_eq!(sdk.raw().IntBox_Read(boxed_pointer).unwrap(), 97);
    sdk.raw().demo_WriteIntBox(boxed_pointer, 101).unwrap();
    assert_eq!(sdk.raw().IntBox_Read(boxed_pointer).unwrap(), 101);
    sdk.raw().IntBox_destroy(boxed_pointer).unwrap();
    let mut owned = Box::pin(MaybeUninit::<types::demo_Implicit>::uninit());
    let owned_pointer = owned.as_mut().get_unchecked_mut().as_mut_ptr();
    assert!(sdk.raw().@IMPLICIT_CONSTRUCT@(-1, owned_pointer).is_err());
    assert_eq!(sdk.raw().demo_living_get().unwrap(), 0);
    assert!(sdk.raw().demo_MakeImplicit(-1, owned_pointer).is_err());
    assert_eq!(sdk.raw().demo_living_get().unwrap(), 0);
    sdk.raw().demo_MakeImplicit(13, owned_pointer).unwrap();
    assert_eq!(sdk.raw().demo_living_get().unwrap(), 1);
    let mut failed_copy = Box::pin(MaybeUninit::<types::demo_Implicit>::uninit());
    let failed_pointer = failed_copy.as_mut().get_unchecked_mut().as_mut_ptr();
    assert!(sdk.raw().demo_CopyImplicit(owned_pointer, failed_pointer).is_err());
    assert_eq!(sdk.raw().demo_living_get().unwrap(), 1);
    sdk.raw().demo_Implicit_destroy(owned_pointer).unwrap();
    assert_eq!(sdk.raw().demo_living_get().unwrap(), 0);
    let mut owned_box = Box::pin(MaybeUninit::<types::OwnedIntBox>::uninit());
    let owned_box_pointer = owned_box.as_mut().get_unchecked_mut().as_mut_ptr();
    sdk.raw().@OWNED_BOX_CONSTRUCT@(11, owned_box_pointer).unwrap();
    assert_eq!(sdk.raw().demo_living_get().unwrap(), 1);
    sdk.raw().OwnedIntBox_destroy(owned_box_pointer).unwrap();
    assert_eq!(sdk.raw().demo_living_get().unwrap(), 0);
    assert!(Object::<types::demo_Object>::from_raw(&sdk, std::ptr::null_mut()).is_none());
    assert!(matches!(api::DemoObject::get(&sdk), Err(CallError::NullPointer { .. })));
    assert!(api::demo_read_nested_int(&sdk).unwrap().is_none());
    {
        let object = api::DemoObject::new(&sdk, 14).unwrap();
        let address = object.as_ptr();
        let moved = [object];
        assert_eq!(moved[0].as_ptr(), address);
        sdk.raw().demo_global_set(address).unwrap();
        assert_eq!(api::DemoObject::get(&sdk).unwrap().value().unwrap(), 14);
        sdk.raw().demo_global_set(std::ptr::null_mut()).unwrap();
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
    assert_eq!(sdk.raw().demo_destroyed_get().unwrap(), 4);
    {
        let value = api::DemoImplicit::new(&sdk, 4).unwrap();
        assert_eq!(sdk.raw().demo_living_get().unwrap(), 1);
        let copied = api::demo_copy_implicit(&sdk, &value).unwrap();
        assert_eq!(sdk.raw().demo_living_get().unwrap(), 2);
        drop(copied);
        assert_eq!(sdk.raw().demo_living_get().unwrap(), 1);
    }
    assert_eq!(sdk.raw().demo_living_get().unwrap(), 0);
    assert!(api::DemoImplicit::new(&sdk, -1).is_err());
    assert_eq!(sdk.raw().demo_living_get().unwrap(), 0);
} }
"#;
    let replacements = [
        ("OBJECT_CONSTRUCT", name("demo_Object_construct_", None)),
        ("ADD_INT", name("demo_Object_Add_", Some("i32"))),
        ("ADD_DOUBLE", name("demo_Object_Add_", Some("f64"))),
        ("MUT_REF", name("demo_Object_Ref_", Some("*mut types::demo_Object"))),
        ("CONST_REF", name("demo_Object_Ref_", Some("*const types::demo_Object"))),
        ("FREE_INT", name("demo_Overload_", Some("i32"))),
        ("FREE_DOUBLE", name("demo_Overload_", Some("f64"))),
        ("BOX_CONSTRUCT", name("IntBox_construct_", None)),
        ("IMPLICIT_CONSTRUCT", name("demo_Implicit_construct_", None)),
        ("OWNED_BOX_CONSTRUCT", name("OwnedIntBox_construct_", None)),
    ];
    let runtime = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../crates/source2rust-sys/src/lib.rs"))?
        .replace("#![doc = include_str!(\"../README.md\")]", "")
        .replace("generated/windows.rs", "generated.rs")
        .replace("generated/linux.rs", "generated.rs");
    fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../crates/source2rust-sys/src/object.rs"),
        directory.path().join("object.rs"),
    )?;
    let harness = format!("{runtime}\n{harness}");
    let harness = replacements
        .into_iter()
        .fold(harness.to_owned(), |source, (key, name)| source.replace(&format!("@{key}@"), &name));
    let harness_path = directory.path().join("harness.rs");
    fs::write(&harness_path, &harness)?;
    let executable = directory.path().join(if cfg!(windows) { "harness.exe" } else { "harness" });
    successful(
        Command::new("rustc")
            .arg("--edition=2024")
            .arg(&harness_path)
            .arg("-L")
            .arg(format!("native={}", directory.path().display()))
            .args(["-l", "dylib=fixture", "-o"])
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
    let unit = parse(&format!("{updated_fixture}\n{probes}"))?;
    check_diagnostics(&unit)?;
    let updated = model::extract(unit.get_entity(), &config)?;
    let old_contracts = emit::contracts(&model, std::env::consts::OS)?;
    let new_contracts = emit::contracts(&updated, std::env::consts::OS)?;
    assert_eq!(old_contracts["demo_Object_value_get"], new_contracts["demo_Object_value_get"]);
    assert_ne!(old_contracts["demo_Object_ValueResult"], new_contracts["demo_Object_ValueResult"]);
    assert_ne!(old_contracts["demo_Object_mode_get"], new_contracts["demo_Object_mode_get"]);
    assert_ne!(old_contracts["demo_Object_Callback"], new_contracts["demo_Object_Callback"]);
    assert_ne!(old_contracts["demo_Object_Linked"], new_contracts["demo_Object_Linked"]);
    assert!(new_contracts.values().any(|key| key == &old_contracts["demo_Object_Fail"]));
    let old_cpp = emit::generate(&model, FIXTURE, std::env::consts::OS)?.1;
    let new_cpp = emit::generate(&updated, &updated_fixture, std::env::consts::OS)?.1;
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
    let missing_destructor = model::extract(unit.get_entity(), &config)?;
    let missing_cpp = emit::generate(&missing_destructor, FIXTURE, std::env::consts::OS)?.1;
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
    let with_api = |api: serde_json::Value| serde_json::json!({
        "declarations": [], "public_api": {}, "operation_contracts": {}, "ergonomic_api": api
    }).to_string();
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
