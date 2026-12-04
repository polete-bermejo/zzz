use std::{
    fs::{self, File},
    io::{BufReader, BufWriter},
};

use zzz::{
    compression::{
        self,
        dumb_byte_seq::{short_byte_seq_compress, short_byte_seq_compress_with_ram},
    },
    decompression::dumb_byte_seq::{short_byte_seq_decompress, short_byte_seq_decompress_with_ram},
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
    let path = DATA_TEST_PATH;
    let zzz = path.to_owned() + ".zzz";
    let mut input = BufReader::new(File::open(path).unwrap());
    let mut output = BufWriter::new(File::create(&zzz).unwrap());

    short_byte_seq_compress(&mut input, &mut output).unwrap();

    let raw_len = fs::metadata(path).unwrap().len();
    let shorted = fs::metadata(&zzz).unwrap().len();
    short_byte_seq_decompress(
        &mut BufReader::new(File::open(zzz).unwrap()),
        &mut BufWriter::new(File::create(path).unwrap()),
    )
    .unwrap();
    let new_raw_len = fs::metadata(path).unwrap().len();
    println!(
        "raw len -> {}\nshorted len -> {}\nnew raw len -> {}",
        raw_len, shorted, new_raw_len
    );

    assert!(raw_len == new_raw_len)
}

#[test]
fn lz77_compression() {
    let path = "/home/polete/Downloads/Unknown/Over the Garden Wall (2014) Season 1 S01 + Extras (1080p BluRay x265 HEVC 10bit AAC 2.0 RZeroX)/Over the Garden Wall (2014) - S01E04 - Songs of the Dark Lantern (1080p BluRay x265 RZeroX).mkv";
    let zzz = path.to_owned() + ".zzz";
    let mut input = BufReader::new(File::open(path).unwrap());
    let mut output = BufWriter::new(File::create(&zzz).unwrap());

    compression::lz77::compress(&mut input, &mut output).unwrap();

    let raw_len = fs::metadata(path).unwrap().len();
    let shorted = fs::metadata(&zzz).unwrap().len();
    println!("raw len -> {}\nshorted len -> {}", raw_len, shorted);

    let worth = shorted as f32 / raw_len as f32;
    println!("Rel: {}", worth)

    //assert!(raw_len == new_raw_len)
}
