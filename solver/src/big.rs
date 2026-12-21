//! The shortcut game (Alice wants a red 4-clique, Bob only blocks) on boards of 10 and 11
//! points. Self-contained: own geometry, own relabelling, own table of solved positions.
//! The search rules are the same as in mb.rs (which only goes up to 9 points); on 8 and 9
//! points the two programs must look at exactly the same number of positions.

use std::alloc::{alloc_zeroed, dealloc, Layout};
use std::fs::File;
use std::io::{BufWriter, Read, Write};
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

pub const MAXN: usize = 11;
pub const ME: usize = 55;
pub const MK: usize = 330;
const EKMAX: usize = 36;

/// Positions looked at by all search threads together (for the status line).
pub static BIGPROG: AtomicU64 = AtomicU64::new(0);

#[inline]
pub fn eidx(i: usize, j: usize) -> usize {
    if i < j {
        j * (j - 1) / 2 + i
    } else {
        i * (i - 1) / 2 + j
    }
}

pub struct BGeom {
    pub n: usize,
    pub m: usize,
    pub all: u64,
    pub nk4: usize,
    pub k4_mask: [u64; MK],
    pub k4_edges: [[u8; 6]; MK],
    pub edge_k4: [[u16; EKMAX]; ME],
    pub ek_len: usize,
}

impl BGeom {
    pub fn new(n: usize) -> BGeom {
        assert!((4..=MAXN).contains(&n));
        let m = n * (n - 1) / 2;
        let all = (1u64 << m) - 1;
        let mut k4_mask = [0u64; MK];
        let mut k4_edges = [[0u8; 6]; MK];
        let mut edge_k4 = [[0u16; EKMAX]; ME];
        let mut ecount = [0usize; ME];
        let mut nk4 = 0;
        for s in 0u32..(1 << n) {
            if s.count_ones() != 4 {
                continue;
            }
            let mut mask = 0u64;
            for j in 1..n {
                if s >> j & 1 == 0 {
                    continue;
                }
                for i in 0..j {
                    if s >> i & 1 != 0 {
                        mask |= 1 << eidx(i, j);
                    }
                }
            }
            k4_mask[nk4] = mask;
            let mut t = mask;
            let mut q = 0;
            while t != 0 {
                let e = t.trailing_zeros() as usize;
                t &= t - 1;
                k4_edges[nk4][q] = e as u8;
                q += 1;
                edge_k4[e][ecount[e]] = nk4 as u16;
                ecount[e] += 1;
            }
            nk4 += 1;
        }
        let ek_len = (n - 2) * (n - 3) / 2;
        for c in ecount.iter().take(m) {
            assert_eq!(*c, ek_len);
        }
        BGeom { n, m, all, nk4, k4_mask, k4_edges, edge_k4, ek_len }
    }
}

// ---------------------------------------------------------------- relabelling (canonical form)

#[inline]
fn mix(mut x: u64) -> u64 {
    x ^= x >> 30;
    x = x.wrapping_mul(0xbf58476d1ce4e5b9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94d049bb133111eb);
    x ^ (x >> 31)
}

struct Cs {
    n: usize,
    rr: [u16; MAXN],
    br: [u16; MAXN],
    order: [u8; MAXN],
    cstart: [u8; MAXN],
    cend: [u8; MAXN],
    used: u16,
    cur: [u8; MAXN],
    cur_row: [u32; MAXN],
    best: [u8; MAXN],
    best_row: [u32; MAXN],
    commits: u32,
}

impl Cs {
    #[inline]
    fn twins(&self, u: usize, v: usize) -> bool {
        let m = !((1u16 << u) | (1u16 << v));
        (self.rr[u] ^ self.rr[v]) & m == 0 && (self.br[u] ^ self.br[v]) & m == 0
    }

    fn rec(&mut self, k: usize, mut lt: bool) {
        if k == self.n {
            if lt {
                self.best = self.cur;
                self.best_row = self.cur_row;
                self.commits += 1;
            }
            return;
        }
        let cs = self.cstart[k] as usize;
        let ce = self.cend[k] as usize;
        let mut tried = [0u8; MAXN];
        let mut nt = 0;
        for idx in cs..ce {
            let v = self.order[idx] as usize;
            if self.used >> v & 1 != 0 {
                continue;
            }
            let mut skip = false;
            for &t in &tried[..nt] {
                if self.twins(t as usize, v) {
                    skip = true;
                    break;
                }
            }
            if skip {
                continue;
            }
            tried[nt] = v as u8;
            nt += 1;
            let mut pr = 0u32;
            let mut pb = 0u32;
            for i in 0..k {
                let u = self.cur[i] as u32;
                pr |= ((self.rr[v] as u32 >> u) & 1) << i;
                pb |= ((self.br[v] as u32 >> u) & 1) << i;
            }
            let key = (pb << 16) | pr;
            let mut lt2 = lt;
            if !lt {
                let bk = self.best_row[k];
                if key > bk {
                    continue;
                }
                if key < bk {
                    lt2 = true;
                }
            }
            self.cur[k] = v as u8;
            self.cur_row[k] = key;
            self.used |= 1 << v;
            let c0 = self.commits;
            self.rec(k + 1, lt2);
            self.used &= !(1 << v);
            if self.commits != c0 {
                lt = false;
            }
        }
    }
}

/// Returns canonical (red, blue) masks; `lab[k]` = original point placed at canonical label k.
pub fn canon(n: usize, r: u64, b: u64, lab: &mut [u8; MAXN]) -> (u64, u64) {
    let mut rr = [0u16; MAXN];
    let mut br = [0u16; MAXN];
    let mut e = 0;
    for j in 1..n {
        for i in 0..j {
            if r >> e & 1 != 0 {
                rr[i] |= 1 << j;
                rr[j] |= 1 << i;
            }
            if b >> e & 1 != 0 {
                br[i] |= 1 << j;
                br[j] |= 1 << i;
            }
            e += 1;
        }
    }
    let mut inv = [0u64; MAXN];
    for v in 0..n {
        inv[v] = (rr[v].count_ones() as u64) * 16 + br[v].count_ones() as u64;
    }
    for round in 0..3 {
        let mut nx = [0u64; MAXN];
        for v in 0..n {
            let mut s = mix(inv[v]);
            let mut t = rr[v];
            while t != 0 {
                let u = t.trailing_zeros() as usize;
                t &= t - 1;
                s = s.wrapping_add(mix(inv[u] ^ 0x1234_5678_9abc_def1));
            }
            let mut t = br[v];
            while t != 0 {
                let u = t.trailing_zeros() as usize;
                t &= t - 1;
                s = s.wrapping_add(mix(inv[u].wrapping_add(0x9e37_79b9_7f4a_7c15)).rotate_left(17));
            }
            nx[v] = s;
        }
        inv = nx;
        if round < 2 {
            let mut distinct = true;
            'o: for a in 0..n {
                for c in 0..a {
                    if inv[a] == inv[c] {
                        distinct = false;
                        break 'o;
                    }
                }
            }
            if distinct {
                break;
            }
        }
    }
    let mut order = [0u8; MAXN];
    for (v, o) in order.iter_mut().enumerate().take(n) {
        *o = v as u8;
    }
    for a in 1..n {
        let x = order[a];
        let mut p = a;
        while p > 0 && inv[order[p - 1] as usize] > inv[x as usize] {
            order[p] = order[p - 1];
            p -= 1;
        }
        order[p] = x;
    }
    let mut cstart = [0u8; MAXN];
    let mut cend = [0u8; MAXN];
    let mut a = 0;
    while a < n {
        let mut c = a + 1;
        while c < n && inv[order[c] as usize] == inv[order[a] as usize] {
            c += 1;
        }
        for k in a..c {
            cstart[k] = a as u8;
            cend[k] = c as u8;
        }
        a = c;
    }
    let mut cs = Cs {
        n,
        rr,
        br,
        order,
        cstart,
        cend,
        used: 0,
        cur: [0; MAXN],
        cur_row: [0; MAXN],
        best: [0; MAXN],
        best_row: [0; MAXN],
        commits: 0,
    };
    cs.rec(0, true);
    *lab = cs.best;
    let mut cr = 0u64;
    let mut cb = 0u64;
    for k in 1..n {
        let row = cs.best_row[k] as u64;
        let sh = k * (k - 1) / 2;
        cr |= (row & 0xffff) << sh;
        cb |= (row >> 16) << sh;
    }
    (cr, cb)
}

// ---------------------------------------------------------------- table of solved positions

const CK_MAGIC: u64 = 0x434c_5142_4947_3031; // "CLQBIG01"
const A_KEY: u64 = (1u64 << 56) - 1; // 55 bits of red lines + 1 bit whose turn
const A_VAL: u64 = 1 << 56;
const A_CLS: u32 = 57;
const A_VALID: u64 = 1 << 63;
const NLOCK: usize = 1 << 14;

/// Each entry is two 64-bit words: word A = red lines | whose turn | answer | size class,
/// word B = blue lines. So an entry holds the FULL position and a lookup can never confuse
/// two positions. A small set of locks makes sure no entry is ever read half-written.
pub struct TT2 {
    ptr: *mut AtomicU64,
    pub entries: usize,
    shift: u32,
    layout: Layout,
    locks: Vec<AtomicBool>,
}
unsafe impl Send for TT2 {}
unsafe impl Sync for TT2 {}

struct Guard<'a>(&'a AtomicBool);
impl Drop for Guard<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

impl TT2 {
    /// 2^bits entries of 16 bytes, in buckets of 4 (one cache line).
    pub fn new(bits: u32) -> TT2 {
        assert!(bits >= 4);
        let entries = 1usize << bits;
        let layout = Layout::from_size_align(entries * 16, 64).unwrap();
        let ptr = unsafe { alloc_zeroed(layout) } as *mut AtomicU64;
        if ptr.is_null() {
            panic!("table allocation failed");
        }
        let locks = (0..NLOCK).map(|_| AtomicBool::new(false)).collect();
        TT2 { ptr, entries, shift: 64 - (bits - 2), layout, locks }
    }

    #[inline]
    fn index(&self, a: u64, b: u64) -> usize {
        (mix((a & A_KEY) ^ mix(b).rotate_left(23)) >> self.shift) as usize
    }

    #[inline]
    fn lock(&self, idx: usize) -> Guard<'_> {
        let l = &self.locks[idx & (NLOCK - 1)];
        while l.compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed).is_err() {
            std::hint::spin_loop();
        }
        Guard(l)
    }

    #[inline]
    fn bucket(&self, idx: usize) -> &[AtomicU64] {
        unsafe { std::slice::from_raw_parts(self.ptr.add(idx * 8), 8) }
    }

    /// `a` = red lines | (maker to move) << 55, `b` = blue lines.
    #[inline]
    pub fn probe(&self, a: u64, b: u64) -> Option<bool> {
        let idx = self.index(a, b);
        let _g = self.lock(idx);
        let bk = self.bucket(idx);
        for i in 0..4 {
            let wa = bk[2 * i].load(Ordering::Relaxed);
            if wa & A_VALID != 0 && wa & A_KEY == a && bk[2 * i + 1].load(Ordering::Relaxed) == b {
                return Some(wa & A_VAL != 0);
            }
        }
        None
    }

    #[inline]
    pub fn store(&self, a: u64, b: u64, val: bool, cls: u64) {
        let idx = self.index(a, b);
        let _g = self.lock(idx);
        let bk = self.bucket(idx);
        let newa = A_VALID | (cls.min(7) << A_CLS) | if val { A_VAL } else { 0 } | a;
        let mut worst = 0;
        let mut worst_cls = u64::MAX;
        for i in 0..4 {
            let wa = bk[2 * i].load(Ordering::Relaxed);
            if wa == 0 || (wa & A_KEY == a && bk[2 * i + 1].load(Ordering::Relaxed) == b) {
                worst = i;
                break;
            }
            let c = (wa >> A_CLS) & 7;
            if c < worst_cls {
                worst_cls = c;
                worst = i;
            }
        }
        bk[2 * worst].store(newa, Ordering::Relaxed);
        bk[2 * worst + 1].store(b, Ordering::Relaxed);
    }

    /// Save solved positions of size class >= min_cls (small ones are quick to redo and would
    /// only make the file huge). Temp file first, then rename: a crash mid-write cannot damage
    /// the previous save. Returns entries saved.
    pub fn dump(&self, path: &Path, tag: u64, min_cls: u64) -> std::io::Result<u64> {
        let tmp = path.with_extension("tmp");
        let mut count = 0u64;
        {
            let mut f = BufWriter::with_capacity(1 << 22, File::create(&tmp)?);
            f.write_all(&CK_MAGIC.to_le_bytes())?;
            f.write_all(&tag.to_le_bytes())?;
            for idx in 0..self.entries / 4 {
                let mut w = [0u64; 8];
                {
                    let _g = self.lock(idx);
                    let bk = self.bucket(idx);
                    for (x, a) in w.iter_mut().zip(bk) {
                        *x = a.load(Ordering::Relaxed);
                    }
                }
                for i in 0..4 {
                    if w[2 * i] & A_VALID != 0 && (w[2 * i] >> A_CLS) & 7 >= min_cls {
                        f.write_all(&w[2 * i].to_le_bytes())?;
                        f.write_all(&w[2 * i + 1].to_le_bytes())?;
                        count += 1;
                    }
                }
            }
            f.write_all(&(count ^ CK_MAGIC).to_le_bytes())?;
            f.flush()?;
            f.get_ref().sync_all()?;
        }
        std::fs::rename(&tmp, path)?;
        Ok(count)
    }

    pub fn load(&self, path: &Path, tag: u64) -> std::io::Result<u64> {
        let bad = |m: &str| std::io::Error::new(std::io::ErrorKind::InvalidData, m.to_string());
        let len = std::fs::metadata(path)?.len();
        if len < 24 || (len - 24) % 16 != 0 {
            return Err(bad("wrong length"));
        }
        let count = (len - 24) / 16;
        let mut f = std::io::BufReader::with_capacity(1 << 22, File::open(path)?);
        let mut rd = || -> std::io::Result<u64> {
            let mut x = [0u8; 8];
            f.read_exact(&mut x)?;
            Ok(u64::from_le_bytes(x))
        };
        if rd()? != CK_MAGIC || rd()? != tag {
            return Err(bad("wrong header or wrong game"));
        }
        // First pass only checks the file is whole; nothing is loaded from a damaged file.
        for _ in 0..count {
            if rd()? & A_VALID == 0 {
                return Err(bad("bad entry"));
            }
            rd()?;
        }
        if rd()? != count ^ CK_MAGIC {
            return Err(bad("cut short"));
        }
        let mut f = std::io::BufReader::with_capacity(1 << 22, File::open(path)?);
        let mut rd = || -> std::io::Result<u64> {
            let mut x = [0u8; 8];
            f.read_exact(&mut x)?;
            Ok(u64::from_le_bytes(x))
        };
        rd()?;
        rd()?;
        for _ in 0..count {
            let a = rd()?;
            let b = rd()?;
            self.store(a & A_KEY, b, a & A_VAL != 0, (a >> A_CLS) & 7);
        }
        Ok(count)
    }

    pub fn fill(&self) -> f64 {
        let n = self.entries.min(1 << 20);
        let mut used = 0usize;
        for i in 0..n {
            if unsafe { &*self.ptr.add(2 * i) }.load(Ordering::Relaxed) != 0 {
                used += 1;
            }
        }
        used as f64 / n as f64
    }
}

impl Drop for TT2 {
    fn drop(&mut self) {
        unsafe { dealloc(self.ptr as *mut u8, self.layout) }
    }
}

// ---------------------------------------------------------------- position

#[derive(Clone)]
pub struct BState {
    pub red: u64,
    pub blue: u64,
    pub live_edges: u64,
    pub alive: [u64; 6],
    pub rc: [u8; MK],  // red lines in each 4-clique
    pub w: [u16; ME],  // per line: sum of 2^rc over live 4-cliques through it
    pub cnt: [u8; ME], // per line: number of live 4-cliques through it
    pub phi: u32,      // sum of 2^rc over live 4-cliques (danger score times 64)
    pub n4: u16,
    pub n5: u16,
    pub won: bool,
}

impl BState {
    pub fn new(g: &BGeom) -> BState {
        let mut alive = [0u64; 6];
        for k in 0..g.nk4 {
            alive[k >> 6] |= 1 << (k & 63);
        }
        let mut w = [0u16; ME];
        let mut cnt = [0u8; ME];
        for e in 0..g.m {
            w[e] = g.ek_len as u16;
            cnt[e] = g.ek_len as u8;
        }
        BState { red: 0, blue: 0, live_edges: g.all, alive, rc: [0; MK], w, cnt, phi: g.nk4 as u32, n4: 0, n5: 0, won: false }
    }

    pub fn from_masks(g: &BGeom, red: u64, blue: u64) -> BState {
        let mut s = BState::new(g);
        let mut t = blue;
        while t != 0 {
            s.play_blue(g, t.trailing_zeros() as usize);
            t &= t - 1;
        }
        let mut t = red;
        while t != 0 {
            s.play_red(g, t.trailing_zeros() as usize);
            t &= t - 1;
        }
        s
    }

    #[inline]
    pub fn is_alive(&self, k: usize) -> bool {
        self.alive[k >> 6] >> (k & 63) & 1 != 0
    }

    pub fn play_red(&mut self, g: &BGeom, e: usize) {
        self.red |= 1 << e;
        for &k in &g.edge_k4[e][..g.ek_len] {
            let k = k as usize;
            if !self.is_alive(k) {
                continue;
            }
            let c = self.rc[k];
            let w0 = 1u16 << c;
            self.rc[k] = c + 1;
            self.phi += w0 as u32;
            for &x in &g.k4_edges[k] {
                self.w[x as usize] += w0;
            }
            match c + 1 {
                4 => self.n4 += 1,
                5 => {
                    self.n4 -= 1;
                    self.n5 += 1;
                }
                6 => {
                    self.n5 -= 1;
                    self.won = true;
                }
                _ => {}
            }
        }
    }

    pub fn play_blue(&mut self, g: &BGeom, e: usize) {
        self.blue |= 1 << e;
        for &k in &g.edge_k4[e][..g.ek_len] {
            let k = k as usize;
            if !self.is_alive(k) {
                continue;
            }
            self.alive[k >> 6] &= !(1 << (k & 63));
            let c = self.rc[k];
            let w0 = 1u16 << c;
            self.phi -= w0 as u32;
            for &x in &g.k4_edges[k] {
                let x = x as usize;
                self.w[x] -= w0;
                self.cnt[x] -= 1;
                if self.cnt[x] == 0 {
                    self.live_edges &= !(1 << x);
                }
            }
            match c {
                4 => self.n4 -= 1,
                5 => self.n5 -= 1,
                _ => {}
            }
        }
    }
}

// ---------------------------------------------------------------- search

pub struct BSearch<'a> {
    pub g: &'a BGeom,
    pub tt: &'a TT2,
    pub stop: &'a AtomicBool,
    pub nodes: u64,
    pub limit: u64,
    pub aborted: bool,
    /// Maker-to-move positions: start the move list this far round (helper threads use
    /// different values so that together they cover Alice's moves sooner). 0 = plain order.
    pub rot: usize,
}

impl<'a> BSearch<'a> {
    pub fn new(g: &'a BGeom, tt: &'a TT2, stop: &'a AtomicBool) -> Self {
        BSearch { g, tt, stop, nodes: 0, limit: u64::MAX, aborted: false, rot: 0 }
    }

    /// Table key: red lines that still matter, every dead line painted blue, relabelled.
    pub fn key(&self, st: &BState, maker: bool) -> (u64, u64) {
        let mut lab = [0u8; MAXN];
        let (cr, cb) = canon(self.g.n, st.red & st.live_edges, self.g.all & !st.live_edges, &mut lab);
        (cr | ((maker as u64) << 55), cb)
    }

    #[inline]
    pub fn dominated(&self, st: &BState, e: usize, fl: u64) -> bool {
        let c = st.cnt[e];
        if c as usize > self.g.n - 3 {
            return false; // two lines share at most n-3 four-cliques
        }
        let g = self.g;
        let mut inter = fl & !(1u64 << e);
        for &k in &g.edge_k4[e][..g.ek_len] {
            let k = k as usize;
            if st.is_alive(k) {
                inter &= g.k4_mask[k];
                if inter == 0 {
                    return false;
                }
            }
        }
        while inter != 0 {
            let x = inter.trailing_zeros() as usize;
            inter &= inter - 1;
            if st.cnt[x] > c || (st.cnt[x] == c && x < e) {
                return true;
            }
        }
        false
    }

    fn double_threat(&self, st: &BState) -> bool {
        let g = self.g;
        let mut partner = [255u8; ME];
        for k in 0..g.nk4 {
            if st.rc[k] != 4 || !st.is_alive(k) {
                continue;
            }
            let fm = g.k4_mask[k] & !st.red;
            let a = fm.trailing_zeros() as usize;
            let b = 63 - fm.leading_zeros() as usize;
            for (x, y) in [(a, b), (b, a)] {
                if partner[x] == 255 {
                    partner[x] = y as u8;
                } else if partner[x] != y as u8 {
                    return true;
                }
            }
        }
        false
    }

    pub fn solve_pos(&mut self, st: &BState, maker: bool) -> i8 {
        if st.won {
            return 1;
        }
        self.search(st, maker)
    }

    /// 1 = Maker (Alice) gets a red 4-clique, 0 = Breaker (Bob) stops her, -1 = stopped early.
    pub fn search(&mut self, st: &BState, maker: bool) -> i8 {
        self.nodes += 1;
        if self.nodes >= self.limit {
            self.aborted = true;
        }
        if self.nodes & 0x3ff == 0 {
            BIGPROG.fetch_add(1024, Ordering::Relaxed);
            if self.stop.load(Ordering::Relaxed) {
                self.aborted = true;
            }
        }
        if self.aborted {
            return -1;
        }
        let g = self.g;
        let fl = st.live_edges & !st.red;
        if maker {
            if st.n5 > 0 {
                return 1;
            }
            let mut maxw = 0u32;
            let mut t = fl;
            while t != 0 {
                maxw = maxw.max(st.w[t.trailing_zeros() as usize] as u32);
                t &= t - 1;
            }
            if st.phi + maxw < 64 {
                return 0;
            }
            if st.n4 >= 2 && self.double_threat(st) {
                return 1;
            }
        } else {
            if st.phi < 64 {
                return 0;
            }
            if st.n5 > 0 {
                let mut first = usize::MAX;
                for k in 0..g.nk4 {
                    if st.rc[k] == 5 && st.is_alive(k) {
                        let f = (g.k4_mask[k] & !st.red).trailing_zeros() as usize;
                        if first == usize::MAX {
                            first = f;
                        } else if f != first {
                            return 1;
                        }
                    }
                }
                let mut c = st.clone();
                c.play_blue(g, first);
                return self.search(&c, true);
            }
        }
        let (ka, kb) = self.key(st, maker);
        if let Some(v) = self.tt.probe(ka, kb) {
            return v as i8;
        }
        let n0 = self.nodes;
        let mut mv = [(0u16, 0u8); ME];
        let mut nm = 0;
        let mut t = fl;
        while t != 0 {
            let e = t.trailing_zeros() as usize;
            t &= t - 1;
            if self.dominated(st, e, fl) {
                continue;
            }
            let item = (st.w[e], e as u8);
            let mut p = nm;
            while p > 0 && mv[p - 1].0 < item.0 {
                mv[p] = mv[p - 1];
                p -= 1;
            }
            mv[p] = item;
            nm += 1;
        }
        let start = if maker && nm > 0 { self.rot % nm } else { 0 };
        let mut res = !maker;
        for i in 0..nm {
            // another thread may have finished this position meanwhile
            if i > 0 && self.rot != 0 && i & 3 == 0 {
                if let Some(v) = self.tt.probe(ka, kb) {
                    return v as i8;
                }
            }
            let e = mv[(start + i) % nm].1;
            let mut c = st.clone();
            if maker {
                c.play_red(g, e as usize);
            } else {
                c.play_blue(g, e as usize);
            }
            let v = self.search(&c, !maker);
            if v < 0 {
                return -1;
            }
            if (v == 1) == maker {
                res = maker;
                break;
            }
        }
        let sub = self.nodes - n0 + 1;
        self.tt.store(ka, kb, res, ((64 - sub.leading_zeros()) / 3) as u64);
        res as i8
    }
}

// ---------------------------------------------------------------- commands

fn who(v: i8) -> &'static str {
    match v {
        1 => "ALICE gets a red 4-clique",
        0 => "BOB stops every red 4-clique",
        _ => "undecided (stopped)",
    }
}

/// mb2 <n> <ttbits> <secs>: one search thread, give up after `secs`.
pub fn mb2(n: usize, bits: u32, secs: u64, maker_first: bool) {
    let g = BGeom::new(n);
    let tt = TT2::new(bits);
    let stop = AtomicBool::new(false);
    let done = AtomicBool::new(false);
    let t0 = std::time::Instant::now();
    let (v, nodes) = std::thread::scope(|sc| {
        let (stop, done) = (&stop, &done);
        sc.spawn(move || {
            while !done.load(Ordering::Relaxed) {
                if t0.elapsed().as_secs() >= secs {
                    stop.store(true, Ordering::Relaxed);
                }
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
        });
        let mut s = BSearch::new(&g, &tt, stop);
        let v = s.solve_pos(&BState::new(&g), maker_first);
        done.store(true, Ordering::Relaxed);
        (v, s.nodes)
    });
    println!("shortcut(big) n={n} first_to_move={}: {}  positions={nodes} time={:.2}s table_fill={:.4}", if maker_first { "Alice(builder)" } else { "Bob(blocker)" }, who(v), t0.elapsed().as_secs_f64(), tt.fill());
}

/// selftest-canon2 <n> <count> <seed>
pub fn selftest_canon(n: usize, count: u64, seed: u64) {
    let m = n * (n - 1) / 2;
    let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    let mut next = || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x
    };
    let mut fails = 0u64;
    for it in 0..count {
        let dens = 1 + (it % 4);
        let (mut r, mut b) = (0u64, 0u64);
        for e in 0..m {
            match next() % (2 + dens) {
                0 => r |= 1 << e,
                1 => b |= 1 << e,
                _ => {}
            }
        }
        let mut lab = [0u8; MAXN];
        let (cr, cb) = canon(n, r, b, &mut lab);
        // 1. the canonical form is an honest relabelling of the input
        let (mut r1, mut b1) = (0u64, 0u64);
        let mut seen = 0u32;
        for k in 0..n {
            seen |= 1 << lab[k];
        }
        for l in 1..n {
            for k in 0..l {
                let e0 = eidx(lab[k] as usize, lab[l] as usize);
                r1 |= (r >> e0 & 1) << eidx(k, l);
                b1 |= (b >> e0 & 1) << eidx(k, l);
            }
        }
        let mut ok = seen == (1 << n) - 1 && r1 == cr && b1 == cb;
        // 2. a random relabelling of the input gets the same canonical form
        let mut p: Vec<usize> = (0..n).collect();
        for i in (1..n).rev() {
            let j = (next() % (i as u64 + 1)) as usize;
            p.swap(i, j);
        }
        let (mut r2, mut b2) = (0u64, 0u64);
        for j in 1..n {
            for i in 0..j {
                let e0 = eidx(i, j);
                let e1 = eidx(p[i], p[j]);
                r2 |= (r >> e0 & 1) << e1;
                b2 |= (b >> e0 & 1) << e1;
            }
        }
        let mut lab2 = [0u8; MAXN];
        ok &= canon(n, r2, b2, &mut lab2) == (cr, cb);
        if !ok {
            fails += 1;
        }
    }
    println!("selftest-canon2 n={n} count={count} failures={fails}");
}
