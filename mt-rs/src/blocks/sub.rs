#[cfg(feature = "dynamic")]
use crate::dynamic::{DynamicBlock, DynamicError, DynamicPort};
use crate::{
    Block,
    value::{ModelValue, Value},
};
#[cfg(feature = "dynamic")]
use alloc::{format, string::String, vec, vec::Vec};
use core::ops::Sub;

#[derive(Debug, Default, Clone, Copy)]
pub struct SubtractBlock<T: Sub<T, Output = T> + ModelValue> {
    pub x1: T,
    pub x2: T,
    pub y: T,
}

impl<T: Sub<T, Output = T> + ModelValue> Block for SubtractBlock<T> {
    fn step(&mut self) {
        self.y = self.x1 - self.x2;
    }

    fn reset(&mut self) {
        self.step();
    }
}

#[cfg(feature = "dynamic")]
impl<T: Sub<T, Output = T> + ModelValue> DynamicBlock for SubtractBlock<T> {
    fn get_name(&self) -> String {
        return format!("sub<{}>", T::get_value_type());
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

    fn set_inport(&mut self, _port: usize, _val: Value) -> Result<(), DynamicError> {
        Err(DynamicError)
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
