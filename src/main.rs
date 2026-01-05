mod code;
mod ie;
pub mod vm;
pub mod types;
pub mod collections;
pub mod os;
pub mod ast;
pub mod match_runtime;
pub mod threading;
pub mod math;
pub mod time;

use clap::Parser;

#[derive(Parser)]
struct Args {
    file: Option<String>,
}

pub fn main() {
    let args = Args::parse();

    if let Some(s) = args.file {
        code::main(&s);
    } else {
        ie::main();
    }
}