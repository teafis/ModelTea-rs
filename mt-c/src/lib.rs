use std::ffi::{CStr, c_char};

use mt_rs::{dynamic::DynamicBlock, value::Value};

pub struct MtBlock {
    block: Box<dyn DynamicBlock>,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
#[repr(u32)]
#[non_exhaustive]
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
    fn from_ptr(&self, ptr: *const core::ffi::c_void) -> Result<Value, ()> {
        if !ptr.is_null() {
            match self {
                Self::BOOL => Ok(Value::BOOL(unsafe { *(ptr as *const u32) } != 0)),
                Self::I8 => Ok(Value::I8(unsafe { *(ptr as *const i8) })),
                Self::U8 => Ok(Value::U8(unsafe { *(ptr as *const u8) })),
                Self::I16 => Ok(Value::I16(unsafe { *(ptr as *const i16) })),
                Self::U16 => Ok(Value::U16(unsafe { *(ptr as *const u16) })),
                Self::I32 => Ok(Value::I32(unsafe { *(ptr as *const i32) })),
                Self::U32 => Ok(Value::U32(unsafe { *(ptr as *const u32) })),
                Self::I64 => Ok(Value::I64(unsafe { *(ptr as *const i64) })),
                Self::U64 => Ok(Value::U64(unsafe { *(ptr as *const u64) })),
                Self::F32 => Ok(Value::F32(unsafe { *(ptr as *const f32) })),
                Self::F64 => Ok(Value::F64(unsafe { *(ptr as *const f64) })),
                _ => Err(()),
            }
        } else {
            Err(())
        }
    }
}

impl MtBlock {
    fn run_func<T: Fn(&mut dyn DynamicBlock)>(blk: *mut MtBlock, func: T) -> i32 {
        Self::run_func_ret(blk, |b| {
            func(b);
            None
        })
    }

    fn run_func_ret<T: Fn(&mut dyn DynamicBlock) -> Option<i32>>(
        blk: *mut MtBlock,
        func: T,
    ) -> i32 {
        if !blk.is_null() {
            let val = unsafe { &mut *blk };
            func(val.block.as_mut()).unwrap_or(0)
        } else {
            1
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn mt_block_create(name: *const c_char) -> *mut MtBlock {
    let rust_name = unsafe {
        match CStr::from_ptr(name).to_str() {
            Ok(v) => v,
            Err(_) => return core::ptr::null_mut(),
        }
    };

    match mt_rs::dynamic::create_block(rust_name) {
        Ok(block) => Box::into_raw(Box::new(MtBlock { block })),
        Err(_) => core::ptr::null_mut(),
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn mt_block_step(blk: *mut MtBlock) -> i32 {
    MtBlock::run_func(blk, |b| b.step())
}

#[unsafe(no_mangle)]
pub extern "C" fn mt_block_reset(blk: *mut MtBlock) -> i32 {
    MtBlock::run_func(blk, |b| b.reset())
}

#[unsafe(no_mangle)]
pub extern "C" fn mt_block_set_input(
    blk: *mut MtBlock,
    port: u32,
    value: *const core::ffi::c_void,
    value_ty: ValueType,
) -> i32 {
    MtBlock::run_func_ret(blk, |b| {
        let val = match value_ty.from_ptr(value) {
            Ok(v) => v,
            Err(_) => return Some(1),
        };

        b.set_inport(port as usize, val).map_or(Some(1), |_| None)
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn mt_block_destroy(blk: *mut MtBlock) -> i32 {
    if !blk.is_null() {
        unsafe { drop(Box::from_raw(blk)) }
        0
    } else {
        1
    }
}
