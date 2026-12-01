use std::fmt::Write;

use crate::Result;
use crate::emit::{enum_value, identifier};
use crate::model::Enum;

pub fn append(out: &mut String, name: &str, en: &Enum) -> Result<()> {
    let ident = identifier(name)?;
    let bits = en.size * 8;
    writeln!(
        out,
        "\n/// Engine enum `{name}`, preserving its {bits}-bit representation.\n///\n/// This is an open `u{bits}` newtype, not an exhaustive Rust `enum`.\n/// Unknown values and aliases are retained. Read raw bits with `.0`, or construct\n/// a value with `{ident}(bits)`. `Default` produces zero, which need not be a named value.\n/// See the [enum guide](crate::schema::enums) for imports, matching and bit flags.\n///\n/// # Named values\n///"
    )?;
    if en.items.is_empty() {
        out.push_str("/// This schema revision declares no named values.\n");
    } else {
        writeln!(out, "/// | Constant | Raw bits (`u{bits}`) |\n/// | --- | --- |")?;
        for item in &en.items {
            writeln!(
                out,
                "/// | [`{}`](Self::{}) | `0x{:0width$X}` |",
                item.name,
                identifier(&item.name)?,
                enum_value(item.value, en.size),
                width = en.size as usize * 2
            )?;
        }
    }
    writeln!(
        out,
        "#[repr(transparent)]\n#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]\npub struct {ident}(\n    /// Raw engine bits, including values not named by this SDK revision.\n    pub u{bits}\n);"
    )?;
    writeln!(out, "\n#[allow(non_upper_case_globals)]\nimpl {ident} {{")?;

    for item in &en.items {
        let constant = identifier(&item.name)?;
        writeln!(
            out,
            "    /// Engine constant `{}` (value `{}`).\n    pub const {constant}: Self = Self({}i64 as u{bits});",
            item.name, item.value, item.value
        )?;
    }

    out.push_str("}\n");
    writeln!(
        out,
        "\nimpl crate::schema::SchemaRead for {ident} {{\n    fn read_schema(object: source2rust_host::schema::SchemaObject) -> Result<Self, crate::ApiError> {{\n        use source2rust_host::schema::ValueType;\n        Ok(Self(u{bits}::from_ne_bytes(object.read_value::<{}>(ValueType::Enum{bits})?)))\n    }}\n}}",
        en.size
    )?;
    writeln!(
        out,
        "\nimpl crate::schema::SchemaWrite for {ident} {{\n    fn write_schema_with_state(&self, object: &source2rust_host::schema::SchemaObject, change_state: bool) -> Result<(), crate::ApiError> {{\n        use source2rust_host::schema::ValueType;\n        object.write_value(ValueType::Enum{bits}, &self.0.to_ne_bytes(), change_state)\n    }}\n}}"
    )?;

    for (trait_name, method, operator) in [("BitOr", "bitor", "|"), ("BitAnd", "bitand", "&"), ("BitXor", "bitxor", "^")] {
        writeln!(
            out,
            "\nimpl core::ops::{trait_name} for {ident} {{\n    type Output = Self;\n\n    fn {method}(self, rhs: Self) -> Self {{\n        Self(self.0 {operator} rhs.0)\n    }}\n}}"
        )?;
    }

    writeln!(
        out,
        "\nimpl core::ops::Not for {ident} {{\n    type Output = Self;\n\n    fn not(self) -> Self {{\n        Self(!self.0)\n    }}\n}}"
    )?;

    Ok(())
}
