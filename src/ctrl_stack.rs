use core::{error::Error, fmt::Display, iter};

use log::debug;

use crate::{
    lang::{ip::Ip, loc::Loc, opnd::Opnd},
    runtime::{
        Runtime,
        closure::{Closure, ClosureError, ClosureMut},
        global_area::GlobalAccessError,
        op_stack::{self, PushError},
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

#[derive(Debug)]
pub struct ClosureSpError;
impl Display for ClosureSpError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Cannot get current closure: frame is not a closure")
    }
}
impl Error for ClosureSpError {}

#[derive(Debug)]
pub struct LocalSpError(usize, usize);
impl Display for LocalSpError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Cannot get local {}: only {} locals available",
            self.0, self.1
        )
    }
}
impl Error for LocalSpError {}

#[derive(Debug)]
pub struct ArgSpError(usize, usize);
impl Display for ArgSpError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Cannot get arg {}: only {} args available",
            self.0, self.1
        )
    }
}
impl Error for ArgSpError {}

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

    fn closure(&self, sp: usize) -> Result<usize, ClosureSpError> {
        if self.is_closure {
            Ok(sp - 1 - self.sp)
        } else {
            Err(ClosureSpError)
        }
    }

    fn local(&self, sp: usize, ind: usize) -> Result<usize, LocalSpError> {
        if ind >= self.locals {
            Err(LocalSpError(ind, self.locals))?
        }
        Ok(sp - 1 - self.sp - self.closure_off() - self.args - ind)
    }

    fn arg(&self, sp: usize, ind: usize) -> Result<usize, ArgSpError> {
        if ind >= self.args {
            Err(ArgSpError(ind, self.args))?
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

#[derive(Debug)]
pub struct PopError(usize);
impl Display for PopError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Cannot at depth {}: frame data starts", self.0)
    }
}
impl Error for PopError {}

#[derive(Debug)]
pub struct GetClosureError(op_stack::AccessError);
impl Display for GetClosureError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Couldn't get closure\n{}", self.0)
    }
}
impl Error for GetClosureError {}

#[derive(Debug)]
pub enum CaptureAccessError {
    ClosureSp(ClosureSpError),
    Access(ClosureError),
}
impl Display for CaptureAccessError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CaptureAccessError::ClosureSp(e) => write!(f, "Couldn't get closure\n{e}"),
            CaptureAccessError::Access(e) => write!(f, "Couldn't access capture\n{e}"),
        }
    }
}
impl Error for CaptureAccessError {}

#[derive(Debug)]
pub enum AccessError {
    Local(LocalSpError),
    Arg(ArgSpError),
    Global(GlobalAccessError),
    Caprure(CaptureAccessError),
}
impl Display for AccessError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AccessError::Local(e) => write!(f, "Couldn't access local\n{e}"),
            AccessError::Arg(e) => write!(f, "Couldn't access arg\n{e}"),
            AccessError::Global(e) => write!(f, "Couldn't access global\n{e}"),
            AccessError::Caprure(e) => write!(f, "Couldn't access capture\n{e}"),
        }
    }
}
impl Error for AccessError {}

#[derive(Debug)]
pub struct ValidationError(usize, usize);
impl Display for ValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Frame depth is {}, but should be {} to end",
            self.0, self.1
        )
    }
}
impl Error for ValidationError {}

impl<'a> CurFrame<'a> {
    pub fn push(&'a mut self, opnd: Opnd) -> Result<(), PushError> {
        self.rt.op_stack().push(opnd)
    }

    pub fn pop(&'a mut self) -> Result<Opnd, PopError> {
        if self.rt.op_stack().len() <= self.frame.end() {
            Err(PopError(self.rt.op_stack().len()))?
        }
        Ok(self.rt.op_stack().pop().expect("Should have elements"))
    }

    pub fn get_closure_val(&mut self, args: usize) -> Result<Opnd, GetClosureError> {
        self.rt.op_stack().get(args).map_err(|e| GetClosureError(e))
    }

    pub fn get(&mut self, loc: Loc) -> Result<Opnd, AccessError> {
        let sp = self.rt.op_stack().len();
        Ok(match loc {
            Loc::Local(ind) => self
                .rt
                .op_stack()
                .get(
                    self.frame
                        .local(sp, ind as usize)
                        .map_err(|e| AccessError::Local(e))?,
                )
                .expect("Should be correct sp"),
            Loc::Global(ind) => self
                .rt
                .global_area()
                .get(ind as usize)
                .map_err(|e| AccessError::Global(e))?,
            Loc::Captured(ind) => self
                .get_capture(sp, ind)
                .map_err(|e| AccessError::Caprure(e))?,
            Loc::Arg(ind) => self
                .rt
                .op_stack()
                .get(
                    self.frame
                        .arg(sp, ind as usize)
                        .map_err(|e| AccessError::Arg(e))?,
                )
                .expect("Should be correct sp"),
        })
    }

    fn get_capture(&mut self, sp: usize, ind: u32) -> Result<Opnd, CaptureAccessError> {
        unsafe {
            self.rt
                .op_stack()
                .get(
                    self.frame
                        .closure(sp)
                        .map_err(|e| CaptureAccessError::ClosureSp(e))?,
                )
                .expect("Closure should be on stack")
                .get(ind as usize)
                .map_err(|e| CaptureAccessError::Access(e))
        }
    }

    pub fn set(&mut self, loc: Loc, value: Opnd) -> Result<(), AccessError> {
        let sp = self.rt.op_stack().len();
        Ok(match loc {
            Loc::Local(ind) => self
                .rt
                .op_stack()
                .set(
                    self.frame
                        .local(sp, ind as usize)
                        .map_err(|e| AccessError::Local(e))?,
                    value,
                )
                .expect("Should be correct sp"),
            Loc::Global(ind) => self
                .rt
                .global_area()
                .set(ind as usize, value)
                .map_err(|e| AccessError::Global(e))?,
            Loc::Captured(ind) => self
                .set_capture(sp, ind, value)
                .map_err(|e| AccessError::Caprure(e))?,
            Loc::Arg(ind) => self
                .rt
                .op_stack()
                .set(
                    self.frame
                        .arg(sp, ind as usize)
                        .map_err(|e| AccessError::Arg(e))?,
                    value,
                )
                .expect("Should be correct sp"),
        })
    }

    fn set_capture(&mut self, sp: usize, ind: u32, value: Opnd) -> Result<(), CaptureAccessError> {
        unsafe {
            self.rt
                .op_stack()
                .get(
                    self.frame
                        .closure(sp)
                        .map_err(|e| CaptureAccessError::ClosureSp(e))?,
                )
                .expect("Closure should be on stack")
                .set(ind as usize, value)
                .map_err(|e| CaptureAccessError::Access(e))
        }
    }

    fn validate(&mut self) -> Result<(), ValidationError> {
        if self.frame.end() + 1 != self.rt.op_stack().len() {
            Err(ValidationError(
                self.rt.op_stack().len() - self.frame.sp,
                1 + self.frame.total(),
            ))?
        }
        Ok(())
    }
}

#[derive(Debug)]
pub struct CtrlStackOverflow(usize);
impl Display for CtrlStackOverflow {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Ctrl stack overflow: max frames {} reached", self.0)
    }
}
impl Error for CtrlStackOverflow {}

#[derive(Debug)]
pub struct CtrlStackDepletion;
impl Display for CtrlStackDepletion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Ctrl stack depleted: no frames to pop")
    }
}
impl Error for CtrlStackDepletion {}

#[derive(Debug)]
pub enum FramePushError {
    FramePush(CtrlStackOverflow),
    OpndPush(PushError),
}
impl Display for FramePushError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FramePushError::FramePush(e) => write!(f, "Couldn't push new stack frame\n{e}"),
            FramePushError::OpndPush(e) => write!(f, "Couldn't push operands on stack\n{e}"),
        }
    }
}
impl Error for FramePushError {}

#[derive(Debug)]
pub enum FramePopError {
    FramePop(CtrlStackDepletion),
    Validation(ValidationError),
}
impl Display for FramePopError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FramePopError::FramePop(e) => write!(f, "Couldn't pop stack frame\n{e}"),
            FramePopError::Validation(e) => {
                write!(f, "Stack frame is in invalid state on pop\n{e}")
            }
        }
    }
}
impl Error for FramePopError {}

pub struct Stack {
    frames: Vec<Frame>,
}

impl Stack {
    pub fn new(max_frames: usize) -> Self {
        Self {
            frames: Vec::with_capacity(max_frames),
        }
    }

    pub fn push_frame(
        &mut self,
        rt: &mut Runtime,
        closure: Option<Opnd>,
        locals: usize,
        args: usize,
        ret: Ip,
    ) -> Result<(), FramePushError> {
        let frame = Frame::new(ret, closure.is_some(), rt.op_stack().len(), locals, args);
        if self.frames.len() == self.frames.capacity() {
            Err(FramePushError::FramePush(CtrlStackOverflow(
                self.frames.capacity(),
            )))?
        }
        iter::repeat_n(Opnd::null(), locals)
            .map(|opnd| rt.op_stack().push(opnd))
            .collect::<anyhow::Result<Vec<_>, _>>()
            .map_err(|e| FramePushError::OpndPush(e))?;
        self.frames.push(frame);
        debug!("{:?}", self.frames);
        Ok(())
    }

    pub fn pop_frame(&mut self, rt: &mut Runtime) -> Result<Option<Ip>, FramePopError> {
        debug!("{:?}", self.frames);
        self.cur_frame(rt)
            .map_err(|e| FramePopError::FramePop(e))?
            .validate()
            .map_err(|e| FramePopError::Validation(e))?;
        let frame = self
            .frames
            .pop()
            .expect("Should be present because already accessed");
        debug!("Pop frame. {} left", self.frames.len());
        let ret = rt
            .op_stack()
            .pop()
            .expect("Should be present because validation passed");
        (0..frame.total()).for_each(|_| {
            rt.op_stack()
                .pop()
                .map(|_| ())
                .expect("Should be presetn becasure validation passed")
        });
        rt.op_stack()
            .push(ret)
            .expect("Should be enough space because it was enough before pop");
        Ok(if self.frames.is_empty() {
            None
        } else {
            Some(frame.ret)
        })
    }

    pub fn cur_frame<'a>(
        &'a mut self,
        rt: &'a mut Runtime,
    ) -> Result<CurFrame<'a>, CtrlStackDepletion> {
        Ok(CurFrame {
            rt,
            frame: self.frames.last().ok_or_else(|| CtrlStackDepletion)?,
        })
    }
}
