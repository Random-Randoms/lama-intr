use anyhow::Context;

use crate::{lang::opnd::Opnd, runtime::Runtime};

pub(super) struct GlobalAreaData(Box<[Opnd]>);

impl GlobalAreaData {
    pub fn new(size: usize) -> Self {
        unsafe {
            let area = vec![Opnd::null(); size].into_boxed_slice();
            let start = area.as_ptr_range().start as usize;
            let end = area.as_ptr_range().end as usize;
            set_global_area(start, end);
            Self(area)
        }
    }
}

pub struct GlobalArea<'a> {
    rt: &'a mut Runtime,
}

impl<'a> GlobalArea<'a> {
    fn data(&mut self) -> &mut GlobalAreaData {
        &mut self.rt.ga_data
    }

    pub fn new(rt: &'a mut Runtime) -> Self {
        Self { rt }
    }

    pub fn get(&mut self, at: usize) -> anyhow::Result<Opnd> {
        let len = self.data().0.len();
        self.data()
            .0
            .get(at)
            .context(format!(
                "Global index {at} is out of range for {len} globals"
            ))
            .cloned()
    }

    pub fn set(&mut self, at: usize, value: Opnd) -> anyhow::Result<()> {
        let len = self.data().0.len();
        *self.data().0.get_mut(at).context(format!(
            "Global index {at} is out of range for {} globals",
            len
        ))? = value;
        Ok(())
    }
}

#[link(name = "runtime")]
unsafe extern "C" {
    fn set_global_area(start: usize, stop: usize);
}
