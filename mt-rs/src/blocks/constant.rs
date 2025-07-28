#[cfg(feature = "dynamic")]
use crate::dynamic::{BlockInfo, generate_all_funcs};
#[cfg(feature = "dynamic")]
use crate::dynamic::{DynamicBlock, DynamicError, DynamicParameter, DynamicPort};
use crate::{
    Block,
    value::{ModelValue, Value},
};
#[cfg(feature = "dynamic")]
use alloc::{format, string::String, vec, vec::Vec};

#[cfg(feature = "dynamic")]
pub const CONSTANT_BLOCK: BlockInfo = const {
    use crate::dynamic::ArgumentType;

    BlockInfo {
        name: "const",
        num_input: 0,
        num_output: 1,
        arguments: &[ArgumentType::Constant],
        map_funcs: generate_all_funcs!(ConstantBlock),
    }
};

#[derive(Debug, Default, Clone, Copy)]
pub struct ConstantBlock<T: ModelValue> {
    pub value: T,
}

impl<T: ModelValue> Block for ConstantBlock<T> {
    fn reset(&mut self) {}
    fn step(&mut self) {}
}

#[cfg(feature = "dynamic")]
impl<T: ModelValue> DynamicBlock for ConstantBlock<T> {
    fn get_name(&self) -> String {
        use alloc::format;
        return format!("const<{}>", T::get_value_type());
    }

    fn get_inports(&self) -> Vec<DynamicPort> {
        vec![]
    }

    fn get_outports(&self) -> Vec<DynamicPort> {
        vec![DynamicPort::new("value", T::get_value_type())]
    }

    fn set_inport(&mut self, _port: usize, _val: Value) -> Result<(), DynamicError> {
        Err(DynamicError)
    }

    fn get_inport(&mut self, _port: usize) -> Result<Value, DynamicError> {
        Err(DynamicError)
    }

    fn set_parameter(&mut self, param: DynamicParameter) -> Result<(), DynamicError> {
        if let DynamicParameter::ConstantVal(v) = param {
            if let Ok(x) = T::try_from(v) {
                self.value = x;
                Ok(())
            } else {
                Err(DynamicError)
            }
        } else {
            Err(DynamicError)
        }
    }

    fn get_outport(&mut self, port: usize) -> Result<Value, DynamicError> {
        if port == 0 {
            Ok(self.value.as_value())
        } else {
            Err(DynamicError)
        }
    }
}
