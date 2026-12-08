use core::{error::Error, fmt::Display};

use crate::{
    lang::{insn::Insn, ip::Ip},
    verification::sym_intr::{insn::Call, ctrl_stack::Frame},
};

fn bool_is(b: bool) -> &'static str {
    match b {
        true => "",
        false => "not ",
    }
}

fn bool_expectes(b: bool) -> &'static str {
    match b {
        true => "expects",
        false => "does not expect",
    }
}

#[derive(Debug)]
enum InnerCallError {
    Args { caller: usize, callee: usize },
    Closure { caller: bool, callee: bool },
    NotABegin,
}
impl Display for InnerCallError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            InnerCallError::Args { caller, callee } => write!(
                f,
                "Argument count mismatch, caller: {caller}, callee: {callee}"
            ),
            InnerCallError::Closure { caller, callee } => write!(
                f,
                "Closure-ness mismatch, caller {} a closure, callee is {}a closure",
                bool_expectes(*caller),
                bool_is(*callee)
            ),
            InnerCallError::NotABegin => write!(f, "Callee is not a BEGIN or CBEGIN"),
        }
    }
}
impl Error for InnerCallError {}

#[derive(Debug)]
pub struct CallError {
    src: FunCall,
    callee: Insn,
    e: InnerCallError,
}
impl Display for CallError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let CallError { src, callee, e } = self;
        match src {
            FunCall::Call(src, caller) => {
                write!(
                    f,
                    "{} at {src} incorrectly calls {callee}\n{e}",
                    caller.caller()
                )
            }
            FunCall::Main(..) => write!(f, "main incorrectly starts with {callee}\n{e}"),
        }
    }
}
impl Error for CallError {}

#[derive(Debug, Clone, Copy)]
pub enum FunCall {
    Call(Ip, Call),
    Main(Ip),
}

impl FunCall {
    pub fn target(&self) -> Ip {
        match self {
            FunCall::Call(_, call) => call.target(),
            FunCall::Main(ip) => *ip,
        }
    }
    
    pub fn visit(&self, callee: Insn) -> Result<Frame, CallError> {
        let wrap_err = |e| {
            Err(CallError {
                src: *self,
                callee,
                e,
            })
        };
        let Insn::Begin {
            args,
            locals,
            is_closure,
        } = callee
        else {
            wrap_err(InnerCallError::NotABegin)?
        };
        let call_target = Frame {
            args: args as usize,
            locals: locals as usize,
            is_closure,
        };
        let FunCall::Call(_, call) = self else {
            return Ok(call_target);
        };
        if !call.is_closure() && call_target.is_closure {
            wrap_err(InnerCallError::Closure {
                caller: call.is_closure(),
                callee: call_target.is_closure,
            })?
        }
        if let Some(caller_args) = call.args()
            && caller_args != call_target.args
        {
            wrap_err(InnerCallError::Args {
                caller: caller_args,
                callee: call_target.args,
            })?
        }
        Ok(call_target)
    }
}
