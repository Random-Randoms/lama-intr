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
        code::LoadIp,
        load::Load,
        string_tab::{LoadStringPointer, StringTab},
    },
    util::catch,
};

use anyhow::{Context, anyhow, bail};

trait FromLow {
    fn from_low(low: u8) -> anyhow::Result<Self>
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
    fn from_low(low: u8) -> anyhow::Result<Self> {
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
            _ => Err(anyhow!("Incorrect low opcode for binop")),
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
    fn from_low(low: u8) -> anyhow::Result<Self> {
        Ok(match low {
            STR_CMP_PAT_LOW => Pattern::Binary(BinaryPattern::StrCmp),
            STRING_PAT_LOW => Pattern::Unary(UnaryPattern::String),
            ARRAY_PAT_LOW => Pattern::Unary(UnaryPattern::Array),
            SEXP_PAT_LOW => Pattern::Unary(UnaryPattern::Sexp),
            BOXED_PAT_LOW => Pattern::Unary(UnaryPattern::Boxed),
            UNBOXED_PAT_LOW => Pattern::Unary(UnaryPattern::Unboxed),
            CLOSURE_PAT_LOW => Pattern::Unary(UnaryPattern::Closure),
            _ => bail!("Incorrect low opcode {low:x} for pattern"),
        })
    }
}

pub trait LoadInsn: Load {
    fn load_insn<'a>(
        &'a self,
        off: usize,
        string_tab: StringTab<'a>,
    ) -> anyhow::Result<Option<(Insn, usize)>>;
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
const BEGIN_LOW: u8 = 2;
const CBEGIN_LOW: u8 = 3;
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

fn load_loc<T: Load + ?Sized>(ld: &T, off: usize, low: u8) -> anyhow::Result<Loc> {
    match low {
        GLOBAL_LOW => Ok(Loc::Global(
            ld.load_i32(off + 1)
                .and_then(|val| Ok(val.try_into()?))
                .context("Couldn't load Global variable location")?,
        )),
        LOCAL_LOW => Ok(Loc::Local(
            ld.load_i32(off + 1)
                .and_then(|val| Ok(val.try_into()?))
                .context("Couldn't load Local variable location")?,
        )),
        ARG_LOW => Ok(Loc::Arg(
            ld.load_i32(off + 1)
                .and_then(|val| Ok(val.try_into()?))
                .context("Couldn't load Arg location")?,
        )),
        CAPTURED_LOW => Ok(Loc::Captured(
            ld.load_i32(off + 1)
                .and_then(|val| Ok(val.try_into()?))
                .context("Couldn't load Captured variable location")?,
        )),
        _ => bail!("Incorrect low opcode {low:x}"),
    }
}

pub trait LoadCapture: Load {
    fn load_capt(&self, off: usize) -> anyhow::Result<(Loc, usize)>;
}

impl<T: Load + ?Sized> LoadCapture for T {
    fn load_capt(&self, off: usize) -> anyhow::Result<(Loc, usize)> {
        catch! {{
            let low = self.load_u8(off).context("Couldn't load value kind")?;
            let loc = load_loc(self, off, low).context("Couldn't load value index")?;
            Ok::<_, anyhow::Error>((loc, off + 5))
        }}
        .context("Loading captured value at {off}")
    }
}

pub trait LoadCapturePointer: Load {
    fn load_capture_pointer(&self, off: usize) -> anyhow::Result<(CapturePointer, usize)>;
}

impl<T: Load + ?Sized> LoadCapturePointer for T {
    fn load_capture_pointer(&self, off: usize) -> anyhow::Result<(CapturePointer, usize)> {
        catch! {{
            let capts = self.load_i32(off).context("Couldn't load number of captured values")? as usize;
            Ok::<_, anyhow::Error>((CapturePointer::from_raw(off), off + 4 + capts * 5))
        }}.context(format!("Loading capture pointer at {off}"))
    }
}

impl<T: Load + ?Sized> LoadInsn for T {
    fn load_insn<'a>(
        &'a self,
        off: usize,
        string_tab: StringTab<'a>,
    ) -> anyhow::Result<Option<(Insn, usize)>> {
        let (high, low) = high_low(self.load_u8(off).context("Couldn't load instruction")?);
        Ok(Some(match high {
            BINOP_HIGH => (Insn::Binop(Binop::from_low(low)?), off + 1),
            CONST_TO_ELEM_HIGH => match low {
                CONST_LOW => (Insn::Const(self.load_i32(off + 1)? as isize), off + 5),
                STRING_LOW => (Insn::String(self.load_string_pointer(off + 1)?), off + 5),
                SEXP_LOW => (
                    Insn::Sexp {
                        tag: string_tab
                            .get_tag_hash(self.load_string_pointer(off + 1).context(format!(
                                "Couldn't load string pointer in SEXP insn at {off:x}"
                            ))?)
                            .context(format!("Couldn't get hash of tag in SEXP insn at {off:x}"))?,
                        arity: self
                            .load_i32(off + 5)
                            .context(format!("Couldn't load arity count in SEXP insn at {off:x}"))?
                            .try_into()
                            .context(format!("Negative arity count in SEXP insn at {off:x}"))?,
                    },
                    off + 9,
                ),
                STI_LOW => (Insn::Sti, off + 1),
                STA_LOW => (Insn::Sta, off + 1),
                JMP_LOW => (Insn::Jmp(self.load_ip(off + 1)?), off + 5),
                END_LOW => (Insn::End, off + 1),
                RET_LOW => (Insn::Ret, off + 1),
                DROP_LOW => (Insn::Drop, off + 1),
                DUP_LOW => (Insn::Dup, off + 1),
                SWAP_LOW => (Insn::Swap, off + 1),
                ELEM_LOW => (Insn::Elem, off + 1),
                _ => bail!("Unknown low opcode {low:x} for high opcode {high:x}"),
            },
            LD_HIGH..=ST_HIGH => {
                let insn = match high {
                    LD_HIGH => Insn::Ld(
                        load_loc(self, off, low).context("Couldn't load LD insn at {off:x}")?,
                    ),
                    LDA_HIGH => Insn::Lda(
                        load_loc(self, off, low).context("Couldn't load LDA insn at {off:x}")?,
                    ),
                    ST_HIGH => Insn::St(
                        load_loc(self, off, low).context("Couldn't load ST insn at {off:x}")?,
                    ),
                    _ => unreachable!(),
                };
                (insn, off + 5)
            }
            CJMP_TO_LINE_HIGH => match low {
                CJMP_Z_LOW => (
                    Insn::Cjmp(self.load_ip(off + 1)?, JumpCondition::Zero),
                    off + 5,
                ),
                CJMP_NZ_LOW => (
                    Insn::Cjmp(self.load_ip(off + 1)?, JumpCondition::NotZero),
                    off + 5,
                ),
                BEGIN_LOW..=CBEGIN_LOW => {
                    let args: u32 = self
                        .load_i32(off + 1)?
                        .try_into()
                        .context("Negative args count in BEGIN insn")?;
                    let locals: u32 = self
                        .load_i32(off + 5)?
                        .try_into()
                        .context("Negative args count in BEGIN insn")?;
                    let is_closure = high == CBEGIN_LOW;
                    (
                        Insn::Begin {
                            args,
                            locals,
                            is_closure,
                        },
                        off + 9,
                    )
                }
                CLOSURE_LOW => {
                    let ip = self.load_ip(off + 1)?;
                    let (cp, next) = self.load_capture_pointer(off + 5)?;
                    (Insn::Closure(ip, cp), next)
                }
                CALLC_LOW => (
                    Insn::Callc(
                        self.load_i32(off + 1)
                            .context(format!("Couldn't load ip in CALLC insn at {off:x}"))?
                            .try_into()?,
                    ),
                    off + 5,
                ),
                CALL_LOW => (
                    Insn::Call(
                        self.load_ip(off + 1)
                            .context(format!("Couldn't load ip in CALL insn at {off:x}"))?,
                        self.load_i32(off + 5)
                            .context(format!("Couldn't load arg count in CALL insn at {off:x}"))?
                            .try_into()
                            .context(format!("Negative arg count in CALL insn at {off:x}"))?,
                    ),
                    off + 9,
                ),
                TAG_LOW => (
                    Insn::Tag {
                        tag: string_tab
                            .get_tag_hash(self.load_string_pointer(off + 1).context(format!(
                                "Couldn't load string pointer in TAG insn at {off:x}"
                            ))?)
                            .context(format!("Couldn't get hash of tag in TAG insn at {off:x}"))?,
                        arity: self
                            .load_i32(off + 5)
                            .context(format!("Couldn't load arity count in TAG insn at {off:x}"))?
                            .try_into()
                            .context(format!("Negative arity count in TAG insn at {off:x}"))?,
                    },
                    off + 9,
                ),
                ARRAY_LOW => (
                    Insn::Array(
                        self.load_i32(off + 1)
                            .context(format!("Couldn't load length in ARRAY insn at {off:x}"))?
                            .try_into()
                            .context(format!("Negative array length in ARRAY insn at {off:x}"))?,
                    ),
                    off + 5,
                ),
                FAIL_LOW => (
                    Insn::Fail {
                        line: self
                            .load_i32(off + 1)
                            .context(format!("Couldn't load line in FAIL insn at {off:x}"))?
                            .try_into()
                            .context(format!("Negative line in FAIL insn at {off:x}"))?,
                        col: self
                            .load_i32(off + 1)
                            .context(format!("Couldn't load col in FAIL insn at {off:x}"))?
                            .try_into()
                            .context(format!("Negative col in FAIL insn at {off:x}"))?,
                    },
                    off + 9,
                ),
                LINE_LOW => (
                    Insn::Line(
                        self.load_i32(off + 1)
                            .context(format!("Couldn't load line in LINE insn at {off:x}"))?
                            .try_into()
                            .context(format!("Negative line in LINE insn at {off:x}"))?,
                    ),
                    off + 5,
                ),
                _ => bail!("Incorrect low opcode {low:x} for high opcode {high:x}"),
            },
            PATT_HIGH => (Insn::Patt(Pattern::from_low(low)?), off + 1),
            CALL_BUILTIN_HIGH => match low {
                BUILTINT_READ_LOW => (Insn::CallBuiltin(Builtin::Read), off + 1),
                BUILTINT_WRITE_LOW => (Insn::CallBuiltin(Builtin::Write), off + 1),
                BUILTINT_LENGTH_LOW => (Insn::CallBuiltin(Builtin::Length), off + 1),
                BUILTINT_STRING_LOW => (Insn::CallBuiltin(Builtin::String), off + 1),
                BUILTINT_ARRAY_LOW => (
                    Insn::CallBuiltin(Builtin::Array(
                        self.load_i32(off + 1)
                            .context(format!(
                                "Couldn't load length in CALL .array insn at {off:x}"
                            ))?
                            .try_into()
                            .context(format!(
                                "Negative array length in CALL .array insn at {off:x}"
                            ))?,
                    )),
                    off + 5,
                ),
                _ => bail!("Incorrect low opcode {low:x} for high opcode {high:x}"),
            },
            END_HIGH => return Ok(None),
            _ => bail!("Unknown high opcode"),
        }))
    }
}
