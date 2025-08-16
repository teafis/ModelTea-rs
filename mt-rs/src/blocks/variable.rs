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
pub const VARIABLE_BLOCK: BlockInfo = const {
    use crate::dynamic::ArgumentType;

    BlockInfo {
        name: "dict",
        num_input: 0,
        num_output: 1,
        arguments: &[ArgumentType::Pointer],
        map_funcs: generate_all_funcs!(VariableBlock),
    }
};

#[derive(Debug, Default, Clone)]
pub struct VariableBlock<T: ModelValue> {
    ptr: *mut T,
    pub value: T,
}

impl<T: ModelValue> Block for VariableBlock<T> {
    fn reset(&mut self) {
        if !self.ptr.is_null() {
            self.value = unsafe { *self.ptr };
        } else {
            panic!("unexpected null pointer");
        }
    }

    fn step(&mut self) {
        self.reset();
    }
}

#[cfg(feature = "dynamic")]
impl<T: ModelValue> DynamicBlock for VariableBlock<T> {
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
        if let DynamicParameter::Pointer(v) = param {
            if let Ok(x) = v.of_type::<T>() {
                self.ptr = x;
                self.reset();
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

#[cfg(test)]
mod test {
    use alloc::boxed::Box;

    use crate::{
        Block,
        blocks::variable::VariableBlock,
        dynamic::{DynamicBlock, DynamicParameter, ValuePointer},
    };

    #[test]
    fn test_simple_pointer() {
        let mut block = VariableBlock::<u32>::default();
        static mut TEST_VAL: u32 = 0u32;
        block
            .set_parameter(DynamicParameter::Pointer(ValuePointer::U32(
                &raw mut TEST_VAL,
            )))
            .unwrap();

        block.step();

        assert_eq!(block.value, unsafe { TEST_VAL });

        unsafe { TEST_VAL = 5 };
        block.step();

        assert_eq!(block.value, unsafe { TEST_VAL });
    }

    struct PtrRef<T: Copy> {
        ptr: *mut T,
    }

    impl<T: Copy> PtrRef<T> {
        fn new(val: T) -> Self {
            Self {
                ptr: Box::into_raw(Box::new(val)),
            }
        }

        fn get_val(&mut self) -> T {
            let b = unsafe { Box::from_raw(self.ptr) };
            let tmp = *b;
            self.ptr = Box::into_raw(b);
            tmp
        }

        fn set_val(&mut self, val: T) {
            let mut b = unsafe { Box::from_raw(self.ptr) };
            *b = val;
            self.ptr = Box::into_raw(b);
        }
    }

    impl<T: Copy> Drop for PtrRef<T> {
        fn drop(&mut self) {
            if !self.ptr.is_null() {
                drop(unsafe { Box::from_raw(self.ptr) });
                self.ptr = core::ptr::null_mut();
            }
        }
    }

    #[test]
    fn test_box_pointer() {
        let mut block = VariableBlock::<u32>::default();
        let mut ptr = PtrRef::new(0u32);

        block
            .set_parameter(DynamicParameter::Pointer(ValuePointer::U32(ptr.ptr)))
            .unwrap();
        block.step();

        assert_eq!(block.value, ptr.get_val());
        ptr.set_val(5);

        block
            .set_parameter(DynamicParameter::Pointer(ValuePointer::U32(ptr.ptr)))
            .unwrap();
        block.step();

        assert_eq!(block.value, ptr.get_val());
    }
}
