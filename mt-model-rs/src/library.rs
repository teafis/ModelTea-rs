use std::{
    cell::RefCell,
    collections::HashMap,
    fmt::Debug,
    rc::Rc,
    sync::{Arc, Mutex},
};

use mt_rs::dynamic::{DynamicBlock, DynamicError};

use crate::Model;

#[derive(Debug, Default)]
struct LibraryManager {
    libraries: HashMap<String, UserLibrary>,
    mtstd: StandardLibrary,
}

impl LibraryManager {
    const STDNAME: &str = "mtstd";

    pub fn get_std(&self) -> &StandardLibrary {
        &self.mtstd
    }

    pub fn get(&self, name: &str) -> Option<&dyn BlockLibrary> {
        if name == Self::STDNAME {
            Some(&self.mtstd as &dyn BlockLibrary)
        } else if let Some(lib) = self.libraries.get(name) {
            Some(lib)
        } else {
            None
        }
    }

    pub fn get_mut(&mut self, name: &str) -> Option<&mut dyn BlockLibrary> {
        if name == Self::STDNAME {
            Some(&mut self.mtstd as &mut dyn BlockLibrary)
        } else if let Some(lib) = self.libraries.get_mut(name) {
            Some(lib)
        } else {
            None
        }
    }

    pub fn get_blocks(&self) -> Vec<String> {
        let mut blocks = self
            .mtstd
            .get_blocks()
            .into_iter()
            .map(|x| format!("{}::{x}", Self::STDNAME))
            .collect::<Vec<_>>();

        for b in self.libraries.values() {
            let name = b.get_name();
            blocks.extend(b.get_blocks().into_iter().map(|x| format!("{name}::{x}")));
        }

        blocks
    }
}

trait BlockLibrary: Debug {
    fn get_blocks(&self) -> Vec<String>;
    fn create_block(&self, name: &str) -> Result<Box<dyn DynamicBlock>, DynamicError>;
    fn get_name(&self) -> String;
}

#[derive(Debug, Default, Clone, Copy)]
struct StandardLibrary {}

impl BlockLibrary for StandardLibrary {
    fn get_blocks(&self) -> Vec<String> {
        let infos = mt_rs::dynamic::get_block_info();
        infos.iter().map(|x| x.name.to_string()).collect()
    }

    fn get_name(&self) -> String {
        LibraryManager::STDNAME.into()
    }

    fn create_block(&self, name: &str) -> Result<Box<dyn DynamicBlock>, DynamicError> {
        mt_rs::dynamic::create_block(name)
    }
}

#[derive(Debug, Default, Clone)]
struct UserLibrary {
    name: String,
    models: HashMap<String, Rc<RefCell<Model>>>,
}

impl BlockLibrary for UserLibrary {
    fn get_blocks(&self) -> Vec<String> {
        self.models.keys().cloned().collect::<Vec<_>>()
    }

    fn get_name(&self) -> String {
        self.name.clone()
    }

    fn create_block(&self, name: &str) -> Result<Box<dyn DynamicBlock>, DynamicError> {
        Err(DynamicError)
    }
}
