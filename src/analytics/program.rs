use crate::{
    analytics::{analytic_insn::AnalyticInsn, insn_iter::AnalyticInsns},
    program::Program,
};

pub struct AnalyticProgram<'a>(pub Program<'a>);

impl<'a> crate::analyze::insn::Code<'a, AnalyticInsn> for AnalyticProgram<'a> {
    fn instructions(&'a self) -> Box<dyn Iterator<Item = AnalyticInsn> + 'a> {
        Box::new(self.0.analytic_insns())
    }

    fn entry_points(&'a self) -> Box<dyn Iterator<Item = usize> + 'a> {
        Box::new(
            self.0
                .public_tab
                .get_entries()
                .filter(|entry| entry.is_function)
                .map(|entry| entry.code_off.raw()),
        )
    }
}
