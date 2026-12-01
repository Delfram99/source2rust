use source2rust_abi::{NATIVE_MAX_ARGUMENTS, RSNativeType, RSNativeValue};

use super::{NativeArguments, NativeValue, sealed};

macro_rules! integer {
    ($($ty:ty => $kind:ident),* $(,)?) => {
        $(
            impl sealed::Value for $ty {}

            impl NativeValue for $ty {
                const TYPE: RSNativeType = RSNativeType::$kind;

                fn encode(self) -> RSNativeValue {
                    RSNativeValue { bits: self as u64 }
                }

                fn decode(value: RSNativeValue) -> Self {
                    value.bits as Self
                }
            }
        )*
    };
}

integer!(
    i8 => Int8,
    u8 => UInt8,
    i16 => Int16,
    u16 => UInt16,
    i32 => Int32,
    u32 => UInt32,
    i64 => Int64,
    u64 => UInt64,
    isize => Int64,
    usize => UInt64,
);

impl sealed::Value for bool {}

impl NativeValue for bool {
    const TYPE: RSNativeType = RSNativeType::Bool;

    fn encode(self) -> RSNativeValue {
        RSNativeValue { bits: u64::from(self) }
    }

    fn decode(value: RSNativeValue) -> Self {
        value.bits as u8 != 0
    }
}

impl sealed::Value for () {}

impl NativeValue for () {
    const TYPE: RSNativeType = RSNativeType::Void;

    fn encode(self) -> RSNativeValue {
        RSNativeValue::default()
    }

    fn decode(_: RSNativeValue) -> Self {}
}

macro_rules! float {
    ($ty:ty, $bits:ty, $kind:ident) => {
        impl sealed::Value for $ty {}

        impl NativeValue for $ty {
            const TYPE: RSNativeType = RSNativeType::$kind;

            fn encode(self) -> RSNativeValue {
                RSNativeValue {
                    bits: self.to_bits() as u64,
                }
            }

            fn decode(value: RSNativeValue) -> Self {
                Self::from_bits(value.bits as $bits)
            }
        }
    };
}

float!(f32, u32, Float32);
float!(f64, u64, Float64);

macro_rules! pointer {
    ($qualifier:ident) => {
        impl<T: 'static> sealed::Value for *$qualifier T {}

        impl<T: 'static> NativeValue for *$qualifier T {
            const TYPE: RSNativeType = RSNativeType::Pointer;

            fn encode(self) -> RSNativeValue {
                RSNativeValue { bits: self as u64 }
            }

            fn decode(value: RSNativeValue) -> Self {
                value.bits as Self
            }
        }
    };
}

pointer!(const);
pointer!(mut);

impl sealed::Arguments for () {}

impl NativeArguments for () {
    const TYPES: &'static [RSNativeType] = &[];

    fn encode(self) -> [RSNativeValue; NATIVE_MAX_ARGUMENTS] {
        [RSNativeValue::default(); NATIVE_MAX_ARGUMENTS]
    }

    fn decode(_: &[RSNativeValue]) -> Self {}
}

macro_rules! arguments {
    ($($ty:ident:$index:tt),+) => {
        impl<$($ty: NativeValue),+> sealed::Arguments for ($($ty,)+) {}

        impl<$($ty: NativeValue),+> NativeArguments for ($($ty,)+) {
            const TYPES: &'static [RSNativeType] = &[$($ty::TYPE,)+];

            fn encode(self) -> [RSNativeValue; NATIVE_MAX_ARGUMENTS] {
                let mut values = [RSNativeValue::default(); NATIVE_MAX_ARGUMENTS];
                $(values[$index] = self.$index.encode();)+
                values
            }

            fn decode(values: &[RSNativeValue]) -> Self {
                ($($ty::decode(values[$index]),)+)
            }
        }
    };
}

arguments!(A: 0);
arguments!(A: 0, B: 1);
arguments!(A: 0, B: 1, C: 2);
arguments!(A: 0, B: 1, C: 2, D: 3);
arguments!(A: 0, B: 1, C: 2, D: 3, E: 4);
arguments!(A: 0, B: 1, C: 2, D: 3, E: 4, F: 5);
arguments!(A: 0, B: 1, C: 2, D: 3, E: 4, F: 5, G: 6);
arguments!(A: 0, B: 1, C: 2, D: 3, E: 4, F: 5, G: 6, H: 7);
arguments!(A: 0, B: 1, C: 2, D: 3, E: 4, F: 5, G: 6, H: 7, I: 8);
arguments!(A: 0, B: 1, C: 2, D: 3, E: 4, F: 5, G: 6, H: 7, I: 8, J: 9);
arguments!(A: 0, B: 1, C: 2, D: 3, E: 4, F: 5, G: 6, H: 7, I: 8, J: 9, K: 10);
arguments!(A: 0, B: 1, C: 2, D: 3, E: 4, F: 5, G: 6, H: 7, I: 8, J: 9, K: 10, L: 11);
arguments!(A: 0, B: 1, C: 2, D: 3, E: 4, F: 5, G: 6, H: 7, I: 8, J: 9, K: 10, L: 11, M: 12);
arguments!(A: 0, B: 1, C: 2, D: 3, E: 4, F: 5, G: 6, H: 7, I: 8, J: 9, K: 10, L: 11, M: 12, N: 13);
arguments!(A: 0, B: 1, C: 2, D: 3, E: 4, F: 5, G: 6, H: 7, I: 8, J: 9, K: 10, L: 11, M: 12, N: 13, O: 14);
arguments!(A: 0, B: 1, C: 2, D: 3, E: 4, F: 5, G: 6, H: 7, I: 8, J: 9, K: 10, L: 11, M: 12, N: 13, O: 14, P: 15);
