use std::{fmt::Display, hash::Hash, iter};

use crate::analytics::resolved_insn::ResolvedInsn;

#[derive(Clone)]
pub struct AnalyticInsn {
    addr: usize,
    insn: ResolvedInsn,
}

impl AnalyticInsn {
    pub fn new(insn: ResolvedInsn, addr: usize) -> Self {
        Self { addr, insn }
    }
}

impl Display for AnalyticInsn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.insn)
    }
}

impl Hash for AnalyticInsn {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.insn.hash(state);
    }
}

impl PartialEq for AnalyticInsn {
    fn eq(&self, other: &Self) -> bool {
        self.insn == other.insn
    }
}

impl Eq for AnalyticInsn {}

impl crate::analyze::insn::Instruction for AnalyticInsn {
    fn addr(&self) -> usize {
        self.addr
    }

    fn jumps<'a>(&'a self) -> Box<dyn Iterator<Item = usize> + 'a> {
        match self.insn.clone() {
            ResolvedInsn::Jmp(ip) => Box::new(iter::once(ip.raw())),
            ResolvedInsn::Cjmp(ip, _) => Box::new(iter::once(ip.raw())),
            ResolvedInsn::Call(ip, _) => Box::new(iter::once(ip.raw())),
            _ => Box::new(iter::empty()),
        }
    }

    fn is_return(&self) -> bool {
        matches!(
            self.insn,
            ResolvedInsn::Jmp(..)
                | ResolvedInsn::Cjmp(..)
                | ResolvedInsn::Begin { .. }
                | ResolvedInsn::End
                | ResolvedInsn::Callc(..)
                | ResolvedInsn::Call(..)
                | ResolvedInsn::CallBuiltin(..)
                | ResolvedInsn::Ret
        )
    }
}
