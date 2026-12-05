use core::{error::Error, ffi::c_void, fmt::Display};

use libc::c_char;

use crate::runtime::{
    builtin::Builtin,
    global_area::{GlobalArea, GlobalAreaData},
    op_stack::OpStack,
};

pub mod builtin;
pub mod closure;
pub mod global_area;
pub mod op_stack;

type Obj = *const c_void;
type Objs = *const Obj;
type Cstr = *const c_char;
type Aint = i64;
type Aints = *const Aint;

#[link(name = "runtime")]
unsafe extern "C" {
    fn __gc_init();
}

static mut GUARD: Option<()> = Some(());

pub struct Runtime {
    ga_data: GlobalAreaData,
}

#[derive(Debug)]
pub struct CreateRuntimeError;
impl Display for CreateRuntimeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Runtime already initialized")
    }
}
impl Error for CreateRuntimeError {}

impl Runtime {
    fn new(globals: usize) -> Self {
        unsafe {
            __gc_init();
        }
        op_stack::OpStack::init();
        let ga_data = GlobalAreaData::new(globals);
        Self { ga_data }
    }

    pub fn get(globals: usize) -> Result<Self, CreateRuntimeError> {
        unsafe {
            #[allow(static_mut_refs)]
            GUARD.take().ok_or_else(|| CreateRuntimeError)?;
            Ok(Runtime::new(globals))
        }
    }

    pub fn builtin<'a>(&'a mut self) -> Builtin<'a> {
        Builtin::new(self)
    }

    pub fn op_stack<'a>(&'a mut self) -> OpStack<'a> {
        OpStack::new(self)
    }

    pub fn global_area<'a>(&'a mut self) -> GlobalArea<'a> {
        GlobalArea::new(self)
    }
}

pub mod gc {
    use super::__gc_init;

    pub fn init() {
        unsafe {
            __gc_init();
        }
    }
}
