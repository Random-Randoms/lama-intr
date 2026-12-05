use std::fmt::Display;

use crate::{
    lang::{
        binop::Binop, builtin::Builtin, insn::Insn, ip::Ip, jump_condition::JumpCondition,
        loc::Loc, patt::Pattern,
    },
    program::Program,
    util::unhash,
};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ResolvedInsn {
    Binop(Binop),
    Const(isize),
    String(String),
    Sexp {
        tag: String,
        arity: u32,
    },
    Ld(Loc),
    Lda(Loc),
    St(Loc),
    Sti,
    Sta,
    Elem,
    Jmp(Ip),
    Cjmp(Ip, JumpCondition),
    Begin {
        args: u32,
        locals: u32,
        is_closure: bool,
    },
    End,
    Closure(Ip, Vec<Loc>),
    Callc(u32),
    Call(Ip, u32),
    CallBuiltin(Builtin),
    Ret,
    Drop,
    Dup,
    Swap,
    Tag {
        tag: String,
        arity: u32,
    },
    Array(u32),
    Patt(Pattern),
    Fail {
        line: u32,
        col: u32,
    },
}

impl ResolvedInsn {
    pub fn from_insn<'a>(prg: &'a Program<'a>, insn: Insn) -> anyhow::Result<Option<Self>> {
        match insn {
            Insn::Binop(op) => Ok(Some(Self::Binop(op))),
            Insn::Const(val) => Ok(Some(Self::Const(val))),
            Insn::String(ptr) => Ok(Some(Self::String(
                prg.string_tab.get_string(ptr)?.to_owned(),
            ))),
            Insn::Sexp { tag, arity } => Ok(Some(Self::Sexp {
                tag: unhash(tag)?,
                arity,
            })),
            Insn::Ld(loc) => Ok(Some(Self::Ld(loc))),
            Insn::Lda(loc) => Ok(Some(Self::Lda(loc))),
            Insn::St(loc) => Ok(Some(Self::St(loc))),
            Insn::Sti => Ok(Some(Self::Sti)),
            Insn::Sta => Ok(Some(Self::Sta)),
            Insn::Elem => Ok(Some(Self::Elem)),
            Insn::Jmp(ip) => Ok(Some(Self::Jmp(ip))),
            Insn::Cjmp(ip, jc) => Ok(Some(Self::Cjmp(ip, jc))),
            Insn::Begin {
                args,
                locals,
                is_closure,
            } => Ok(Some(Self::Begin {
                args,
                locals,
                is_closure,
            })),
            Insn::End => Ok(Some(Self::End)),
            Insn::Closure(ip, cp) => Ok(Some(Self::Closure(
                ip,
                prg.code.resolve_capture_pointer(cp)?.collect(),
            ))),
            Insn::Call(ip, args) => Ok(Some(Self::Call(ip, args))),
            Insn::Callc(ip) => Ok(Some(Self::Callc(ip))),
            Insn::CallBuiltin(builtin) => Ok(Some(Self::CallBuiltin(builtin))),
            Insn::Ret => Ok(Some(Self::Ret)),
            Insn::Drop => Ok(Some(Self::Drop)),
            Insn::Dup => Ok(Some(Self::Dup)),
            Insn::Swap => Ok(Some(Self::Swap)),
            Insn::Tag { tag, arity } => Ok(Some(Self::Tag {
                tag: unhash(tag)?,
                arity,
            })),
            Insn::Array(elts) => Ok(Some(Self::Array(elts))),
            Insn::Patt(pat) => Ok(Some(Self::Patt(pat))),
            Insn::Fail { line, col } => Ok(Some(Self::Fail { line, col })),
            Insn::Line(_) => Ok(None),
        }
    }
}

impl Display for ResolvedInsn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Binop(op) => write!(f, "BINOP   {op}"),
            Self::Const(val) => write!(f, "CONST   {val}"),
            Self::String(string) => write!(f, "STRING  {string}"),
            Self::Sexp { tag, arity } => write!(f, "SEXP    #{tag} {arity}"),
            Self::Ld(loc) => write!(f, "LD      {loc}"),
            Self::Lda(loc) => write!(f, "LDA     {loc}"),
            Self::St(loc) => write!(f, "ST      {loc}"),
            Self::Sti => write!(f, "STI     "),
            Self::Sta => write!(f, "STA     "),
            Self::Elem => write!(f, "ELEM    "),
            Self::Jmp(ip) => write!(f, "JMP     {ip}"),
            Self::Cjmp(ip, jc) => write!(f, "CJMP    {jc} {ip}"),
            Self::Begin {
                args,
                locals,
                is_closure: true,
            } => write!(f, "CBEGIN  A{args} L{locals}"),
            Self::Begin {
                args,
                locals,
                is_closure: false,
            } => write!(f, "BEGIN   A{args} L{locals}"),
            Self::End => write!(f, "END     "),
            Self::Closure(ip, capts) => {
                write!(f, "CLOSURE {ip}")?;
                capts
                    .iter()
                    .map(|cpt| write!(f, " {cpt}"))
                    .collect::<Result<Vec<_>, _>>()?;
                Ok(())
            }
            Self::Call(ip, args) => write!(f, "CALL    {ip} {args}"),
            Self::Callc(ip) => write!(f, "CALLC   {ip}"),
            Self::CallBuiltin(builtin) => write!(f, "CALL    {builtin}"),
            Self::Ret => write!(f, "RET     "),
            Self::Drop => write!(f, "DROP    "),
            Self::Dup => write!(f, "DUP     "),
            Self::Swap => write!(f, "SWAP    "),
            Self::Tag { tag, arity } => write!(f, "TAG     #{tag} {arity}"),
            Self::Array(elts) => write!(f, "ARRAY   {elts}"),
            Self::Patt(pat) => write!(f, "PATT    {pat}"),
            Self::Fail { line, col } => write!(f, "FAIL    {line}:{col}"),
        }
    }
}
