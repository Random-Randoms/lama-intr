use std::{cmp, error::Error, fmt::Display};

use crate::{
    lang::{insn::Insn, ip::Ip},
    program::{GetInsnError, Program},
    verification::sym_intr::{
        call::{CallError, FunCall},
        fun_meta::{FunMeta, FunMetaEntry},
        insn::{ControlFlow, SymInsnMetaError, SymbolicInsnMeta},
        ctrl_stack::{AccessError, CtrlStack, MinMaxDiffError, ValidationError},
        insn_meta::{InsnMeta, InsnMetaEntry, StackDepthError},
    },
};

mod call;
pub mod fun_meta;
mod insn;
mod ctrl_stack;
mod insn_meta;

#[derive(Debug)]
pub enum SymExecError {
    StackDepth(Ip, StackDepthError),
    Call(CallError),
    GetInsn(GetInsnError),
    Insn(SymInsnMetaError),
    MinMaxDiff(MinMaxDiffError),
    Access(AccessError),
    Return(Ip, Insn, ValidationError),
}
impl Display for SymExecError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SymExecError::StackDepth(ip, e) => {
                write!(f, "Control flow error at {ip}\n{e}")
            }
            SymExecError::GetInsn(e) => write!(f, "Malformed instructions\n{e}"),
            SymExecError::Insn(e) => write!(f, "{e}"),
            SymExecError::MinMaxDiff(e) => write!(f, "Insn execution error\n{e}"),
            SymExecError::Access(e) => write!(f, "Access error\n{e}"),
            SymExecError::Call(e) => write!(f, "Incorrect call\n{e}"),
            SymExecError::Return(ip, insn, e) => {
                write!(f, "{insn} at {ip} returns in incorrect state\n{e}")
            }
        }
    }
}
impl Error for SymExecError {}

struct SymbolicIntr<'a> {
    program: Program<'a>,
    insn_meta: InsnMeta,
    fun_meta: FunMeta,
}

pub struct ProgramMetadata {
    fun_meta: FunMeta,
}
impl ProgramMetadata {
    pub fn fun_meta(&self) -> &FunMeta {
        &self.fun_meta
    }
}

pub fn verify<'a>(prg: Program<'a>) -> Result<ProgramMetadata, SymExecError> {
    SymbolicIntr::new(prg).run()
}

impl<'a> SymbolicIntr<'a> {
    pub fn new(program: Program<'a>) -> Self {
        Self {
            program,
            insn_meta: InsnMeta::default(),
            fun_meta: FunMeta::default(),
        }
    }

    pub fn run(mut self) -> Result<ProgramMetadata, SymExecError> {
        self.run_fun(FunCall::Main(self.program.entry_point.code_off))?;
        Ok(ProgramMetadata {
            fun_meta: self.fun_meta,
        })
    }

    fn run_fun(&mut self, call: FunCall) -> Result<(), SymExecError> {
        let mut ip = call.target();
        let fun = ip;
        let (insn, next) = self.get_insn(ip)?;
        ip = next;
        let frame = call.visit(insn).map_err(SymExecError::Call)?;
        let mut mxdepth = 0usize;
        let mut ctrl = CtrlStack::new(frame, self.program.global_area_elts);
        let mut points = Vec::<(Ip, usize)>::new();
        points.push((ip, ctrl.depth()));
        self.fun_meta.record(fun, FunMetaEntry::from_frame(frame));
        while let Some((mut ip, mut depth)) = points.pop() {
            ctrl.set_depth(depth);
            loop {
                depth = ctrl.depth();
                let (insn, next) = self.get_insn(ip)?;
                log::debug!("Depth {depth} at {ip} | {insn}");
                let SymbolicInsnMeta {
                    mmd,
                    cf,
                    call,
                    touches,
                    is_panic,
                } = SymbolicInsnMeta::resolve(insn, self.program)
                    .map_err(SymExecError::Insn)?;
                if self
                    .insn_meta
                    .record(ip, InsnMetaEntry { fun, depth, is_panic })
                    .map_err(|e| SymExecError::StackDepth(ip, e))?
                {
                    break;
                };
                let imxdepth = ctrl
                    .min_max_diff(mmd)
                    .map_err(SymExecError::MinMaxDiff)?;
                mxdepth = cmp::max(mxdepth, imxdepth);
                touches
                    .map(|loc| ctrl.touch(loc))
                    .collect::<Result<Vec<_>, _>>()
                    .map_err(SymExecError::Access)?;
                if let Some(call) = call {
                    self.run_fun(FunCall::Call(ip, call))?;
                }
                match cf {
                    ControlFlow::NoJump => {
                        ip = next;
                    }
                    ControlFlow::CondJump(jip) => {
                        points.push((jip, ctrl.depth()));
                        ip = next;
                    }
                    ControlFlow::UncondJump(jip) => {
                        ip = jip;
                    }
                    ControlFlow::Return => {
                        ctrl.finish()
                            .map_err(|e| SymExecError::Return(ip, insn, e))?;
                        break;
                    }
                }
            }
        }
        self.fun_meta.update_depth(fun, mxdepth);
        Ok(())
    }

    fn get_insn(&mut self, ip: Ip) -> Result<(Insn, Ip), SymExecError> {
        self.program
            .code
            .get_insn(ip)
            .map_err(SymExecError::GetInsn)
    }
}
