use std::ops::Add;

use anyhow::Context;

use crate::lang::{ip::Ip, opnd::Opnd};

/// # Safety
///
/// Caller must ensure that ind is a correct index for closure
pub unsafe trait Closure {
    unsafe fn get_ip(self) -> anyhow::Result<Ip>;

    unsafe fn get(self, ind: usize) -> anyhow::Result<Opnd>;
}

/// # Safety
///
/// Caller must ensure that ind is a correct index for closure
pub unsafe trait ClosureMut: Closure {
    unsafe fn set(self, ind: usize, value: Opnd) -> anyhow::Result<()>;
}

unsafe impl Closure for &mut Opnd {
    unsafe fn get_ip(self) -> anyhow::Result<Ip> {
        unsafe {
            Ok(*(self
                .into_value()
                .into_ptr()
                .context("Closure was boxed value")? as *const Ip))
        }
    }

    unsafe fn get(self, ind: usize) -> anyhow::Result<Opnd> {
        unsafe {
            Ok(*(self
                .into_value()
                .into_ptr()
                .context("Closure was boxed value")?
                .add(8 * (ind + 1)) as *const Opnd)
                .as_ref()
                .context("Couldn't convert pointer to ref")?)
        }
    }
}

unsafe impl Closure for &Opnd {
    unsafe fn get_ip(self) -> anyhow::Result<Ip> {
        unsafe {
            Ok(*(self
                .into_value()
                .into_ptr()
                .context("Closure was boxed value")? as *const Ip))
        }
    }

    unsafe fn get(self, ind: usize) -> anyhow::Result<Opnd> {
        unsafe {
            Ok(*(self
                .into_value()
                .into_ptr()
                .context("Closure was boxed value")?
                .add(8 * (ind + 1)) as *const Opnd)
                .as_ref()
                .context("Couldn't convert pointer to ref")?)
        }
    }
}

unsafe impl ClosureMut for &mut Opnd {
    unsafe fn set(self, ind: usize, value: Opnd) -> anyhow::Result<()> {
        unsafe {
            *(self
                .into_value()
                .into_ptr()
                .context("Closure was boxed value")?
                .add(8 * (ind + 1)) as *mut isize)
                .as_mut()
                .context("Couldn't convert pointer to ref")? = value.raw();
            Ok(())
        }
    }
}
