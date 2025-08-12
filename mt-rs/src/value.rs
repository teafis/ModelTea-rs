use core::fmt::{Debug, Display};

use alloc::string::ToString;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ValueTypeMismatch;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ValueConversionError;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UnknownTypeString;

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

impl TryFrom<&str> for ValueType {
    type Error = UnknownTypeString;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Ok(match value {
            "bool" => Self::BOOL,
            "i8" => Self::I8,
            "u8" => Self::U8,
            "i16" => Self::I16,
            "u16" => Self::U16,
            "i32" => Self::I32,
            "u32" => Self::U32,
            "i64" => Self::I64,
            "u64" => Self::U64,
            "f32" => Self::F32,
            "f64" => Self::F64,
            _ => return Err(Self::Error {}),
        })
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

macro_rules! foreach_value {
    ($v:ident, $id:ident, $e:expr) => {
        match $v {
            Self::BOOL($id) => $e,
            Self::U8($id) => $e,
            Self::I8($id) => $e,
            Self::U16($id) => $e,
            Self::I16($id) => $e,
            Self::U32($id) => $e,
            Self::I32($id) => $e,
            Self::U64($id) => $e,
            Self::I64($id) => $e,
            Self::F32($id) => $e,
            Self::F64($id) => $e,
        }
    };
}

impl Value {
    pub fn get_type(&self) -> ValueType {
        match self {
            Self::BOOL(_) => ValueType::BOOL,
            Self::U8(_) => ValueType::U8,
            Self::I8(_) => ValueType::I8,
            Self::U16(_) => ValueType::U16,
            Self::I16(_) => ValueType::I16,
            Self::U32(_) => ValueType::U32,
            Self::I32(_) => ValueType::I32,
            Self::U64(_) => ValueType::U64,
            Self::I64(_) => ValueType::I64,
            Self::F32(_) => ValueType::F32,
            Self::F64(_) => ValueType::F64,
        }
    }

    pub fn into_type(self, new_type: ValueType) -> Result<Self, ValueConversionError> {
        macro_rules! generic_conversion {
            ($id:ident, $v:expr, $mac:ident, $zero:literal) => {
                match $id {
                    ValueType::BOOL => Ok(Self::BOOL($v != $zero)),
                    ValueType::U8 => Ok(Self::U8($mac!($v) as u8)),
                    ValueType::I8 => Ok(Self::I8($mac!($v) as i8)),
                    ValueType::U16 => Ok(Self::U16($mac!($v) as u16)),
                    ValueType::I16 => Ok(Self::I16($mac!($v) as i16)),
                    ValueType::U32 => Ok(Self::U32($mac!($v) as u32)),
                    ValueType::I32 => Ok(Self::I32($mac!($v) as i32)),
                    ValueType::U64 => Ok(Self::U64($mac!($v) as u64)),
                    ValueType::I64 => Ok(Self::I64($mac!($v) as i64)),
                    ValueType::F32 => Ok(Self::F32($mac!($v) as f32)),
                    ValueType::F64 => Ok(Self::F64($mac!($v) as f64)),
                }
            };
        }

        macro_rules! bool_to_num {
            ($v:expr) => {
                if $v { 1 } else { 0 }
            };
        }

        macro_rules! passthrough {
            ($v:expr) => {
                $v
            };
        }

        macro_rules! bool_conversion {
            ($id:ident, $v:expr) => {
                generic_conversion!($id, $v, bool_to_num, false)
            };
        }

        macro_rules! integer_conversion {
            ($id:ident, $v:expr) => {
                generic_conversion!($id, $v, passthrough, 0)
            };
        }

        macro_rules! float_conversion {
            ($id:ident, $v:expr) => {
                generic_conversion!($id, $v, passthrough, 0.0)
            };
        }

        match self {
            Self::BOOL(v) => bool_conversion!(new_type, v),
            Self::U8(v) => integer_conversion!(new_type, v),
            Self::I8(v) => integer_conversion!(new_type, v),
            Self::U16(v) => integer_conversion!(new_type, v),
            Self::I16(v) => integer_conversion!(new_type, v),
            Self::U32(v) => integer_conversion!(new_type, v),
            Self::I32(v) => integer_conversion!(new_type, v),
            Self::U64(v) => integer_conversion!(new_type, v),
            Self::I64(v) => integer_conversion!(new_type, v),
            Self::F32(v) => float_conversion!(new_type, v),
            Self::F64(v) => float_conversion!(new_type, v),
        }
    }
}

#[cfg(feature = "dynamic")]
impl Display for Value {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let t = self.get_type();
        foreach_value!(self, v, write!(f, "{t}:{v}"))
    }
}

#[cfg(feature = "dynamic")]
impl TryFrom<&str> for Value {
    type Error = ValueTypeMismatch;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        if let Some(v) = value.strip_prefix("bool:")
            && let Ok(val) = v.parse::<bool>()
        {
            Ok(Self::BOOL(val))
        } else if let Some(v) = value.strip_prefix("u8:")
            && let Ok(val) = v.parse::<u8>()
        {
            Ok(Self::U8(val))
        } else {
            Err(ValueTypeMismatch)
        }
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

        impl ModelValue for $t {
            fn get_value_type() -> ValueType {
                ValueType::$e
            }

            #[cfg(feature = "dynamic")]
            fn as_value(&self) -> Value {
                Value::$e(*self)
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
