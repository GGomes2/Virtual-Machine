
pub mod decoder;
pub mod loader;
pub mod memory;
pub mod ops;
pub mod registers;
pub mod bitpack;


use std::io::{Read, Write};

pub use decoder::Instruction;
pub use memory::Memory;
pub use registers::Registers;


pub struct UniversalMachine {
    pub regs: Registers,
    pub mem: Memory,
    pub pc: usize,
}

impl UniversalMachine {
    /// Create an empty UM. load_program to initialize m[0].
    pub fn new() -> Self {
        Self {
            regs: Registers::new(),
            mem: Memory::new(),
            pc: 0,
        }
    }

    /// Load the program words into segment 0 (replaces any existing m[0]).
    pub fn load_program(&mut self, words: Vec<u32>) {
        self.mem.load_program(words);
        self.pc = 0;
    }

    /// Run using stdin/stdout.
    pub fn run(&mut self) {
        let stdin = std::io::stdin();
        let mut reader = stdin.lock();
        let stdout = std::io::stdout();
        let mut writer = stdout.lock();
        self.run_with_io(&mut reader, &mut writer);
    }

    /// Run the VM with injected I/O (useful for tests).
    pub fn run_with_io<R: Read, W: Write>(&mut self, input: &mut R, output: &mut W) {
        loop {
            // Fetch instruction from m[0][pc]
            let instr_word = self.mem.fetch_pc(self.pc);
            // Advance pc by default (may be overwritten by Load Program)
            self.pc = self.pc.wrapping_add(1);

            let instr = decoder::decode(instr_word);

            let continue_flag =
                ops::execute(self, instr, input, output);

            if !continue_flag {
                break;
            }
        }
    }
}

pub use UniversalMachine as UM;
