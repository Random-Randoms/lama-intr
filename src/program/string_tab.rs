use core::{
    error::Error,
    ffi::{CStr, FromBytesUntilNulError},
    fmt::Display,
    str,
};

use crate::{
    lang::string_pointer::StringPointer,
    program::{
        layout::Layout,
        load::{Load, LoadError},
    },
    util::{self, HashError},
};

#[derive(Debug)]
pub enum StringHashError {
    PtrOutOfRange { ptr: usize, max: usize },
    Hash(HashError),
}
impl Display for StringHashError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StringHashError::PtrOutOfRange { ptr, max } => {
                write!(f, "Pointer 0x{ptr:010x} is out of range for {max} bytes")
            }
            StringHashError::Hash(e) => write!(f, "Couldn't hash string\n{e}"),
        }
    }
}
impl Error for StringHashError {}

#[derive(Debug)]
pub enum GetStringError {
    BadPtr(StringPointer),
    FromBytes(FromBytesUntilNulError),
    BadString(str::Utf8Error),
}
impl Display for GetStringError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GetStringError::BadPtr(sp) => write!(f, "Pointer {sp} is out of range"),
            GetStringError::FromBytes(e) => write!(f, "Couldn't get string from string tab\n{e}"),
            GetStringError::BadString(e) => write!(f, "Couldn't convert string\n{e}"),
        }
    }
}
impl Error for GetStringError {}

#[derive(Debug)]
pub struct GetPtrError(StringPointer);
impl Display for GetPtrError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "String pointer {} out of range", self.0)
    }
}

#[derive(Clone, Copy)]
pub struct StringTab<'a> {
    data: &'a [u8],
}

impl<'a> StringTab<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data }
    }

    pub fn get_string(&self, ptr: StringPointer) -> Result<&'a str, GetStringError> {
        CStr::from_bytes_until_nul(
            self.data
                .get(ptr.raw()..)
                .ok_or(GetStringError::BadPtr(ptr))?,
        )
        .map_err(GetStringError::FromBytes)?
        .to_str()
        .map_err(GetStringError::BadString)
    }

    pub fn get_tag_hash(&self, ptr: StringPointer) -> Result<usize, StringHashError> {
        util::hash(
            self.data
                .get(ptr.raw()..)
                .ok_or(StringHashError::PtrOutOfRange {
                    ptr: ptr.raw(),
                    max: self.data.len(),
                })?
                .split(|c| *c == 0)
                .next()
                .expect("should be at least one split"),
        )
        .map_err(StringHashError::Hash)
    }

    pub unsafe fn get_tag_hash_unchecked(&self, ptr: StringPointer) -> usize {
        unsafe {
            util::hash_unchecked(
                self.data
                    .get_unchecked(ptr.raw()..)
                    .split(|c| *c == 0)
                    .next()
                    .unwrap_unchecked(),
            )
        }
    }

    pub fn get_ptr(&self, ptr: StringPointer) -> Result<usize, GetPtrError> {
        Ok(self
            .data
            .get(ptr.raw()..)
            .ok_or(GetPtrError(ptr))?
            .as_ptr() as usize)
    }

    pub fn get_ptr_unchecked(&self, ptr: StringPointer) -> usize {
        unsafe { self.data.get_unchecked(ptr.raw()..) }.as_ptr() as usize
    }
}

#[derive(Debug)]
pub struct LoadStringPointerError(LoadError);
impl Display for LoadStringPointerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Couldn't load string pointer\n{}", self.0)
    }
}

pub type LoadStringPointerResult<T> = Result<T, LoadStringPointerError>;

pub trait LoadStringPointer: Load {
    fn load_string_pointer(&self, off: usize) -> LoadStringPointerResult<StringPointer>;

    unsafe fn load_string_pointer_unchecked(&self, off: usize) -> StringPointer;
}

impl<T: Load + ?Sized> LoadStringPointer for T {
    fn load_string_pointer(&self, off: usize) -> LoadStringPointerResult<StringPointer> {
        Ok(StringPointer::from_raw(
            self.load_u32(off).map_err(LoadStringPointerError)? as usize,
        ))
    }

    unsafe fn load_string_pointer_unchecked(&self, off: usize) -> StringPointer {
        StringPointer::from_raw(unsafe { self.load_u32_unchecked(off) as usize })
    }
}

#[derive(Debug)]
pub struct LoadStringTabError(LoadError);
impl Display for LoadStringTabError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Couldn't load stirng tab pointer\n{}", self.0)
    }
}

pub trait LoadStringTab: Load {
    fn load_string_tab<'a>(&'a self, layout: &Layout) -> Result<StringTab<'a>, LoadStringTabError>;
}

impl<T: Load + ?Sized> LoadStringTab for T {
    fn load_string_tab<'a>(&'a self, layout: &Layout) -> Result<StringTab<'a>, LoadStringTabError> {
        self.subslice(layout.string_tab.off, layout.string_tab.len)
            .map_err(LoadStringTabError)
            .map(StringTab::new)
    }
}
