use std::collections::HashMap;

use core::cmp;

use crate::{lang::ip::Ip, verification::sym_intr::ctrl_stack::Frame};

pub struct FunMetaEntry {
    pub frame: Frame,
    pub max_depth: usize,
}

impl FunMetaEntry {
    pub fn max_depth(&self) -> usize {
        self.max_depth + self.frame.offset()
    }

    pub fn from_frame(frame: Frame) -> Self {
        Self {
            frame,
            max_depth: frame.locals,
        }
    }
}

#[derive(Default)]
pub struct FunMeta(HashMap<Ip, FunMetaEntry>);

impl FunMeta {
    pub unsafe fn get_unchecked(&self, fun: Ip) -> &FunMetaEntry {
        unsafe { self.0.get(&fun).unwrap_unchecked() }
    }

    pub fn record(&mut self, fun: Ip, entry: FunMetaEntry) {
        self.0.insert(fun, entry);
    }

    pub fn update_depth(&mut self, fun: Ip, depth: usize) {
        let e = self
            .0
            .get_mut(&fun)
            .expect("Should have already been insered");
        e.max_depth = cmp::max(e.max_depth, depth);
    }
}
