use core::{error::Error, fmt::Display};
use std::collections::HashMap;

use crate::lang::ip::Ip;

pub struct InsnMetaEntry {
    pub fun: Ip,
    pub is_panic: bool,
    pub depth: usize,
}

impl InsnMetaEntry {
    fn visit(&self, other: &InsnMetaEntry) -> Result<(), StackDepthError> {
        if !self.is_panic && self.depth != other.depth {
            Err(StackDepthError::DifferentDepth {
                depth1: self.depth,
                depth2: other.depth,
            })?
        }
        if self.fun != other.fun {
            Err(StackDepthError::ReachedFromDifferentFunctions {
                fun1: self.fun,
                fun2: other.fun,
            })?
        }
        Ok(())
    }
}

#[derive(Debug)]
pub enum StackDepthError {
    ReachedFromDifferentFunctions { fun1: Ip, fun2: Ip },
    DifferentDepth { depth1: usize, depth2: usize },
}
impl Display for StackDepthError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StackDepthError::ReachedFromDifferentFunctions { fun1, fun2 } => write!(
                f,
                "Position can be reached from functions {fun1} and {fun2}"
            ),
            StackDepthError::DifferentDepth { depth1, depth2 } => write!(
                f,
                "Position can be reached at different stack depths ({depth1} and {depth2})"
            ),
        }
    }
}
impl Error for StackDepthError {}

#[derive(Default)]
pub struct InsnMeta(HashMap<Ip, InsnMetaEntry>);

impl InsnMeta {
    pub fn record(&mut self, ip: Ip, entry: InsnMetaEntry) -> Result<bool, StackDepthError> {
        if let Some(old_entry) = self.0.get_mut(&ip) {
            old_entry.visit(&entry)?;
            Ok(true)
        } else {
            self.0.insert(ip, entry);
            Ok(false)
        }
    }
}
