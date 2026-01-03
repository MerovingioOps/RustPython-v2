mod code;
mod ie;

use clap::Parser;

#[derive(Parser)]
struct Args {
    input: Option<String>,
}

pub fn main() {
    let args = Args::parse();

    if let Some(s) = args.input {
        code::main(&s);
    } else {
        ie::main();
    }
}