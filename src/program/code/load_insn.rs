use core::{error::Error, fmt::Display};

use crate::{
    lang::{
        binop::{ArithBinop, Binop},
        builtin::Builtin,
        capture_pointer::CapturePointer,
        insn::Insn,
        jump_condition::JumpCondition,
        loc::Loc,
        patt::{BinaryPattern, Pattern, UnaryPattern},
    },
    program::{
        code::{LoadIp, LoadIpError},
        load::{Load, LoadError},
        string_tab::{LoadStringPointer, LoadStringPointerError, StringHashError, StringTab},
    },
};

#[derive(Debug)]
pub enum FromLowError {
    IncorrectLowOpcode(u8),
}
impl Display for FromLowError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::IncorrectLowOpcode(low) => write!(f, "Incorrect low opcode {low}"),
        }
    }
}
impl Error for FromLowError {}
type FromLowResult<T> = Result<T, FromLowError>;

trait FromLow {
    fn from_low(low: u8) -> FromLowResult<Self>
    where
        Self: Sized;

    unsafe fn from_low_unchecked(low: u8) -> Self
    where
        Self: Sized;
}

const ADD_LOW: u8 = 1;
const SUB_LOW: u8 = 2;
const MUL_LOW: u8 = 3;
const DIV_LOW: u8 = 4;
const MOD_LOW: u8 = 5;
const LT_LOW: u8 = 6;
const LE_LOW: u8 = 7;
const GT_LOW: u8 = 8;
const GE_LOW: u8 = 9;
const EQ_LOW: u8 = 10;
const NE_LOW: u8 = 11;
const AND_LOW: u8 = 12;
const OR_LOW: u8 = 13;

impl FromLow for Binop {
    fn from_low(low: u8) -> FromLowResult<Self> {
        match low {
            ADD_LOW => Ok(Binop::Arith(ArithBinop::Add)),
            SUB_LOW => Ok(Binop::Arith(ArithBinop::Sub)),
            MUL_LOW => Ok(Binop::Arith(ArithBinop::Mul)),
            DIV_LOW => Ok(Binop::Arith(ArithBinop::Div)),
            MOD_LOW => Ok(Binop::Arith(ArithBinop::Mod)),
            LT_LOW => Ok(Binop::Arith(ArithBinop::Lt)),
            LE_LOW => Ok(Binop::Arith(ArithBinop::Le)),
            GT_LOW => Ok(Binop::Arith(ArithBinop::Gt)),
            GE_LOW => Ok(Binop::Arith(ArithBinop::Ge)),
            EQ_LOW => Ok(Binop::Eq),
            NE_LOW => Ok(Binop::Arith(ArithBinop::Ne)),
            AND_LOW => Ok(Binop::Arith(ArithBinop::And)),
            OR_LOW => Ok(Binop::Arith(ArithBinop::Or)),
            _ => Err(FromLowError::IncorrectLowOpcode(low)),
        }
    }

    unsafe fn from_low_unchecked(low: u8) -> Self {
        match low {
            ADD_LOW => Binop::Arith(ArithBinop::Add),
            SUB_LOW => Binop::Arith(ArithBinop::Sub),
            MUL_LOW => Binop::Arith(ArithBinop::Mul),
            DIV_LOW => Binop::Arith(ArithBinop::Div),
            MOD_LOW => Binop::Arith(ArithBinop::Mod),
            LT_LOW => Binop::Arith(ArithBinop::Lt),
            LE_LOW => Binop::Arith(ArithBinop::Le),
            GT_LOW => Binop::Arith(ArithBinop::Gt),
            GE_LOW => Binop::Arith(ArithBinop::Ge),
            EQ_LOW => Binop::Eq,
            NE_LOW => Binop::Arith(ArithBinop::Ne),
            AND_LOW => Binop::Arith(ArithBinop::And),
            _ => Binop::Arith(ArithBinop::Or),
        }
    }
}

const STR_CMP_PAT_LOW: u8 = 0;
const STRING_PAT_LOW: u8 = 1;
const ARRAY_PAT_LOW: u8 = 2;
const SEXP_PAT_LOW: u8 = 3;
const BOXED_PAT_LOW: u8 = 4;
const UNBOXED_PAT_LOW: u8 = 5;
const CLOSURE_PAT_LOW: u8 = 6;

impl FromLow for Pattern {
    fn from_low(low: u8) -> FromLowResult<Self> {
        Ok(match low {
            STR_CMP_PAT_LOW => Pattern::Binary(BinaryPattern::StrCmp),
            STRING_PAT_LOW => Pattern::Unary(UnaryPattern::String),
            ARRAY_PAT_LOW => Pattern::Unary(UnaryPattern::Array),
            SEXP_PAT_LOW => Pattern::Unary(UnaryPattern::Sexp),
            BOXED_PAT_LOW => Pattern::Unary(UnaryPattern::Boxed),
            UNBOXED_PAT_LOW => Pattern::Unary(UnaryPattern::Unboxed),
            CLOSURE_PAT_LOW => Pattern::Unary(UnaryPattern::Closure),
            _ => Err(FromLowError::IncorrectLowOpcode(low))?,
        })
    }

    unsafe fn from_low_unchecked(low: u8) -> Self {
        match low {
            STR_CMP_PAT_LOW => Pattern::Binary(BinaryPattern::StrCmp),
            STRING_PAT_LOW => Pattern::Unary(UnaryPattern::String),
            ARRAY_PAT_LOW => Pattern::Unary(UnaryPattern::Array),
            SEXP_PAT_LOW => Pattern::Unary(UnaryPattern::Sexp),
            BOXED_PAT_LOW => Pattern::Unary(UnaryPattern::Boxed),
            UNBOXED_PAT_LOW => Pattern::Unary(UnaryPattern::Unboxed),
            _ => Pattern::Unary(UnaryPattern::Closure),
        }
    }
}

fn high_low(code: u8) -> (u8, u8) {
    (code >> 4, code & 0xF)
}

const BINOP_HIGH: u8 = 0;
const CONST_TO_ELEM_HIGH: u8 = 1;
const CONST_LOW: u8 = 0;
const STRING_LOW: u8 = 1;
const SEXP_LOW: u8 = 2;
const STI_LOW: u8 = 3;
const STA_LOW: u8 = 4;
const JMP_LOW: u8 = 5;
const END_LOW: u8 = 6;
const RET_LOW: u8 = 7;
const DROP_LOW: u8 = 8;
const DUP_LOW: u8 = 9;
const SWAP_LOW: u8 = 10;
const ELEM_LOW: u8 = 11;
const LD_HIGH: u8 = 2;
const LDA_HIGH: u8 = 3;
const ST_HIGH: u8 = 4;
const CJMP_TO_LINE_HIGH: u8 = 5;
const CJMP_Z_LOW: u8 = 0;
const CJMP_NZ_LOW: u8 = 1;
const BEGIN_HIGH: u8 = 2;
const CBEGIN_HIGH: u8 = 3;
const CLOSURE_LOW: u8 = 4;
const CALLC_LOW: u8 = 5;
const CALL_LOW: u8 = 6;
const TAG_LOW: u8 = 7;
const ARRAY_LOW: u8 = 8;
const FAIL_LOW: u8 = 9;
const LINE_LOW: u8 = 10;
const PATT_HIGH: u8 = 6;
const CALL_BUILTIN_HIGH: u8 = 7;
const END_HIGH: u8 = 15;

const GLOBAL_LOW: u8 = 0;
const LOCAL_LOW: u8 = 1;
const ARG_LOW: u8 = 2;
const CAPTURED_LOW: u8 = 3;

const BUILTINT_READ_LOW: u8 = 0;
const BUILTINT_WRITE_LOW: u8 = 1;
const BUILTINT_LENGTH_LOW: u8 = 2;
const BUILTINT_STRING_LOW: u8 = 3;
const BUILTINT_ARRAY_LOW: u8 = 4;

#[derive(Debug)]
pub enum LoadLocError {
    LoadIndex(LoadError),
    IncorrectLowOpcode(u8),
}
impl Display for LoadLocError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LoadLocError::LoadIndex(e) => write!(f, "Couldn't load index of location\n{e}"),
            LoadLocError::IncorrectLowOpcode(low) => {
                write!(f, "Couldn't load loc: incorrect low opcode {low}")
            }
        }
    }
}
impl Error for LoadLocError {}
pub type LoadLocResult<T> = Result<T, LoadLocError>;

fn load_loc<T: Load + ?Sized>(ld: &T, off: usize, low: u8) -> LoadLocResult<Loc> {
    match low {
        GLOBAL_LOW => Ok(Loc::Global(
            ld.load_u32(off + 1)
                .map_err(LoadLocError::LoadIndex)?,
        )),
        LOCAL_LOW => Ok(Loc::Local(
            ld.load_u32(off + 1)
                .map_err(LoadLocError::LoadIndex)?,
        )),
        ARG_LOW => Ok(Loc::Arg(
            ld.load_u32(off + 1)
                .map_err(LoadLocError::LoadIndex)?,
        )),
        CAPTURED_LOW => Ok(Loc::Captured(
            ld.load_u32(off + 1)
                .map_err(LoadLocError::LoadIndex)?,
        )),
        _ => Err(LoadLocError::IncorrectLowOpcode(low)),
    }
}

unsafe fn load_loc_unchecked<T: Load + ?Sized>(ld: &T, off: usize, low: u8) -> Loc {
    match low {
        GLOBAL_LOW => Loc::Global(unsafe { ld.load_u32_unchecked(off + 1) }),
        LOCAL_LOW => Loc::Local(unsafe { ld.load_u32_unchecked(off + 1) }),
        ARG_LOW => Loc::Arg(unsafe { ld.load_u32_unchecked(off + 1) }),
        _ => Loc::Captured(unsafe { ld.load_u32_unchecked(off + 1) }),
    }
}

#[derive(Debug)]
pub enum LoadCaptureError {
    LoadKind(LoadError),
    LoadLoc(LoadLocError),
}
impl Display for LoadCaptureError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LoadCaptureError::LoadKind(e) => write!(f, "Couldn't load capture kind\n{e}"),
            LoadCaptureError::LoadLoc(e) => write!(f, "Couldn't load capture loc\n{e}"),
        }
    }
}
impl Error for LoadCaptureError {}
pub type LoadCaptureResult<T> = Result<T, LoadCaptureError>;

pub trait LoadCapture: Load {
    fn load_capt(&self, off: usize) -> LoadCaptureResult<(Loc, usize)>;

    unsafe fn load_capt_unchecked(&self, off: usize) -> (Loc, usize);
}

impl<T: Load + ?Sized> LoadCapture for T {
    fn load_capt(&self, off: usize) -> LoadCaptureResult<(Loc, usize)> {
        let low = self
            .load_u8(off)
            .map_err(LoadCaptureError::LoadKind)?;
        let loc = load_loc(self, off, low).map_err(LoadCaptureError::LoadLoc)?;
        Ok((loc, off + 5))
    }

    unsafe fn load_capt_unchecked(&self, off: usize) -> (Loc, usize) {
        let low = unsafe { self.load_u8_unchecked(off) };
        let loc = unsafe { load_loc_unchecked(self, off, low) };
        (loc, off + 5)
    }
}

#[derive(Debug)]
pub enum LoadCapturePointerError {
    LoadNumberOfCaptures { off: usize, err: LoadError },
}
impl Display for LoadCapturePointerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LoadCapturePointerError::LoadNumberOfCaptures { off, err } => {
                write!(f, "Couldn't load number of captures at 0x{off:010x}\n{err}")
            }
        }
    }
}
impl Error for LoadCapturePointerError {}
pub type LoadCapturePointerResult<T> = Result<T, LoadCapturePointerError>;

pub trait LoadCapturePointer: Load {
    fn load_capture_pointer(&self, off: usize)
    -> LoadCapturePointerResult<(CapturePointer, usize)>;

    unsafe fn load_capture_pointer_unchecked(&self, off: usize) -> (CapturePointer, usize);
}

impl<T: Load + ?Sized> LoadCapturePointer for T {
    fn load_capture_pointer(
        &self,
        off: usize,
    ) -> LoadCapturePointerResult<(CapturePointer, usize)> {
        let capts = self
            .load_u32(off)
            .map_err(|err| LoadCapturePointerError::LoadNumberOfCaptures { off, err })?
            as usize;
        Ok((CapturePointer::from_raw(off), off + 4 + capts * 5))
    }

    unsafe fn load_capture_pointer_unchecked(&self, off: usize) -> (CapturePointer, usize) {
        let capts = unsafe { self.load_u32_unchecked(off) } as usize;
        (CapturePointer::from_raw(off), off + 4 + capts * 5)
    }
}

#[derive(Debug)]
pub enum LoadSexpError {
    LoadTag(LoadStringPointerError),
    HashTag(StringHashError),
    LoadArity(LoadError),
}
impl Display for LoadSexpError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LoadSexpError::LoadTag(e) => write!(f, "Couldn't load tag\n{e}"),
            LoadSexpError::HashTag(e) => write!(f, "Couldn't hash tag\n{e}"),
            LoadSexpError::LoadArity(e) => write!(f, "Couldn't load arity {e}"),
        }
    }
}
impl Error for LoadSexpError {}

trait LoadSexp: Load {
    fn load_sexp<'a>(
        &'a self,
        off: usize,
        string_tab: StringTab<'a>,
    ) -> Result<(Insn, usize), LoadSexpError>;

    unsafe fn load_sexp_unchecked<'a>(
        &'a self,
        off: usize,
        string_tab: StringTab<'a>,
    ) -> (Insn, usize);
}

impl<T: ?Sized + Load> LoadSexp for T {
    fn load_sexp<'a>(
        &'a self,
        off: usize,
        string_tab: StringTab<'a>,
    ) -> Result<(Insn, usize), LoadSexpError> {
        Ok((
            Insn::Sexp {
                tag: string_tab
                    .get_tag_hash(
                        self.load_string_pointer(off + 1)
                            .map_err(LoadSexpError::LoadTag)?,
                    )
                    .map_err(LoadSexpError::HashTag)?,
                arity: self
                    .load_u32(off + 5)
                    .map_err(LoadSexpError::LoadArity)?,
            },
            off + 9,
        ))
    }

    unsafe fn load_sexp_unchecked<'a>(
        &'a self,
        off: usize,
        string_tab: StringTab<'a>,
    ) -> (Insn, usize) {
        (
            Insn::Sexp {
                tag: unsafe {
                    string_tab.get_tag_hash_unchecked(self.load_string_pointer_unchecked(off + 1))
                },
                arity: unsafe { self.load_u32_unchecked(off + 5) },
            },
            off + 9,
        )
    }
}

#[derive(Debug)]
pub enum LoadBeginError {
    Args(LoadError),
    Locals(LoadError),
}
impl Display for LoadBeginError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LoadBeginError::Args(e) => write!(f, "Couldn't load umber of args\n{e}"),
            LoadBeginError::Locals(e) => write!(f, "Couldn't load umber of locals\n{e}"),
        }
    }
}
impl Error for LoadBeginError {}

trait LoadBegin: Load {
    fn load_begin(&self, high: u8, off: usize) -> Result<(Insn, usize), LoadBeginError>;

    unsafe fn load_begin_unchecked(&self, high: u8, off: usize) -> (Insn, usize);
}

impl<T: ?Sized + Load> LoadBegin for T {
    fn load_begin(&self, high: u8, off: usize) -> Result<(Insn, usize), LoadBeginError> {
        Ok((
            Insn::Begin {
                args: self
                    .load_u32(off + 1)
                    .map_err(LoadBeginError::Args)?,
                locals: self
                    .load_u32(off + 5)
                    .map_err(LoadBeginError::Locals)?,
                is_closure: high == CBEGIN_HIGH,
            },
            off + 9,
        ))
    }

    unsafe fn load_begin_unchecked(&self, high: u8, off: usize) -> (Insn, usize) {
        (
            Insn::Begin {
                args: unsafe { self.load_u32_unchecked(off + 1) },
                locals: unsafe { self.load_u32_unchecked(off + 5) },
                is_closure: high == CBEGIN_HIGH,
            },
            off + 9,
        )
    }
}

#[derive(Debug)]
pub enum LoadClosureError {
    Ip(LoadIpError),
    CapturePointer(LoadCapturePointerError),
}
impl Display for LoadClosureError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LoadClosureError::Ip(e) => write!(f, "Couldn't load ip\n{e}"),
            LoadClosureError::CapturePointer(e) => write!(f, "Couldn't load capture pointer\n{e}"),
        }
    }
}
impl Error for LoadClosureError {}

trait LoadClosure: Load {
    fn load_closure(&self, off: usize) -> Result<(Insn, usize), LoadClosureError>;

    unsafe fn load_closure_unchecked(&self, off: usize) -> (Insn, usize);
}

impl<T: ?Sized + Load> LoadClosure for T {
    fn load_closure(&self, off: usize) -> Result<(Insn, usize), LoadClosureError> {
        let ip = self.load_ip(off + 1).map_err(LoadClosureError::Ip)?;
        let (cp, next) = self
            .load_capture_pointer(off + 5)
            .map_err(LoadClosureError::CapturePointer)?;
        Ok((Insn::Closure(ip, cp), next))
    }

    unsafe fn load_closure_unchecked(&self, off: usize) -> (Insn, usize) {
        let ip = unsafe { self.load_ip_unchecked(off + 1) };
        let (cp, next) = unsafe { self.load_capture_pointer_unchecked(off + 5) };
        (Insn::Closure(ip, cp), next)
    }
}

#[derive(Debug)]
pub enum LoadCallError {
    Ip(LoadIpError),
    Args(LoadError),
}
impl Display for LoadCallError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LoadCallError::Ip(e) => write!(f, "Couldn't load ip\n{e}"),
            LoadCallError::Args(e) => write!(f, "Couldn't load argument count\n{e}"),
        }
    }
}
impl Error for LoadCallError {}

trait LoadCall: Load {
    fn load_call(&self, off: usize) -> Result<(Insn, usize), LoadCallError>;

    unsafe fn load_call_unchecked(&self, off: usize) -> (Insn, usize);
}

impl<T: ?Sized + Load> LoadCall for T {
    fn load_call(&self, off: usize) -> Result<(Insn, usize), LoadCallError> {
        Ok((
            Insn::Call(
                self.load_ip(off + 1).map_err(LoadCallError::Ip)?,
                self.load_u32(off + 5).map_err(LoadCallError::Args)?,
            ),
            off + 9,
        ))
    }

    unsafe fn load_call_unchecked(&self, off: usize) -> (Insn, usize) {
        (
            Insn::Call(unsafe { self.load_ip_unchecked(off + 1) }, unsafe {
                self.load_u32_unchecked(off + 5)
            }),
            off + 9,
        )
    }
}

#[derive(Debug)]
pub enum LoadTagError {
    LoadTag(LoadStringPointerError),
    HashTag(StringHashError),
    LoadArity(LoadError),
}
impl Display for LoadTagError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LoadTagError::LoadTag(e) => write!(f, "Couldn't load tag\n{e}"),
            LoadTagError::HashTag(e) => write!(f, "Couldn't hash tag\n{e}"),
            LoadTagError::LoadArity(e) => write!(f, "Couldn't load arity {e}"),
        }
    }
}
impl Error for LoadTagError {}

trait LoadTag: Load {
    fn load_tag<'a>(
        &'a self,
        off: usize,
        string_tab: StringTab<'a>,
    ) -> Result<(Insn, usize), LoadTagError>;

    unsafe fn load_tag_unchecked<'a>(
        &'a self,
        off: usize,
        string_tab: StringTab<'a>,
    ) -> (Insn, usize);
}

impl<T: ?Sized + Load> LoadTag for T {
    fn load_tag<'a>(
        &'a self,
        off: usize,
        string_tab: StringTab<'a>,
    ) -> Result<(Insn, usize), LoadTagError> {
        Ok((
            Insn::Tag {
                tag: string_tab
                    .get_tag_hash(
                        self.load_string_pointer(off + 1)
                            .map_err(LoadTagError::LoadTag)?,
                    )
                    .map_err(LoadTagError::HashTag)?,
                arity: self
                    .load_u32(off + 5)
                    .map_err(LoadTagError::LoadArity)?,
            },
            off + 9,
        ))
    }

    unsafe fn load_tag_unchecked<'a>(
        &'a self,
        off: usize,
        string_tab: StringTab<'a>,
    ) -> (Insn, usize) {
        (
            Insn::Tag {
                tag: unsafe {
                    string_tab.get_tag_hash_unchecked(self.load_string_pointer_unchecked(off + 1))
                },
                arity: unsafe { self.load_u32_unchecked(off + 5) },
            },
            off + 9,
        )
    }
}

#[derive(Debug)]
pub enum LoadFailError {
    Line(LoadError),
    Col(LoadError),
}
impl Display for LoadFailError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LoadFailError::Line(e) => write!(f, "Couldn't load line count\n{e}"),
            LoadFailError::Col(e) => write!(f, "Couldn't load column count\n{e}"),
        }
    }
}
impl Error for LoadFailError {}

trait LoadFail: Load {
    fn load_fail(&self, off: usize) -> Result<(Insn, usize), LoadFailError>;

    unsafe fn load_fail_unchecked(&self, off: usize) -> (Insn, usize);
}

impl<T: ?Sized + Load> LoadFail for T {
    fn load_fail(&self, off: usize) -> Result<(Insn, usize), LoadFailError> {
        Ok((
            Insn::Fail {
                line: self.load_u32(off + 1).map_err(LoadFailError::Line)?,
                col: self.load_u32(off + 5).map_err(LoadFailError::Col)?,
            },
            off + 9,
        ))
    }

    unsafe fn load_fail_unchecked(&self, off: usize) -> (Insn, usize) {
        (
            Insn::Fail {
                line: unsafe { self.load_u32_unchecked(off + 1) },
                col: unsafe { self.load_u32_unchecked(off + 5) },
            },
            off + 9,
        )
    }
}

#[derive(Debug)]
pub struct LoadInsnError {
    off: usize,
    e: LoadInsnErrorInner,
}
impl Display for LoadInsnError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Couldn't load insn at 0x{:010x}\n{}", self.off, self.e)
    }
}

#[derive(Debug)]
pub enum LoadInsnErrorInner {
    Opcode(LoadError),
    Binop(FromLowError),
    Const(LoadError),
    String(LoadStringPointerError),
    Sexp(LoadSexpError),
    Jmp(LoadIpError),
    Ld(LoadLocError),
    Lda(LoadLocError),
    St(LoadLocError),
    Cjmp(LoadIpError),
    Begin(LoadBeginError),
    Closure(LoadClosureError),
    Callc(LoadError),
    Call(LoadCallError),
    Tag(LoadTagError),
    Array(LoadError),
    Fail(LoadFailError),
    Line(LoadError),
    Pattern(FromLowError),
    CallBuiltinArray(LoadError),
    IncorrectLow { low: u8, high: u8 },
    IncorrectHigh { high: u8 },
}
impl Display for LoadInsnErrorInner {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LoadInsnErrorInner::Opcode(e) => write!(f, "Couldn't load opcode\n{e}"),
            LoadInsnErrorInner::Binop(e) => write!(f, "Couldn't load BINOP\n{e}"),
            LoadInsnErrorInner::Const(e) => write!(f, "Couldn't load CONST\n{e}"),
            LoadInsnErrorInner::String(e) => write!(f, "Couldn't load STRING\n{e}"),
            LoadInsnErrorInner::Sexp(e) => write!(f, "Couldn't load SEXP\n{e}"),
            LoadInsnErrorInner::Jmp(e) => write!(f, "Couldn't load JMP\n{e}"),
            LoadInsnErrorInner::Ld(e) => write!(f, "Couldn't load LD\n{e}"),
            LoadInsnErrorInner::Lda(e) => write!(f, "Couldn't load LDA\n{e}"),
            LoadInsnErrorInner::St(e) => write!(f, "Couldn't load ST\n{e}"),
            LoadInsnErrorInner::Cjmp(e) => write!(f, "Couldn't load CJMP\n{e}"),
            LoadInsnErrorInner::Begin(e) => write!(f, "Couldn't load BEGIN\n{e}"),
            LoadInsnErrorInner::Closure(e) => write!(f, "Couldn't load CLOSURE\n{e}"),
            LoadInsnErrorInner::Callc(e) => write!(f, "Couldn't load CALLC\n{e}"),
            LoadInsnErrorInner::Call(e) => write!(f, "Couldn't load CALL\n{e}"),
            LoadInsnErrorInner::Tag(e) => write!(f, "Couldn't load TAG\n{e}"),
            LoadInsnErrorInner::Array(e) => write!(f, "Couldn't load ARRAY\n{e}"),
            LoadInsnErrorInner::Fail(e) => write!(f, "Couldn't load FAIL\n{e}"),
            LoadInsnErrorInner::Line(e) => write!(f, "Couldn't load LINE\n{e}"),
            LoadInsnErrorInner::Pattern(e) => write!(f, "Couldn't load PATTERN\n{e}"),
            LoadInsnErrorInner::CallBuiltinArray(e) => write!(f, "Couldn't load CALL\n{e}"),
            LoadInsnErrorInner::IncorrectLow { low, high } => write!(
                f,
                "Incorrect low opcode 0x{low:02x} for high opcode 0x{high:02}"
            ),
            LoadInsnErrorInner::IncorrectHigh { high } => {
                write!(f, "Incorrect high opcodoe 0x{high:02x}")
            }
        }
    }
}

pub type LoadInsnResult<T> = Result<T, LoadInsnError>;

trait LoadInsnInner: Load {
    fn load_insn_inner<'a>(
        &'a self,
        off: usize,
        string_tab: StringTab<'a>,
    ) -> Result<Option<(Insn, usize)>, LoadInsnErrorInner>;

    unsafe fn load_insn_inner_unchecked<'a>(
        &'a self,
        off: usize,
        string_tab: StringTab<'a>,
    ) -> (Insn, usize);
}

impl<T: Load + ?Sized> LoadInsnInner for T {
    fn load_insn_inner<'a>(
        &'a self,
        off: usize,
        string_tab: StringTab<'a>,
    ) -> Result<Option<(Insn, usize)>, LoadInsnErrorInner> {
        let (high, low) = high_low(
            self.load_u8(off)
                .map_err(LoadInsnErrorInner::Opcode)?,
        );
        Ok(Some(match high {
            BINOP_HIGH => (
                Insn::Binop(Binop::from_low(low).map_err(LoadInsnErrorInner::Binop)?),
                off + 1,
            ),
            CONST_TO_ELEM_HIGH => match low {
                CONST_LOW => (
                    Insn::Const(
                        self.load_i32(off + 1)
                            .map_err(LoadInsnErrorInner::Const)?
                            as isize,
                    ),
                    off + 5,
                ),
                STRING_LOW => (
                    Insn::String(
                        self.load_string_pointer(off + 1)
                            .map_err(LoadInsnErrorInner::String)?,
                    ),
                    off + 5,
                ),
                SEXP_LOW => self
                    .load_sexp(off, string_tab)
                    .map_err(LoadInsnErrorInner::Sexp)?,
                STI_LOW => (Insn::Sti, off + 1),
                STA_LOW => (Insn::Sta, off + 1),
                JMP_LOW => (
                    Insn::Jmp(
                        self.load_ip(off + 1)
                            .map_err(LoadInsnErrorInner::Jmp)?,
                    ),
                    off + 5,
                ),
                END_LOW => (Insn::End, off + 1),
                RET_LOW => (Insn::Ret, off + 1),
                DROP_LOW => (Insn::Drop, off + 1),
                DUP_LOW => (Insn::Dup, off + 1),
                SWAP_LOW => (Insn::Swap, off + 1),
                ELEM_LOW => (Insn::Elem, off + 1),
                _ => Err(LoadInsnErrorInner::IncorrectLow { low, high })?,
            },
            LD_HIGH..=ST_HIGH => (
                match high {
                    LD_HIGH => {
                        Insn::Ld(load_loc(self, off, low).map_err(LoadInsnErrorInner::Ld)?)
                    }
                    LDA_HIGH => {
                        Insn::Lda(load_loc(self, off, low).map_err(LoadInsnErrorInner::Lda)?)
                    }
                    ST_HIGH => {
                        Insn::St(load_loc(self, off, low).map_err(LoadInsnErrorInner::St)?)
                    }
                    _ => unreachable!(),
                },
                off + 5,
            ),
            CJMP_TO_LINE_HIGH => match low {
                CJMP_Z_LOW => (
                    Insn::Cjmp(
                        self.load_ip(off + 1)
                            .map_err(LoadInsnErrorInner::Cjmp)?,
                        JumpCondition::Zero,
                    ),
                    off + 5,
                ),
                CJMP_NZ_LOW => (
                    Insn::Cjmp(
                        self.load_ip(off + 1)
                            .map_err(LoadInsnErrorInner::Cjmp)?,
                        JumpCondition::NotZero,
                    ),
                    off + 5,
                ),
                BEGIN_HIGH..=CBEGIN_HIGH => self
                    .load_begin(high, off)
                    .map_err(LoadInsnErrorInner::Begin)?,
                CLOSURE_LOW => self
                    .load_closure(off)
                    .map_err(LoadInsnErrorInner::Closure)?,
                CALLC_LOW => (
                    Insn::Callc(
                        self.load_u32(off + 1)
                            .map_err(LoadInsnErrorInner::Callc)?,
                    ),
                    off + 5,
                ),
                CALL_LOW => self
                    .load_call(off)
                    .map_err(LoadInsnErrorInner::Call)?,
                TAG_LOW => self
                    .load_tag(off, string_tab)
                    .map_err(LoadInsnErrorInner::Tag)?,
                ARRAY_LOW => (
                    Insn::Array(
                        self.load_u32(off + 1)
                            .map_err(LoadInsnErrorInner::Array)?,
                    ),
                    off + 5,
                ),
                FAIL_LOW => self
                    .load_fail(off)
                    .map_err(LoadInsnErrorInner::Fail)?,
                LINE_LOW => (
                    Insn::Line(
                        self.load_u32(off + 1)
                            .map_err(LoadInsnErrorInner::Line)?,
                    ),
                    off + 5,
                ),
                _ => Err(LoadInsnErrorInner::IncorrectLow { low, high })?,
            },
            PATT_HIGH => (
                Insn::Patt(Pattern::from_low(low).map_err(LoadInsnErrorInner::Pattern)?),
                off + 1,
            ),
            CALL_BUILTIN_HIGH => match low {
                BUILTINT_READ_LOW => (Insn::CallBuiltin(Builtin::Read), off + 1),
                BUILTINT_WRITE_LOW => (Insn::CallBuiltin(Builtin::Write), off + 1),
                BUILTINT_LENGTH_LOW => (Insn::CallBuiltin(Builtin::Length), off + 1),
                BUILTINT_STRING_LOW => (Insn::CallBuiltin(Builtin::String), off + 1),
                BUILTINT_ARRAY_LOW => (
                    Insn::CallBuiltin(Builtin::Array(
                        self.load_u32(off + 1)
                            .map_err(LoadInsnErrorInner::CallBuiltinArray)?,
                    )),
                    off + 5,
                ),
                _ => Err(LoadInsnErrorInner::IncorrectLow { low, high })?,
            },
            END_HIGH => return Ok(None),
            _ => Err(LoadInsnErrorInner::IncorrectHigh { high })?,
        }))
    }

    unsafe fn load_insn_inner_unchecked<'a>(
        &'a self,
        off: usize,
        string_tab: StringTab<'a>,
    ) -> (Insn, usize) {
        let (high, low) = high_low(unsafe { self.load_u8_unchecked(off) });
        match high {
            BINOP_HIGH => (
                Insn::Binop(unsafe { Binop::from_low_unchecked(low) }),
                off + 1,
            ),
            CONST_TO_ELEM_HIGH => match low {
                CONST_LOW => (
                    Insn::Const(unsafe { self.load_i32_unchecked(off + 1) } as isize),
                    off + 5,
                ),
                STRING_LOW => (
                    Insn::String(unsafe { self.load_string_pointer_unchecked(off + 1) }),
                    off + 5,
                ),
                SEXP_LOW => unsafe { self.load_sexp_unchecked(off, string_tab) },
                STI_LOW => (Insn::Sti, off + 1),
                STA_LOW => (Insn::Sta, off + 1),
                JMP_LOW => (
                    Insn::Jmp(unsafe { self.load_ip_unchecked(off + 1) }),
                    off + 5,
                ),
                END_LOW => (Insn::End, off + 1),
                RET_LOW => (Insn::Ret, off + 1),
                DROP_LOW => (Insn::Drop, off + 1),
                DUP_LOW => (Insn::Dup, off + 1),
                SWAP_LOW => (Insn::Swap, off + 1),
                _ => (Insn::Elem, off + 1),
            },
            LD_HIGH..=ST_HIGH => (
                match high {
                    LD_HIGH => Insn::Ld(unsafe { load_loc_unchecked(self, off, low) }),
                    LDA_HIGH => Insn::Lda(unsafe { load_loc_unchecked(self, off, low) }),
                    ST_HIGH => Insn::St(unsafe { load_loc_unchecked(self, off, low) }),
                    _ => unreachable!(),
                },
                off + 5,
            ),
            CJMP_TO_LINE_HIGH => match low {
                CJMP_Z_LOW => (
                    Insn::Cjmp(
                        unsafe { self.load_ip_unchecked(off + 1) },
                        JumpCondition::Zero,
                    ),
                    off + 5,
                ),
                CJMP_NZ_LOW => (
                    Insn::Cjmp(
                        unsafe { self.load_ip_unchecked(off + 1) },
                        JumpCondition::NotZero,
                    ),
                    off + 5,
                ),
                BEGIN_HIGH..=CBEGIN_HIGH => unsafe { self.load_begin_unchecked(high, off) },
                CLOSURE_LOW => unsafe { self.load_closure_unchecked(off) },
                CALLC_LOW => (
                    Insn::Callc(unsafe { self.load_u32_unchecked(off + 1) }),
                    off + 5,
                ),
                CALL_LOW => unsafe { self.load_call_unchecked(off) },
                TAG_LOW => unsafe { self.load_tag_unchecked(off, string_tab) },
                ARRAY_LOW => (
                    Insn::Array(unsafe { self.load_u32_unchecked(off + 1) }),
                    off + 5,
                ),
                FAIL_LOW => unsafe { self.load_fail_unchecked(off) },
                _ => (
                    Insn::Line(unsafe { self.load_u32_unchecked(off + 1) }),
                    off + 5,
                ),
            },
            PATT_HIGH => (
                Insn::Patt(unsafe { Pattern::from_low_unchecked(low) }),
                off + 1,
            ),
            _ => match low {
                BUILTINT_READ_LOW => (Insn::CallBuiltin(Builtin::Read), off + 1),
                BUILTINT_WRITE_LOW => (Insn::CallBuiltin(Builtin::Write), off + 1),
                BUILTINT_LENGTH_LOW => (Insn::CallBuiltin(Builtin::Length), off + 1),
                BUILTINT_STRING_LOW => (Insn::CallBuiltin(Builtin::String), off + 1),
                _ => (
                    Insn::CallBuiltin(Builtin::Array(unsafe { self.load_u32_unchecked(off + 1) })),
                    off + 5,
                ),
            },
        }
    }
}

pub trait LoadInsn: Load {
    fn load_insn<'a>(
        &'a self,
        off: usize,
        string_tab: StringTab<'a>,
    ) -> LoadInsnResult<Option<(Insn, usize)>>;

    unsafe fn load_insn_unchecked<'a>(
        &'a self,
        off: usize,
        string_tab: StringTab<'a>,
    ) -> (Insn, usize);
}

impl<T: Load + ?Sized> LoadInsn for T {
    fn load_insn<'a>(
        &'a self,
        off: usize,
        string_tab: StringTab<'a>,
    ) -> LoadInsnResult<Option<(Insn, usize)>> {
        self.load_insn_inner(off, string_tab)
            .map_err(|e| LoadInsnError { off, e })
    }

    unsafe fn load_insn_unchecked<'a>(
        &'a self,
        off: usize,
        string_tab: StringTab<'a>,
    ) -> (Insn, usize) {
        unsafe { self.load_insn_inner_unchecked(off, string_tab) }
    }
}
