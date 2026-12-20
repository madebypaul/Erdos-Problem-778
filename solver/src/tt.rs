//! Shared table of solved positions. One 64-bit word per entry holding the FULL position
//! (58-bit base-3 code + whose turn), so a lookup can never confuse two different positions,
//! and a single atomic word can never be half-written.

use std::alloc::{alloc_zeroed, dealloc, Layout};
use std::sync::atomic::{AtomicU64, Ordering};

use std::fs::File;
use std::io::{BufWriter, Read, Write};
use std::path::Path;

/// Search progress (positions looked at), published for the status line.
pub static PROGRESS: AtomicU64 = AtomicU64::new(0);
const CK_MAGIC: u64 = 0x434c_5139_434b_5031; // "CLQ9CKP1"

pub const KEY_MASK: u64 = (1u64 << 59) - 1;
const VAL_BIT: u64 = 1 << 59;
const VALID: u64 = 1 << 63;

pub struct TT {
    ptr: *mut AtomicU64,
    pub entries: usize,
    shift: u32,
    layout: Layout,
}
unsafe impl Send for TT {}
unsafe impl Sync for TT {}

impl TT {
    /// 2^bits entries of 8 bytes each, in buckets of 8 (one cache line).
    pub fn new(bits: u32) -> TT {
        assert!(bits >= 4);
        let entries = 1usize << bits;
        let layout = Layout::from_size_align(entries * 8, 64).unwrap();
        let ptr = unsafe { alloc_zeroed(layout) } as *mut AtomicU64;
        if ptr.is_null() {
            panic!("table allocation failed");
        }
        TT { ptr, entries, shift: 64 - (bits - 3), layout }
    }

    #[inline]
    fn bucket(&self, key: u64) -> &[AtomicU64] {
        let h = (key ^ (key >> 31)).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let idx = (h >> self.shift) as usize;
        unsafe { std::slice::from_raw_parts(self.ptr.add(idx * 8), 8) }
    }

    #[inline]
    pub fn probe(&self, key: u64) -> Option<bool> {
        for a in self.bucket(key) {
            let w = a.load(Ordering::Relaxed);
            if w & VALID != 0 && w & KEY_MASK == key {
                return Some(w & VAL_BIT != 0);
            }
        }
        None
    }

    #[inline]
    pub fn store(&self, key: u64, val: bool, cls: u64) {
        let b = self.bucket(key);
        let neww = VALID | (cls.min(7) << 60) | if val { VAL_BIT } else { 0 } | key;
        let mut worst = 0;
        let mut worst_cls = u64::MAX;
        for (i, a) in b.iter().enumerate() {
            let w = a.load(Ordering::Relaxed);
            if w == 0 || w & KEY_MASK == key {
                a.store(neww, Ordering::Relaxed);
                return;
            }
            let c = (w >> 60) & 7;
            if c < worst_cls {
                worst_cls = c;
                worst = i;
            }
        }
        b[worst].store(neww, Ordering::Relaxed);
    }

    /// Save every solved position to `path` (written to a temp file first, then renamed, so a
    /// crash or power cut mid-write can never damage the previous save). Returns entries saved.
    pub fn dump(&self, path: &Path, tag: u64) -> std::io::Result<u64> {
        let tmp = path.with_extension("tmp");
        let mut count = 0u64;
        {
            let mut f = BufWriter::with_capacity(1 << 20, File::create(&tmp)?);
            f.write_all(&CK_MAGIC.to_le_bytes())?;
            f.write_all(&tag.to_le_bytes())?;
            for i in 0..self.entries {
                let w = unsafe { &*self.ptr.add(i) }.load(Ordering::Relaxed);
                if w != 0 {
                    f.write_all(&w.to_le_bytes())?;
                    count += 1;
                }
            }
            f.write_all(&(count ^ CK_MAGIC).to_le_bytes())?;
            f.flush()?;
            f.get_ref().sync_all()?;
        }
        std::fs::rename(&tmp, path)?;
        Ok(count)
    }

    /// Reload a save made by `dump`. Refuses a file for a different game or a damaged file.
    pub fn load(&self, path: &Path, tag: u64) -> std::io::Result<u64> {
        let mut buf = Vec::new();
        File::open(path)?.read_to_end(&mut buf)?;
        let bad = |m: &str| std::io::Error::new(std::io::ErrorKind::InvalidData, m.to_string());
        if buf.len() < 24 || buf.len() % 8 != 0 {
            return Err(bad("wrong length"));
        }
        let word = |i: usize| u64::from_le_bytes(buf[i * 8..i * 8 + 8].try_into().unwrap());
        let count = (buf.len() / 8 - 3) as u64;
        if word(0) != CK_MAGIC || word(1) != tag || word(buf.len() / 8 - 1) != count ^ CK_MAGIC {
            return Err(bad("wrong header, wrong game, or cut short"));
        }
        for i in 0..count as usize {
            let w = word(2 + i);
            if w & VALID == 0 {
                return Err(bad("bad entry"));
            }
            self.store(w & KEY_MASK, w & VAL_BIT != 0, (w >> 60) & 7);
        }
        Ok(count)
    }

    /// Fraction of a sample of the table that is in use.
    pub fn fill(&self) -> f64 {
        let n = self.entries.min(1 << 20);
        let mut used = 0usize;
        for i in 0..n {
            let w = unsafe { &*self.ptr.add(i) }.load(Ordering::Relaxed);
            if w != 0 {
                used += 1;
            }
        }
        used as f64 / n as f64
    }
}

impl Drop for TT {
    fn drop(&mut self) {
        unsafe { dealloc(self.ptr as *mut u8, self.layout) }
    }
}
