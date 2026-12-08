use std::fmt::Display;

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
pub enum Pattern {
    Unary(UnaryPattern),
    Binary(BinaryPattern),
}

impl Display for Pattern {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unary(pat) => write!(f, "{pat}"),
            Self::Binary(pat) => write!(f, "{pat}"),
        }
    }
}

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
pub enum BinaryPattern {
    StrCmp,
}

impl Display for BinaryPattern {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::StrCmp => write!(f, "StrCmp"),
        }
    }
}

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
pub enum UnaryPattern {
    String,
    Array,
    Sexp,
    Boxed,
    Unboxed,
    Closure,
}

impl Display for UnaryPattern {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::String => write!(f, "String"),
            Self::Array => write!(f, "Array"),
            Self::Sexp => write!(f, "Sexp"),
            Self::Boxed => write!(f, "Boxed"),
            Self::Unboxed => write!(f, "Unboxed"),
            Self::Closure => write!(f, "Closure"),
        }
    }
}
