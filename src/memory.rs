/// Memory representation: vector indexed by 32-bit identifiers.
/// Each entry is Option<Vec<u32>>; None means unmapped.
#[derive(Debug, Clone)]

pub struct Memory {
    segments: Vec<Option<Vec<u32>>>,
    free_ids: Vec<u32>,
}

impl Memory {
    pub fn new() -> Self {
        // start with segment 0 unmapped until load_program is called
        Self {
            segments: vec![None],
            free_ids: Vec::new(),
        }
    }

    /// load program into m[0] replacing previous m[0]
    pub fn load_program(&mut self, words: Vec<u32>) {
        if self.segments.is_empty() {
            self.segments.push(Some(words));
        } else {
            self.segments[0] = Some(words);
        }
    }

    /// Fetch m[0][pc] (panics on OOB / unmapped per spec)
    pub fn fetch_pc(&self, pc: usize) -> u32 {
        let seg0 = self.segments[0].as_ref().expect("m[0] is unmapped (fetch)");
        seg0.get(pc).copied().expect("pc points outside m[0]")
    }

    /// Map a new segment of length `nwords`. Returns the 32-bit id.
    pub fn map_segment(&mut self, nwords: usize) -> u32 {
        if let Some(id) = self.free_ids.pop() {
            let idx = id as usize;
            if idx < self.segments.len() {
                self.segments[idx] = Some(vec![0u32; nwords]);
                return id;
            }
            // weird: id refers beyond current length; fall through to push
        }
        let id = self.segments.len() as u32;
        self.segments.push(Some(vec![0u32; nwords]));
        id
    }

    /// Unmap segment id (panics if id invalid or already unmapped or id == 0)
    pub fn unmap_segment(&mut self, id: u32) {
        let idx = id as usize;
        if idx == 0 {
            panic!("Attempt to unmap segment 0");
        }
        if idx >= self.segments.len() {
            panic!("Attempt to unmap non-existent segment id {}", id);
        }
        if self.segments[idx].is_none() {
            panic!("Attempt to unmap already unmapped segment {}", id);
        }
        self.segments[idx] = None;
        self.free_ids.push(id);
    }

    /// Get reference to a mapped segment (panics if unmapped)
    pub fn get_segment(&self, id: u32) -> &Vec<u32> {
        let idx = id as usize;
        self.segments.get(idx)
            .and_then(|o| o.as_ref())
            .expect("Referenced unmapped segment")
    }

    /// Get mutable reference to a mapped segment (panics if unmapped)
    pub fn get_segment_mut(&mut self, id: u32) -> &mut Vec<u32> {
        let idx = id as usize;
        self.segments.get_mut(idx)
            .and_then(|o| o.as_mut())
            .expect("Referenced unmapped segment")
    }

    /// Replace m[0] with a clone of m[id]. Panics if id unmapped.
    pub fn replace_segment0_with_clone_of(&mut self, id: u32) {
        let seg_clone = self.get_segment(id).clone();
        self.segments[0] = Some(seg_clone);
    }
}
