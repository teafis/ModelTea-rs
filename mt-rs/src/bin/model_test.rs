use mt_rs::dynamic::create_block_type;
use mt_rs::value::ValueType;

fn main() {
    if let Ok(b) = create_block_type("add", ValueType::U32) {
        println!("OK - {}", b.get_name());
    } else {
        eprintln!("unable to create block :-(");
    }
}
