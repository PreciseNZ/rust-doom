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
}
