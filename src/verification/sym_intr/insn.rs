use core::{cmp::max, error::Error, fmt::Display, iter};

use crate::{
    lang::{builtin::Builtin, insn::Insn, ip::Ip, loc::Loc, patt::Pattern},
    program::{Program, ResolveCapturePointerError},
};

pub enum ControlFlow {
    NoJump,
    CondJump(Ip),
    UncondJump(Ip),
    Return,
}

#[derive(Debug, Clone, Copy)]
pub struct MinMaxDiff {
    pub min: usize,
    pub max: usize,
    pub diff: usize,
}

#[derive(Debug, Clone, Copy)]
pub enum Call {
    Direct { caller: Insn, target: Ip, args: u32 },
    Closure { caller: Insn, target: Ip },
}

impl Call {
    pub fn target(&self) -> Ip {
        match self {
            Call::Closure { target, .. } => *target,
            Call::Direct { target, .. } => *target,
        }
    }

    pub fn caller(&self) -> Insn {
        match self {
            Call::Closure { caller, .. } => *caller,
            Call::Direct { caller, .. } => *caller,
        }
    }

    pub fn args(&self) -> Option<usize> {
        let Call::Direct { args, .. } = self else {
            return None;
        };
        Some(*args as usize)
    }

    pub fn is_closure(&self) -> bool {
        matches!(self, Call::Closure { .. })
    }
}

pub type Touches = Box<dyn Iterator<Item = Loc>>;

#[derive(Debug)]
pub struct SymInsnMetaError(Insn, ResolveCapturePointerError);
impl Display for SymInsnMetaError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Couldn't get insn metadata for insn {}\n{}",
            self.0, self.1
        )
    }
}
impl Error for SymInsnMetaError {}

pub struct SymbolicInsnMeta {
    pub mmd: MinMaxDiff,
    pub cf: ControlFlow,
    pub call: Option<Call>,
    pub touches: Touches,
    pub is_panic: bool,
}

impl SymbolicInsnMeta {
    pub fn resolve<'a>(insn: Insn, prg: Program<'a>) -> Result<Self, SymInsnMetaError> {
        if let Insn::Closure(ip, cp) = insn {
            let capts = prg
                .code
                .resolve_capture_pointer(cp)
                .map_err(|e| SymInsnMetaError(insn, e))?
                .collect::<Vec<_>>();
            let mmd = MinMaxDiff {
                min: 0,
                max: capts.len() + 1,
                diff: 1,
            };
            let cf = ControlFlow::NoJump;
            let call = Some(Call::Closure {
                caller: insn,
                target: ip,
            });
            let touches = Box::new(capts.into_iter());
            return Ok(Self {
                mmd,
                cf,
                call,
                touches,
                is_panic: false,
            });
        }
        let mmd = match insn {
            Insn::Jmp(..)
            | Insn::Begin { .. }
            | Insn::End
            | Insn::Ret
            | Insn::Line(..)
            | Insn::Fail { .. } => MinMaxDiff {
                min: 0,
                max: 0,
                diff: 0,
            },
            Insn::Cjmp(..) | Insn::Drop => MinMaxDiff {
                min: 1,
                max: 1,
                diff: 0,
            },
            Insn::Const(..) | Insn::String(_) | Insn::Ld(_) | Insn::CallBuiltin(Builtin::Read) => {
                MinMaxDiff {
                    min: 0,
                    max: 0,
                    diff: 1,
                }
            }
            Insn::Closure(..) => panic!("already matched"),
            Insn::St(..)
            | Insn::Patt(Pattern::Unary(..))
            | Insn::Tag { .. }
            | Insn::Array(..)
            | Insn::CallBuiltin(Builtin::Write | Builtin::Length | Builtin::String) => MinMaxDiff {
                min: 1,
                max: 0,
                diff: 1,
            },
            Insn::Binop(..) | Insn::Elem | Insn::Patt(Pattern::Binary(..)) => MinMaxDiff {
                min: 2,
                max: 1,
                diff: 1,
            },
            Insn::Sta => MinMaxDiff {
                min: 3,
                max: 2,
                diff: 1,
            },
            Insn::Callc(arity) => MinMaxDiff {
                min: arity as usize + 1,
                max: arity as usize,
                diff: 1,
            },
            Insn::Sexp { arity, .. }
            | Insn::CallBuiltin(Builtin::Array(arity))
            | Insn::Call(_, arity) => MinMaxDiff {
                min: arity as usize,
                max: max(arity as usize, 1) - 1,
                diff: 1,
            },
            Insn::Dup => MinMaxDiff {
                min: 1,
                max: 0,
                diff: 2,
            },
            Insn::Swap => MinMaxDiff {
                min: 2,
                max: 0,
                diff: 2,
            },
            Insn::Lda(..) => panic!("Lda unsupported"),
            Insn::Sti => panic!("Sti unsupported"),
        };
        let cf = match insn {
            Insn::Jmp(ip) => ControlFlow::UncondJump(ip),
            Insn::Cjmp(ip, ..) => ControlFlow::CondJump(ip),
            Insn::Ret | Insn::End | Insn::Fail { .. } => ControlFlow::Return,
            _ => ControlFlow::NoJump,
        };
        let call = match insn {
            Insn::Call(ip, args) => Some(Call::Direct {
                caller: insn,
                target: ip,
                args,
            }),
            _ => None,
        };
        let touches: Touches = match insn {
            Insn::Ld(loc) | Insn::Lda(loc) | Insn::St(loc) => Box::new(iter::once(loc)),
            _ => Box::new(iter::empty()),
        };
        let is_panic = matches!(insn, Insn::Fail { .. });
        Ok(Self {
            mmd,
            cf,
            call,
            touches,
            is_panic,
        })
    }
}
