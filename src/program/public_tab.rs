use log::debug;
use core::{
    error::Error,
    fmt::Display,
};

use crate::{
    lang::{ip::Ip, string_pointer::StringPointer},
    program::{
        code::{LoadIp, LoadIpError},
        layout::Layout,
        load::{Load, LoadError},
        string_tab::{GetStringError, LoadStringPointer, LoadStringPointerError, StringTab},
    },
};

pub const ENTRY_SIZE: usize = 9;
const ENTRY_POINT_NAME: &str = "main";

#[derive(Debug)]
pub enum GetEntryPointError {
    LoadEntry(LoadEntryError),
    LoadName(GetStringError),
    NoMain,
}
impl Display for GetEntryPointError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GetEntryPointError::LoadEntry(e) => write!(f, "Couldn't load public table entry\n{e}"),
            GetEntryPointError::LoadName(e) => write!(f, "Couldn't get public symbol name\n{e}"),
            GetEntryPointError::NoMain => write!(f, "Public table contains no `main` symbol"),
        }
    }
}
impl Error for GetEntryPointError {}

pub struct Entry {
    pub name_off: StringPointer,
    pub code_off: Ip,
    pub is_function: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct PublicPointer(usize);

struct EntryIterator<'a> {
    off: usize,
    tab: PublicTab<'a>,
}

impl<'a> Iterator for EntryIterator<'a> {
    type Item = Entry;

    fn next(&mut self) -> Option<Self::Item> {
        let old_off = self.off;
        self.off += ENTRY_SIZE;
        self.tab.get_entry_at(old_off).ok()
    }
}

#[derive(Clone, Copy)]
pub struct PublicTab<'a> {
    data: &'a [u8],
}

impl<'a> PublicTab<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data }
    }

    fn get_entry_at(&self, at: usize) -> Result<Entry, LoadEntryError> {
        self.data.load_entry(at)
    }

    pub fn get(&self, ptr: PublicPointer) -> Result<Entry, LoadEntryError> {
        self.data.load_entry(ptr.0 * ENTRY_SIZE)
    }

    pub fn get_entries(&self) -> impl Iterator<Item = Entry> {
        EntryIterator { off: 0, tab: *self }
    }

    pub fn get_entry_point<'b>(
        &self,
        string_tab: StringTab<'b>,
    ) -> Result<Entry, GetEntryPointError> {
        let mut cur = 0usize;
        loop {
            if cur + ENTRY_SIZE > self.data.len() {
                Err(GetEntryPointError::NoMain)?
            }
            let entry = self
                .data
                .load_entry(cur)
                .map_err(|e| GetEntryPointError::LoadEntry(e))?;
            let name = string_tab
                .get_string(entry.name_off)
                .map_err(|e| GetEntryPointError::LoadName(e))?;
            debug!("Entry: {name} at {}", entry.code_off);
            if name == ENTRY_POINT_NAME {
                break Ok(entry);
            } else {
                cur += ENTRY_SIZE;
                continue;
            }
        }
    }
}

#[derive(Debug)]
pub enum LoadEntryError {
    StringPointer(LoadStringPointerError),
    Ip(LoadIpError),
    IsFunction(LoadError),
}
impl Display for LoadEntryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LoadEntryError::StringPointer(e) => write!(f, "Couldn't load string pointer\n{e}"),
            LoadEntryError::Ip(e) => write!(f, "Couldn't load instruction pointer\n{e}"),
            LoadEntryError::IsFunction(e) => write!(f, "Couldn't load `is_function` flag\n{e}"),
        }
    }
}
impl Error for LoadEntryError {}

trait LoadEntry: Load {
    fn load_entry(&self, off: usize) -> Result<Entry, LoadEntryError>;
}

impl<T: Load + ?Sized> LoadEntry for T {
    fn load_entry(&self, off: usize) -> Result<Entry, LoadEntryError> {
        Ok(Entry {
            name_off: self
                .load_string_pointer(off)
                .map_err(|e| LoadEntryError::StringPointer(e))?,
            code_off: self.load_ip(off + 4).map_err(|e| LoadEntryError::Ip(e))?,
            is_function: self
                .load_u8(off + 8)
                .map_err(|e| LoadEntryError::IsFunction(e))?
                == 0,
        })
    }
}

#[derive(Debug)]
pub struct LoadPublicTabError(LoadError);
impl Display for LoadPublicTabError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Couldn't load public table\n{}", self.0)
    }
}
impl Error for LoadPublicTabError {}

pub trait LoadPublicTab: Load {
    fn load_public_tab<'a>(&'a self, layout: &Layout) -> Result<PublicTab<'a>, LoadPublicTabError>;
}

impl<T: Load + ?Sized> LoadPublicTab for T {
    fn load_public_tab<'a>(&'a self, layout: &Layout) -> Result<PublicTab<'a>, LoadPublicTabError> {
        Ok(PublicTab::new(
            self.subslice(layout.public_tab.off, layout.public_tab.len)
                .map_err(|e| LoadPublicTabError(e))?,
        ))
    }
}
