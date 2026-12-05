use core::{error::Error, fmt::Display, ops::Add};

use crate::lang::{ip::Ip, opnd::Opnd};

#[derive(Debug)]
pub struct ClosureError(Opnd);
impl Display for ClosureError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Closure {} was boxed value", self.0)
    }
}
impl Error for ClosureError {}

/// # Safety
///
/// Caller must ensure that ind is a correct index for closure
pub unsafe trait Closure {
    unsafe fn get_ip(self) -> Result<Ip, ClosureError>;

    unsafe fn get(self, ind: usize) -> Result<Opnd, ClosureError>;
}

/// # Safety
///
/// Caller must ensure that ind is a correct index for closure
pub unsafe trait ClosureMut: Closure {
    unsafe fn set(self, ind: usize, value: Opnd) -> Result<(), ClosureError>;
}

unsafe impl Closure for &mut Opnd {
    unsafe fn get_ip(self) -> Result<Ip, ClosureError> {
        unsafe {
            Ok(*(self
                .into_value()
                .into_ptr()
                .map_err(|_| ClosureError(*self))? as *const Ip))
        }
    }

    unsafe fn get(self, ind: usize) -> Result<Opnd, ClosureError> {
        unsafe {
            Ok(*(self
                .into_value()
                .into_ptr()
                .map_err(|_| ClosureError(*self))?
                .add(8 * (ind + 1)) as *const Opnd)
                .as_ref_unchecked())
        }
    }
}

unsafe impl Closure for &Opnd {
    unsafe fn get_ip(self) -> Result<Ip, ClosureError> {
        unsafe {
            Ok(*(self
                .into_value()
                .into_ptr()
                .map_err(|_| ClosureError(*self))? as *const Ip))
        }
    }

    unsafe fn get(self, ind: usize) -> Result<Opnd, ClosureError> {
        unsafe {
            Ok(*(self
                .into_value()
                .into_ptr()
                .map_err(|_| ClosureError(*self))?
                .add(8 * (ind + 1)) as *const Opnd)
                .as_ref_unchecked())
        }
    }
}

unsafe impl ClosureMut for &mut Opnd {
    unsafe fn set(self, ind: usize, value: Opnd) -> Result<(), ClosureError> {
        unsafe {
            *(self
                .into_value()
                .into_ptr()
                .map_err(|_| ClosureError(*self))?
                .add(8 * (ind + 1)) as *mut isize)
                .as_mut_unchecked() = value.raw();
            Ok(())
        }
    }
}
