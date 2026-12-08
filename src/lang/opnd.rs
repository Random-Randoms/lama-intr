use core::{error::Error, fmt::Display};

#[derive(Debug, Default, Clone, Copy)]
#[repr(align(8))]
pub struct Opnd(isize);

impl Display for Opnd {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.into_value() {
            Value::Int(v) => write!(f, "Boxed({v})"),
            Value::Ptr(0) => write!(f, "null"),
            Value::Ptr(p) => write!(f, "Unboxed(0x{p:010x})"),
        }
    }
}

pub enum Value {
    Int(isize),
    Ptr(usize),
}

#[derive(Debug)]
pub struct IntoIntError;
impl Display for IntoIntError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Exepected boxed value")
    }
}
impl Error for IntoIntError {}

#[derive(Debug)]
pub struct IntoPtrError;
impl Display for IntoPtrError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Exepected pointer")
    }
}
impl Error for IntoPtrError {}

impl Value {
    pub fn into_opnd(self) -> Opnd {
        match self {
            Value::Int(val) => Opnd(val * 2 + 1),
            Value::Ptr(val) => Opnd(val as isize),
        }
    }

    pub fn into_int(self) -> Result<isize, IntoIntError> {
        match self {
            Value::Int(val) => Ok(val),
            _ => Err(IntoIntError),
        }
    }

    pub fn into_ptr(self) -> Result<usize, IntoPtrError> {
        match self {
            Value::Ptr(val) => Ok(val),
            _ => Err(IntoPtrError),
        }
    }
}

impl Opnd {
    pub fn null() -> Self {
        Self(0)
    }

    pub fn from_raw(val: isize) -> Self {
        Self(val)
    }

    pub fn raw(self) -> isize {
        self.0
    }

    pub fn into_value(self) -> Value {
        if self.0 % 2 != 0 {
            Value::Int((self.0 - 1) / 2)
        } else {
            Value::Ptr(self.0 as usize)
        }
    }

    pub fn into_int_unchecked(self) -> isize {
        (self.0 - 1) / 2
    }
}
