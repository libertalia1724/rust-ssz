mod constants;

use crate::constants::{BYTES_PER_CHUNK, BYTES_PER_LENGTH_OFFSET, BITS_PER_BYTE};

fn main() {
    println!("{}", BYTES_PER_CHUNK);
    println!("{}", BYTES_PER_LENGTH_OFFSET);
    println!("{}", BITS_PER_BYTE);
}
