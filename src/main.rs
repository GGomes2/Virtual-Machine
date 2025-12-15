use std::env;
use std::process;

use um::{UM, loader::load_file};

fn main() {
    // Get the UM binary path from the command line
    let path = env::args().nth(1).unwrap_or_else(|| {
        eprintln!("Usage: um <program.um>");
        process::exit(1);
    });

    let program = match load_file(&path) {
        Ok(words) => words,
        Err(e) => {
            eprintln!("Failed to load '{}': {}", path, e);
            process::exit(1);
        }
    };

    let mut um = UM::new();
    um.load_program(program);
    um.run();
}
