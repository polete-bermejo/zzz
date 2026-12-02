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
