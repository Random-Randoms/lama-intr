use core::{error::Error, fmt::Display, iter};

use crate::{
    lang::{ip::Ip, loc::Loc, opnd::Opnd},
    runtime::{
        Runtime,
        closure::{UncheckedClosure, UncheckedClosureMut},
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

    fn closure(&self, sp: usize) -> usize {
        sp.wrapping_sub(1).wrapping_sub(self.sp)
    }

    fn local(&self, sp: usize, ind: usize) -> usize {
        sp.wrapping_sub(1)
            .wrapping_sub(self.sp)
            .wrapping_sub(self.closure_off())
            .wrapping_sub(self.args)
            .wrapping_sub(ind)
    }

    fn arg(&self, sp: usize, ind: usize) -> usize {
        sp.wrapping_sub(1)
            .wrapping_sub(self.sp)
            .wrapping_sub(self.closure_off())
            .wrapping_sub(ind)
    }

    fn total(&self) -> usize {
        self.args
            .wrapping_add(self.closure_off())
            .wrapping_add(self.locals)
    }
}

pub struct CurFrame<'a> {
    rt: &'a mut Runtime,
    frame: &'a Frame,
}

impl<'a> CurFrame<'a> {
    pub unsafe fn push(&'a mut self, opnd: Opnd) {
        unsafe { self.rt.op_stack().push_unchecked(opnd) }
    }

    pub unsafe fn pop(&'a mut self) -> Opnd {
        unsafe { self.rt.op_stack().pop_unchecked() }
    }

    pub unsafe fn get_closure_val(&mut self, args: usize) -> Opnd {
        unsafe { self.rt.op_stack().get_unchecked(args) }
    }

    pub unsafe fn get(&mut self, loc: Loc) -> Opnd {
        let sp = self.rt.op_stack().len();
        unsafe {
            match loc {
                Loc::Local(ind) => self
                    .rt
                    .op_stack()
                    .get_unchecked(self.frame.local(sp, ind as usize)),
                Loc::Global(ind) => self.rt.global_area().get_unchecked(ind as usize),
                Loc::Captured(ind) => self.get_capture_unchecked(sp, ind),
                Loc::Arg(ind) => self
                    .rt
                    .op_stack()
                    .get_unchecked(self.frame.arg(sp, ind as usize)),
            }
        }
    }

    unsafe fn get_capture_unchecked(&mut self, sp: usize, ind: u32) -> Opnd {
        unsafe {
            self.rt
                .op_stack()
                .get_unchecked(self.frame.closure(sp))
                .get_unchecked(ind as usize)
        }
    }

    pub unsafe fn set(&mut self, loc: Loc, value: Opnd) {
        let sp = self.rt.op_stack().len();
        unsafe {
            match loc {
                Loc::Local(ind) => self
                    .rt
                    .op_stack()
                    .set_unchecked(self.frame.local(sp, ind as usize), value),
                Loc::Global(ind) => self.rt.global_area().set_unchecked(ind as usize, value),
                Loc::Captured(ind) => self.set_capture_unchecked(sp, ind, value),
                Loc::Arg(ind) => self
                    .rt
                    .op_stack()
                    .set_unchecked(self.frame.arg(sp, ind as usize), value),
            }
        }
    }

    unsafe fn set_capture_unchecked(&mut self, sp: usize, ind: u32, value: Opnd) {
        unsafe {
            self.rt
                .op_stack()
                .get_unchecked(self.frame.closure(sp))
                .set_unchecked(ind as usize, value)
        }
    }
}

#[derive(Debug)]
pub struct FramePushError(usize);
impl Display for FramePushError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Ctrl stack overflow: max frames {} reached", self.0)
    }
}
impl Error for FramePushError {}

pub struct CtrlStack {
    frames: Vec<Frame>,
}

impl CtrlStack {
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
            Err(FramePushError(self.frames.capacity()))?
        }
        iter::repeat_n(Opnd::null(), locals)
            .for_each(|opnd| unsafe { rt.op_stack().push_unchecked(opnd) });
        self.frames.push(frame);
        Ok(())
    }

    pub unsafe fn pop_frame(&mut self, rt: &mut Runtime) -> Option<Ip> {
        let frame = unsafe { self.frames.pop().unwrap_unchecked() };
        let ret = unsafe { rt.op_stack().pop_unchecked() };
        (0..frame.total()).for_each(|_| unsafe {
            rt.op_stack().pop_unchecked();
        });
        unsafe { rt.op_stack().push_unchecked(ret) };
        if self.frames.is_empty() {
            None
        } else {
            Some(frame.ret)
        }
    }

    pub unsafe fn cur_frame<'a>(&'a mut self, rt: &'a mut Runtime) -> CurFrame<'a> {
        CurFrame {
            rt,
            frame: unsafe { self.frames.last().unwrap_unchecked() },
        }
    }
}
