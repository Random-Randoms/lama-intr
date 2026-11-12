use crate::{
    analytics::{analytic_insn::AnalyticInsn, resolved_insn::ResolvedInsn},
    lang::ip::Ip,
    program::Program,
};

struct InsnIter<'a> {
    prg: &'a Program<'a>,
    off: usize,
}

impl<'a> Iterator for InsnIter<'a> {
    type Item = AnalyticInsn;

    fn next(&mut self) -> Option<Self::Item> {
        let (insn, next_off) = loop {
            let (insn, ip) = self
                .prg
                .code
                .get_insn_or_end(Ip::from_raw(self.off))
                .ok()??;
            let resolved = ResolvedInsn::from_insn(self.prg, insn).ok()?;
            if let Some(insn) = resolved {
                break (insn, ip);
            }
            self.off = ip.raw();
        };
        let old_off = self.off;
        self.off = next_off.raw();
        Some(AnalyticInsn::new(insn, old_off))
    }
}

pub trait AnalyticInsns {
    fn analytic_insns(&self) -> impl Iterator<Item = AnalyticInsn>;
}

impl<'a> AnalyticInsns for Program<'a> {
    fn analytic_insns(&self) -> impl Iterator<Item = AnalyticInsn> {
        InsnIter { off: 0, prg: self }
    }
}
