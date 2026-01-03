use crate::code;
use std::io;

pub fn main() {
    loop {
        execution();
    }
}

fn execution() {
    let mut line = String::new();
    
    print!(">>> ");
    io::stdin()
        .read_line(&mut line)
        .expect("Failed to read line");
    
    line = line.trim().to_string();
    print!("{}", '\n');
    code::run_line(line);
}