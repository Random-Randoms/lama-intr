use core::{error::Error, fmt::Display};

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

#[derive(Debug)]
pub struct GlobalAccessError(pub usize, pub usize);
impl Display for GlobalAccessError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Cannot get global {}: only {} globals available",
            self.0, self.1
        )
    }
}
impl Error for GlobalAccessError {}

impl<'a> GlobalArea<'a> {
    fn data(&mut self) -> &mut GlobalAreaData {
        &mut self.rt.ga_data
    }

    pub fn new(rt: &'a mut Runtime) -> Self {
        Self { rt }
    }

    pub fn get(&mut self, at: usize) -> Result<Opnd, GlobalAccessError> {
        let len = self.data().0.len();
        self.data()
            .0
            .get(at)
            .ok_or(GlobalAccessError(at, len))
            .cloned()
    }

    pub unsafe fn get_unchecked(&mut self, at: usize) -> Opnd {
        unsafe { *self.data().0.get_unchecked(at) }
    }

    pub fn set(&mut self, at: usize, value: Opnd) -> Result<(), GlobalAccessError> {
        let len = self.data().0.len();
        *self
            .data()
            .0
            .get_mut(at)
            .ok_or(GlobalAccessError(at, len))? = value;
        Ok(())
    }

    pub unsafe fn set_unchecked(&mut self, at: usize, value: Opnd) {
        unsafe { *self.data().0.get_unchecked_mut(at) = value }
    }
}

#[link(name = "runtime")]
unsafe extern "C" {
    fn set_global_area(start: usize, stop: usize);
}
