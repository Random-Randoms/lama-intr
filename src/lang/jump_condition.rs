use core::{error::Error, fmt::Display};

use crate::lang::opnd::{IntoIntError, Opnd};

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
pub enum JumpCondition {
    Zero,
    NotZero,
}

#[derive(Debug)]
pub struct CondEvalError(IntoIntError);
impl Display for CondEvalError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Couldn't compare value to zero\n{}", self.0)
    }
}
impl Error for CondEvalError {}

impl JumpCondition {
    pub fn eval(self, val: Opnd) -> Result<bool, CondEvalError> {
        match self {
            JumpCondition::Zero => {
                Ok(val.into_value().into_int().map_err(CondEvalError)? == 0)
            }
            JumpCondition::NotZero => {
                Ok(val.into_value().into_int().map_err(CondEvalError)? != 0)
            }
        }
    }

    pub fn eval_unchecked(self, val: Opnd) -> bool {
        match self {
            JumpCondition::Zero => val.into_int_unchecked() == 0,
            JumpCondition::NotZero => val.into_int_unchecked() != 0,
        }
    }
}

impl Display for JumpCondition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Zero => write!(f, "z"),
            Self::NotZero => write!(f, "nz"),
        }
    }
}
