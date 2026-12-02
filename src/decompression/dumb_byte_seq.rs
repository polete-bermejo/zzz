use std::io::{Read, Write};

use anyhow::anyhow;

use crate::error::DecompressionError::IncompletedPair;

#[allow(clippy::chunks_exact_to_as_chunks)]
pub fn short_byte_seq_decompress_with_ram(data: &[u8]) -> Vec<u8> {
    let mut raw: Vec<u8> = Vec::new();

    for i in data.chunks_exact(2) {
        let byte = i[0];
        let count = i[1];

        for _ in 0..count {
            raw.push(byte);
        }
    }

    raw
}

pub fn short_byte_seq_decompress<R: Read, W: Write>(
    input: &mut R,
    output: &mut W,
) -> anyhow::Result<()> {
    let mut pair = [0u8; 2];
    loop {
        let bytes_buffed = input.read(&mut pair)?;
        if bytes_buffed == 0 {
            break;
        }
        let byte = pair[0];
        let count = pair[1];

        if count == 0 {
            return Err(anyhow!(IncompletedPair));
        }

        let mut buf: Vec<u8> = Vec::new();
        for _ in 0..count {
            buf.push(byte);
        }
        output.write_all(&buf)?;
    }

    output.flush()?;
    Ok(())
}
