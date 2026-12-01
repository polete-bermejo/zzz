use crate::error::CompressionError;

mod compression;
pub mod error;

pub fn compress(data: &[u8]) -> Result<Vec<u8>, CompressionError> {
    compression::compress(data)
}

pub fn short_in_line_compress(data: &[u8]) -> Vec<u8> {
    compression::short_byte_seq_compress(data)
}
