use core::{error::Error, fmt::Display};

use crate::program::load::LoadError::Overflow;

#[derive(Debug)]
pub enum LoadError {
    Overflow { off: usize, len: usize, max: usize },
}
impl Display for LoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Overflow { off, len, max } = self;
        write!(
            f,
            "Load of {len} bytes from {off} overeflows total length {max}"
        )
    }
}
impl Error for LoadError {}
pub type LoadResult<T> = Result<T, LoadError>;

pub trait Load {
    fn len(&self) -> usize;

    fn subslice(&self, off: usize, len: usize) -> LoadResult<&[u8]>;

    fn load_i32(&self, off: usize) -> LoadResult<i32>;

    fn load_u32(&self, off: usize) -> LoadResult<u32>;

    fn load_u8(&self, off: usize) -> LoadResult<u8>;
}

impl Load for [u8] {
    fn len(&self) -> usize {
        self.len()
    }

    fn subslice(&self, off: usize, len: usize) -> LoadResult<&[u8]> {
        self.get(off..off + len).ok_or_else(|| LoadError::Overflow {
            off,
            len,
            max: self.len(),
        })
    }

    fn load_i32(&self, off: usize) -> LoadResult<i32> {
        Ok(self
            .get(off..off + 4)
            .ok_or_else(|| LoadError::Overflow {
                off,
                len: 4,
                max: self.len(),
            })?
            .as_array()
            .map(|arr| i32::from_le_bytes(*arr))
            .expect("Exactly 4 bytes slice to array"))
    }

    fn load_u32(&self, off: usize) -> LoadResult<u32> {
        Ok(self
            .get(off..off + 4)
            .ok_or_else(|| LoadError::Overflow {
                off,
                len: 4,
                max: self.len(),
            })?
            .as_array()
            .map(|arr| u32::from_le_bytes(*arr))
            .expect("Exactly 4 bytes slice to array"))
    }

    fn load_u8(&self, off: usize) -> LoadResult<u8> {
        self.get(off)
            .ok_or_else(|| LoadError::Overflow {
                off,
                len: 1,
                max: self.len(),
            })
            .cloned()
    }
}
