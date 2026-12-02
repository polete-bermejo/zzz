use std::io::{Read, Write};

use tokio::io;

use crate::compression::C_BUF_SIZE;

/// Inefficient compression algorithm (usually bloats).
/// Uses RAM, so be careful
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
pub fn short_byte_seq_compress_with_ram(data: &[u8]) -> Vec<u8> {
    let mut raw: Vec<u8> = Vec::new();
    let mut check_byte: u8 = data[0];
    let mut pos: usize = 0;

    raw.push(check_byte);
    raw.push(1);

    for byte in &data[1..] {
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
            } else {
                raw[pos + 1] += 1;
            }
        }
    }

    raw
}

/// Inefficient compression algorithm (usually bloats).
/// Uses disk, so there is no possible RAM explosion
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
pub fn short_byte_seq_compress<R: Read, W: Write>(input: &mut R, output: &mut W) -> io::Result<()> {
    let mut buf = [0u8; C_BUF_SIZE];
    let mut pair: Option<(u8, u8)> = None;

    loop {
        let bytes_buffed = input.read(&mut buf)?;
        if bytes_buffed == 0 {
            break;
        }
        for &byte in &buf[..bytes_buffed] {
            pair = match pair {
                Some((current_byte, count)) if current_byte == byte && count < u8::MAX => {
                    Some((current_byte, count + 1))
                }
                Some((current_byte, count)) => {
                    output.write_all(&[current_byte, count])?;
                    Some((byte, 1))
                }
                None => Some((byte, 1)),
            };
        }
    }

    if let Some((byte, count)) = pair {
        output.write_all(&[byte, count])?;
    }

    output.flush()?;
    Ok(())
}
