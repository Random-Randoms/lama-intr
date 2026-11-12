use std::iter;

use anyhow::{Context, anyhow, bail};
use log::debug;

use crate::{
    lang::{ip::Ip, loc::Loc, opnd::Opnd},
    runtime::{
        Runtime,
        closure::{Closure, ClosureMut},
    },
};

#[derive(Debug)]
struct Frame {
    ret: Ip,
    is_closure: bool,
    sp: usize,
    locals: usize,
    args: usize,
}

impl Frame {
    fn new(ret: Ip, is_closure: bool, cur_sp: usize, locals: usize, args: usize) -> Self {
        Self {
            ret,
            is_closure,
            sp: cur_sp - args - if is_closure { 1 } else { 0 },
            locals,
            args,
        }
    }

    fn closure_off(&self) -> usize {
        if self.is_closure { 1 } else { 0 }
    }

    fn closure(&self, sp: usize) -> anyhow::Result<usize> {
        if self.is_closure {
            Ok(sp - 1 - self.sp)
        } else {
            bail!("Frame is not a closure")
        }
    }

    fn local(&self, sp: usize, ind: usize) -> anyhow::Result<usize> {
        if ind >= self.locals {
            bail!("Local index {ind} out of range for {} locals", self.locals)
        }
        Ok(sp - 1 - self.sp - self.closure_off() - self.args - ind)
    }

    fn arg(&self, sp: usize, ind: usize) -> anyhow::Result<usize> {
        if ind >= self.args {
            bail!("Argument index {ind} out of range for {} args", self.args)
        }
        Ok(sp - 1 - self.sp - self.closure_off() - ind)
    }

    fn total(&self) -> usize {
        self.args + self.closure_off() + self.locals
    }

    fn end(&self) -> usize {
        self.total() + self.sp
    }
}

pub struct CurFrame<'a> {
    rt: &'a mut Runtime,
    frame: &'a Frame,
}

impl<'a> CurFrame<'a> {
    pub fn push(&'a mut self, opnd: Opnd) -> anyhow::Result<()> {
        self.rt.op_stack().push(opnd)
    }

    pub fn pop(&'a mut self) -> anyhow::Result<Opnd> {
        if self.rt.op_stack().len() <= self.frame.end() {
            bail!("Operand stack depleted: trying to pop frame data")
        }
        Ok(self.rt.op_stack().pop().expect("Should have elements"))
    }

    pub fn get_closure_val(&mut self, args: usize) -> anyhow::Result<Opnd> {
        self.rt
            .op_stack()
            .get(args)
            .context("Couldn't get closure operand")
    }

    pub fn get(&mut self, loc: Loc) -> anyhow::Result<Opnd> {
        let sp = self.rt.op_stack().len();
        match loc {
            Loc::Local(ind) => self
                .rt
                .op_stack()
                .get(self.frame.local(sp, ind as usize)?)
                .context(format!("Incorrect local index {ind}")),
            Loc::Global(ind) => self
                .rt
                .global_area()
                .get(ind as usize)
                .context(format!("Incorrect global pointer {ind}")),
            Loc::Captured(ind) => unsafe {
                self.rt
                    .op_stack()
                    .get(self.frame.closure(sp)?)
                    .expect("Closure should be on stack")
                    .get(ind as usize)
            },
            Loc::Arg(ind) => self
                .rt
                .op_stack()
                .get(self.frame.arg(sp, ind as usize)?)
                .context(format!("Incorrect argument index {ind}")),
        }
        .context(format!("Loading {loc}"))
    }

    pub fn set(&mut self, loc: Loc, value: Opnd) -> anyhow::Result<()> {
        let sp = self.rt.op_stack().len();
        match loc {
            Loc::Local(ind) => self
                .rt
                .op_stack()
                .set(self.frame.local(sp, ind as usize)?, value)
                .context(format!("Incorrect local index {ind}")),
            Loc::Global(ind) => self
                .rt
                .global_area()
                .set(ind as usize, value)
                .context(format!("Incorrect global pointer {ind}")),
            Loc::Captured(ind) => unsafe {
                self.rt
                    .op_stack()
                    .get(self.frame.closure(sp)?)
                    .expect("Closure should be on stack")
                    .set(ind as usize, value)
            },
            Loc::Arg(ind) => self
                .rt
                .op_stack()
                .set(self.frame.arg(sp, ind as usize)?, value)
                .context(format!("Incorrect argument index {ind}")),
        }
        .context("Setting to {loc}")
    }

    fn validate(&mut self) -> anyhow::Result<()> {
        if self.frame.end() + 1 != self.rt.op_stack().len() {
            bail!(
                "Frame depth is {}, but should be {} to end",
                self.rt.op_stack().len() - self.frame.sp,
                1 + self.frame.total(),
            )
        }
        Ok(())
    }
}

pub struct Stack {
    frames: Vec<Frame>,
}

impl Stack {
    pub fn new(max_frames: usize) -> anyhow::Result<Self> {
        {
            Ok::<_, anyhow::Error>(Self {
                frames: Vec::with_capacity(max_frames),
            })
        }
        .context("Failed to create program stack")
    }

    pub fn push_frame(
        &mut self,
        rt: &mut Runtime,
        closure: Option<Opnd>,
        locals: usize,
        args: usize,
        ret: Ip,
    ) -> anyhow::Result<()> {
        let frame = Frame::new(ret, closure.is_some(), rt.op_stack().len(), locals, args);
        if self.frames.len() == self.frames.capacity() {
            bail!("Ctrl stack overflow")
        }
        iter::repeat_n(Opnd::null(), locals)
            .map(|opnd| rt.op_stack().push(opnd))
            .collect::<anyhow::Result<Vec<_>, _>>()?;
        self.frames.push(frame);
        debug!("{:?}", self.frames);
        Ok(())
    }

    pub fn pop_frame(&mut self, rt: &mut Runtime) -> anyhow::Result<Option<Ip>> {
        debug!("{:?}", self.frames);
        self.cur_frame(rt)?.validate()?;
        let frame = self.frames.pop().ok_or(anyhow!("Ctrl stack depleted"))?;
        debug!("Pop frame. {} left", self.frames.len());
        let ret = rt.op_stack().pop().context("Getting return value")?;
        (0..frame.total())
            .map(|_| rt.op_stack().pop().map(|_| ()))
            .collect::<Result<Vec<_>, _>>()?;
        rt.op_stack()
            .push(ret)
            .context("Pushing return value back to stack")?;
        Ok(if self.frames.is_empty() {
            None
        } else {
            Some(frame.ret)
        })
    }

    pub fn cur_frame<'a>(&'a mut self, rt: &'a mut Runtime) -> anyhow::Result<CurFrame<'a>> {
        Ok(CurFrame {
            rt,
            frame: self.frames.last().ok_or(anyhow!("Ctrl stack depleted"))?,
        })
    }
}
