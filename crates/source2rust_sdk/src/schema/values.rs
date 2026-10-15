use source2rust_host::schema::{SchemaObject, ValueType};

use crate::ApiError;

pub trait SchemaRead: Sized {
    fn read_schema(object: SchemaObject) -> Result<Self, ApiError>;
}

pub trait SchemaWrite: SchemaRead {
    fn write_schema(&self, object: &SchemaObject) -> Result<(), ApiError> {
        self.write_schema_with_state(object, true)
    }

    fn write_schema_with_state(&self, object: &SchemaObject, change_state: bool) -> Result<(), ApiError>;
}

/// A copy of text from a char pointer whose allocation belongs to the engine.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct StringPointer(pub String);

impl SchemaRead for StringPointer {
    fn read_schema(object: SchemaObject) -> Result<Self, ApiError> {
        Ok(Self(object.read_string()?))
    }
}

macro_rules! scalar {
    ($ty:ty, $kind:ident, $size:expr) => {
        impl SchemaRead for $ty {
            fn read_schema(object: SchemaObject) -> Result<Self, ApiError> {
                Ok(Self::from_ne_bytes(object.read_value::<$size>(ValueType::$kind)?))
            }
        }

        impl SchemaWrite for $ty {
            fn write_schema_with_state(&self, object: &SchemaObject, change_state: bool) -> Result<(), ApiError> {
                object.write_value(ValueType::$kind, &self.to_ne_bytes(), change_state)
            }
        }
    };
}

scalar!(i8, Int8, 1);
scalar!(u8, UInt8, 1);
scalar!(i16, Int16, 2);
scalar!(u16, UInt16, 2);
scalar!(i32, Int32, 4);
scalar!(u32, UInt32, 4);
scalar!(i64, Int64, 8);
scalar!(u64, UInt64, 8);
scalar!(f32, Float32, 4);
scalar!(f64, Float64, 8);

impl SchemaRead for bool {
    fn read_schema(object: SchemaObject) -> Result<Self, ApiError> {
        Ok(object.read_value::<1>(ValueType::Bool)?[0] != 0)
    }
}

impl SchemaWrite for bool {
    fn write_schema_with_state(&self, object: &SchemaObject, change_state: bool) -> Result<(), ApiError> {
        object.write_value(ValueType::Bool, &[u8::from(*self)], change_state)
    }
}

impl SchemaRead for String {
    fn read_schema(object: SchemaObject) -> Result<Self, ApiError> {
        object.read_string()
    }
}

impl SchemaWrite for String {
    fn write_schema_with_state(&self, object: &SchemaObject, change_state: bool) -> Result<(), ApiError> {
        object.write_string(self, change_state)
    }
}

macro_rules! scalar_wrapper {
    ($name:ident, $inner:ty, $kind:ident, $size:expr) => {
        #[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
        pub struct $name(pub $inner);

        impl SchemaRead for $name {
            fn read_schema(object: SchemaObject) -> Result<Self, ApiError> {
                Ok(Self(<$inner>::from_ne_bytes(object.read_value::<$size>(ValueType::$kind)?)))
            }
        }

        impl SchemaWrite for $name {
            fn write_schema_with_state(&self, object: &SchemaObject, change_state: bool) -> Result<(), ApiError> {
                object.write_value(ValueType::$kind, &self.0.to_ne_bytes(), change_state)
            }
        }
    };
}

scalar_wrapper!(SchemaChar, u8, Char, 1);
scalar_wrapper!(StringToken, u32, StringToken, 4);
scalar_wrapper!(EntityIndex, i32, EntityIndex, 4);
scalar_wrapper!(WorldGroupId, u32, WorldGroupId, 4);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
/// An opaque resource binding, exposed for reading like CounterStrikeSharp's CStrongHandle.
pub struct ResourceHandle(pub u64);

impl SchemaRead for ResourceHandle {
    fn read_schema(object: SchemaObject) -> Result<Self, ApiError> {
        Ok(Self(u64::from_ne_bytes(object.read_value::<8>(ValueType::ResourceHandle)?)))
    }
}

macro_rules! float_components {
    ($name:ident, $kind:ident, $size:expr, $( $field:ident : $offset:expr ),+) => {
        #[derive(Debug, Clone, Copy, Default, PartialEq)]
        pub struct $name {
            $(pub $field: f32),+
        }

        impl SchemaRead for $name {
            fn read_schema(object: SchemaObject) -> Result<Self, ApiError> {
                let bytes = object.read_value::<$size>(ValueType::$kind)?;
                Ok(Self { $($field: f32::from_ne_bytes(bytes[$offset..$offset + 4].try_into().unwrap())),+ })
            }
        }

        impl SchemaWrite for $name {
            fn write_schema_with_state(&self, object: &SchemaObject, change_state: bool) -> Result<(), ApiError> {
                let mut bytes = [0; $size];
                $(bytes[$offset..$offset + 4].copy_from_slice(&self.$field.to_ne_bytes());)+
                object.write_value(ValueType::$kind, &bytes, change_state)
            }
        }
    };
}

float_components!(Vector2D, Vector2D, 8, x: 0, y: 4);
float_components!(Vector, Vector, 12, x: 0, y: 4, z: 8);
float_components!(Vector4D, Vector4D, 16, x: 0, y: 4, z: 8, w: 12);
float_components!(QAngle, QAngle, 12, x: 0, y: 4, z: 8);
float_components!(Quaternion, Quaternion, 16, x: 0, y: 4, z: 8, w: 12);

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl SchemaRead for Color {
    fn read_schema(object: SchemaObject) -> Result<Self, ApiError> {
        let [r, g, b, a] = object.read_value::<4>(ValueType::Color)?;
        Ok(Self { r, g, b, a })
    }
}

impl SchemaWrite for Color {
    fn write_schema_with_state(&self, object: &SchemaObject, change_state: bool) -> Result<(), ApiError> {
        object.write_value(ValueType::Color, &[self.r, self.g, self.b, self.a], change_state)
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Transform {
    pub position: Vector,
    pub orientation: Quaternion,
}

impl SchemaRead for Transform {
    fn read_schema(object: SchemaObject) -> Result<Self, ApiError> {
        let bytes = object.read_value::<32>(ValueType::Transform)?;
        let component = |offset| f32::from_ne_bytes(bytes[offset..offset + 4].try_into().unwrap());
        Ok(Self {
            position: Vector {
                x: component(0),
                y: component(4),
                z: component(8),
            },
            orientation: Quaternion {
                x: component(16),
                y: component(20),
                z: component(24),
                w: component(28),
            },
        })
    }
}

impl SchemaWrite for Transform {
    fn write_schema_with_state(&self, object: &SchemaObject, change_state: bool) -> Result<(), ApiError> {
        let mut bytes = [0; 32];
        for (offset, value) in [
            self.position.x,
            self.position.y,
            self.position.z,
            0.0,
            self.orientation.x,
            self.orientation.y,
            self.orientation.z,
            self.orientation.w,
        ]
        .into_iter()
        .enumerate()
        {
            bytes[offset * 4..offset * 4 + 4].copy_from_slice(&value.to_ne_bytes());
        }
        object.write_value(ValueType::Transform, &bytes, change_state)
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Matrix3x4(pub [[f32; 4]; 3]);

impl SchemaRead for Matrix3x4 {
    fn read_schema(object: SchemaObject) -> Result<Self, ApiError> {
        let bytes = object.read_value::<48>(ValueType::Matrix3x4)?;
        let mut value = Self::default();
        for (index, component) in value.0.iter_mut().flatten().enumerate() {
            *component = f32::from_ne_bytes(bytes[index * 4..index * 4 + 4].try_into().unwrap());
        }
        Ok(value)
    }
}

impl SchemaWrite for Matrix3x4 {
    fn write_schema_with_state(&self, object: &SchemaObject, change_state: bool) -> Result<(), ApiError> {
        let mut bytes = [0; 48];
        for (index, component) in self.0.iter().flatten().enumerate() {
            bytes[index * 4..index * 4 + 4].copy_from_slice(&component.to_ne_bytes());
        }
        object.write_value(ValueType::Matrix3x4, &bytes, change_state)
    }
}
