use std::iter::FusedIterator;

use crate::{
    lang::{capture_pointer::CapturePointer, insn::Insn, ip::Ip, loc::Loc},
    program::{
        code::load_insn::{LoadCapture, LoadInsn},
        layout::Layout,
        load::Load,
        string_tab::StringTab,
    },
    util::catch,
};
use anyhow::{Context, anyhow, ensure};
use log::debug;

mod load_insn;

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
    ) -> anyhow::Result<impl FusedIterator<Item = Loc>> {
        catch! {{
            let capts = self.data.load_i32(cp.raw()).context("Couldn't load number of captures")?;
            Ok::<_, anyhow::Error>(CaptureIter { code: *self, left: capts as usize, off: cp.raw() + 4 })
        }}.context(format!("Couldn't resolve capture pointer at {}", cp.raw()))
    }

    pub fn get_insn(&self, ip: Ip) -> anyhow::Result<(Insn, Ip)> {
        self.get_insn_or_end(ip)?
            .ok_or(anyhow!("Code area end reached at {:x}", ip.raw()))
    }

    pub fn get_insn_or_end(&self, ip: Ip) -> anyhow::Result<Option<(Insn, Ip)>> {
        Ok(self
            .data
            .load_insn(ip.raw(), self.string_tab)
            .context(format!("Couldn't load insn at {:x}", ip.raw()))?
            .map(|(insn, off)| (insn, Ip::from_raw(off))))
    }

    pub fn get_fun(&self, ip: Ip) -> anyhow::Result<Function> {
        match self
            .data
            .load_insn(ip.raw(), self.string_tab)
            .context(format!("Couldn't get function definition for address {ip}"))?
            .ok_or(anyhow!(
                "Code area end instead of function definition at {:x}",
                ip.raw()
            ))?
            .0
        {
            Insn::Begin {
                args: _,
                locals,
                is_closure,
            } => Ok(Function { locals, is_closure }),
            _ => Err(anyhow!("Function doesn't start ar this address")),
        }
    }
}

pub trait LoadIp: Load {
    fn load_ip(&self, off: usize) -> anyhow::Result<Ip>;
}

impl<T: Load + ?Sized> LoadIp for T {
    fn load_ip(&self, off: usize) -> anyhow::Result<Ip> {
        catch! {{
            let ip = self
                .load_i32(off)?
                .try_into()
                .context("Insn pointer should be non-negative")?;
            ensure!(ip < self.len(), "Insn pointer {ip} on offset {off} is out of range");
            Ok::<_, anyhow::Error>(Ip::from_raw(ip))
        }}
        .context("Couldn't load instruction pointer")
    }
}

pub trait LoadCode: Load {
    fn load_code<'a>(
        &'a self,
        string_tab: StringTab<'a>,
        layout: &Layout,
    ) -> anyhow::Result<Code<'a>>;
}

impl<T: Load + ?Sized> LoadCode for T {
    fn load_code<'a>(
        &'a self,
        string_tab: StringTab<'a>,
        layout: &Layout,
    ) -> anyhow::Result<Code<'a>> {
        let off = layout.code_off;
        let mut to = off;
        loop {
            let Some((insn, next_to)) = self
                .load_insn(to, string_tab)
                .context(format!("Malformed insn in code area at {to:x}"))?
            else {
                break;
            };
            debug!("load insn {:25} at {to:#010x}", format!("{insn}"));
            to = next_to;
        }
        self.subslice(off, to - off)
            .context("Couldn't load code area")
            .map(|slice| Code::new(slice, string_tab))
    }
}
