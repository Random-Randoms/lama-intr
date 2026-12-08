use core::{error::Error, fmt::Display};

const CHARS: &[u8] = b"_abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789'";

const BITS_PER_CHAR: usize = 6;

#[derive(Debug)]
pub enum HashError {
    IncorrectSymbol { byte: u8, at: usize },
}
impl Display for HashError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HashError::IncorrectSymbol { byte, at } => write!(
                f,
                "Couldn't hash stirng: incorrect symbol {byte:02x} at {at}"
            ),
        }
    }
}
impl Error for HashError {}

pub fn hash(data: &[u8]) -> Result<usize, HashError> {
    data.iter()
        .take(10)
        .enumerate()
        .try_fold(0usize, |cum, (ind, cur)| {
            CHARS
                .iter()
                .enumerate()
                .find(|(_, c)| **c == *cur)
                .ok_or(HashError::IncorrectSymbol {
                    byte: *cur,
                    at: ind,
                })
                .map(|val| (cum << BITS_PER_CHAR) | val.0)
        })
}

pub unsafe fn hash_unchecked(data: &[u8]) -> usize {
    data.iter().take(10).fold(0usize, |cum, cur| {
        (cum << BITS_PER_CHAR)
            | unsafe {
                CHARS
                    .iter()
                    .enumerate()
                    .find(|(_, c)| **c == *cur)
                    .unwrap_unchecked()
                    .0
            }
    })
}

pub fn unhash(mut data: usize) -> anyhow::Result<String> {
    let mut vc: Vec<u8> = vec![];
    while data > 0 {
        vc.push(CHARS[data & 0x3F]);
        data >>= 6;
    }
    Ok(String::from_utf8(vc)?)
}
