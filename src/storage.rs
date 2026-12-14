extern crate alloc;
use alloc::vec:Vec;

// Cell unit: transistor (u32) and node (u16) pair
pub struct Cell {
    pub transistor: u32,
    pub node: u16,
}

pub struct VectorTape<T> {
    storage: Vec<T> // adjust to be vector of pairs
    // TODO: add current readng head
}

