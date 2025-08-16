extern crate std;

use crate::{
    Block,
    blocks::{
        ADD_BLOCK, CONSTANT_BLOCK, DIV_BLOCK, MOD_BLOCK, MUL_BLOCK, SUB_BLOCK, VARIABLE_BLOCK,
    },
    value::{ModelValue, Value, ValueType, ValueTypeMismatch},
};
use alloc::{boxed::Box, string::String, vec::Vec};
use regex::Regex;
use std::{collections::HashMap, sync::LazyLock};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DynamicError;

impl From<ValueTypeMismatch> for DynamicError {
    fn from(_value: ValueTypeMismatch) -> Self {
        Self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DynamicPort {
    pub name: &'static str,
    pub display_name: &'static str,
    pub ty: ValueType,
}

impl DynamicPort {
    pub fn new(name: &'static str, ty: ValueType) -> Self {
        Self {
            name,
            display_name: name,
            ty,
        }
    }

    pub fn new_display(name: &'static str, display_name: &'static str, ty: ValueType) -> Self {
        Self {
            name,
            display_name,
            ty,
        }
    }
}

#[derive(Clone, PartialEq)]
pub enum DynamicParameter {
    TimeStep(f64),
    ConstantVal(Value),
    Pointer(ValuePointer),
}

pub trait DynamicBlock: Block {
    fn get_name(&self) -> String;
    fn get_inports(&self) -> Vec<DynamicPort>;
    fn get_outports(&self) -> Vec<DynamicPort>;
    #[allow(unused_variables)]
    fn set_parameter(&mut self, param: DynamicParameter) -> Result<(), DynamicError> {
        Err(DynamicError)
    }
    fn set_inport(&mut self, port: usize, val: Value) -> Result<(), DynamicError>;
    fn get_inport(&mut self, port: usize) -> Result<Value, DynamicError>;
    fn get_outport(&mut self, port: usize) -> Result<Value, DynamicError>;
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct BasicTypeMask(pub(crate) u32);

impl BasicTypeMask {
    const MAPPING: &[(u32, ValueType)] = &[
        (1 << 0, ValueType::BOOL),
        (1 << 1, ValueType::U8),
        (1 << 2, ValueType::I8),
        (1 << 3, ValueType::U16),
        (1 << 4, ValueType::I16),
        (1 << 5, ValueType::U32),
        (1 << 6, ValueType::I32),
        (1 << 7, ValueType::U64),
        (1 << 8, ValueType::I64),
        (1 << 9, ValueType::F32),
        (1 << 10, ValueType::F64),
    ];

    pub const SIGNED_INTEGER: BasicTypeMask = BasicTypeMask::from_value_types(&[
        ValueType::I8,
        ValueType::I16,
        ValueType::I32,
        ValueType::I64,
    ]);
    pub const UNSIGNED_INTEGER: BasicTypeMask = BasicTypeMask::from_value_types(&[
        ValueType::U8,
        ValueType::U16,
        ValueType::U32,
        ValueType::U64,
    ]);
    pub const FLOAT: Self = BasicTypeMask::from_value_types(&[ValueType::F32, ValueType::F64]);
    pub const INTEGER: Self =
        BasicTypeMask(BasicTypeMask::SIGNED_INTEGER.0 | BasicTypeMask::UNSIGNED_INTEGER.0);
    pub const NUMERIC: Self = BasicTypeMask(BasicTypeMask::INTEGER.0 | BasicTypeMask::FLOAT.0);

    pub fn to_value_types(&self) -> Vec<ValueType> {
        let mut vals = Vec::new();

        for (bt, vt) in Self::MAPPING {
            if (self.0 & *bt as u32) != 0 {
                vals.push(*vt);
            }
        }

        vals
    }

    pub const fn has_type(&self, t: ValueType) -> bool {
        let mut i = 0;
        while i < Self::MAPPING.len() {
            let (msk, it) = Self::MAPPING[i];
            if (t as u32) == (it as u32) {
                return (self.0 & msk) != 0;
            }
            i += 1;
        }

        false
    }

    pub const fn to_value_type(&self) -> Option<ValueType> {
        let vals = self.0.count_ones();
        if vals == 0 {
            None
        } else if vals == 1 {
            let mut i = 0;
            while i < Self::MAPPING.len() {
                if (self.0 & Self::MAPPING[i].0) != 0 {
                    return Some(Self::MAPPING[i].1);
                }
                i += 1;
            }

            panic!("no valid mapping found");
        } else {
            panic!("unsupported number of entries");
        }
    }

    pub const fn from_value_type(t: ValueType) -> Self {
        let mut j = 0;
        while j < Self::MAPPING.len() {
            if (t as u32) == (Self::MAPPING[j].1 as u32) {
                return Self(Self::MAPPING[j].0);
            }
            j += 1;
        }
        panic!("type not found!");
    }

    pub const fn from_value_types(types: &[ValueType]) -> Self {
        let mut i = 0;
        let mut mask = 0;
        while i < types.len() {
            let mut j = 0;
            let t = types[i];
            while j < Self::MAPPING.len() {
                if (t as u32) == (Self::MAPPING[j].1 as u32) {
                    mask |= Self::MAPPING[j].0;
                    break;
                }
                j += 1;
            }
            i += 1;
        }
        Self(mask)
    }
}

pub enum ArgumentType {
    TimeStep,
    Constant,
    Pointer,
}

#[derive(Clone, PartialEq, PartialOrd)]
pub enum ValuePointer {
    BOOL(*mut bool),
    I8(*mut i8),
    U8(*mut u8),
    I16(*mut i16),
    U16(*mut u16),
    I32(*mut i32),
    U32(*mut u32),
    I64(*mut i64),
    U64(*mut u64),
    F32(*mut f32),
    F64(*mut f64),
}

impl ValuePointer {
    pub fn of_type<T: ModelValue>(&self) -> Result<*mut T, ValueTypeMismatch> {
        let t = T::get_value_type();
        let r: *mut T = match *self {
            Self::BOOL(v) if matches!(t, ValueType::BOOL) => v as *mut T,
            Self::U8(v) if matches!(t, ValueType::U8) => v as *mut T,
            Self::I8(v) if matches!(t, ValueType::I8) => v as *mut T,
            Self::U16(v) if matches!(t, ValueType::U16) => v as *mut T,
            Self::I16(v) if matches!(t, ValueType::I16) => v as *mut T,
            Self::U32(v) if matches!(t, ValueType::U32) => v as *mut T,
            Self::I32(v) if matches!(t, ValueType::I32) => v as *mut T,
            Self::U64(v) if matches!(t, ValueType::U64) => v as *mut T,
            Self::I64(v) if matches!(t, ValueType::I64) => v as *mut T,
            Self::F32(v) if matches!(t, ValueType::F32) => v as *mut T,
            Self::F64(v) if matches!(t, ValueType::F64) => v as *mut T,
            _ => return Err(ValueTypeMismatch),
        };

        Ok(r)
    }
}

#[derive(Clone)]
pub struct BlockInfo {
    pub name: &'static str,
    pub arguments: &'static [ArgumentType],
    pub num_input: usize,
    pub num_output: usize,
    pub map_funcs: BlockFuncs,
}

pub type BlockFunc = fn() -> Box<dyn DynamicBlock>;

#[derive(Copy, Clone)]
pub struct BlockFuncs {
    pub(crate) create_u8: Option<BlockFunc>,
    pub(crate) create_u16: Option<BlockFunc>,
    pub(crate) create_u32: Option<BlockFunc>,
    pub(crate) create_u64: Option<BlockFunc>,
    pub(crate) create_i8: Option<BlockFunc>,
    pub(crate) create_i16: Option<BlockFunc>,
    pub(crate) create_i32: Option<BlockFunc>,
    pub(crate) create_i64: Option<BlockFunc>,
    pub(crate) create_f32: Option<BlockFunc>,
    pub(crate) create_f64: Option<BlockFunc>,
    pub(crate) create_bool: Option<BlockFunc>,
}

impl BlockFuncs {
    const fn get_func_for_type(&self, ty: ValueType) -> Option<BlockFunc> {
        match ty {
            ValueType::BOOL => self.create_bool,
            ValueType::U8 => self.create_u8,
            ValueType::U16 => self.create_u16,
            ValueType::U32 => self.create_u32,
            ValueType::U64 => self.create_u64,
            ValueType::I8 => self.create_i8,
            ValueType::I16 => self.create_i16,
            ValueType::I32 => self.create_i32,
            ValueType::I64 => self.create_i64,
            ValueType::F32 => self.create_f32,
            ValueType::F64 => self.create_f64,
        }
    }

    pub fn create_func(&self, ty: ValueType) -> Result<Box<dyn DynamicBlock>, DynamicError> {
        if let Some(f) = self.get_func_for_type(ty) {
            Ok(f())
        } else {
            Err(DynamicError)
        }
    }

    pub const fn type_mask(&self) -> BasicTypeMask {
        let mut mask = 0;
        let mut i = 0;

        while i < BasicTypeMask::MAPPING.len() {
            let t = BasicTypeMask::MAPPING[i].1;
            if let Some(_) = self.get_func_for_type(t) {
                mask |= BasicTypeMask::from_value_type(t).0;
            }
            i += 1;
        }

        BasicTypeMask(mask)
    }
}

macro_rules! gen_block_func {
    ($block:ident, $t:ty) => {
        const { Some(|| alloc::boxed::Box::new($block::<$t>::default())) }
    };
}

macro_rules! generate_numeric_funcs {
    ( $block:ident ) => {
        const {
            use $crate::dynamic::gen_block_func;
            $crate::dynamic::BlockFuncs {
                create_u8: gen_block_func!($block, u8),
                create_u16: gen_block_func!($block, u16),
                create_u32: gen_block_func!($block, u32),
                create_u64: gen_block_func!($block, u64),
                create_i8: gen_block_func!($block, i8),
                create_i16: gen_block_func!($block, i16),
                create_i32: gen_block_func!($block, i32),
                create_i64: gen_block_func!($block, i64),
                create_f32: gen_block_func!($block, f32),
                create_f64: gen_block_func!($block, f64),
                create_bool: None,
            }
        }
    };
}

macro_rules! generate_all_funcs {
    ( $block:ident ) => {
        const {
            use $crate::dynamic::gen_block_func;
            $crate::dynamic::BlockFuncs {
                create_u8: gen_block_func!($block, u8),
                create_u16: gen_block_func!($block, u16),
                create_u32: gen_block_func!($block, u32),
                create_u64: gen_block_func!($block, u64),
                create_i8: gen_block_func!($block, i8),
                create_i16: gen_block_func!($block, i16),
                create_i32: gen_block_func!($block, i32),
                create_i64: gen_block_func!($block, i64),
                create_f32: gen_block_func!($block, f32),
                create_f64: gen_block_func!($block, f64),
                create_bool: gen_block_func!($block, bool),
            }
        }
    };
}

pub(crate) use gen_block_func;
pub(crate) use generate_all_funcs;
pub(crate) use generate_numeric_funcs;

static BLOCK_ARRAY: &'static [&'static BlockInfo] = &[
    &ADD_BLOCK,
    &SUB_BLOCK,
    &MUL_BLOCK,
    &DIV_BLOCK,
    &MOD_BLOCK,
    &CONSTANT_BLOCK,
    &VARIABLE_BLOCK,
];

static BLOCKS: LazyLock<HashMap<&'static str, &'static BlockInfo>> =
    LazyLock::<HashMap<&'static str, &'static BlockInfo>>::new(|| {
        let mut map = HashMap::new();
        for info in BLOCK_ARRAY {
            map.insert(info.name, *info);
        }
        map
    });

pub fn get_block_info() -> &'static [&'static BlockInfo] {
    return BLOCK_ARRAY;
}

pub fn create_block_type(name: &str, ty: ValueType) -> Result<Box<dyn DynamicBlock>, DynamicError> {
    if let Some(block) = BLOCKS.get(name) {
        block.map_funcs.create_func(ty)
    } else {
        Err(DynamicError)
    }
}

pub fn create_block(name: &str) -> Result<Box<dyn DynamicBlock>, DynamicError> {
    const NAME_REGEX: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^(?<name>\w+)<(?<type>\w+)>$").unwrap());

    if let Some(val) = NAME_REGEX.captures(name) {
        let block = match val.name("name") {
            Some(v) => v.as_str(),
            None => return Err(DynamicError),
        };
        let ty_name = match val.name("type") {
            Some(v) => v.as_str(),
            None => return Err(DynamicError),
        };

        let ty = match ValueType::try_from(ty_name) {
            Ok(v) => v,
            Err(_) => return Err(DynamicError),
        };

        create_block_type(block, ty)
    } else {
        Err(DynamicError)
    }
}

#[cfg(test)]
mod test {
    use crate::{
        dynamic::{BLOCKS, create_block_type},
        value::ValueType,
    };

    #[test]
    fn test_block_types() {
        for (bn, bi) in BLOCKS.iter() {
            let msk = bi.map_funcs.type_mask();

            for t in ValueType::ALL_TYPES.iter().copied() {
                if msk.has_type(t) {
                    assert!(create_block_type(bn, t).is_ok());
                } else {
                    assert!(create_block_type(bn, t).is_err());
                }
            }
        }
    }

    #[test]
    fn create_add_block() {
        assert!(create_block_type("add", ValueType::F32).is_ok());
        assert!(create_block_type("add", ValueType::U32).is_ok());
        assert!(create_block_type("add", ValueType::I8).is_ok());
        assert!(create_block_type("add", ValueType::BOOL).is_err());
    }

    #[test]
    fn create_sub_block() {
        assert!(create_block_type("sub", ValueType::F32).is_ok());
        assert!(create_block_type("sub", ValueType::U32).is_ok());
        assert!(create_block_type("sub", ValueType::I8).is_ok());
        assert!(create_block_type("sub", ValueType::BOOL).is_err());
    }
}
