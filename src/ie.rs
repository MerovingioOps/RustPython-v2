use crate::code;
use std::io::{self, Write};

pub fn main() {
    loop {
        execution();
    }
}

fn execution() {
    let mut line = String::new();
    
    print!(">>> ");
    io::stdout().flush().unwrap();

    io::stdin()
        .read_line(&mut line)
        .expect("Failed to read line");
    
    line = line.trim().to_string();
    println!();
    code::run_line(line);
}