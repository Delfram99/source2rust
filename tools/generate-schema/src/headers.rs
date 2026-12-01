use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use crate::Result;
use crate::model::{Atomic, Category, Class, Enum, EnumItem, Field, FieldType, Schema};

#[derive(Debug, PartialEq, Eq)]
pub struct RawClass {
    name: String,
    parent: Option<String>,
    fields: Vec<(String, String)>,
}

pub enum Definition {
    Class(RawClass),
    Enum(String, Enum),
}

pub fn load(root: &Path) -> Result<Schema> {
    if !root.join("server").is_dir() {
        return Err(format!("{} must point to the full DumpSource2/schemas directory", root.display()).into());
    }

    let mut paths = Vec::new();
    visit(root, &mut paths)?;
    paths.sort_by(|left, right| priority(left).cmp(&priority(right)).then_with(|| left.cmp(right)));

    let mut definitions = Vec::new();
    for path in paths {
        let text = fs::read_to_string(&path)?;
        definitions.push(parse(&text).map_err(|error| format!("{}: {error}", path.display()))?);
    }

    convert(definitions)
}

fn priority(path: &Path) -> u8 {
    match path.parent().and_then(Path::file_name).and_then(|name| name.to_str()) {
        Some("server") => 0,
        Some("client") => 2,
        _ => 1,
    }
}

fn visit(root: &Path, paths: &mut Vec<PathBuf>) -> Result<()> {
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        if kind.is_dir() {
            visit(&entry.path(), paths)?;
        } else if kind.is_file() && entry.path().extension().is_some_and(|ext| ext == "h") {
            paths.push(entry.path());
        }
    }

    Ok(())
}

pub fn parse(text: &str) -> Result<Definition> {
    let lines: Vec<_> = text
        .trim_start_matches('\u{feff}')
        .lines()
        .map(|line| line.split_once("//").map_or(line, |(declaration, _)| declaration).trim())
        .filter(|line| !line.is_empty())
        .collect();

    if lines.len() < 3 || lines[1] != "{" || lines.last() != Some(&"};") {
        return Err("expected a class or enum definition with a complete body".into());
    }

    let declaration = lines[0];
    let body = &lines[2..lines.len() - 1];
    if let Some(class) = declaration.strip_prefix("class ") {
        parse_class(class, body)
    } else if let Some(enumeration) = declaration.strip_prefix("enum ") {
        parse_enum(enumeration, body)
    } else {
        Err(format!("unsupported declaration: {declaration}").into())
    }
}

fn parse_class(declaration: &str, body: &[&str]) -> Result<Definition> {
    let (name, bases) = declaration
        .split_once(" : ")
        .map_or((declaration, None), |(name, bases)| (name, Some(bases)));
    let parent = bases
        .map(|bases| {
            bases
                .split(',')
                .next()
                .unwrap()
                .trim()
                .strip_prefix("public ")
                .ok_or("expected public base class")
                .map(str::to_owned)
        })
        .transpose()?;

    let mut fields = Vec::new();
    let mut names = BTreeSet::new();

    for line in body {
        let declaration = line.strip_suffix(';').ok_or_else(|| format!("unsupported field: {line}"))?;
        let (ty, field) = declaration
            .rsplit_once(char::is_whitespace)
            .ok_or_else(|| format!("unsupported field: {line}"))?;
        if field.is_empty() || !field.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') || !names.insert(field) {
            return Err(format!("invalid or duplicate field: {field}").into());
        }

        fields.push((field.to_owned(), ty.trim().to_owned()));
    }

    Ok(Definition::Class(RawClass {
        name: name.to_owned(),
        parent,
        fields,
    }))
}

fn parse_enum(declaration: &str, body: &[&str]) -> Result<Definition> {
    let (name, underlying) = declaration.split_once(" : ").ok_or("enum has no underlying type")?;
    let size = match underlying.trim_end_matches("_t") {
        "uint8" | "int8" => 1,
        "uint16" | "int16" => 2,
        "uint32" | "int32" => 4,
        "uint64" | "int64" => 8,
        _ => return Err(format!("unsupported enum underlying type: {underlying}").into()),
    };

    let mut items = Vec::new();
    for line in body {
        let (name, value) = line
            .trim_end_matches(',')
            .split_once('=')
            .ok_or_else(|| format!("unsupported enum item: {line}"))?;
        let value = value.trim();
        let number = if let Some(hex) = value.strip_prefix("0x") {
            i128::from_str_radix(hex, 16)?
        } else {
            value.parse::<i128>()?
        };
        if number < i64::MIN as i128 || number > u64::MAX as i128 {
            return Err(format!("enum value outside 64 bits: {value}").into());
        }

        items.push(EnumItem {
            name: name.trim().to_owned(),
            value: number as i64,
        });
    }

    Ok(Definition::Enum(name.to_owned(), Enum { size, items }))
}

pub fn convert(definitions: Vec<Definition>) -> Result<Schema> {
    let mut raw = BTreeMap::new();
    let mut enums = BTreeMap::new();

    for definition in definitions {
        match definition {
            Definition::Class(class) => {
                raw.entry(class.name.clone()).or_insert(class);
            }
            Definition::Enum(name, en) => {
                enums.entry(name).or_insert(en);
            }
        }
    }

    let has_server_entities = raw.contains_key("CBaseEntity");
    let mut classes = BTreeMap::new();

    for (name, class) in &raw {
        if has_server_entities && is_client_entity(name, &raw)? {
            continue;
        }

        let mut fields = Vec::new();
        for (field, ty) in &class.fields {
            // Shared classes dumped under client use the client spelling of this server entity type.
            let normalized = (has_server_entities && ty.contains("C_BaseEntity")).then(|| server_type(ty));
            let ty = parse_type(normalized.as_deref().unwrap_or(ty), &raw, &enums).map_err(|error| format!("{name}::{field}: {error}"))?;
            fields.push(Field { name: field.clone(), ty });
        }

        classes.insert(
            name.clone(),
            Class {
                name: name.clone(),
                parent: class.parent.clone(),
                fields,
            },
        );
    }

    Ok(Schema { classes, enums })
}

fn is_client_entity(name: &str, classes: &BTreeMap<String, RawClass>) -> Result<bool> {
    let mut current = Some(name);
    let mut seen = BTreeSet::new();

    while let Some(name) = current {
        if !seen.insert(name) {
            return Err(format!("inheritance cycle at {name}").into());
        }
        if name.starts_with("C_") {
            return Ok(true);
        }

        current = classes.get(name).and_then(|class| class.parent.as_deref());
    }

    Ok(false)
}

fn server_type(source: &str) -> String {
    let mut result = String::new();
    let mut token = String::new();

    for c in source.chars().chain(std::iter::once(' ')) {
        if c.is_ascii_alphanumeric() || c == '_' || c == ':' {
            token.push(c);
        } else {
            result.push_str(if token == "C_BaseEntity" { "CBaseEntity" } else { &token });
            token.clear();
            result.push(c);
        }
    }

    result.pop();
    result
}

fn parse_type(source: &str, classes: &BTreeMap<String, RawClass>, enums: &BTreeMap<String, Enum>) -> Result<FieldType> {
    let source = source.trim();
    if let Some(element) = source.strip_suffix('*') {
        return Ok(FieldType {
            name: "unknown".into(),
            category: Category::Pointer,
            atomic: None,
            inner: Some(Box::new(parse_type(element, classes, enums)?)),
            array_size: None,
        });
    }

    if source.ends_with(']') {
        let (element, count) = source.rsplit_once('[').ok_or("array has no opening bracket")?;
        let count: usize = count.trim_end_matches(']').parse()?;
        let inner = parse_type(element, classes, enums)?;
        return Ok(FieldType {
            name: format!("{}[{count}]", inner.name),
            category: Category::FixedArray,
            atomic: None,
            inner: Some(Box::new(inner)),
            array_size: Some(count),
        });
    }

    if source.starts_with("bitfield:") {
        return Ok(FieldType {
            name: source.into(),
            category: Category::Bitfield,
            atomic: None,
            inner: None,
            array_size: None,
        });
    }

    let builtin = [
        "float32", "float64", "int8", "int16", "int32", "int64", "uint8", "uint16", "uint32", "uint64", "bool", "char", "void",
    ];
    let category = if builtin.contains(&source) {
        Category::Builtin
    } else if classes.contains_key(source) {
        Category::DeclaredClass
    } else if enums.contains_key(source) {
        Category::DeclaredEnum
    } else {
        Category::Atomic
    };

    let atomic = (category == Category::Atomic).then(|| {
        if source.contains("CUtlVector") || source.contains("CNetworkUtlVectorBase") {
            Atomic::Collection
        } else if source.contains("CHandle") || source.contains("CWeakHandle") {
            Atomic::Template
        } else {
            Atomic::Basic
        }
    });

    let inner = if let Some(open) = source.find('<') {
        let body = source[open + 1..].strip_suffix('>').ok_or("unterminated template")?;
        let mut depth = 0usize;
        let mut end = body.len();

        for (i, c) in body.char_indices() {
            match c {
                '<' => depth += 1,
                '>' => depth = depth.checked_sub(1).ok_or("unbalanced template")?,
                ',' if depth == 0 => {
                    end = i;
                    break;
                }
                _ => {}
            }
        }

        if depth != 0 {
            return Err("unbalanced template".into());
        }

        let argument = body[..end].trim();
        if argument.is_empty() {
            return Err("empty template argument".into());
        }

        Some(Box::new(if argument.parse::<i128>().is_ok() {
            FieldType {
                name: "unknown".into(),
                category: Category::None,
                atomic: None,
                inner: None,
                array_size: None,
            }
        } else {
            parse_type(argument, classes, enums)?
        }))
    } else {
        None
    };

    Ok(FieldType {
        name: source.into(),
        category,
        atomic,
        inner,
        array_size: None,
    }
    .normalize())
}
