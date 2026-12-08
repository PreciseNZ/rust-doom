use std::cell::RefCell;
use std::fs;
use std::io;
use std::path::Path;
pub struct WadStore {
    data: RefCell<Vec<u8>>,
}

impl WadStore {
    pub fn new(bytes: Vec<u8>) -> Self {
        Self {
            data: RefCell::new(bytes),
        }
    }

    pub fn load(path: impl AsRef<Path>) -> io::Result<Self> {
        let bytes = fs::read(path)?;
        Ok(Self {
            data: RefCell::new(bytes),
        })
    }

    pub fn with_bytes<F, R>(&self, f: F) -> R
    where
        F: FnOnce(&[u8]) -> R,
    {
        let borrow = self.data.borrow();
        f(&borrow)
    }

    pub fn apply_patch(&self, offset: usize, patch: &[u8]) {
        let mut borrow = self.data.borrow_mut();
        if let Some(dest) = borrow.get_mut(offset..offset + patch.len()) {
            dest.copy_from_slice(patch);
        }
    }

    pub fn header(&self) -> Option<WadHeader> {
        self.with_bytes(WadHeader::from_bytes)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WadHeader {
    pub identification: [u8; 4],
    pub numlumps: u32,
    pub infotableofs: u32,
}

impl WadHeader {
    pub const SIZE: usize = 12;

    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        let chunk: &[u8; Self::SIZE] = bytes.get(..Self::SIZE)?.try_into().ok()?;

        let identification: [u8; 4] = chunk[0..4].try_into().ok()?;
        let numlumps = u32::from_le_bytes(chunk[4..8].try_into().ok()?);
        let infotableofs = u32::from_le_bytes(chunk[8..12].try_into().ok()?);

        Some(Self {
            identification,
            numlumps,
            infotableofs,
        })
    }
}

pub struct wadinfo_t {
    identification: [char; 4],
    numlumps: i32,
    infotableofs: i32,
}

pub struct filelump_t {
    filepos: i32,
    size: i32,
    name: [char; 8],
}

pub struct lumpinfo_t {
    name: [char; 8],
    handle: i32,
    position: i32,
    size: i32,
}
