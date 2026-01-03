mod code;
mod ie;

use clap::Parser;
use std::io;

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