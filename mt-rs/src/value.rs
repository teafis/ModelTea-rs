use core::fmt::{Debug, Display};

use alloc::string::ToString;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ValueTypeMismatch;

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
#[repr(u32)]
pub enum ValueType {
    BOOL,
    I8,
    U8,
    I16,
    U16,
    I32,
    U32,
    I64,
    U64,
    F32,
    F64,
}

impl ValueType {
    pub const ALL_TYPES: &[ValueType] = &[
        ValueType::BOOL,
        ValueType::I8,
        ValueType::U8,
        ValueType::I16,
        ValueType::U16,
        ValueType::I32,
        ValueType::U32,
        ValueType::I64,
        ValueType::U64,
        ValueType::F32,
        ValueType::F64,
    ];
}

impl Display for ValueType {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::BOOL => write!(f, "bool"),
            Self::I8 => write!(f, "i8"),
            Self::U8 => write!(f, "u8"),
            Self::I16 => write!(f, "i16"),
            Self::U16 => write!(f, "u16"),
            Self::I32 => write!(f, "i32"),
            Self::U32 => write!(f, "u32"),
            Self::I64 => write!(f, "i64"),
            Self::U64 => write!(f, "u64"),
            Self::F32 => write!(f, "f32"),
            Self::F64 => write!(f, "f64"),
        }
    }
}

#[cfg(feature = "dynamic")]
#[derive(Copy, Clone, PartialEq, PartialOrd)]
pub enum Value {
    BOOL(bool),
    I8(i8),
    U8(u8),
    I16(i16),
    U16(u16),
    I32(i32),
    U32(u32),
    I64(i64),
    U64(u64),
    F32(f32),
    F64(f64),
}

#[cfg(feature = "dynamic")]
impl Display for Value {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::BOOL(v) => write!(f, "{v}"),
            Self::I8(v) => write!(f, "{v}"),
            Self::U8(v) => write!(f, "{v}"),
            Self::I16(v) => write!(f, "{v}"),
            Self::U16(v) => write!(f, "{v}"),
            Self::I32(v) => write!(f, "{v}"),
            Self::U32(v) => write!(f, "{v}"),
            Self::I64(v) => write!(f, "{v}"),
            Self::U64(v) => write!(f, "{v}"),
            Self::F32(v) => write!(f, "{v}"),
            Self::F64(v) => write!(f, "{v}"),
        }
    }
}

#[cfg(feature = "dynamic")]
impl TryFrom<&str> for Value {
    type Error = ValueTypeMismatch;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        panic!()
    }
}

pub trait ModelValue: Debug + Clone + Copy + ToString + Default + TryFrom<Value> {
    fn get_value_type() -> ValueType;

    #[cfg(feature = "dynamic")]
    fn as_value(&self) -> Value;
}

macro_rules! value_from {
    ($t:ty, $e:ident) => {
        impl TryFrom<Value> for $t {
            type Error = ValueTypeMismatch;

            fn try_from(value: Value) -> Result<Self, Self::Error> {
                if let Value::$e(b) = value {
                    Ok(b)
                } else {
                    Err(ValueTypeMismatch)
                }
            }
        }
    };
}

value_from!(bool, BOOL);
value_from!(i8, I8);
value_from!(u8, U8);
value_from!(i16, I16);
value_from!(u16, U16);
value_from!(i32, I32);
value_from!(u32, U32);
value_from!(i64, I64);
value_from!(u64, U64);
value_from!(f32, F32);
value_from!(f64, F64);

impl ModelValue for bool {
    fn get_value_type() -> ValueType {
        ValueType::BOOL
    }

    #[cfg(feature = "dynamic")]
    fn as_value(&self) -> Value {
        Value::BOOL(*self)
    }
}

impl ModelValue for i8 {
    fn get_value_type() -> ValueType {
        ValueType::I8
    }

    #[cfg(feature = "dynamic")]
    fn as_value(&self) -> Value {
        Value::I8(*self)
    }
}

impl ModelValue for u8 {
    fn get_value_type() -> ValueType {
        ValueType::U8
    }

    #[cfg(feature = "dynamic")]
    fn as_value(&self) -> Value {
        Value::U8(*self)
    }
}

impl ModelValue for i16 {
    fn get_value_type() -> ValueType {
        ValueType::I16
    }

    #[cfg(feature = "dynamic")]
    fn as_value(&self) -> Value {
        Value::I16(*self)
    }
}

impl ModelValue for u16 {
    fn get_value_type() -> ValueType {
        ValueType::U16
    }

    #[cfg(feature = "dynamic")]
    fn as_value(&self) -> Value {
        Value::U16(*self)
    }
}

impl ModelValue for i32 {
    fn get_value_type() -> ValueType {
        ValueType::I32
    }

    #[cfg(feature = "dynamic")]
    fn as_value(&self) -> Value {
        Value::I32(*self)
    }
}

impl ModelValue for u32 {
    fn get_value_type() -> ValueType {
        ValueType::U32
    }

    #[cfg(feature = "dynamic")]
    fn as_value(&self) -> Value {
        Value::U32(*self)
    }
}

impl ModelValue for i64 {
    fn get_value_type() -> ValueType {
        ValueType::I64
    }

    #[cfg(feature = "dynamic")]
    fn as_value(&self) -> Value {
        Value::I64(*self)
    }
}

impl ModelValue for u64 {
    fn get_value_type() -> ValueType {
        ValueType::U64
    }

    #[cfg(feature = "dynamic")]
    fn as_value(&self) -> Value {
        Value::U64(*self)
    }
}

impl ModelValue for f32 {
    fn get_value_type() -> ValueType {
        ValueType::F32
    }

    #[cfg(feature = "dynamic")]
    fn as_value(&self) -> Value {
        Value::F32(*self)
    }
}

impl ModelValue for f64 {
    fn get_value_type() -> ValueType {
        ValueType::F64
    }

    #[cfg(feature = "dynamic")]
    fn as_value(&self) -> Value {
        Value::F64(*self)
    }
}
