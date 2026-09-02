use std::fs::File;
use std::io::{BufRead, BufReader};
use sha2::{Sha256, Digest};
use hybrid_array::ArrayN;


pub struct DictFile {
    plain_pass_list: Vec<String>,
    hash_list: Vec<ArrayN<u8, 32>>,
}


const DICT_MINIMUM_SIZE: usize = 1024;
impl DictFile {
    pub fn new() -> DictFile {
        let mut plain = Vec::<String>::new();
        let mut hashes = Vec::<ArrayN<u8, 32>>::new();

        plain.reserve(DICT_MINIMUM_SIZE);
        hashes.reserve(plain.capacity());
        DictFile{
            plain_pass_list: plain,
            hash_list: hashes,
        }
    }
    fn read_all(&mut self, path: &str, mut count:i16) {
        let mut hasher = Sha256::new();

        let file = File::open(path).unwrap();
        let lines = BufReader::new(file).lines();
        for line in lines.map_while(Result::ok) {
            hasher.update(line.as_bytes());
            let value = hasher.clone().finalize();
            hasher.reset();

            self.plain_pass_list.push(line);
            self.hash_list.push(value);
            count -= 1;
            if count == 0 {
                break;
            }
        }
    }

    pub fn populate(&mut self, path: &str) {
        self.read_all(path, 32);
    }

    pub fn display_hashes(self) {
        for (index, hash) in self.hash_list.into_iter().enumerate() {
            println!("{index}, {hash:?}")
        }
    }
}