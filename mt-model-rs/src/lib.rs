mod library;

use std::{collections::HashMap, fmt::Display};

use mt_rs::{Block, dynamic::DynamicBlock, value::ValueType};

#[derive(
    Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub struct BlockPosition {
    pub x: i64,
    pub y: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct BlockInfo {
    pub pos: BlockPosition,
    pub name: Option<String>,
    pub id: u64,
}

pub struct SavedModel {
    info: BlockInfo,
}

#[derive(Debug)]
pub struct ModelBlock {
    block: Box<dyn DynamicBlock>,
    info: BlockInfo,
}

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub struct PortIdentifier {
    block: u64,
    port: u64,
}

#[derive(Debug, Clone)]
pub struct CompileError {
    trace: Vec<usize>,
    message: String,
}

impl Display for CompileError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {}
}

pub struct CompileInfo {
    pub dt: f64,
}

pub trait LibraryBlock {
    fn get_name(&self) -> String;
    fn num_inports(&self) -> usize;
    fn num_outports(&self) -> usize;
    fn set_inport_type(&self, port: usize, ty: ValueType);
    fn get_inport_type(&self, port: usize) -> Option<ValueType>;
    fn get_outport_type(&self, port: usize) -> Option<ValueType>;
    fn compile_model(&self, info: &CompileInfo) -> Result<Box<CompiledModel>, CompileError>;
}

#[derive(Debug)]
pub struct ModelError;

#[derive(Debug)]
pub struct Model {
    blocks: HashMap<u64, ModelBlock>,
    connections: Vec<(PortIdentifier, PortIdentifier)>,
}

impl Model {
    pub fn add_block(&mut self, block: ModelBlock) -> Result<u64, ModelError> {
        for i in 1..u64::MAX {
            match self.blocks.entry(i) {
                std::collections::hash_map::Entry::Vacant(e) => {
                    e.insert(block);
                    return Ok(i);
                }
                _ => (),
            };
        }

        Err(ModelError)
    }

    pub fn remove_block(&mut self, id: u64) -> Result<(), ModelError> {
        match self.blocks.remove(&id) {
            Some(_) => Ok(()),
            None => Err(ModelError),
        }
    }

    pub fn get_block(&self, id: u64) -> Result<&ModelBlock, ModelError> {
        match self.blocks.get(&id) {
            Some(x) => Ok(x),
            None => Err(ModelError),
        }
    }

    pub fn get_block_mut(&mut self, id: u64) -> Result<&mut ModelBlock, ModelError> {
        match self.blocks.get_mut(&id) {
            Some(x) => Ok(x),
            None => Err(ModelError),
        }
    }

    pub fn add_connection(&mut self, from: PortIdentifier, to: PortIdentifier) {
        todo!()
    }

    pub fn add_input_port(&mut self, val: ValueType) -> Result<u64, ModelError> {
        todo!()
    }

    pub fn change_input_port(&mut self, num: u64, val: ValueType) -> Result<u64, ModelError> {
        todo!()
    }

    pub fn remove_input_port(&mut self, num: u64) -> Result<u64, ModelError> {
        todo!()
    }

    pub fn compile(&self) -> Result<Box<CompiledModel>, ModelError> {
        todo!()
    }
}

#[derive(Debug)]
pub struct CompiledModel {
    blocks: Vec<Box<dyn DynamicBlock>>,
    connections: HashMap<usize, (u64, u64)>,
}

impl Block for CompiledModel {
    fn init(&mut self) {
        for (i, b) in self.blocks.iter_mut().enumerate() {
            b.init();
        }
    }

    fn step(&mut self) {
        for b in self.blocks.iter_mut() {
            b.step();
        }
    }

    fn reset(&mut self) {
        for b in self.blocks.iter_mut() {
            b.reset();
        }
    }
}
