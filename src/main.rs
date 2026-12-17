use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() {
    let file_path = get_path();
    let file = open_file(file_path);
    read_lines(file);
}

fn read_lines(file: File) {
    let reader = BufReader::new(file);
    for line in reader.lines() {
        match line {
            Ok(line) => println!("{}", line),
            Err(error) => panic!("Error reading line: {}", error),
        }
    }
}

fn open_file(file_path: String) -> File {
    let file = match File::open(file_path) {
        Ok(file) => file,
        Err(error) => match error.kind() {
            std::io::ErrorKind::NotFound => panic!("File not found: {}", error),
            std::io::ErrorKind::PermissionDenied => panic!("Permission denied: {}", error),
            _ => panic!("Error opening file: {}", error),
        },
    };
    file
}

fn get_path() -> String {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        panic!("Please provide a file path as an argument.");
    }
    args[1].clone()
}
