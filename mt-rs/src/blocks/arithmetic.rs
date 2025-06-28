use core::ops::{Add, Div, Mul, Rem, Sub};

#[cfg(feature = "dynamic")]
use crate::dynamic::{BlockInfo, DynamicBlock, DynamicError, DynamicPort, generate_numeric_funcs};
use crate::{
    Block,
    value::{ModelValue, Value},
};
#[cfg(feature = "dynamic")]
use alloc::{format, string::String, vec, vec::Vec};

macro_rules! gen_arith_block {
    ($name:expr, $info_name:ident, $arith_name:ident, $func:tt) => {
        #[cfg(feature = "dynamic")]
        pub const $info_name: BlockInfo = BlockInfo {
            name: $name,
            uses_ts: false,
            num_input: 2,
            num_output: 1,
            takes_argument: false,
            map_funcs: generate_numeric_funcs!($arith_name),
        };

        #[derive(Debug, Clone, Copy, Default)]
        pub struct $arith_name<T: Add<T, Output=T> + Sub<T, Output=T> + Mul<T, Output=T> + Div<T, Output=T> + Rem<T, Output=T> + ModelValue> {
            pub x1: T,
            pub x2: T,
            pub y: T,
        }

        impl<T: Add<T, Output=T> + Sub<T, Output=T> + Mul<T, Output=T> + Div<T, Output=T> + Rem<T, Output=T> + ModelValue> Block for $arith_name<T> {
            fn step(&mut self) {
                self.y = self.x1 $func self.x2;
            }

            fn reset(&mut self) {
                self.step();
            }
        }

        #[cfg(feature = "dynamic")]
        impl<T: Add<T, Output=T> + Sub<T, Output=T> + Mul<T, Output=T> + Div<T, Output=T> + Rem<T, Output=T> + ModelValue> DynamicBlock for $arith_name<T> {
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
    };
}

gen_arith_block!("add", ADD_BLOCK, AddBlock, +);
gen_arith_block!("sub", SUB_BLOCK, SubBlock, -);
gen_arith_block!("mul", MUL_BLOCK, MulBlock, *);
gen_arith_block!("div", DIV_BLOCK, DivBlock, /);
gen_arith_block!("mod", MOD_BLOCK, ModBlock, %);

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
