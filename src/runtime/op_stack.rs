use core::marker::PhantomData;

use anyhow::bail;

use crate::{
    lang::opnd::Opnd,
    runtime::{Aint, Runtime},
};

pub struct OpStack<'a> {
    rt: PhantomData<&'a mut Runtime>,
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

    pub fn push(&mut self, opnd: Opnd) -> anyhow::Result<()> {
        unsafe {
            if op_stack_push(opnd.raw() as i64) != 0 {
                bail!("Operand stack overflow")
            }
            Ok(())
        }
    }

    pub fn pop(&mut self) -> anyhow::Result<Opnd> {
        unsafe {
            let ptr = op_stack_pop();
            if ptr.is_null() {
                bail!("Operand stack depletion")
            }
            Ok(Opnd::from_raw(*ptr as isize))
        }
    }

    pub(super) fn pop_n(&mut self, n: usize) -> anyhow::Result<*const i64> {
        unsafe {
            let ptr = op_stack_pop_n(n);
            if ptr.is_null() {
                bail!("Operand stack depletion")
            }
            Ok(ptr.cast())
        }
    }

    unsafe fn raw_get(&self, at: usize) -> anyhow::Result<*mut i64> {
        unsafe {
            let ptr = op_stack_get(at);
            if ptr.is_null() {
                bail!(
                    "Operand stack value {at} ot of range for {} elemetns",
                    op_stack_len()
                )
            }
            Ok(ptr.cast())
        }
    }

    pub fn get(&self, at: usize) -> anyhow::Result<Opnd> {
        unsafe { Ok(Opnd::from_raw(*self.raw_get(at)? as isize)) }
    }

    pub fn set(&mut self, at: usize, value: Opnd) -> anyhow::Result<()> {
        unsafe {
            *self.raw_get(at)? = value.raw() as i64;
        }
        Ok(())
    }

    pub fn len(&self) -> usize {
        unsafe { op_stack_len() }
    }
}

#[link(name = "runtime")]
unsafe extern "C" {
    fn op_stack_init();

    fn op_stack_get(at: usize) -> *mut Aint;

    fn op_stack_push(value: Aint) -> usize;

    fn op_stack_pop() -> *mut Aint;

    fn op_stack_pop_n(n: usize) -> *mut Aint;

    fn op_stack_len() -> usize;
}
