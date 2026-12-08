use std::fmt::Display;

use crate::lang::{
    binop::Binop, builtin::Builtin, capture_pointer::CapturePointer, ip::Ip,
    jump_condition::JumpCondition, loc::Loc, patt::Pattern, string_pointer::StringPointer,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Insn {
    Binop(Binop),
    Const(isize),
    String(StringPointer),
    Sexp {
        tag: usize,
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
    Closure(Ip, CapturePointer),
    Callc(u32),
    Call(Ip, u32),
    CallBuiltin(Builtin),
    Ret,
    Drop,
    Dup,
    Swap,
    Tag {
        tag: usize,
        arity: u32,
    },
    Array(u32),
    Patt(Pattern),
    Fail {
        line: u32,
        col: u32,
    },
    Line(u32),
}

impl Display for Insn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Binop(op) => write!(f, "BINOP   {op}"),
            Self::Const(val) => write!(f, "CONST   {val}"),
            Self::String(ptr) => write!(f, "STRING  {ptr}"),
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
            Self::Closure(ip, cp) => write!(f, "CLOSURE {ip} {cp}"),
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
            Self::Line(line) => write!(f, "LINE    {line}"),
        }
    }
}
