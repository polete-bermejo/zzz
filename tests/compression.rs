use std::{
    fs::{self, File},
    io::{BufReader, BufWriter, Cursor},
};

use tempfile::tempdir;

use zzz::{
    compression::{
        self,
        dumb_byte_seq::{short_byte_seq_compress, short_byte_seq_compress_with_ram},
    },
    decompression::dumb_byte_seq::{short_byte_seq_decompress, short_byte_seq_decompress_with_ram},
};

// Source file that always exists, so the test can run without a previous build.
const DATA_TEST_PATH: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/src/compression/dumb_byte_seq.rs"
);

/// BLAKE3 hash used to verify content equality, not just its length.
fn hash(data: &[u8]) -> blake3::Hash {
    blake3::hash(data)
}

/// Asserts that `actual` has exactly the same content as `expected`.
///
/// Both the length and the BLAKE3 hash are checked, so two buffers with the
/// same size but different bytes are detected.
fn assert_same_content(expected: &[u8], actual: &[u8], context: &str) {
    assert_eq!(
        expected.len(),
        actual.len(),
        "{context}: length mismatch (expected {}, got {})",
        expected.len(),
        actual.len()
    );
    assert_eq!(
        hash(expected),
        hash(actual),
        "{context}: blake3 hash mismatch"
    );
}

/// Deterministic sample data that mixes long runs, short runs and every byte
/// value. It also includes a run longer than `u8::MAX` to exercise the split
/// performed by the run-length encoder.
fn sample_data() -> Vec<u8> {
    let mut data = Vec::new();

    for byte in 0u8..=255 {
        let repetitions = (byte as usize % 7) + 1;
        data.extend(std::iter::repeat_n(byte, repetitions));
    }

    // Long run: the encoder must emit several `(byte, count)` pairs.
    data.extend(std::iter::repeat_n(b'x', 300));

    data.extend_from_slice(b"the quick brown fox jumps over the lazy dog");
    data
}

#[test]
fn seq_byte_dumb_compression() {
    let raw = fs::read(DATA_TEST_PATH).unwrap();

    // Work in a temporary directory so the test never overwrites the input.
    let dir = tempdir().unwrap();
    let zzz = dir.path().join("libzzz.rlib.zzz");
    let restored_path = dir.path().join("libzzz.rlib.restored");

    {
        let mut input = BufReader::new(Cursor::new(raw.as_slice()));
        let mut output = BufWriter::new(File::create(&zzz).unwrap());
        short_byte_seq_compress(&mut input, &mut output).unwrap();
    }

    let raw_len = raw.len() as u64;
    let shorted = fs::metadata(&zzz).unwrap().len();

    {
        let mut input = BufReader::new(File::open(&zzz).unwrap());
        let mut output = BufWriter::new(File::create(&restored_path).unwrap());
        short_byte_seq_decompress(&mut input, &mut output).unwrap();
    }

    let restored = fs::read(&restored_path).unwrap();
    println!(
        "raw len -> {}\nshorted len -> {}\nnew raw len -> {}",
        raw_len,
        shorted,
        restored.len()
    );

    // Length check (kept from the original test).
    assert_eq!(raw_len, restored.len() as u64);
    // Content check: same bytes, verified through a BLAKE3 hash.
    assert_same_content(&raw, &restored, "file roundtrip");
}

#[test]
fn seq_byte_dumb_compression_with_ram() {
    let raw = sample_data();

    let shorted = short_byte_seq_compress_with_ram(&raw);
    println!("raw len -> {}\nshorted len -> {}", raw.len(), shorted.len());

    let restored = short_byte_seq_decompress_with_ram(&shorted);

    assert_same_content(&raw, &restored, "in-memory roundtrip");
}

#[test]
fn short_byte_seq_stream_roundtrip_hash() {
    let raw = sample_data();

    let mut shorted = Vec::new();
    short_byte_seq_compress(&mut Cursor::new(raw.as_slice()), &mut shorted).unwrap();

    let mut restored = Vec::new();
    short_byte_seq_decompress(&mut Cursor::new(shorted.as_slice()), &mut restored).unwrap();

    assert_same_content(&raw, &restored, "stream roundtrip");
}

#[test]
fn short_byte_seq_stream_and_ram_produce_same_output() {
    let raw = sample_data();

    let from_ram = short_byte_seq_compress_with_ram(&raw);

    let mut from_stream = Vec::new();
    short_byte_seq_compress(&mut Cursor::new(raw.as_slice()), &mut from_stream).unwrap();

    assert_same_content(&from_ram, &from_stream, "ram vs stream compression");
}

#[test]
fn short_byte_seq_compresses_repetitive_data() {
    let raw = vec![7u8; 10_000];

    let shorted = short_byte_seq_compress_with_ram(&raw);
    assert!(
        shorted.len() < raw.len(),
        "repetitive data should shrink: raw {} vs compressed {}",
        raw.len(),
        shorted.len()
    );

    let restored = short_byte_seq_decompress_with_ram(&shorted);
    assert_same_content(&raw, &restored, "repetitive roundtrip");
}

#[test]
fn short_byte_seq_max_run_split_roundtrip_hash() {
    // 255 * 2 + 10 => three `(byte, count)` pairs.
    let raw = vec![0xABu8; (u8::MAX as usize) * 2 + 10];

    let shorted = short_byte_seq_compress_with_ram(&raw);
    assert_eq!(shorted.len(), 3 * 2);

    let restored = short_byte_seq_decompress_with_ram(&shorted);
    assert_same_content(&raw, &restored, "max run split roundtrip");
}

#[test]
fn short_byte_seq_stream_empty_roundtrip_hash() {
    let raw: Vec<u8> = Vec::new();

    let mut shorted = Vec::new();
    short_byte_seq_compress(&mut Cursor::new(raw.as_slice()), &mut shorted).unwrap();
    assert!(shorted.is_empty());

    let mut restored = Vec::new();
    short_byte_seq_decompress(&mut Cursor::new(shorted.as_slice()), &mut restored).unwrap();

    assert_same_content(&raw, &restored, "empty roundtrip");
}

#[test]
fn short_byte_seq_decompress_rejects_zero_count_pair() {
    let mut restored = Vec::new();

    let err = short_byte_seq_decompress(&mut Cursor::new([0u8, 0u8]), &mut restored).unwrap_err();

    assert!(
        err.to_string().contains("incompleted pairs"),
        "unexpected error: {err}"
    );
}

#[test]
fn lz77_compression_is_deterministic_by_hash() {
    let raw = sample_data();

    let mut first = Vec::new();
    compression::lz77::compress(&mut Cursor::new(raw.as_slice()), &mut first).unwrap();

    let mut second = Vec::new();
    compression::lz77::compress(&mut Cursor::new(raw.as_slice()), &mut second).unwrap();

    assert_same_content(&first, &second, "lz77 deterministic compression");
}

#[test]
fn lz77_compression() {
    let path = DATA_TEST_PATH;
    let tmp = tempdir().unwrap();
    let zzz = tmp.path().with_extension(".zzz");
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
