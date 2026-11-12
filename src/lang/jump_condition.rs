use std::fmt::Display;

use crate::lang::opnd::Opnd;

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub enum JumpCondition {
    Zero,
    NotZero,
}

impl JumpCondition {
    pub fn eval(self, val: Opnd) -> anyhow::Result<bool> {
        match self {
            JumpCondition::Zero => Ok(val.into_value().into_int()? == 0),
            JumpCondition::NotZero => Ok(val.into_value().into_int()? != 0),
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
