use crate::{emit, headers, model, select, write_output};
use std::collections::BTreeMap;
use std::fs;

#[test]
fn generated_accessors_keep_field_types_inheritance_and_unique_names() {
    let schema = schema(&[
        "class CEntityInstance\n{\n};",
        "class CBaseEntity : public CEntityInstance\n{\nint32 m_iHealth;\nfloat32 m_flScale;\nbool m_bTakesDamage;\nint32 m_health;\nint32 m_Class;\nuint32 m_nFlags;\n};",
        "class Pawn : public CBaseEntity\n{\nBody* m_CBodyComponent;\n};",
        "class Body\n{\nInline m_inline;\n};",
        "class Inline\n{\nfloat32 m_flValue;\n};",
        "class Controller : public CBaseEntity\n{\nCHandle< Pawn > m_hPawn;\n};",
    ]);
    let files = emit::generate(&schema).unwrap();
    let entity = &files["wrappers/CBaseEntity.rs"];

    assert!(entity.contains("fn health(&self) -> i32"));
    assert!(entity.contains("fn try_health(&self) -> Result<i32, crate::ApiError>"));
    assert!(entity.contains("fn set_health(&self, value: i32) {"));
    assert!(entity.contains("fn try_set_health(&self, value: i32) -> Result<(), crate::ApiError>"));
    assert!(entity.contains("fn health_2(&self)"));
    assert!(entity.contains("fn takes_damage(&self) -> bool"));
    assert!(entity.contains("fn try_takes_damage(&self) -> Result<bool, crate::ApiError>"));
    assert!(entity.contains("fn flags(&self) -> u32"));
    assert!(files["classes/CBaseEntity.rs"].contains("pub const CLASS_2:"));
    assert!(files["classes/CBaseEntity.rs"].contains("c\"CBaseEntity\", c\"m_iHealth\""));
    assert!(files["wrappers/Pawn.rs"].contains("type Target = super::CBaseEntity;"));
    assert!(files["wrappers/Pawn.rs"].contains("fn c_body_component(&self) -> super::Body"));
    assert!(files["wrappers/Pawn.rs"].contains("`Pawn::m_CBodyComponent` (`Body*`)"));
    assert!(files["wrappers/Controller.rs"].contains("self.object().entity("));
    assert!(files["wrappers/Body.rs"].contains("self.object().follow("));
    assert!(!files.values().any(|file| file.contains("unsafe {")));
}

fn schema(definitions: &[&str]) -> model::Schema {
    headers::convert(definitions.iter().map(|text| headers::parse(text).unwrap()).collect()).unwrap()
}

#[test]
fn generates_nested_collections_strings_math_and_open_enum_values() {
    let schema = schema(&[
        "enum Flags : uint64\n{\nAll = -1,\nAlias = -1,\n};",
        "class Example\n{\nuint64 m_nWide;\nfloat64 m_flDouble;\nFlags m_Flags;\nchar[8] m_Name;\nchar* m_Text;\nCTransform m_Transform;\nCUtlVector< Flags >[2] m_Values;\nCStrongHandle< Resource > m_Resource;\n};",
    ]);
    let files = emit::generate(&schema).unwrap();
    let wrapper = &files["wrappers/Example.rs"];

    assert!(wrapper.contains("fn try_wide(&self) -> Result<u64"));
    assert!(wrapper.contains("fn try_double(&self) -> Result<f64"));
    assert!(wrapper.contains("fn set_name(&self, value: &str)"));
    assert!(wrapper.contains("fn text(&self) -> String"));
    assert!(wrapper.contains("fn try_text(&self) -> Result<String"));
    assert!(!wrapper.contains("fn set_text("));
    assert!(!wrapper.contains("fn try_set_text("));
    assert!(!wrapper.contains("fn set_resource("));
    assert!(!wrapper.contains("fn try_set_resource("));
    assert!(wrapper.contains("SchemaArray<crate::schema::SchemaVector<crate::schema::enums::Flags>>"));
    assert!(wrapper.contains("fn set_transform(&self, value: crate::schema::Transform)"));

    let enum_code: String = files["enums/Flags.rs"]
        .lines()
        .filter(|line| !line.trim_start().starts_with("///"))
        .flat_map(|line| line.chars().filter(|ch| !ch.is_whitespace()))
        .collect();

    assert!(enum_code.contains("pubstructFlags(pubu64)"));
    assert!(files["enums/Flags.rs"].contains("pub const Alias: Self = Self(-1i64 as u64)"));
}

#[test]
fn schema_reference_links_real_accessors_and_preserves_raw_enum_values() {
    let schema = schema(&[
        "class CEntityInstance\n{\n};",
        "class Base : public CEntityInstance\n{\nint32 m_iHealth;\nint32 m_health;\n};",
        "class Child : public Base\n{\nchar* m_Text;\nCHandle< Base > m_hTarget;\nBase* m_pOwner;\nUnsupported m_data;\n};",
        "enum State::Flags : uint8\n{\nAll = -1,\nAlias = 255,\n};",
        "enum Empty : uint32\n{\n};",
    ]);
    let files = emit::generate(&schema).unwrap();
    let child = &files["wrappers/Child.rs"];

    assert!(child.contains("Inherits from [`Base`](crate::schema::wrappers::Base)"));
    assert!(child.contains("| `m_Text` | `char*` | [`text()`](Self::text) → `String` | Read only |"));
    assert!(child.contains("[`target()`](Self::target) → `wrappers::Base`"));
    assert!(child.contains("[`set_target(i32)`](Self::set_target) (full handle)"));
    assert!(child.contains("| `m_pOwner` | `Base*` | [`owner()`](Self::owner)"));
    assert!(child.contains("| `m_data` | `Unsupported` | Metadata only; no typed accessor | None |"));
    assert!(!child.contains("Self::data"));
    assert!(files["wrappers/Base.rs"].contains("[`health_2()`](Self::health_2)"));
    assert!(files["wrappers/CEntityInstance.rs"].contains("No declared fields are exposed"));
    assert!(files["classes/Child.rs"].contains("crate::schema::wrappers::Child"));

    let flags = &files["enums/StateFlags.rs"];
    assert!(flags.contains("[`All`](Self::All) | `0xFF`"));
    assert!(flags.contains("[`Alias`](Self::Alias) | `0xFF`"));
    assert!(files["enums/Empty.rs"].contains("This schema revision declares no named values"));
    assert!(files["enum_types.rs"].contains("#[doc(inline)]\npub use super::enums::StateFlags::StateFlags;"));
    assert!(files["mod.rs"].contains("**3 classes**, **6 declared fields** and **2 enum types**"));
}

#[test]
fn accessor_names_reserve_try_and_set_prefixes() {
    let schema = schema(&["class Example\n{\nint32 m_iHealth;\nint32 m_tryHealth;\nint32 m_trySetHealth;\nint32 m_setHealth;\n};"]);
    let files = emit::generate(&schema).unwrap();
    let wrapper = &files["wrappers/Example.rs"];

    assert!(wrapper.contains("fn try_health(&self) -> Result<i32"));
    assert!(wrapper.contains("fn try_health_2(&self) -> i32"));
    assert!(wrapper.contains("fn try_set_health_2(&self) -> i32"));
    assert!(wrapper.contains("fn set_health_3(&self) -> i32"));
}

#[test]
fn follows_pointer_descendants_and_dependencies_before_filtering_fields() {
    let mut schema = schema(&[
        "class CBaseEntity\n{\n Component* m_pComponent;\n SkippedFieldDependency m_VoteOptions;\n};",
        "class Component\n{\n};",
        "class DerivedComponent : public Component\n{\n};",
        "class SkippedFieldDependency\n{\n};",
        "class Unrelated\n{\n};",
        "class ExampleVData\n{\n};",
    ]);
    select::select(&mut schema).unwrap();

    assert_eq!(
        schema.classes.keys().map(String::as_str).collect::<Vec<_>>(),
        [
            "CBaseEntity",
            "Component",
            "DerivedComponent",
            "ExampleVData",
            "SkippedFieldDependency"
        ]
    );
    assert_eq!(schema.classes["CBaseEntity"].fields.len(), 1);
    assert_eq!(schema.classes["DerivedComponent"].parent.as_deref(), Some("Component"));
}

#[test]
fn pointer_descendant_edges_also_apply_when_the_pointer_owner_is_not_selected() {
    let mut schema = schema(&[
        "class CBaseEntity\n{\nChild m_child;\n};",
        "class Base\n{\n};",
        "class Child : public Base\n{\n};",
        "class Grandchild : public Child\n{\n};",
        "class Unselected\n{\nBase* m_ptr;\n};",
    ]);
    select::select(&mut schema).unwrap();
    assert_eq!(
        schema.classes.keys().map(String::as_str).collect::<Vec<_>>(),
        ["Base", "CBaseEntity", "Child", "Grandchild"]
    );
}

#[test]
fn normalizes_aliases_nested_types_arrays_and_strings() {
    let schema = schema(&[
        "class GameTime_t\n{\n};",
        "class CBaseEntity\n{\nGameTime_t time;\nCTypedBitVec< 64 > bits;\nchar[32] text;\nCUtlVector< CHandle< CBaseEntity > > handles;\nvoid* opaque;\nbitfield:1 bitfield;\n};",
    ]);
    let fields = &schema.classes["CBaseEntity"].fields;

    assert_eq!(fields[0].ty.name, "float32");
    assert_eq!(fields[0].ty.category, model::Category::Builtin);
    assert_eq!(fields[1].ty.array_size, Some(8));
    assert_eq!(fields[1].ty.inner.as_ref().unwrap().name, "uint8");
    assert_eq!(fields[2].ty.array_size, Some(32));
    assert!(select::emit_field(&fields[2]));
    assert_eq!(fields[3].ty.atomic, Some(model::Atomic::Collection));

    let handle = fields[3].ty.inner.as_ref().unwrap();
    assert_eq!(handle.atomic, Some(model::Atomic::Template));
    assert_eq!(handle.inner.as_ref().unwrap().name, "CBaseEntity");
    assert!(!select::emit_field(&fields[4]));
    assert!(!select::emit_field(&fields[5]));
}

#[test]
fn preserves_enum_bits_aliases_and_unsigned_64_bit_values() {
    for size in [1, 2, 4, 8] {
        assert_eq!(emit::enum_value(-1, size), u64::MAX >> (64 - size as u32 * 8));
    }

    let schema = schema(&[
        "enum State::Flags : uint8\n{\nFirst = -1,\nAlias = 255,\n};",
        "enum Wide : uint64_t\n{\nMax = 0xFFFFFFFFFFFFFFFF,\n};",
        "enum Empty : uint32\n{\n};",
    ]);
    let files = emit::generate(&schema).unwrap();

    assert_eq!(files["enums/StateFlags.rs"].matches("value: 0xFF").count(), 2);
    assert!(files["enums/Wide.rs"].contains("value: 0xFFFFFFFFFFFFFFFF"));
    assert!(schema.enums["Empty"].items.is_empty());
}

#[test]
fn skips_metadata_comments_and_keeps_first_base_and_field_order() {
    let schema = schema(&[
        "// MGetKV3ClassDefaults = {\n// data\n// }\nclass Example : public Base, public Interface\n{\n// MNetworkEnable\nchar[260] text; // = \"https://example.com\"\nint32 number; // = 100\n}; // end",
        "enum Annotated : uint32\n{\nValue = 1, // description\n};",
    ]);
    let class = &schema.classes["Example"];

    assert_eq!(class.parent.as_deref(), Some("Base"));
    assert_eq!(
        class.fields.iter().map(|field| field.name.as_str()).collect::<Vec<_>>(),
        ["text", "number"]
    );
    assert_eq!(class.fields[0].ty.array_size, Some(260));
    assert_eq!(schema.enums["Annotated"].items[0].value, 1);
}

#[test]
fn rejects_incomplete_headers_malformed_types_cycles_and_filename_collisions() {
    assert!(headers::parse("class Incomplete\n{\nint32 value;\n").is_err());
    assert!(headers::parse("class Unsupported\n{\nvoid method();\n};").is_err());
    assert!(headers::parse("enum Bad : uint128\n{\nX = 0,\n};").is_err());

    let bad = headers::parse("class Bad\n{\nCHandle< int32 value;\n};").unwrap();
    assert!(headers::convert(vec![bad]).is_err());

    let mut cycle = schema(&["class One : public Two\n{\n};", "class Two : public One\n{\n};"]);
    assert!(select::select(&mut cycle).is_err());

    let collision = schema(&["class A::B\n{\n};", "class AB\n{\n};"]);
    assert!(emit::generate(&collision).is_err());
}

#[test]
fn resolves_shared_entity_handles_to_server_and_excludes_client_hierarchy() {
    let mut schema = schema(&[
        "class CEntityInstance\n{\n};",
        "class CBaseEntity : public CEntityInstance\n{\n};",
        "class C_BaseEntity : public CEntityInstance\n{\n};",
        "class SharedBase : public CBaseEntity\n{\n};",
        "class C_ClientPawn : public SharedBase\n{\n};",
        "class CTakeDamageInfo\n{\nCHandle< C_BaseEntity > attacker;\n};",
    ]);
    select::select(&mut schema).unwrap();

    assert!(!schema.classes.contains_key("C_BaseEntity"));
    assert!(!schema.classes.contains_key("C_ClientPawn"));

    let ty = &schema.classes["CTakeDamageInfo"].fields[0].ty;
    assert_eq!(ty.name, "CHandle< CBaseEntity >");
    assert_eq!(ty.inner.as_ref().unwrap().name, "CBaseEntity");
}

#[test]
fn loads_all_modules_prefers_server_and_keeps_additional_enums() {
    let root = std::env::temp_dir().join(format!("source2rust-headers-test-{}", std::process::id()));

    for module in ["server", "client", "entity2"] {
        fs::create_dir_all(root.join(module)).unwrap();
    }

    let files = [
        ("server/Example.h", "class Example\n{\nint32 server_value;\n};"),
        ("client/Example.h", "class Example\n{\nint32 client_value;\n};"),
        ("entity2/Shared.h", "class Shared\n{\n};"),
        ("client/Extra.h", "enum Extra : uint32\n{\nValue = 1,\n};"),
    ];

    for (path, text) in files {
        fs::write(root.join(path), text).unwrap();
    }

    let schema = headers::load(&root).unwrap();
    assert_eq!(schema.classes["Example"].fields[0].name, "server_value");
    assert!(schema.classes.contains_key("Shared"));
    assert!(schema.enums.contains_key("Extra"));
    assert!(headers::load(&root.join("server")).is_err());

    for (path, _) in files {
        fs::remove_file(root.join(path)).unwrap();
    }

    for module in ["server", "client", "entity2"] {
        fs::remove_dir(root.join(module)).unwrap();
    }

    fs::remove_dir(root).unwrap();
}

#[test]
fn regeneration_removes_stale_generated_files_and_protects_manual_files() {
    let root = std::env::temp_dir().join(format!("source2rust-schema-test-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let old = BTreeMap::from([
        ("classes/Old.rs".into(), format!("{}old\n", emit::HEADER)),
        ("wrappers/Old.rs".into(), format!("{}wrapper\n", emit::HEADER)),
    ]);
    write_output(&root, &old, false).unwrap();
    fs::write(root.join("classes/Old.rs"), old["classes/Old.rs"].replace('\n', "\r\n")).unwrap();
    write_output(&root, &old, true).unwrap();
    let new = BTreeMap::from([("classes/New.rs".into(), format!("{}new\n", emit::HEADER))]);

    assert!(write_output(&root, &new, true).is_err());
    assert!(root.join("classes/Old.rs").exists());
    write_output(&root, &new, false).unwrap();

    assert!(!root.join("classes/Old.rs").exists());
    assert!(!root.join("wrappers/Old.rs").exists());
    fs::write(root.join("classes/Manual.rs"), "manual").unwrap();

    assert!(write_output(&root, &old, false).is_err());
    assert_eq!(fs::read_to_string(root.join("classes/Manual.rs")).unwrap(), "manual");

    for file in ["classes/New.rs", "classes/Manual.rs"] {
        fs::remove_file(root.join(file)).unwrap();
    }

    for dir in ["classes", "enums", "wrappers"] {
        fs::remove_dir(root.join(dir)).unwrap();
    }

    fs::remove_dir(root).unwrap();
}
