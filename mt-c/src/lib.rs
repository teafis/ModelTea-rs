use std::ffi::{CStr, c_char};

use mt_rs::dynamic::DynamicBlock;

pub struct MtBlock {
    block: Box<dyn DynamicBlock>,
}

#[unsafe(no_mangle)]
pub extern "C" fn mt_block_create(name: *const c_char) -> *mut MtBlock {
    let rust_name = unsafe {
        match CStr::from_ptr(name).to_str() {
            Ok(v) => v,
            Err(_) => return core::ptr::null_mut(),
        }
    };

    match mt_rs::dynamic::create_block(rust_name, mt_rs::value::ValueType::U8) {
        Ok(block) => Box::into_raw(Box::new(MtBlock { block })),
        Err(_) => core::ptr::null_mut(),
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn mt_block_step(blk: *mut MtBlock) {
    if !blk.is_null() {
        let valid = unsafe { &mut *blk };
        valid.block.step();
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn mt_block_destroy(blk: *mut MtBlock) {
    if !blk.is_null() {
        unsafe { drop(Box::from_raw(blk)) }
    }
}
