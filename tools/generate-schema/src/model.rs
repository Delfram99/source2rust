// Type normalization follows CounterStrikeSharp.SchemaGen; see ../NOTICE.md.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnumItem {
    pub name: String,
    pub value: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Category {
    Builtin,
    Pointer,
    Bitfield,
    FixedArray,
    Atomic,
    DeclaredClass,
    DeclaredEnum,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Atomic {
    Basic,
    Template,
    Collection,
}

#[derive(Debug, Clone)]
pub struct FieldType {
    pub name: String,
    pub category: Category,
    pub atomic: Option<Atomic>,
    pub inner: Option<Box<FieldType>>,
    pub array_size: Option<usize>,
}

#[derive(Debug)]
pub struct Field {
    pub name: String,
    pub ty: FieldType,
}

#[derive(Debug)]
pub struct Class {
    pub name: String,
    pub parent: Option<String>,
    pub fields: Vec<Field>,
}

#[derive(Debug)]
pub struct Enum {
    pub size: u8,
    pub items: Vec<EnumItem>,
}

pub struct Schema {
    pub classes: BTreeMap<String, Class>,
    pub enums: BTreeMap<String, Enum>,
}

impl FieldType {
    pub fn normalize(mut self) -> Self {
        match self.name.as_str() {
            "VectorWS" => self.name = "Vector".into(),
            "CTransformWS" => self.name = "CTransform".into(),
            "GameTime_t" | "CNetworkedQuantizedFloat" => {
                self.name = "float32".into();
                self.category = Category::Builtin;
            }
            "CPlayerSlot" | "HSequence" | "CSplitScreenSlot" | "GameTick_t" => {
                self.name = "int32".into();
                self.category = Category::Builtin;
            }
            "AmmoIndex_t" => {
                self.name = "uint8".into();
                self.category = Category::Builtin;
            }
            "AttachmentHandle_t" => {
                self.name = "int8".into();
                self.category = Category::Builtin;
            }

            "CBitVec< 64 >" | "CTypedBitVec< 64 >" => {
                self.name = "uint8[8]".into();
                self.category = Category::FixedArray;
                self.array_size = Some(8);
                self.inner = Some(Box::new(FieldType {
                    name: "uint8".into(),
                    category: Category::Builtin,
                    atomic: None,
                    inner: None,
                    array_size: None,
                }));
            }
            _ => {}
        }

        self
    }
}
