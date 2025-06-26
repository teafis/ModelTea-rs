use core::ops::Add;

#[cfg(feature = "dynamic")]
use crate::dynamic::{DynamicBlock, DynamicError, DynamicPort};
use crate::{
    Block,
    dynamic::BlockInfo,
    value::{ModelValue, Value},
};
#[cfg(feature = "dynamic")]
use alloc::{format, string::String, vec, vec::Vec};

pub const ADD_BLOCK: BlockInfo = BlockInfo {
    name: "add",
    uses_ts: false,
    num_input: 2,
    num_output: 1,
    takes_argument: false,
    type_mask: crate::dynamic::BasicTypeMask::NUMERIC,
};

#[derive(Debug, Clone, Copy, Default)]
pub struct AddBlock<T: Add<T, Output = T> + ModelValue> {
    pub x1: T,
    pub x2: T,
    pub y: T,
}

impl<T: Add<T, Output = T> + ModelValue> Block for AddBlock<T> {
    fn step(&mut self) {
        self.y = self.x1 + self.x2;
    }

    fn reset(&mut self) {
        self.step();
    }
}

#[cfg(feature = "dynamic")]
impl<T: Add<T, Output = T> + ModelValue> DynamicBlock for AddBlock<T> {
    fn get_name(&self) -> String {
        return format!("add<{}>", T::get_value_type());
    }

    fn get_inports(&self) -> Vec<DynamicPort> {
        vec![
            DynamicPort::new("x1", T::get_value_type()),
            DynamicPort::new("x2", T::get_value_type()),
        ]
    }

    fn get_outports(&self) -> Vec<DynamicPort> {
        vec![DynamicPort::new("y", T::get_value_type())]
    }

    fn set_inport(&mut self, port: usize, val: Value) -> Result<(), DynamicError> {
        if port == 0 {
            self.x1 = match T::try_from(val) {
                Ok(v) => v,
                Err(_) => return Err(DynamicError),
            };
            Ok(())
        } else if port == 1 {
            self.x2 = match T::try_from(val) {
                Ok(v) => v,
                Err(_) => return Err(DynamicError),
            };
            Ok(())
        } else {
            Err(DynamicError)
        }
    }

    fn get_inport(&mut self, _port: usize) -> Result<Value, DynamicError> {
        Err(DynamicError)
    }

    fn get_outport(&mut self, port: usize) -> Result<Value, DynamicError> {
        if port == 0 {
            Ok(self.y.as_value())
        } else {
            Err(DynamicError)
        }
    }
}

#[cfg(test)]
mod test {
    use crate::{Block, dynamic::DynamicBlock};

    use super::AddBlock;

    #[test]
    fn name() {
        assert_eq!(AddBlock::<u32>::default().get_name(), "add<u32>");
        assert_eq!(AddBlock::<u16>::default().get_name(), "add<u16>");
    }

    #[test]
    fn add_i32() {
        let mut blk = AddBlock::<i32> {
            x1: 0,
            x2: 0,
            ..Default::default()
        };

        const NUMS_TO_SET: &[(i32, i32)] =
            &[(0, 0), (0, 5), (10, -5), (-100, 1), (100, -1), (5, 8)];
        let mut prev = 0;

        for (x1, x2) in NUMS_TO_SET {
            blk.x1 = *x1;
            blk.x2 = *x2;
            assert_eq!(blk.y, prev);
            blk.step();
            prev = x1 + x2;
            assert_eq!(blk.y, prev);
        }

        blk.reset();
        assert_eq!(blk.y, prev);
    }
}
