use crate::{
    ctrl_stack::Stack,
    lang::{
        builtin::Builtin,
        insn::Insn,
        ip::Ip,
        opnd::{Opnd, Value},
        patt::Pattern,
    },
    program::Program,
    runtime::{
        self, Runtime,
        builtin::{BinaryPatternEval, UnaryPatternEval},
        closure::Closure,
    },
    util::catch,
};

use anyhow::Context;
use log::debug;

pub struct Interpreter<'a> {
    ip: Ip,
    ctrl_stack: Stack,
    program: Program<'a>,
    rt: Runtime,
}

impl<'a> Interpreter<'a> {
    pub fn new(program: Program<'a>) -> anyhow::Result<Self> {
        runtime::gc::init();
        let ip = program.entry_point.code_off;
        let main = program.code.get_fun(ip)?;
        let mut ctrl_stack = Stack::new(1 << 15)?;
        let mut rt = Runtime::get(program.global_area_elts)?;
        ctrl_stack.push_frame(&mut rt, None, main.locals as usize, 0, ip)?;
        Ok(Self {
            ip,
            ctrl_stack,
            program,
            rt,
        })
    }

    pub fn run(&mut self) -> anyhow::Result<()> {
        'a: loop {
            let (insn, next) = self.program.code.get_insn(self.ip)?.clone();
            debug!("Execute {insn}");
            let mut next_ip = Some(next);
            catch! {{ match insn.clone() {
                Insn::Const(val) => {
                    self.ctrl_stack
                        .cur_frame(&mut self.rt)?
                        .push(Value::Int(val).into_opnd())?;
                    Ok::<(), anyhow::Error>(())
                }
                Insn::Drop => {
                    self.ctrl_stack.cur_frame(&mut self.rt)?.pop()?;
                    Ok(())
                }
                Insn::Dup => {
                    let val = self.ctrl_stack.cur_frame(&mut self.rt)?.pop()?;
                    self.ctrl_stack.cur_frame(&mut self.rt)?.push(val)?;
                    self.ctrl_stack.cur_frame(&mut self.rt)?.push(val)?;
                    Ok(())
                }
                Insn::Swap => {
                    let top = self.ctrl_stack.cur_frame(&mut self.rt)?.pop()?;
                    let bot = self.ctrl_stack.cur_frame(&mut self.rt)?.pop()?;
                    self.ctrl_stack.cur_frame(&mut self.rt)?.push(top)?;
                    self.ctrl_stack.cur_frame(&mut self.rt)?.push(bot)?;
                    Ok(())
                }
                Insn::Binop(op) => {
                    let rhs = self.ctrl_stack.cur_frame(&mut self.rt)?.pop()?;
                    let lhs = self.ctrl_stack.cur_frame(&mut self.rt)?.pop()?;
                    self.ctrl_stack.cur_frame(&mut self.rt)?.push(op.eval(lhs, rhs)?)?;
                    Ok(())
                }
                Insn::String(ptr) => {
                    let opnd = self.rt.builtin().string(self.program.string_tab.get_ptr(ptr)?);
                    self.ctrl_stack.cur_frame(&mut self.rt)?.push(opnd)?;
                    Ok(())
                }
                Insn::Sexp { tag, arity } => {
                    self.rt.op_stack().push(Value::Int(tag as isize).into_opnd())?;
                    let opnd = self.rt.builtin().sexp(arity)?;
                    self.ctrl_stack.cur_frame(&mut self.rt)?.push(opnd)?;
                    Ok(())
                }
                Insn::Elem => {
                    let ind = self.ctrl_stack.cur_frame(&mut self.rt)?.pop()?;
                    let arr = self.ctrl_stack.cur_frame(&mut self.rt)?.pop()?;
                    let opnd = self.rt.builtin().elem(arr, ind);
                    self.ctrl_stack.cur_frame(&mut self.rt)?.push(opnd)?;
                    Ok(())
                }
                Insn::Ld(loc) => {
                    let val = self.ctrl_stack.cur_frame(&mut self.rt)?.get(loc)?;
                    self.ctrl_stack.cur_frame(&mut self.rt)?.push(val)?;
                    Ok(())
                }
                Insn::Lda(_) => panic!("Lda unsupported!"),
                Insn::St(loc) => {
                    let val = self.ctrl_stack.cur_frame(&mut self.rt)?.pop()?;
                    self.ctrl_stack.cur_frame(&mut self.rt)?.set(loc, val)?;
                    self.ctrl_stack.cur_frame(&mut self.rt)?.push(val)?;
                    Ok(())
                }
                Insn::Sti => panic!("Sti unsupported!"),
                Insn::Sta => {
                    let val = self.ctrl_stack.cur_frame(&mut self.rt)?.pop()?;
                    let ind = self.ctrl_stack.cur_frame(&mut self.rt)?.pop()?;
                    let obj = self.ctrl_stack.cur_frame(&mut self.rt)?.pop()?;
                    let ret = self.rt.builtin().sta(obj, ind, val);
                    self.ctrl_stack.cur_frame(&mut self.rt)?.push(ret)?;
                    Ok(())
                }
                Insn::Jmp(ip) => {
                    next_ip = Some(ip);
                    Ok(())
                }
                Insn::Cjmp(ip, cond) => {
                    let val = self.ctrl_stack.cur_frame(&mut self.rt)?.pop()?;
                    if cond.eval(val)? {
                        next_ip = Some(ip);
                    }
                    Ok(())
                }
                Insn::Closure(ip, cp) => {
                    self.ctrl_stack.cur_frame(&mut self.rt)?.push(ip.into_opnd())?;
                    let mut nargs = 1;
                    self
                        .program
                        .code
                        .resolve_capture_pointer(cp)
                        .context("Couldn't resolve capture pointer")?
                        .map(|capt| {
                            let mut cf = self.ctrl_stack.cur_frame(&mut self.rt)?;
                            let arg = cf.get(capt)?;
                            cf.push(arg)?;
                            nargs += 1;
                            Ok::<_, anyhow::Error>(())
                        })
                        .collect::<Result<Vec<_>, _>>()?;
                    let res = self.rt.builtin().closure(nargs)?;
                    self.ctrl_stack.cur_frame(&mut self.rt)?.push(res)?;
                    Ok(())
                }
                Insn::Callc(args) => {
                    let closure = self.ctrl_stack.cur_frame(&mut self.rt)?.get_closure_val(args as usize)?;
                    let ip = unsafe { closure.get_ip()? };
                    let ret = next_ip.expect("Is some before insn execuion");
                    let locals = self.program.code.get_fun(ip)?.locals as usize;
                    self.ctrl_stack
                        .push_frame(&mut self.rt, Some(closure), locals, args as usize, ret)?;
                    next_ip = Some(ip);
                    Ok(())
                }
                Insn::Call(ip, args) => {
                    let ret = next_ip.expect("Is some before insn execuion");
                    let locals = self.program.code.get_fun(ip)?.locals as usize;
                    self.ctrl_stack.push_frame(&mut self.rt, None, locals, args as usize, ret)?;
                    next_ip = Some(ip);
                    Ok(())
                }
                Insn::CallBuiltin(builtin) => {
                    match builtin {
                        Builtin::Read => {
                            let res = self.rt.builtin().read();
                            self.ctrl_stack.cur_frame(&mut self.rt)?.push(res)?;
                        }
                        Builtin::Write => {
                            let arg = self.ctrl_stack.cur_frame(&mut self.rt)?.pop()?;
                            self.rt.builtin().write(arg);
                            self.ctrl_stack.cur_frame(&mut self.rt)?.push(Opnd::null())?;
                        }
                        Builtin::Length => {
                            let arg = self.ctrl_stack.cur_frame(&mut self.rt)?.pop()?;
                            let res = self.rt.builtin().length(arg);
                            self.ctrl_stack.cur_frame(&mut self.rt)?.push(res)?;
                        }
                        Builtin::String => {
                            let arg = self.ctrl_stack.cur_frame(&mut self.rt)?.pop()?;
                            let res = self.rt.builtin().l_string(arg);
                            self.ctrl_stack.cur_frame(&mut self.rt)?.push(res)?;
                        }
                        Builtin::Array(nargs) => {
                            let res = self.rt.builtin().array(nargs)?;
                            self.ctrl_stack.cur_frame(&mut self.rt)?.push(res)?;
                        }
                    }
                    Ok(())
                }
                Insn::End => {
                    let ret = self.ctrl_stack.pop_frame(&mut self.rt)?;
                    next_ip = ret;
                    Ok(())
                }
                Insn::Ret => {
                    let ret = self.ctrl_stack.pop_frame(&mut self.rt)?;
                    next_ip = ret;
                    Ok(())
                }
                Insn::Tag { tag, arity } => {
                    let scrt = self.ctrl_stack.cur_frame(&mut self.rt)?.pop()?;
                    let result = self.rt.builtin().tag(scrt, tag, arity);
                    self.ctrl_stack.cur_frame(&mut self.rt)?.push(result)?;
                    Ok(())
                }
                Insn::Array(len) => {
                    let scrt = self.ctrl_stack.cur_frame(&mut self.rt)?.pop()?;
                    let result = self.rt.builtin().array_patt(scrt, len);
                    self.ctrl_stack.cur_frame(&mut self.rt)?.push(result)?;
                    Ok(())
                }
                Insn::Patt(patt) => {
                    let result = match patt {
                        Pattern::Binary(bin) => {
                            let rhs = self.ctrl_stack.cur_frame(&mut self.rt)?.pop()?;
                            let lhs = self.ctrl_stack.cur_frame(&mut self.rt)?.pop()?;
                            bin.eval(&mut self.rt, lhs, rhs)
                        }
                        Pattern::Unary(un) => {
                            let scrt = self.ctrl_stack.cur_frame(&mut self.rt)?.pop()?;
                            un.eval(&mut self.rt, scrt)
                        }
                    };
                    self.ctrl_stack.cur_frame(&mut self.rt)?.push(result)?;
                    Ok(())
                }
                Insn::Fail { line, col } => {
                    let scrt = self.ctrl_stack.cur_frame(&mut self.rt)?.pop()?;
                    self.rt.builtin().match_failure(scrt, "baka", line, col);
                    Ok(())
                }
                Insn::Line(_) => Ok(()),
                Insn::Begin { .. } => Ok(()),
            }}}
            .context(format!("Executing {insn}, at ip {}", self.ip))?;
            match next_ip {
                Some(ip) => {
                    self.ip = ip;
                }
                None => {
                    break 'a Ok(());
                }
            }
        }
    }
}
