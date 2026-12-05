use core::{error::Error, fmt::Display, iter::FusedIterator};

use crate::{
    lang::{capture_pointer::CapturePointer, insn::Insn, ip::Ip, loc::Loc},
    program::{
        code::load_insn::{LoadCapture, LoadInsn, LoadInsnError, LoadInsnResult},
        layout::Layout,
        load::{Load, LoadError},
        string_tab::StringTab,
    },
};
use log::debug;

mod load_insn;

#[derive(Debug)]
pub enum GetInsnError {
    End,
    Load(LoadInsnError),
}
impl Display for GetInsnError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GetInsnError::End => write!(f, "Code area end reached"),
            GetInsnError::Load(e) => write!(f, "Couldn't load insn\n{e}"),
        }
    }
}
impl Error for GetInsnError {}

#[derive(Debug)]
pub enum GetFunError {
    GetInsn(GetInsnError),
    NotABegin(Ip),
}
impl Display for GetFunError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GetFunError::GetInsn(e) => write!(f, "Couldn't get insn\n{e}"),
            GetFunError::NotABegin(ip) => write!(f, "Address {ip} is not a function start\n"),
        }
    }
}
impl Error for GetFunError {}

#[derive(Debug)]
pub struct ResolveCapturePointerError(LoadError);
impl Display for ResolveCapturePointerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Couldn't load captured values number\n{}", self.0)
    }
}
impl Error for ResolveCapturePointerError {}

struct CaptureIter<'a> {
    code: Code<'a>,
    left: usize,
    off: usize,
}

impl<'a> Iterator for CaptureIter<'a> {
    type Item = Loc;

    fn next(&mut self) -> Option<Self::Item> {
        if self.left == 0 {
            return None;
        }
        self.left -= 1;
        let (loc, off) = self.code.data.load_capt(self.off).ok()?;
        self.off = off;
        Some(loc)
    }
}

impl<'a> FusedIterator for CaptureIter<'a> {}

#[derive(Debug)]
pub struct Function {
    pub locals: u32,
    pub is_closure: bool,
}

#[derive(Clone, Copy)]
pub struct Code<'a> {
    data: &'a [u8],
    string_tab: StringTab<'a>,
}

impl<'a> Code<'a> {
    pub fn new(data: &'a [u8], string_tab: StringTab<'a>) -> Self {
        Self { data, string_tab }
    }

    pub fn resolve_capture_pointer(
        &self,
        cp: CapturePointer,
    ) -> Result<impl FusedIterator<Item = Loc>, ResolveCapturePointerError> {
        let capts = self
            .data
            .load_i32(cp.raw())
            .map_err(|e| ResolveCapturePointerError(e))?;
        Ok(CaptureIter {
            code: *self,
            left: capts as usize,
            off: cp.raw() + 4,
        })
    }

    pub fn get_insn(&self, ip: Ip) -> Result<(Insn, Ip), GetInsnError> {
        self.get_insn_or_end(ip)
            .map_err(|e| GetInsnError::Load(e))?
            .ok_or_else(|| GetInsnError::End)
    }

    pub fn get_insn_or_end(&self, ip: Ip) -> LoadInsnResult<Option<(Insn, Ip)>> {
        Ok(self
            .data
            .load_insn(ip.raw(), self.string_tab)?
            .map(|(insn, off)| (insn, Ip::from_raw(off))))
    }

    pub fn get_fun(&self, ip: Ip) -> Result<Function, GetFunError> {
        match self.get_insn(ip).map_err(|e| GetFunError::GetInsn(e))?.0 {
            Insn::Begin {
                args: _,
                locals,
                is_closure,
            } => Ok(Function { locals, is_closure }),
            _ => Err(GetFunError::NotABegin(ip)),
        }
    }
}

#[derive(Debug)]
pub enum LoadIpError {
    LoadU32(LoadError),
    IpOutOfRange { ip: usize, max: usize },
}
impl Display for LoadIpError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LoadIpError::LoadU32(e) => write!(f, "Couldn't load ip\n{e}"),
            LoadIpError::IpOutOfRange { ip, max } => {
                write!(f, "Ip 0x{ip:010x} out of range for 0x{max:010x} area")
            }
        }
    }
}
impl Error for LoadIpError {}
type LoadIpResult<T> = Result<T, LoadIpError>;

pub trait LoadIp: Load {
    fn load_ip(&self, off: usize) -> LoadIpResult<Ip>;
}

impl<T: Load + ?Sized> LoadIp for T {
    fn load_ip(&self, off: usize) -> LoadIpResult<Ip> {
        let ip = self.load_u32(off).map_err(|e| LoadIpError::LoadU32(e))? as usize;
        if ip >= self.len() {
            Err(LoadIpError::IpOutOfRange {
                ip,
                max: self.len(),
            })
        } else {
            Ok(Ip::from_raw(ip))
        }
    }
}

#[derive(Debug)]
pub struct LoadCodeError(LoadInsnError);
impl Display for LoadCodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Couldn't load code area\n{}", self.0)
    }
}
impl Error for LoadCodeError {}

pub trait LoadCode: Load {
    fn load_code<'a>(
        &'a self,
        string_tab: StringTab<'a>,
        layout: &Layout,
    ) -> Result<Code<'a>, LoadCodeError>;
}

impl<T: Load + ?Sized> LoadCode for T {
    fn load_code<'a>(
        &'a self,
        string_tab: StringTab<'a>,
        layout: &Layout,
    ) -> Result<Code<'a>, LoadCodeError> {
        let off = layout.code_off;
        let mut to = off;
        loop {
            let Some((insn, next_to)) = self
                .load_insn(to, string_tab)
                .map_err(|e| LoadCodeError(e))?
            else {
                break;
            };
            debug!("load insn {:25} at {to:#010x}", format!("{insn}"));
            to = next_to;
        }
        let slice = self
            .subslice(off, to - off)
            .expect("Already loaded all these instructions");
        Ok(Code::new(slice, string_tab))
    }
}
