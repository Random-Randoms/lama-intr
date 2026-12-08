use core::{error::Error, fmt::Display};

use crate::{
    lang::{
        builtin::Builtin,
        insn::Insn,
        ip::Ip,
        loc::Loc,
        opnd::{Opnd, Value},
        patt::Pattern,
    },
    program::{GetFunError, Program},
    runtime::{
        self, CreateRuntimeError, Runtime,
        builtin::{BinaryPatternEval, UnaryPatternEval},
        closure::UncheckedClosure,
        op_stack::UncheckedOpStackError,
    },
    verification::{
        sym_intr::{ProgramMetadata, SymExecError, verify, fun_meta::FunMetaEntry},
        verified_intr::ctrl_stack::{CtrlStack, CurFrame, FramePushError},
    },
};

mod ctrl_stack;

#[derive(Debug)]
pub enum CreateIntrError {
    GetEntryPoint(GetFunError),
    GetRuntime(CreateRuntimeError),
    PushEntryFrame(FramePushError),
    Verification(SymExecError),
}
impl Display for CreateIntrError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CreateIntrError::GetEntryPoint(e) => write!(f, "Couldn't get entry point\n{e}"),
            CreateIntrError::GetRuntime(e) => write!(f, "Couldn't create runtime\n{e}"),
            CreateIntrError::PushEntryFrame(e) => write!(f, "Couldn't push entry frame\n{e}"),
            CreateIntrError::Verification(e) => write!(f, "Program verification failed\n{e}"),
        }
    }
}
impl Error for CreateIntrError {}

#[derive(Debug)]
pub enum ExecError {
    OpStack(UncheckedOpStackError),
    FramePush(FramePushError),
}
impl Display for ExecError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ExecError::OpStack(e) => write!(f, "{e}"),
            ExecError::FramePush(e) => write!(f, "Frame push error\n{e}"),
        }
    }
}
impl Error for ExecError {}

pub struct VerifiedIntr<'a> {
    ip: Ip,
    ctrl_stack: CtrlStack,
    program: Program<'a>,
    meta: ProgramMetadata,
    rt: Runtime,
}

impl<'a> VerifiedIntr<'a> {
    pub fn new(program: Program<'a>) -> Result<Self, CreateIntrError> {
        runtime::gc::init();
        let ip = program.entry_point.code_off;
        let main = program
            .code
            .get_fun(ip)
            .map_err(CreateIntrError::GetEntryPoint)?;
        let mut ctrl_stack = CtrlStack::new(1 << 15);
        let mut rt =
            Runtime::get(program.global_area_elts).map_err(CreateIntrError::GetRuntime)?;
        ctrl_stack
            .push_frame(&mut rt, None, main.locals as usize, 0, ip)
            .map_err(CreateIntrError::PushEntryFrame)?;
        let meta = verify(program).map_err(CreateIntrError::Verification)?;
        Ok(Self {
            ip,
            ctrl_stack,
            program,
            meta,
            rt,
        })
    }

    pub fn run(&mut self) -> Result<(), ExecError> {
        loop {
            let (insn, next) = unsafe { self.program.code.get_insn_unchecked(self.ip) };
            let next_ip = self.execute(insn, next)?;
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

    fn execute(&mut self, insn: Insn, next: Ip) -> Result<Option<Ip>, ExecError> {
        let mut next_ip = Some(next);
        match insn {
            Insn::Const(val) => {
                self.push(Value::Int(val).into_opnd());
            }
            Insn::Drop => {
                self.pop();
            }
            Insn::Dup => {
                let val = self.pop();
                self.push(val);
                self.push(val);
            }
            Insn::Swap => {
                let top = self.pop();
                let bot = self.pop();
                self.push(top);
                self.push(bot);
            }
            Insn::Binop(op) => {
                let rhs = self.pop();
                let lhs = self.pop();
                self.push(op.eval_unchecked(lhs, rhs));
            }
            Insn::String(ptr) => {
                let opnd = self
                    .rt
                    .builtin()
                    .string(self.program.string_tab.get_ptr_unchecked(ptr));
                self.push(opnd);
            }
            Insn::Sexp { tag, arity } => {
                self.push(Value::Int(tag as isize).into_opnd());
                let opnd = unsafe { self.rt.builtin().sexp_unchecked(arity) };
                self.push(opnd);
            }
            Insn::Elem => {
                let ind = self.pop();
                let arr = self.pop();
                let opnd = self.rt.builtin().elem(arr, ind);
                self.push(opnd);
            }
            Insn::Ld(loc) => {
                let val = self.get(loc);
                self.push(val);
            }
            Insn::Lda(_) => panic!("Lda unsupported!"),
            Insn::St(loc) => {
                let val = self.pop();
                self.set(loc, val);
                self.push(val);
            }
            Insn::Sti => panic!("Sti unsupported!"),
            Insn::Sta => {
                let val = self.pop();
                let ind = self.pop();
                let obj = self.pop();
                let ret = self.rt.builtin().sta(obj, ind, val);
                self.push(ret);
            }
            Insn::Jmp(ip) => {
                next_ip = Some(ip);
            }
            Insn::Cjmp(ip, cond) => {
                let val = self.pop();
                if cond.eval_unchecked(val) {
                    next_ip = Some(ip);
                }
            }
            Insn::Closure(ip, cp) => {
                self.push(ip.into_opnd());
                let mut nargs = 1;
                unsafe { self.program.code.resolve_capture_pointer_unchecked(cp) }.for_each(
                    |capt| {
                        let mut cf = unsafe { self.ctrl_stack.cur_frame(&mut self.rt) };
                        let arg = unsafe { cf.get(capt) };
                        unsafe { cf.push(arg) };
                        nargs += 1;
                    },
                );
                let res = unsafe { self.rt.builtin().closure_unchecked(nargs) };
                self.push(res);
            }
            Insn::Callc(args) => {
                let closure = unsafe { self.cur_frame().get_closure_val(args as usize) };
                let ip = unsafe { closure.get_ip_unchecked() };
                let ret = next_ip.expect("Is some before insn execuion");
                let fun =
                    unsafe { self.meta.fun_meta().get_unchecked(ip) };
                self.rt
                    .op_stack()
                    .ensure_depth(fun.max_depth())
                    .map_err(ExecError::OpStack)?;
                self.ctrl_stack
                    .push_frame(&mut self.rt, Some(closure), fun.frame.locals, fun.frame.args, ret)
                    .map_err(ExecError::FramePush)?;
                next_ip = Some(ip);
            }
            Insn::Call(ip, _) => {
                let ret = next_ip.expect("Is some before insn execuion");
                let FunMetaEntry { frame, max_depth } =
                    unsafe { self.meta.fun_meta().get_unchecked(ip) };
                self.rt
                    .op_stack()
                    .ensure_depth(*max_depth)
                    .map_err(ExecError::OpStack)?;
                self.ctrl_stack
                    .push_frame(&mut self.rt, None, frame.locals, frame.args, ret)
                    .map_err(ExecError::FramePush)?;
                next_ip = Some(ip);
            }
            Insn::CallBuiltin(builtin) => match builtin {
                Builtin::Read => {
                    let res = self.rt.builtin().read();
                    self.push(res);
                }
                Builtin::Write => {
                    let arg = self.pop();
                    self.rt.builtin().write(arg);
                    self.push(Opnd::null());
                }
                Builtin::Length => {
                    let arg = self.pop();
                    let res = self.rt.builtin().length(arg);
                    self.push(res);
                }
                Builtin::String => {
                    let arg = self.pop();
                    let res = self.rt.builtin().l_string(arg);
                    self.push(res);
                }
                Builtin::Array(nargs) => {
                    let res = unsafe { self.rt.builtin().array_unchecked(nargs) };
                    self.push(res);
                }
            },
            Insn::End | Insn::Ret => {
                let ret = unsafe { self.ctrl_stack.pop_frame(&mut self.rt) };
                next_ip = ret;
            }
            Insn::Tag { tag, arity } => {
                let scrt = self.pop();
                let result = self.rt.builtin().tag(scrt, tag, arity);
                self.push(result);
            }
            Insn::Array(len) => {
                let scrt = self.pop();
                let result = self.rt.builtin().array_patt(scrt, len);
                self.push(result);
            }
            Insn::Patt(patt) => {
                let result = match patt {
                    Pattern::Binary(bin) => {
                        let rhs = self.pop();
                        let lhs = self.pop();
                        bin.eval(&mut self.rt, lhs, rhs)
                    }
                    Pattern::Unary(un) => {
                        let scrt = self.pop();
                        un.eval(&mut self.rt, scrt)
                    }
                };
                self.push(result);
            }
            Insn::Fail { line, col } => {
                let scrt = self.pop();
                self.rt.builtin().match_failure(scrt, "baka", line, col);
            }
            Insn::Line(_) => {}
            Insn::Begin { .. } => {}
        }
        Ok(next_ip)
    }

    fn cur_frame<'b>(&'b mut self) -> CurFrame<'b> {
        unsafe { self.ctrl_stack.cur_frame(&mut self.rt) }
    }

    fn push(&mut self, value: Opnd) {
        unsafe { self.cur_frame().push(value) }
    }

    fn pop(&mut self) -> Opnd {
        unsafe { self.cur_frame().pop() }
    }

    fn get(&mut self, loc: Loc) -> Opnd {
        unsafe { self.cur_frame().get(loc) }
    }

    fn set(&mut self, loc: Loc, value: Opnd) {
        unsafe { self.cur_frame().set(loc, value) }
    }
}
