use crate::{decoder::Instruction, /*Memory, _Registers,*/ UniversalMachine};
use std::io::{Read, Write};

/// Execute a single decoded instruction on the machine.
/// Returns `true` to continue, `false` to halt.
/// This function panics on the failure modes allowed by the spec.
pub fn execute<R: Read, W: Write>(

    um: &mut UniversalMachine,
    instr: Instruction,
    input: &mut R,
    output: &mut W,
) -> bool {

    
    match instr {
        Instruction::LoadValue { a, value } => {
            um.regs.set(a, value);
            true
        }
        Instruction::Three { opcode, a, b, c } => match opcode {
            0 => {
                // Conditional Move
                if um.regs.get(c) != 0 {
                    let val = um.regs.get(b);
                    um.regs.set(a, val);
                }
                true
            }
            1 => {
                // Segmented Load: r[A] = m[r[B]][r[C]]
                let seg_id = um.regs.get(b);
                let offset = um.regs.get(c) as usize;
                let seg = um.mem.get_segment(seg_id);
                let val = *seg.get(offset).expect("segmented load out-of-bounds");
                um.regs.set(a, val);
                true
            }
            2 => {
                // Segmented Store: m[r[A]][r[B]] = r[C]
                let seg_id = um.regs.get(a);
                let offset = um.regs.get(b) as usize;
                let val = um.regs.get(c);
                let seg_mut = um.mem.get_segment_mut(seg_id);
                let cell = seg_mut.get_mut(offset).expect("segmented store out-of-bounds");
                *cell = val;
                true
            }
            3 => {
                // Addition (mod 2^32)
                let res = um.regs.get(b).wrapping_add(um.regs.get(c));
                um.regs.set(a, res);
                true
            }
            4 => {
                // Multiplication (mod 2^32)
                let res = um.regs.get(b).wrapping_mul(um.regs.get(c));
                um.regs.set(a, res);
                true
            }
            5 => {
                // Division (integer)
                let denom = um.regs.get(c);
                if denom == 0 {
                    panic!("Division by zero");
                }
                let res = um.regs.get(b) / denom;
                um.regs.set(a, res);
                true
            }
            6 => {
                // Bitwise NAND
                let res = !(um.regs.get(b) & um.regs.get(c));
                um.regs.set(a, res);
                true
            }
            7 => {
                // Halt
                false
            }
            8 => {
                // Map Segment: new segment with r[C] words; id placed in r[B]
                let nwords = um.regs.get(c) as usize;
                let id = um.mem.map_segment(nwords);
                um.regs.set(b, id);
                true
            }
            9 => {
                // Unmap Segment: unmap m[r[C]]
                let id = um.regs.get(c);
                um.mem.unmap_segment(id);
                true
            }
            10 => {
                // Output: write r[C] (0..255)
                let v = um.regs.get(c);
                if v > 255 {
                    panic!("Output value > 255");
                }
                let byte = [v as u8];
                output.write_all(&byte).expect("write failed");
                output.flush().expect("flush failed");
                true
            }
            11 => {
                // Input: read a byte; if EOF, r[C] = 0xFFFFFFFF else byte
                let mut buf = [0u8; 1];
                match input.read(&mut buf) {
                    Ok(0) => {
                        um.regs.set(c, 0xFFFF_FFFF);
                    }
                    Ok(_) => {
                        um.regs.set(c, buf[0] as u32);
                    }
                    Err(_) => {
                        um.regs.set(c, 0xFFFF_FFFF);
                    }
                }
                true
            }
            12 => {
                // Load Program: duplicate m[r[B]] into m[0] (if r[B] != 0), pc = r[C]
                let b_id = um.regs.get(b);
                let c_off = um.regs.get(c) as usize;
                if b_id != 0 {
                    um.mem.replace_segment0_with_clone_of(b_id);
                }
                um.pc = c_off;
                true
            }
            _ => panic!("Invalid opcode {}", opcode),
        },
    }
}
