use core::{
    error::Error,
    fmt::Display,
};

use crate::program::{
    code::{LoadCode, LoadCodeError},
    layout::{LoadLayout, LoadLayoutError},
    public_tab::{GetEntryPointError, LoadPublicTab, LoadPublicTabError, PublicTab},
    string_tab::{LoadStringTab, LoadStringTabError, StringTab},
};

mod code;
mod layout;
mod load;
mod public_tab;
mod string_tab;

pub use code::{Code, GetFunError, GetInsnError, ResolveCapturePointerError};
pub use string_tab::GetPtrError;

#[derive(Debug)]
pub enum LoadProgramError {
    Layout(LoadLayoutError),
    StringTab(LoadStringTabError),
    Code(LoadCodeError),
    PublicTab(LoadPublicTabError),
    EntryPoint(GetEntryPointError),
}
impl Display for LoadProgramError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LoadProgramError::Layout(e) => write!(f, "Couldn't load program layout\n{e}"),
            LoadProgramError::StringTab(e) => write!(f, "Couldn't load string table\n{e}"),
            LoadProgramError::Code(e) => write!(f, "Couldn't load code\n{e}"),
            LoadProgramError::PublicTab(e) => write!(f, "Couldn't load public table\n{e}"),
            LoadProgramError::EntryPoint(e) => write!(f, "Couldn't load entry point\n{e}"),
        }
    }
}
impl Error for LoadProgramError {}

pub struct Program<'a> {
    pub string_tab: StringTab<'a>,
    pub global_area_elts: usize,
    pub code: Code<'a>,
    pub public_tab: PublicTab<'a>,
    pub entry_point: public_tab::Entry,
}

impl<'a> Program<'a> {
    pub fn load(data: &'a [u8]) -> Result<Self, LoadProgramError> {
        let layout = data
            .load_layout()
            .map_err(|e| LoadProgramError::Layout(e))?;
        let string_tab: StringTab<'a> = data
            .load_string_tab(&layout)
            .map_err(|e| LoadProgramError::StringTab(e))?;
        let code = data
            .load_code(string_tab, &layout)
            .map_err(|e| LoadProgramError::Code(e))?;
        let public_tab = data
            .load_public_tab(&layout)
            .map_err(|e| LoadProgramError::PublicTab(e))?;
        let entry_point = public_tab
            .get_entry_point(string_tab)
            .map_err(|e| LoadProgramError::EntryPoint(e))?;
        Ok(Self {
            string_tab,
            global_area_elts: layout.global_area_elts,
            code,
            public_tab,
            entry_point,
        })
    }
}
