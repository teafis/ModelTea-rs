extern crate std;

use crate::{
    Block,
    blocks::{AddBlock, ConstantBlock, SubtractBlock},
    value::{Value, ValueType, ValueTypeMismatch},
};
use alloc::{
    boxed::Box,
    string::{String, ToString},
    vec::Vec,
};
use std::{
    collections::HashMap,
    sync::{Arc, LazyLock},
};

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

#[derive(Clone, Copy, PartialEq)]
pub enum DynamicParameter {
    TimeStep(f64),
    ConstantVal(Value),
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

type BlockFunc = Arc<dyn Fn() -> Box<dyn DynamicBlock> + Sync + Send>;
type BlockMap = HashMap<&'static str, HashMap<&'static str, BlockFunc>>;

macro_rules! generate_block_functions {
    ( $name:expr, $block:ident, $($t:ident),* ) => {
        ($name, HashMap::<&'static str, BlockFunc>::from([
        $(
        (stringify!($t), Arc::new(|| { Box::new($block::<$t>::default()) as Box<dyn DynamicBlock> }) as BlockFunc),
        )*
        ]))
    };
}

macro_rules! generate_block_functions_num {
    ( $name:expr, $block:ident ) => {
        generate_block_functions!(
            $name, $block, u8, u16, u32, u64, i8, i16, i32, i64, f32, f64
        )
    };
}

macro_rules! generate_block_functions_all {
    ( $name:expr, $block:ident ) => {
        generate_block_functions!(
            $name, $block, u8, u16, u32, u64, i8, i16, i32, i64, f32, f64, bool
        )
    };
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct BasicTypeMask(u32);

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

#[derive(Debug, Clone, Copy)]
pub struct BlockInfo {
    pub name: &'static str,
    pub uses_ts: bool,
    pub takes_argument: bool,
    pub type_mask: BasicTypeMask,
    pub num_input: usize,
    pub num_output: usize,
}

static BLOCK_NAMES: LazyLock<BlockMap> = LazyLock::<BlockMap>::new(|| {
    let mut map = HashMap::new();

    let map_vals = [
        generate_block_functions_num!("add", AddBlock),
        generate_block_functions_num!("sub", SubtractBlock),
        generate_block_functions_all!("const", ConstantBlock),
    ];

    for (name, funcs) in map_vals.into_iter() {
        map.insert(name, funcs);
    }

    map
});

pub fn create_block(name: &str, ty: ValueType) -> Result<Box<dyn DynamicBlock>, DynamicError> {
    if let Some(block) = BLOCK_NAMES.get(name) {
        if let Some(f) = block.get(ty.to_string().to_lowercase().as_str()) {
            Ok(f())
        } else {
            Err(DynamicError)
        }
    } else {
        Err(DynamicError)
    }
}

#[cfg(test)]
mod test {
    use crate::dynamic::create_block;

    #[test]
    fn create_add_block() {
        assert!(create_block("add", crate::value::ValueType::F32).is_ok());
        assert!(create_block("add", crate::value::ValueType::U32).is_ok());
        assert!(create_block("add", crate::value::ValueType::I8).is_ok());
        assert!(create_block("add", crate::value::ValueType::BOOL).is_err());
    }
}
