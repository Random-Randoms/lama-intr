use core::{
    fmt::Display,
    ops::{Add, AddAssign},
};

use crate::lang::opnd::{Opnd, Value};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Ip(usize);

impl Ip {
    pub fn raw(self) -> usize {
        self.0
    }

    pub fn from_raw(raw: usize) -> Self {
        Self(raw)
    }

    pub fn into_opnd(self) -> Opnd {
        Value::Ptr(self.0).into_opnd()
    }
}

impl Display for Ip {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[0x{:05x}]", self.0)
    }
}

impl Add<usize> for Ip {
    type Output = Self;
    fn add(self, other: usize) -> Self {
        Ip(self.0 + other)
    }
}

impl AddAssign<usize> for Ip {
    fn add_assign(&mut self, rhs: usize) {
        self.0 += rhs
    }
}
