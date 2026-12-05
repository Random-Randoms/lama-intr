use core::{error::Error, fmt::Display};

use crate::{
    ctrl_stack::{
        AccessError, CtrlStackDepletion, CurFrame, FramePopError, FramePushError, GetClosureError,
        PopError, Stack,
    },
    lang::{
        binop::BinopEvalError,
        builtin::Builtin,
        insn::Insn,
        ip::Ip,
        jump_condition::CondEvalError,
        loc::Loc,
        opnd::{Opnd, Value},
        patt::Pattern,
    },
    program::{GetFunError, GetInsnError, GetPtrError, Program, ResolveCapturePointerError},
    runtime::{
        self, CreateRuntimeError, Runtime,
        builtin::{BinaryPatternEval, BuiltinVariadicError, UnaryPatternEval},
        closure::{Closure, ClosureError},
        op_stack::PushError,
    },
};

use log::debug;

#[derive(Debug)]
pub enum CreateIntrError {
    GetEntryPoint(GetFunError),
    GetRuntime(CreateRuntimeError),
    PushEntryFrame(FramePushError),
}
impl Display for CreateIntrError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CreateIntrError::GetEntryPoint(e) => write!(f, "Couldn't get entry point\n{e}"),
            CreateIntrError::GetRuntime(e) => write!(f, "Couldn't create runtime\n{e}"),
            CreateIntrError::PushEntryFrame(e) => write!(f, "Couldn't push entry frame\n{e}"),
        }
    }
}
impl Error for CreateIntrError {}

#[derive(Debug)]
pub enum ExecutionError {
    FrameAccess(CtrlStackDepletion),
    FramePush(FramePushError),
    FramePop(FramePopError),
    StackPush(PushError),
    StackPop(PopError),
    BinopEval(BinopEvalError),
    CondEval(CondEvalError),
    GetStringPtr(GetPtrError),
    Builtin(BuiltinVariadicError),
    Access(Loc, AccessError),
    CapturePointer(ResolveCapturePointerError),
    GetFun(Ip, GetFunError),
    GetClosureVal(GetClosureError),
    GetClosureIp(ClosureError),
}
impl Display for ExecutionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ExecutionError::FrameAccess(e) => write!(f, "Couldn't access current stack frame\n{e}"),
            ExecutionError::FramePush(e) => write!(f, "Couldn't push new stack frame\n{e}"),
            ExecutionError::FramePop(e) => write!(f, "Couldnt pop stack frame\n{e}"),
            ExecutionError::StackPush(e) => write!(f, "Couldn't push operand on stack\n{e}"),
            ExecutionError::StackPop(e) => write!(f, "Couldn't pop operand from stack\n{e}"),
            ExecutionError::BinopEval(e) => write!(f, "Binop evaluation error\n{e}"),
            ExecutionError::GetStringPtr(e) => write!(f, "Couldn't get string ptr\n{e}"),
            ExecutionError::Builtin(e) => write!(f, "Builtin function evalutaion error\n{e}"),
            ExecutionError::Access(loc, e) => write!(f, "Couldn't access {loc}\n{e}"),
            ExecutionError::CapturePointer(e) => write!(f, "Couldn't resolve capture pointer\n{e}"),
            ExecutionError::GetFun(ip, e) => {
                write!(f, "Couldn't get definition of function at {ip}\n{e}")
            }
            ExecutionError::CondEval(e) => write!(f, "Couldn't evaluate jump condition\n{e}"),
            ExecutionError::GetClosureIp(e) => write!(f, "Couldn't get closure ip\n{e}"),
            ExecutionError::GetClosureVal(e) => write!(f, "Couldn't get closure\n{e}"),
        }
    }
}
impl Error for ExecutionError {}

#[derive(Debug)]
pub enum IntrError {
    GetInsn(GetInsnError),
    Execute {
        insn: Insn,
        ip: Ip,
        err: ExecutionError,
    },
}
impl Display for IntrError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            IntrError::GetInsn(e) => write!(f, "Couldn't get insn\n{e}"),
            IntrError::Execute { insn, ip: off, err } => {
                write!(f, "Error during execution of {insn} at {off}\n{err}")
            }
        }
    }
}
impl Error for IntrError {}

pub struct Interpreter<'a> {
    ip: Ip,
    ctrl_stack: Stack,
    program: Program<'a>,
    rt: Runtime,
}

impl<'a> Interpreter<'a> {
    pub fn new(program: Program<'a>) -> Result<Self, CreateIntrError> {
        runtime::gc::init();
        let ip = program.entry_point.code_off;
        let main = program
            .code
            .get_fun(ip)
            .map_err(|e| CreateIntrError::GetEntryPoint(e))?;
        let mut ctrl_stack = Stack::new(1 << 15);
        let mut rt =
            Runtime::get(program.global_area_elts).map_err(|e| CreateIntrError::GetRuntime(e))?;
        ctrl_stack
            .push_frame(&mut rt, None, main.locals as usize, 0, ip)
            .map_err(|e| CreateIntrError::PushEntryFrame(e))?;
        Ok(Self {
            ip,
            ctrl_stack,
            program,
            rt,
        })
    }

    pub fn run(&mut self) -> Result<(), IntrError> {
        loop {
            let ip = self.ip;
            let (insn, next) = self
                .program
                .code
                .get_insn(self.ip)
                .map_err(|e| IntrError::GetInsn(e))?
                .clone();
            debug!("Execute {insn}");
            let next_ip = self
                .execute(insn.clone(), next)
                .map_err(|e| IntrError::Execute { insn, ip, err: e })?;
            match next_ip {
                Some(ip) => {
                    self.ip = ip;
                }
                None => {
                    break Ok(());
                }
            }
        }
    }

    fn execute(&mut self, insn: Insn, next: Ip) -> Result<Option<Ip>, ExecutionError> {
        let mut next_ip = Some(next);
        match insn.clone() {
            Insn::Const(val) => {
                self.push(Value::Int(val).into_opnd())?;
            }
            Insn::Drop => {
                self.pop()?;
            }
            Insn::Dup => {
                let val = self.pop()?;
                self.push(val)?;
                self.push(val)?;
            }
            Insn::Swap => {
                let top = self.pop()?;
                let bot = self.pop()?;
                self.push(top)?;
                self.push(bot)?;
            }
            Insn::Binop(op) => {
                let rhs = self.pop()?;
                let lhs = self.pop()?;
                self.push(
                    op.eval(lhs, rhs)
                        .map_err(|e| ExecutionError::BinopEval(e))?,
                )?;
            }
            Insn::String(ptr) => {
                let opnd = self.rt.builtin().string(
                    self.program
                        .string_tab
                        .get_ptr(ptr)
                        .map_err(|e| ExecutionError::GetStringPtr(e))?,
                );
                self.push(opnd)?;
            }
            Insn::Sexp { tag, arity } => {
                self.push(Value::Int(tag as isize).into_opnd())?;
                let opnd = self
                    .rt
                    .builtin()
                    .sexp(arity)
                    .map_err(|e| ExecutionError::Builtin(e))?;
                self.push(opnd)?;
            }
            Insn::Elem => {
                let ind = self.pop()?;
                let arr = self.pop()?;
                let opnd = self.rt.builtin().elem(arr, ind);
                self.push(opnd)?;
            }
            Insn::Ld(loc) => {
                let val = self.get(loc)?;
                self.push(val)?;
            }
            Insn::Lda(_) => panic!("Lda unsupported!"),
            Insn::St(loc) => {
                let val = self.pop()?;
                self.set(loc, val)?;
                self.push(val)?;
            }
            Insn::Sti => panic!("Sti unsupported!"),
            Insn::Sta => {
                let val = self.pop()?;
                let ind = self.pop()?;
                let obj = self.pop()?;
                let ret = self.rt.builtin().sta(obj, ind, val);
                self.push(ret)?;
            }
            Insn::Jmp(ip) => {
                next_ip = Some(ip);
            }
            Insn::Cjmp(ip, cond) => {
                let val = self.pop()?;
                if cond.eval(val).map_err(|e| ExecutionError::CondEval(e))? {
                    next_ip = Some(ip);
                }
            }
            Insn::Closure(ip, cp) => {
                self.push(ip.into_opnd())?;
                let mut nargs = 1;
                self.program
                    .code
                    .resolve_capture_pointer(cp)
                    .map_err(|e| ExecutionError::CapturePointer(e))?
                    .map(|capt| {
                        let mut cf = self
                            .ctrl_stack
                            .cur_frame(&mut self.rt)
                            .map_err(|e| ExecutionError::FrameAccess(e))?;
                        let arg = cf.get(capt).map_err(|e| ExecutionError::Access(capt, e))?;
                        cf.push(arg).map_err(|e| ExecutionError::StackPush(e))?;
                        nargs += 1;
                        Ok(())
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                let res = self
                    .rt
                    .builtin()
                    .closure(nargs)
                    .map_err(|e| ExecutionError::Builtin(e))?;
                self.push(res)?;
            }
            Insn::Callc(args) => {
                let closure = self
                    .cur_frame()?
                    .get_closure_val(args as usize)
                    .map_err(|e| ExecutionError::GetClosureVal(e))?;
                let ip = unsafe {
                    closure
                        .get_ip()
                        .map_err(|e| ExecutionError::GetClosureIp(e))?
                };
                let ret = next_ip.expect("Is some before insn execuion");
                let locals = self
                    .program
                    .code
                    .get_fun(ip)
                    .map_err(|e| ExecutionError::GetFun(ip, e))?
                    .locals as usize;
                self.ctrl_stack
                    .push_frame(&mut self.rt, Some(closure), locals, args as usize, ret)
                    .map_err(|e| ExecutionError::FramePush(e))?;
                next_ip = Some(ip);
            }
            Insn::Call(ip, args) => {
                let ret = next_ip.expect("Is some before insn execuion");
                let locals = self
                    .program
                    .code
                    .get_fun(ip)
                    .map_err(|e| ExecutionError::GetFun(ip, e))?
                    .locals as usize;
                self.ctrl_stack
                    .push_frame(&mut self.rt, None, locals, args as usize, ret)
                    .map_err(|e| ExecutionError::FramePush(e))?;
                next_ip = Some(ip);
            }
            Insn::CallBuiltin(builtin) => match builtin {
                Builtin::Read => {
                    let res = self.rt.builtin().read();
                    self.push(res)?;
                }
                Builtin::Write => {
                    let arg = self.pop()?;
                    self.rt.builtin().write(arg);
                    self.push(Opnd::null())?;
                }
                Builtin::Length => {
                    let arg = self.pop()?;
                    let res = self.rt.builtin().length(arg);
                    self.push(res)?;
                }
                Builtin::String => {
                    let arg = self.pop()?;
                    let res = self.rt.builtin().l_string(arg);
                    self.push(res)?;
                }
                Builtin::Array(nargs) => {
                    let res = self
                        .rt
                        .builtin()
                        .array(nargs)
                        .map_err(|e| ExecutionError::Builtin(e))?;
                    self.push(res)?;
                }
            },
            Insn::End | Insn::Ret => {
                let ret = self
                    .ctrl_stack
                    .pop_frame(&mut self.rt)
                    .map_err(|e| ExecutionError::FramePop(e))?;
                next_ip = ret;
            }
            Insn::Tag { tag, arity } => {
                let scrt = self.pop()?;
                let result = self.rt.builtin().tag(scrt, tag, arity);
                self.push(result)?;
            }
            Insn::Array(len) => {
                let scrt = self.pop()?;
                let result = self.rt.builtin().array_patt(scrt, len);
                self.push(result)?;
            }
            Insn::Patt(patt) => {
                let result = match patt {
                    Pattern::Binary(bin) => {
                        let rhs = self.pop()?;
                        let lhs = self.pop()?;
                        bin.eval(&mut self.rt, lhs, rhs)
                    }
                    Pattern::Unary(un) => {
                        let scrt = self.pop()?;
                        un.eval(&mut self.rt, scrt)
                    }
                };
                self.push(result)?;
            }
            Insn::Fail { line, col } => {
                let scrt = self.pop()?;
                self.rt.builtin().match_failure(scrt, "baka", line, col);
            }
            Insn::Line(_) => {}
            Insn::Begin { .. } => {}
        }
        Ok(next_ip)
    }

    fn cur_frame<'b>(&'b mut self) -> Result<CurFrame<'b>, ExecutionError> {
        self.ctrl_stack
            .cur_frame(&mut self.rt)
            .map_err(|e| ExecutionError::FrameAccess(e))
    }

    fn push(&mut self, value: Opnd) -> Result<(), ExecutionError> {
        self.cur_frame()?
            .push(value)
            .map_err(|e| ExecutionError::StackPush(e))
    }

    fn pop(&mut self) -> Result<Opnd, ExecutionError> {
        self.cur_frame()?
            .pop()
            .map_err(|e| ExecutionError::StackPop(e))
    }

    fn get(&mut self, loc: Loc) -> Result<Opnd, ExecutionError> {
        self.cur_frame()?
            .get(loc)
            .map_err(|e| ExecutionError::Access(loc, e))
    }

    fn set(&mut self, loc: Loc, value: Opnd) -> Result<(), ExecutionError> {
        self.cur_frame()?
            .set(loc, value)
            .map_err(|e| ExecutionError::Access(loc, e))
    }
}
