use crate::bitpack::{getu};

#[derive(Debug, Clone, Copy)]

pub enum Instruction {
    Three { opcode: u8, a: usize, b: usize, c: usize },
    LoadValue { a: usize, value: u32 },
}

pub fn decode(word: u32) -> Instruction {
    let w = word as u64;

    let opcode = getu(w, 4, 28).unwrap() as u8;

    if opcode == 13 {
        // LOAD VALUE 
        let a = getu(w, 3, 25).unwrap() as usize;
        let value = getu(w, 25, 0).unwrap() as u32;

        Instruction::LoadValue {a, value}
    } else {
        // NORMAL 3-REGISTER FORMAT
        let a = getu(w, 3, 6).unwrap() as usize;
        let b = getu(w, 3, 3).unwrap() as usize;
        let c = getu(w, 3, 0).unwrap() as usize;

        Instruction::Three {opcode, a, b, c}
    }
}
