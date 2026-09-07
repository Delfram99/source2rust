use std::fmt::Write;

use crate::Result;
use crate::emit::identifier;
use crate::model::Enum;

pub fn append(out: &mut String, name: &str, en: &Enum) -> Result<()> {
    let ident = identifier(name)?;
    let bits = en.size * 8;
    writeln!(
        out,
        "\n#[repr(transparent)]\n#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]\npub struct {ident}(pub u{bits});"
    )?;
    writeln!(out, "\n#[allow(non_upper_case_globals)]\nimpl {ident} {{")?;
    for item in &en.items {
        let constant = identifier(&item.name)?;
        writeln!(out, "    pub const {constant}: Self = Self({}i64 as u{bits});", item.value)?;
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
