use core::{error::Error, fmt::Display};

use crate::lang::opnd::{IntoIntError, Opnd, Value};

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
pub enum ArithBinop {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Lt,
    Le,
    Gt,
    Ge,
    Ne,
    And,
    Or,
}

impl Display for ArithBinop {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Add => write!(f, "+"),
            Self::Sub => write!(f, "-"),
            Self::Mul => write!(f, "*"),
            Self::Div => write!(f, "/"),
            Self::Mod => write!(f, "%"),
            Self::Lt => write!(f, "<"),
            Self::Le => write!(f, "<="),
            Self::Gt => write!(f, ">"),
            Self::Ge => write!(f, ">="),
            Self::Ne => write!(f, "!="),
            Self::And => write!(f, "&&"),
            Self::Or => write!(f, "||"),
        }
    }
}

impl ArithBinop {
    fn eval(&self, lhs: isize, rhs: isize) -> isize {
        match self {
            ArithBinop::Add => lhs + rhs,
            ArithBinop::Sub => lhs - rhs,
            ArithBinop::Mul => lhs * rhs,
            ArithBinop::Div => lhs / rhs,
            ArithBinop::Mod => lhs % rhs,
            ArithBinop::Lt => (lhs < rhs).to_isize(),
            ArithBinop::Le => (lhs <= rhs).to_isize(),
            ArithBinop::Gt => (lhs > rhs).to_isize(),
            ArithBinop::Ge => (lhs >= rhs).to_isize(),
            ArithBinop::Ne => (lhs != rhs).to_isize(),
            ArithBinop::And => (lhs.to_bool() && rhs.to_bool()).to_isize(),
            ArithBinop::Or => (lhs.to_bool() || rhs.to_bool()).to_isize(),
        }
    }
}

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
pub enum Binop {
    Eq,
    Arith(ArithBinop),
}

impl Display for Binop {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Eq => write!(f, "=="),
            Self::Arith(b) => write!(f, "{b}"),
        }
    }
}

trait ToBool {
    fn to_bool(self) -> bool;
}

impl ToBool for isize {
    fn to_bool(self) -> bool {
        self != 0
    }
}

trait ToIsize {
    fn to_isize(self) -> isize;
}

impl ToIsize for bool {
    fn to_isize(self) -> isize {
        if self { 1 } else { 0 }
    }
}

#[derive(Debug)]
pub enum BinopEvalError {
    Lhs(IntoIntError),
    Rhs(IntoIntError),
}
impl Display for BinopEvalError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BinopEvalError::Lhs(e) => write!(f, "Bad lhs\n{e}"),
            BinopEvalError::Rhs(e) => write!(f, "Bad rhs\n{e}"),
        }
    }
}
impl Error for BinopEvalError {}

impl Binop {
    pub fn eval(&self, lhs: Opnd, rhs: Opnd) -> Result<Opnd, BinopEvalError> {
        match self {
            Binop::Eq => Ok(Value::Int((lhs.raw() == rhs.raw()).to_isize()).into_opnd()),
            Binop::Arith(op) => {
                let lhs = lhs
                    .into_value()
                    .into_int()
                    .map_err(BinopEvalError::Lhs)?;
                let rhs = rhs
                    .into_value()
                    .into_int()
                    .map_err(BinopEvalError::Rhs)?;
                let result = op.eval(lhs, rhs);
                Ok(Value::Int(result).into_opnd())
            }
        }
    }

    pub fn eval_unchecked(&self, lhs: Opnd, rhs: Opnd) -> Opnd {
        match self {
            Binop::Eq => Value::Int((lhs.raw() == rhs.raw()).to_isize()).into_opnd(),
            Binop::Arith(op) => {
                let lhs = lhs.into_int_unchecked();
                let rhs = rhs.into_int_unchecked();
                let result = op.eval(lhs, rhs);
                Value::Int(result).into_opnd()
            }
        }
    }
}
