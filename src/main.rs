use std::fs::exists;

pub mod dict_file;

fn main() {
    println!("Hello, world!");
    let mut dict = dict_file::DictFile::new();
    match exists("rockyou.txt") {
        Ok(true) => {
            dict.populate("rockyou.txt")
        }
        Ok(false) => {
            panic!("Could not find rockyou.txt");
        }
        Err(_e) => {}
    }

    dict.display_hashes()
}
