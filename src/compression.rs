use crate::error::CompressionError;

pub fn compress(_data: &[u8]) -> Result<Vec<u8>, CompressionError> {
    Ok(vec![])
}

/// Inefficient compression algorithm (usually bloats).
///
/// It attempts to reduce consecutive repetitions of the same byte by counting their occurrences,
/// storing each run as a `(byte, count)` pair.
///
/// Example:
///
/// **Input bytes:** `[5, 5, 5, 5, 2, 2, 2, 9, 9]`
///
/// **Output:** `[(5, 4), (2, 3), (9, 2)]`
///
/// If a count exceeds `u8::MAX`, a new pair will be created.
pub fn short_byte_seq_compress(data: &[u8]) -> Vec<u8> {
    let mut raw: Vec<u8> = Vec::new();
    let mut check_byte: u8 = data[0];
    let mut pos: usize = 0;

    raw.push(check_byte);
    raw.push(1);

    for byte in data {
        if &check_byte != byte {
            check_byte = *byte;
            raw.push(*byte);
            raw.push(1);
            pos += 2;
        } else {
            if raw[pos + 1] == u8::MAX {
                raw.push(*byte);
                raw.push(1);
                pos += 2;
            }
            raw[pos + 1] += 1;
        }
    }

    raw
}
