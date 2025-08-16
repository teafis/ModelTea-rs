use mt_rs::dynamic::{DynamicBlock, DynamicError};

trait BlockLibrary {
    fn get_blocks(&self) -> Vec<String>;
    fn create_block(&self, name: &str) -> Result<Box<dyn DynamicBlock>, DynamicError>;
    fn get_name(&self) -> &str;
}

struct StandardLibrary {}

impl BlockLibrary for StandardLibrary {
    fn get_blocks(&self) -> Vec<String> {
        let infos = mt_rs::dynamic::get_block_info();
        infos.iter().map(|x| x.name.to_string()).collect()
    }

    fn get_name(&self) -> &str {
        "mtstd"
    }

    fn create_block(&self, name: &str) -> Result<Box<dyn DynamicBlock>, DynamicError> {
        mt_rs::dynamic::create_block(name)
    }
}
