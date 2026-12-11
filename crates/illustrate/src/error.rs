#[derive(Debug, thiserror::Error)]
pub enum IllustrateError {
    #[error("I/O: {0}")]
    Io(#[from] std::io::Error),
    #[error("image: {0}")]
    Image(#[from] image::ImageError),
    #[error("cut-out: {0}")]
    Cutout(String),
    #[error("no object inside the framing ({seen} seen)")]
    NothingInFrame { seen: u32 },
    #[error("bad input: {0}")]
    BadInput(String),
}
