use std::fs::{self};

use zzz::{
    compression::dumb_byte_seq::short_byte_seq_compress_with_ram,
    decompression::dumb_byte_seq::short_byte_seq_decompress_with_ram,
};

#[test]
fn seq_byte_dumb_compression() {
    let raw = fs::read("target/debug/libzzz.rlib").unwrap();

    let shorted = short_byte_seq_compress_with_ram(&raw);
    assert!(raw != shorted);
    println!("raw len: {}\ncom len: {}", raw.len(), shorted.len());
    let bloated = short_byte_seq_decompress_with_ram(&shorted);
    assert_eq!(raw.as_slice(), bloated.as_slice());
}
