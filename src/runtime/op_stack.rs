use core::{error::Error, fmt::Display, marker::PhantomData};

use crate::{
    lang::opnd::Opnd,
    runtime::{Aint, Runtime},
};

pub struct OpStack<'a> {
    rt: PhantomData<&'a mut Runtime>,
}

#[derive(Debug)]
pub struct PushError;
impl Display for PushError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Operand stack overflow")
    }
}
impl Error for PushError {}

#[derive(Debug)]
pub struct PopError;
impl Display for PopError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Operand stack depletion")
    }
}
impl Error for PopError {}

#[derive(Debug)]
pub struct PopNError(usize);
impl Display for PopNError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Pop of {} elements caused operand stack underflow",
            self.0
        )
    }
}
impl Error for PopNError {}

#[derive(Debug)]
pub struct AccessError(usize, usize);
impl Display for AccessError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Stack pointer {} out of range for depth {}",
            self.0, self.1
        )
    }
}

impl<'a> OpStack<'a> {
    pub(super) fn init() {
        unsafe {
            op_stack_init();
        }
    }

    pub fn new(_rt: &'a mut Runtime) -> Self {
        Self { rt: PhantomData }
    }

    pub fn push(&mut self, opnd: Opnd) -> Result<(), PushError> {
        unsafe {
            if op_stack_push(opnd.raw() as i64) != 0 {
                Err(PushError)?
            }
            Ok(())
        }
    }

    pub fn pop(&mut self) -> Result<Opnd, PopError> {
        unsafe {
            let ptr = op_stack_pop();
            if ptr.is_null() {
                Err(PopError)?
            }
            Ok(Opnd::from_raw(*ptr as isize))
        }
    }

    pub(super) fn pop_n(&mut self, n: usize) -> Result<*const i64, PopNError> {
        unsafe {
            let ptr = op_stack_pop_n(n);
            if ptr.is_null() {
                Err(PopNError(n))?
            }
            Ok(ptr.cast())
        }
    }

    unsafe fn raw_get(&self, at: usize) -> Result<*mut i64, AccessError> {
        unsafe {
            let ptr = op_stack_get(at);
            if ptr.is_null() {
                Err(AccessError(at, op_stack_len()))?
            }
            Ok(ptr.cast())
        }
    }

    pub fn get(&self, at: usize) -> Result<Opnd, AccessError> {
        unsafe { Ok(Opnd::from_raw(*self.raw_get(at)? as isize)) }
    }

    pub fn set(&mut self, at: usize, value: Opnd) -> Result<(), AccessError> {
        unsafe {
            *self.raw_get(at)? = value.raw() as i64;
        }
        Ok(())
    }

        pub fn ensure_depth(&mut self, depth: usize) -> Result<(), UncheckedOpStackError> {
        unsafe {
            if op_stack_ensure_depth(depth) == ENSURE_DEPTH_OK {
                Ok(())
            } else {
                Err(UncheckedOpStackError)
            }
        }
    }

    pub unsafe fn push_unchecked(&mut self, opnd: Opnd) {
        unsafe { unchecked_op_stack_push(opnd.raw() as i64) }
    }

    pub unsafe fn pop_unchecked(&mut self) -> Opnd {
        unsafe {
            let ptr = unchecked_op_stack_pop();
            Opnd::from_raw(*ptr as isize)
        }
    }

    pub(super) unsafe fn pop_n_unchecked(&mut self, n: usize) -> *const i64 {
        unsafe {
            let ptr = unchecked_op_stack_pop_n(n);
            ptr.cast()
        }
    }

    unsafe fn raw_get_unchecked(&self, at: usize) -> *mut i64 {
        unsafe {
            let ptr = unchecked_op_stack_get(at);
            ptr.cast()
        }
    }

    pub unsafe fn get_unchecked(&self, at: usize) -> Opnd {
        unsafe { Opnd::from_raw(*self.raw_get_unchecked(at) as isize) }
    }

    pub unsafe fn set_unchecked(&mut self, at: usize, value: Opnd) {
        unsafe { *self.raw_get_unchecked(at) = value.raw() as i64 }
    }

    pub fn len(&self) -> usize {
        unsafe { op_stack_len() }
    }
}

#[derive(Debug)]
pub struct UncheckedOpStackError;
impl Display for UncheckedOpStackError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Operand stack overflow")
    }
}
impl Error for UncheckedOpStackError {}

const ENSURE_DEPTH_OK: u8 = 1u8;

#[link(name = "runtime")]
unsafe extern "C" {
    fn op_stack_init();

    fn op_stack_get(at: usize) -> *mut Aint;

    fn unchecked_op_stack_get(at: usize) -> *mut Aint;

    fn op_stack_push(value: Aint) -> usize;

    fn unchecked_op_stack_push(value: Aint);

    fn op_stack_pop() -> *mut Aint;

    fn unchecked_op_stack_pop() -> *mut Aint;

    fn op_stack_pop_n(n: usize) -> *mut Aint;

    fn unchecked_op_stack_pop_n(n: usize) -> *mut Aint;

    fn op_stack_len() -> usize;

    fn op_stack_ensure_depth(depth: usize) -> u8;
}
