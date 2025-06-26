#![no_std]

use core::fmt::Debug;
mod block_info;
pub mod blocks;
#[cfg(feature = "dynamic")]
pub mod dynamic;
pub mod value;

extern crate alloc;

pub trait Block: Debug {
    fn init(&mut self) {}
    fn reset(&mut self);
    fn step(&mut self);
}
