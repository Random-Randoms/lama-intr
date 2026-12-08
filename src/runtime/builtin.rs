use core::{error::Error, ffi::c_int, fmt::Display};

use crate::{
    lang::{
        opnd::{Opnd, Value},
        patt::{BinaryPattern, UnaryPattern},
    },
    runtime::{Aint, Aints, Cstr, Obj, Objs, op_stack::PopNError},
};

use super::Runtime;

#[derive(Debug)]
pub enum BuiltinVariadicFn {
    Sexp,
    Array,
    Closure,
}
impl Display for BuiltinVariadicFn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BuiltinVariadicFn::Sexp => write!(f, "sexp"),
            BuiltinVariadicFn::Array => write!(f, "array"),
            BuiltinVariadicFn::Closure => write!(f, "closure"),
        }
    }
}

#[derive(Debug)]
pub struct BuiltinVariadicError(BuiltinVariadicFn, PopNError);
impl Display for BuiltinVariadicError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} function call caused error\n{}", self.0, self.1)
    }
}
impl Error for BuiltinVariadicError {}

pub struct Builtin<'a> {
    rt: &'a mut Runtime,
}

impl<'a> Builtin<'a> {
    pub fn new(rt: &'a mut Runtime) -> Self {
        Self { rt }
    }

    pub fn string(&mut self, ptr: usize) -> Opnd {
        Opnd::from_raw(unsafe { Bstring((&ptr as *const usize).cast()) as isize })
    }

    pub fn sexp(&mut self, nargs: u32) -> Result<Opnd, BuiltinVariadicError> {
        let args = self
            .rt
            .op_stack()
            .pop_n((nargs + 1) as usize)
            .map_err(|e| BuiltinVariadicError(BuiltinVariadicFn::Sexp, e))?;
        Ok(Value::Ptr(unsafe {
            Bsexp(
                args.cast(),
                Value::Int((nargs + 1) as isize).into_opnd().raw() as Aint,
            ) as usize
        })
        .into_opnd())
    }

    pub unsafe fn sexp_unchecked(&mut self, nargs: u32) -> Opnd {
        let args = unsafe { self.rt.op_stack().pop_n_unchecked((nargs + 1) as usize) };
        Value::Ptr(unsafe {
            Bsexp(
                args.cast(),
                Value::Int((nargs + 1) as isize).into_opnd().raw() as Aint,
            ) as usize
        })
        .into_opnd()
    }

    pub fn array(&mut self, nargs: u32) -> Result<Opnd, BuiltinVariadicError> {
        let args = self
            .rt
            .op_stack()
            .pop_n(nargs as usize)
            .map_err(|e| BuiltinVariadicError(BuiltinVariadicFn::Array, e))?;
        Ok(Opnd::from_raw(unsafe {
            Barray(args, Value::Int(nargs as isize).into_opnd().raw() as Aint) as isize
        }))
    }

    pub unsafe fn array_unchecked(&mut self, nargs: u32) -> Opnd {
        let args = unsafe { self.rt.op_stack().pop_n_unchecked(nargs as usize) };
        Opnd::from_raw(unsafe {
            Barray(args, Value::Int(nargs as isize).into_opnd().raw() as Aint) as isize
        })
    }

    pub fn closure(&mut self, nargs: usize) -> Result<Opnd, BuiltinVariadicError> {
        let args = self
            .rt
            .op_stack()
            .pop_n(nargs)
            .map_err(|e| BuiltinVariadicError(BuiltinVariadicFn::Closure, e))?;
        let nargs = Value::Int(nargs as isize).into_opnd();
        Ok(Opnd::from_raw(unsafe {
            Bclosure(args, nargs.raw() as Aint) as isize
        }))
    }

    pub unsafe fn closure_unchecked(&mut self, nargs: usize) -> Opnd {
        let args = unsafe { self.rt.op_stack().pop_n_unchecked(nargs) };
        let nargs = Value::Int(nargs as isize).into_opnd();
        Opnd::from_raw(unsafe { Bclosure(args, nargs.raw() as Aint) as isize })
    }

    pub fn elem(&mut self, ptr: Opnd, ind: Opnd) -> Opnd {
        Opnd::from_raw(unsafe { Belem(ptr.raw() as Obj, ind.raw() as Aint) as isize })
    }

    pub fn sta(&mut self, obj: Opnd, ind: Opnd, val: Opnd) -> Opnd {
        Opnd::from_raw(unsafe {
            Bsta(obj.raw() as Obj, ind.raw() as Aint, val.raw() as Obj) as isize
        })
    }

    pub fn tag(&mut self, scrt: Opnd, tag: usize, arity: u32) -> Opnd {
        let tag = Value::Int(tag as isize).into_opnd();
        let arity = Value::Int(arity as isize).into_opnd();
        Opnd::from_raw(unsafe {
            Btag(scrt.raw() as Obj, tag.raw() as Aint, arity.raw() as Aint) as isize
        })
    }

    pub fn array_patt(&mut self, scrt: Opnd, len: u32) -> Opnd {
        let len = Value::Int(len as isize).into_opnd();
        Opnd::from_raw(unsafe { Barray_patt(scrt.raw() as Obj, len.raw() as Aint) as isize })
    }

    pub fn string_patt(&mut self, lhs: Opnd, rhs: Opnd) -> Opnd {
        Opnd::from_raw(unsafe { Bstring_patt(lhs.raw() as Obj, rhs.raw() as Obj) as isize })
    }

    pub fn array_tag_patt(&mut self, scrt: Opnd) -> Opnd {
        Opnd::from_raw(unsafe { Barray_tag_patt(scrt.raw() as Obj) as isize })
    }

    pub fn string_tag_patt(&mut self, scrt: Opnd) -> Opnd {
        Opnd::from_raw(unsafe { Bstring_tag_patt(scrt.raw() as Obj) as isize })
    }

    pub fn sexp_tag_patt(&mut self, scrt: Opnd) -> Opnd {
        Opnd::from_raw(unsafe { Bsexp_tag_patt(scrt.raw() as Obj) as isize })
    }

    pub fn closure_tag_patt(&mut self, scrt: Opnd) -> Opnd {
        Opnd::from_raw(unsafe { Bclosure_tag_patt(scrt.raw() as Obj) as isize })
    }

    pub fn boxed_patt(&mut self, scrt: Opnd) -> Opnd {
        Opnd::from_raw(unsafe { Bboxed_patt(scrt.raw() as Obj) as isize })
    }

    pub fn unboxed_patt(&mut self, scrt: Opnd) -> Opnd {
        Opnd::from_raw(unsafe { Bunboxed_patt(scrt.raw() as Obj) as isize })
    }

    pub fn match_failure(&mut self, scrt: Opnd, fname: &str, line: u32, col: u32) {
        unsafe {
            Bmatch_failure(
                scrt.raw() as Obj,
                fname.as_ptr().cast(),
                line as Aint,
                col as Aint,
            );
        }
    }

    pub fn read(&mut self) -> Opnd {
        Opnd::from_raw(unsafe { Lread() as isize })
    }

    pub fn write(&mut self, opnd: Opnd) {
        unsafe {
            Lwrite(opnd.raw() as Aint);
        }
    }

    pub fn length(&mut self, obj: Opnd) -> Opnd {
        Opnd::from_raw(unsafe { Llength(obj.raw() as Obj) as isize })
    }

    pub fn l_string(&mut self, obj: Opnd) -> Opnd {
        let obj = obj.raw();
        Opnd::from_raw(unsafe { Lstring((&obj as *const isize).cast()) as isize })
    }
}

pub trait UnaryPatternEval {
    fn eval(&self, rt: &mut Runtime, scrt: Opnd) -> Opnd;
}

impl UnaryPatternEval for UnaryPattern {
    fn eval(&self, rt: &mut Runtime, scrt: Opnd) -> Opnd {
        match self {
            UnaryPattern::String => rt.builtin().string_tag_patt(scrt),
            UnaryPattern::Array => rt.builtin().array_tag_patt(scrt),
            UnaryPattern::Boxed => rt.builtin().boxed_patt(scrt),
            UnaryPattern::Unboxed => rt.builtin().unboxed_patt(scrt),
            UnaryPattern::Closure => rt.builtin().closure_tag_patt(scrt),
            UnaryPattern::Sexp => rt.builtin().sexp_tag_patt(scrt),
        }
    }
}

pub trait BinaryPatternEval {
    fn eval(&self, rt: &mut Runtime, lhs: Opnd, rhs: Opnd) -> Opnd;
}

impl BinaryPatternEval for BinaryPattern {
    fn eval(&self, rt: &mut Runtime, lhs: Opnd, rhs: Opnd) -> Opnd {
        match self {
            BinaryPattern::StrCmp => rt.builtin().string_patt(lhs, rhs),
        }
    }
}

#[link(name = "runtime")]
unsafe extern "C" {
    fn Bstring(val: *const Cstr) -> Obj;

    fn Bsexp(args: Objs, nargs: Aint) -> Obj;

    fn Barray(args: Aints, nargs: Aint) -> Obj;

    fn Bclosure(args: Aints, nargs: Aint) -> Obj;

    fn Belem(arr: Obj, ind: Aint) -> Obj;

    fn Bsta(obj: Obj, ind: Aint, val: Obj) -> Obj;

    fn Btag(obj: Obj, tag: Aint, arity: Aint) -> Obj;

    fn Barray_patt(scrt: Obj, len: Aint) -> Obj;

    fn Bstring_patt(lhs: Obj, rhs: Obj) -> Obj;

    fn Barray_tag_patt(scrt: Obj) -> Obj;

    fn Bstring_tag_patt(scrt: Obj) -> Obj;

    fn Bsexp_tag_patt(scrt: Obj) -> Obj;

    fn Bclosure_tag_patt(scrt: Obj) -> Obj;

    fn Bboxed_patt(scrt: Obj) -> Obj;

    fn Bunboxed_patt(scrt: Obj) -> Obj;

    fn Bmatch_failure(scrt: Obj, fname: Cstr, line: Aint, col: Aint);

    fn Lwrite(n: Aint) -> c_int;

    fn Lread() -> c_int;

    fn Llength(obj: Obj) -> Aint;

    fn Lstring(obj: Aints) -> Obj;
}
