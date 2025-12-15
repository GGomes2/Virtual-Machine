

#[derive(Debug, Clone)]
pub struct Registers {
    pub r: [u32; 8],
}

impl Registers {
    pub fn new() -> Self {
        Self { r: [0u32; 8] }
    }

    pub fn get(&self, idx: usize) -> u32 {
        self.r[idx]
    }

    pub fn set(&mut self, idx: usize, val: u32) {
        self.r[idx] = val;
    }
}
