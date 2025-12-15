

use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

/// Load a UM binary (big-endian 32-bit words) from disk.
pub fn load_file<P: AsRef<Path>>(path: P) -> io::Result<Vec<u32>> {
    let mut f = File::open(path)?;
    let mut buf = Vec::new();
    f.read_to_end(&mut buf)?;
    if buf.len() % 4 != 0 {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "file size not multiple of 4"));
    }
    let mut words = Vec::with_capacity(buf.len() / 4);
    for chunk in buf.chunks_exact(4) {
        let w = u32::from_be_bytes(chunk.try_into().unwrap());
        words.push(w);
    }
    Ok(words)
} 

