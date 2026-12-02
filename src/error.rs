use thiserror::Error;

#[derive(Debug, Error)]
pub enum CompressionError {}

#[derive(Debug, Error)]
#[non_exhaustive]
pub enum DecompressionError {
    #[error("Compressed file has incompleted pairs...")]
    IncompletedPair,
}
