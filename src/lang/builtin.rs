use std::fmt::Display;

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
pub enum Builtin {
    Read,
    Write,
    Length,
    String,
    Array(u32),
}

impl Display for Builtin {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Read => write!(f, "read"),
            Self::Write => write!(f, "write"),
            Self::Length => write!(f, "length"),
            Self::String => write!(f, "string"),
            Self::Array(elts) => write!(f, ".array {elts}"),
        }
    }
}
