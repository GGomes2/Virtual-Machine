#[derive(Debug, Clone, Copy)]
pub enum Instruction {
    Three { opcode: u8, a: usize, b: usize, c: usize },
    LoadValue { a: usize, value: u32 },
}

pub fn decode(word: u32) -> Instruction {
    let opcode = ((word >> 28) & 0xF) as u8; // top 4 bits

    if opcode == 13 {
        // LoadValue instruction
        let a = ((word >> 25) & 0x7) as usize;     // bits 25..27
        let value = word & 0x01FF_FFFF;           // bits 0..24
        Instruction::LoadValue { a, value }
    } else {
        // Three-register instruction
        let a = ((word >> 6) & 0x7) as usize;     // bits 6..8
        let b = ((word >> 3) & 0x7) as usize;     // bits 3..5
        let c = (word & 0x7) as usize;            // bits 0..2
        Instruction::Three { opcode, a, b, c }
    }
}
