use core::{error::Error, fmt::Display};

use crate::{
    ctrl_stack::{ArgSpError, LocalSpError},
    lang::loc::Loc,
    runtime::global_area::GlobalAccessError,
    verification::sym_intr::insn::MinMaxDiff,
};

#[derive(Debug)]
pub enum AccessError {
    Local(LocalSpError),
    Arg(ArgSpError),
    Global(GlobalAccessError),
}
impl Display for AccessError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AccessError::Local(e) => write!(f, "Couldn't access local\n{e}"),
            AccessError::Arg(e) => write!(f, "Couldn't access arg\n{e}"),
            AccessError::Global(e) => write!(f, "Couldn't access global\n{e}"),
        }
    }
}
impl Error for AccessError {}

#[derive(Debug, Clone, Copy)]
pub struct Frame {
    pub locals: usize,
    pub args: usize,
    pub is_closure: bool,
}

impl Frame {
    pub fn offset(&self) -> usize {
        self.locals + if self.is_closure { 1 } else { 0 }
    }

    fn local(&self, ind: usize) -> Result<(), LocalSpError> {
        if ind >= self.locals {
            Err(LocalSpError(ind, self.locals))?
        }
        Ok(())
    }

    fn arg(&self, ind: usize) -> Result<(), ArgSpError> {
        if ind >= self.args {
            Err(ArgSpError(ind, self.args))?
        }
        Ok(())
    }
}

pub struct CtrlStack {
    frame: Frame,
    globals: usize,
    depth: usize,
}

#[derive(Debug)]
pub struct MinMaxDiffError {
    min: usize,
    depth: usize,
}
impl Display for MinMaxDiffError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Min {} depth diff more than current diff {}",
            self.min, self.depth
        )
    }
}
impl Error for MinMaxDiffError {}

#[derive(Debug)]
pub struct ValidationError(usize);
impl Display for ValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Frame depth is {}, but should be 1 to end", self.0)
    }
}
impl Error for ValidationError {}

impl CtrlStack {
    pub fn new(frame: Frame, globals: usize) -> Self {
        Self {
            frame,
            globals,
            depth: 0,
        }
    }

    pub fn depth(&mut self) -> usize {
        self.depth
    }

    pub fn set_depth(&mut self, depth: usize) {
        self.depth = depth;
    }

    pub fn min_max_diff(
        &mut self,
        MinMaxDiff { min, max, diff }: MinMaxDiff,
    ) -> Result<usize, MinMaxDiffError> {
        if self.depth < min {
            Err(MinMaxDiffError {
                min,
                depth: self.depth,
            })?
        }
        self.depth -= min;
        self.depth += diff;
        Ok(self.depth + max)
    }

    pub fn touch(&self, loc: Loc) -> Result<(), AccessError> {
        match loc {
            Loc::Local(ind) => self
                .frame
                .local(ind as usize)
                .map_err(AccessError::Local),
            Loc::Global(ind) => {
                if ind as usize >= self.globals {
                    Err(AccessError::Global(GlobalAccessError(
                        ind as usize,
                        self.globals,
                    )))
                } else {
                    Ok(())
                }
            }
            Loc::Captured(_) => Ok(()),
            Loc::Arg(ind) => self
                .frame
                .arg(ind as usize)
                .map_err(AccessError::Arg),
        }
    }

    pub fn finish(&self) -> Result<(), ValidationError> {
        if self.depth != 1 {
            Err(ValidationError(self.depth))?
        }
        Ok(())
    }
}
