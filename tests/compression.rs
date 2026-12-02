use std::{
    fs::{self, File},
    io::{BufReader, BufWriter, copy},
    path::PathBuf,
};

use tempfile::tempdir_in;
use zzz::{
    compression::dumb_byte_seq::{short_byte_seq_compress, short_byte_seq_compress_with_ram},
    decompression::dumb_byte_seq::short_byte_seq_decompress_with_ram,
};

const DATA_TEST_PATH: &str = "target/debug/libzzz.rlib";

#[test]
fn seq_byte_dumb_compression_with_ram() {
    let raw = fs::read(DATA_TEST_PATH).unwrap();

    let shorted = short_byte_seq_compress_with_ram(&raw);
    assert!(raw != shorted);
    println!("raw len: {}\ncom len: {}", raw.len(), shorted.len());
    let bloated = short_byte_seq_decompress_with_ram(&shorted);
    assert_eq!(raw.as_slice(), bloated.as_slice());
}

#[test]
fn seq_byte_dumb_compression() {
    let zzz = DATA_TEST_PATH.to_owned() + ".zzz";
    let mut input = BufReader::new(File::open(DATA_TEST_PATH).unwrap());
    let mut output = BufWriter::new(File::create(&zzz).unwrap());

    short_byte_seq_compress(&mut input, &mut output).unwrap();

    let raw = fs::read(DATA_TEST_PATH).unwrap();
    let raw_len = raw.len();
    let shorted = fs::read(&zzz).unwrap().len();

    println!("raw: {}\ncom: {}", raw_len, shorted);
    let new_raw = short_byte_seq_decompress_with_ram(&fs::read(zzz).unwrap());

    println!("new raw: {}", new_raw.len());

    assert!(raw == new_raw);
}

fn _prepare_path() -> PathBuf {
    let tmp = tempdir_in(".").unwrap().path().to_owned();
    let file = tmp.join("TEST_FILE");
    copy(
        &mut File::open(DATA_TEST_PATH).unwrap(),
        &mut File::create(&file).unwrap(),
    )
    .unwrap();
    file
}
