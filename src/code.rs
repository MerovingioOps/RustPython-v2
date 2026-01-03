
use std::process;
use std::fs;
use std::io;

pub fn main(filename: &str) {
    let contents : String;
    match fs::read_to_string(filename) {
        Ok(file_contents) => contents = file_contents,
        Err(e) => {
            eprintln!("Error reading file: {}", e);
            process::exit(1);
        },
    }
    run_file(contents);
}

fn run_file(contents: String) {
    for line in contents.lines() {
        run_line(line.to_string());
    }
}

pub fn run_line(line: String) {
    println!("placeholder {}", line);
}