use mt_rs::dynamic::create_block;
use mt_rs::value::ValueType;

fn main() {
    if let Ok(b) = create_block("add", ValueType::U32) {
        println!("OK - {}", b.get_name());
    } else {
        eprintln!("unable to create block :-(");
    }
}
