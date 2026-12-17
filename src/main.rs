use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() {
    let file = match File::open("file_to_read.txt") {
        Ok(file) => file,
        Err(error) => match error.kind() {
            std::io::ErrorKind::NotFound => panic!("File not found: {}", error),
            _ => panic!("Error opening file: {}", error)
        }
    };
    
    let reader = BufReader::new(file);
    for line in reader.lines() {
        match line {
            Ok(line) => println!("{}", line),
            Err(error) => panic!("Error reading line: {}", error)
        }
    }
}
