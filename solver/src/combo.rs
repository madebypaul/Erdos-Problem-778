//! The "combined game" on n points.
//!
//! Same board and same turns as the real game (Alice red first, Bob blue, until every line is
//! coloured). Bob wins the combined game if the finished board has a blue 4-clique AND no red
//! 5-clique. Then the biggest red clique is at most 4 and the biggest blue one at least 4, so
//! Bob also wins the real game. (The other direction is not claimed: Alice winning the combined
//! game says nothing final about the real game.)
//!
//! Two phases:
//!   before Bob has his 4-clique: Bob builds, Alice blocks, and Alice may also push 5-cliques;
//!   after: only the red 5-cliques matter (Alice tries to make one, Bob blocks).
//!
//! Bookkeeping per position:
//!   every 4-clique with no red line ("live") counts 2^(blue lines in it); 64 = finished.
//!   every 5-clique with no blue line ("live") counts 2^(red lines in it); 1024 = finished.
//! The sums of those numbers give safe "this side can no longer be stopped / can no longer
//! succeed" rules (Erdos-Selfridge counting, proved on paper in the write-up).

use crate::big::{canon, eidx, MAXN, ME, MK, TT2};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

pub const MK5: usize = 462;

pub struct CGeom {
    pub n: usize,
    pub m: usize,
    pub all: u64,
    pub k4m: Vec<u64>,
    pub k4e: Vec<[u8; 6]>,
    pub e4: Vec<Vec<u16>>,
    pub k5m: Vec<u64>,
    pub k5e: Vec<[u8; 10]>,
    pub e5: Vec<Vec<u16>>,
}

impl CGeom {
    pub fn new(n: usize) -> CGeom {
        assert!(n <= MAXN);
        let m = n * (n.max(1) - 1) / 2;
        let mut g = CGeom { n, m, all: if m == 0 { 0 } else { (1u64 << m) - 1 }, k4m: Vec::new(), k4e: Vec::new(), e4: vec![Vec::new(); ME], k5m: Vec::new(), k5e: Vec::new(), e5: vec![Vec::new(); ME] };
        for a in 0..n {
            for b in a + 1..n {
                for c in b + 1..n {
                    for d in c + 1..n {
                        let p = [a, b, c, d];
                        let mut es = [0u8; 6];
                        let mut t = 0;
                        let mut mask = 0u64;
                        for i in 0..4 {
                            for j in i + 1..4 {
                                let e = eidx(p[i], p[j]);
                                es[t] = e as u8;
                                t += 1;
                                mask |= 1 << e;
                            }
                        }
                        let id = g.k4m.len() as u16;
                        g.k4m.push(mask);
                        g.k4e.push(es);
                        for &e in &es {
                            g.e4[e as usize].push(id);
                        }
                        for f in d + 1..n {
                            let p = [a, b, c, d, f];
                            let mut es = [0u8; 10];
                            let mut t = 0;
                            let mut mask = 0u64;
                            for i in 0..5 {
                                for j in i + 1..5 {
                                    let e = eidx(p[i], p[j]);
                                    es[t] = e as u8;
                                    t += 1;
                                    mask |= 1 << e;
                                }
                            }
                            let id = g.k5m.len() as u16;
                            g.k5m.push(mask);
                            g.k5e.push(es);
                            for &e in &es {
                                g.e5[e as usize].push(id);
                            }
                        }
                    }
                }
            }
        }
        g
    }
}

#[derive(Clone)]
pub struct CState {
    pub red: u64,
    pub blue: u64,
    a4: [u64; 6],
    bc: [u8; MK],
    /// per line: sum over live 4-cliques through it of 2^(blue lines)
    pub w4: [u16; ME],
    /// per line: number of live 4-cliques through it
    pub c4: [u8; ME],
    pub phi4: u32,
    /// live 4-cliques with 5 blue lines (one line from finished)
    pub n4t: u16,
    pub bob4: bool,
    a5: [u64; 8],
    rc: [u8; MK5],
    pub w5: [u32; ME],
    pub c5: [u8; ME],
    pub phi5: u32,
    /// live 5-cliques with 9 red lines
    pub n5t: u16,
    pub alice5: bool,
}

impl CState {
    pub fn new(g: &CGeom) -> CState {
        let mut s = CState {
            red: 0,
            blue: 0,
            a4: [0; 6],
            bc: [0; MK],
            w4: [0; ME],
            c4: [0; ME],
            phi4: g.k4m.len() as u32,
            n4t: 0,
            bob4: false,
            a5: [0; 8],
            rc: [0; MK5],
            w5: [0; ME],
            c5: [0; ME],
            phi5: g.k5m.len() as u32,
            n5t: 0,
            alice5: false,
        };
        for k in 0..g.k4m.len() {
            s.a4[k >> 6] |= 1 << (k & 63);
        }
        for k in 0..g.k5m.len() {
            s.a5[k >> 6] |= 1 << (k & 63);
        }
        for e in 0..g.m {
            s.c4[e] = g.e4[e].len() as u8;
            s.w4[e] = g.e4[e].len() as u16;
            s.c5[e] = g.e5[e].len() as u8;
            s.w5[e] = g.e5[e].len() as u32;
        }
        s
    }

    pub fn from_masks(g: &CGeom, red: u64, blue: u64) -> CState {
        let mut s = CState::new(g);
        let mut t = red;
        while t != 0 {
            let e = t.trailing_zeros() as usize;
            t &= t - 1;
            s.play_red(g, e);
        }
        let mut t = blue;
        while t != 0 {
            let e = t.trailing_zeros() as usize;
            t &= t - 1;
            s.play_blue(g, e);
        }
        s
    }

    #[inline]
    fn alive4(&self, k: usize) -> bool {
        self.a4[k >> 6] >> (k & 63) & 1 != 0
    }

    #[inline]
    fn alive5(&self, k: usize) -> bool {
        self.a5[k >> 6] >> (k & 63) & 1 != 0
    }

    pub fn play_red(&mut self, g: &CGeom, e: usize) {
        self.red |= 1 << e;
        for &k in &g.e4[e] {
            let k = k as usize;
            if self.alive4(k) {
                self.a4[k >> 6] &= !(1 << (k & 63));
                let v = 1u32 << self.bc[k];
                self.phi4 -= v;
                if self.bc[k] == 5 {
                    self.n4t -= 1;
                }
                for &f in &g.k4e[k] {
                    self.w4[f as usize] -= v as u16;
                    self.c4[f as usize] -= 1;
                }
            }
        }
        for &k in &g.e5[e] {
            let k = k as usize;
            if self.alive5(k) {
                let v = 1u32 << self.rc[k];
                self.rc[k] += 1;
                self.phi5 += v;
                for &f in &g.k5e[k] {
                    self.w5[f as usize] += v;
                }
                if self.rc[k] == 9 {
                    self.n5t += 1;
                } else if self.rc[k] == 10 {
                    self.n5t -= 1;
                    self.alice5 = true;
                }
            }
        }
    }

    pub fn play_blue(&mut self, g: &CGeom, e: usize) {
        self.blue |= 1 << e;
        for &k in &g.e4[e] {
            let k = k as usize;
            if self.alive4(k) {
                let v = 1u32 << self.bc[k];
                self.bc[k] += 1;
                self.phi4 += v;
                for &f in &g.k4e[k] {
                    self.w4[f as usize] += v as u16;
                }
                if self.bc[k] == 5 {
                    self.n4t += 1;
                } else if self.bc[k] == 6 {
                    self.n4t -= 1;
                    self.bob4 = true;
                }
            }
        }
        for &k in &g.e5[e] {
            let k = k as usize;
            if self.alive5(k) {
                self.a5[k >> 6] &= !(1 << (k & 63));
                let v = 1u32 << self.rc[k];
                self.phi5 -= v;
                if self.rc[k] == 9 {
                    self.n5t -= 1;
                }
                for &f in &g.k5e[k] {
                    self.w5[f as usize] -= v;
                    self.c5[f as usize] -= 1;
                }
            }
        }
    }
}

pub struct CSearch<'a> {
    pub g: &'a CGeom,
    /// table for positions before Bob's 4-clique
    tpre: &'a TT2,
    /// table for positions after it
    tpost: &'a TT2,
    stop: &'a AtomicBool,
    pub nodes: u64,
    pub limit: u64,
    pub aborted: bool,
    /// move-ordering weights: Alice (4-clique part, 5-clique part), Bob (same). Speed only.
    pub wts: [u32; 4],
    /// table keys without renumbering the points (the plain search the checker repeats)
    pub exact: bool,
    /// switch off the one Alice-move shortcut that needs its own lemma (measurements only)
    pub nodom4: bool,
}

impl<'a> CSearch<'a> {
    pub fn new(g: &'a CGeom, tpre: &'a TT2, tpost: &'a TT2, stop: &'a AtomicBool) -> Self {
        CSearch { g, tpre, tpost, stop, nodes: 0, limit: u64::MAX, aborted: false, wts: [1, 1, 1, 1], exact: false, nodom4: false }
    }

    /// Table key. Lines that can no longer matter are folded together, and the points are
    /// renumbered into a standard order, so that equivalent positions share one entry.
    pub fn key(&self, st: &CState, alice: bool) -> (u64, u64) {
        let g = self.g;
        let mut lab = [0u8; MAXN];
        if st.bob4 {
            // only live 5-cliques matter: red lines inside them, and which lines are outside
            let mut l5 = 0u64;
            for e in 0..g.m {
                if st.c5[e] > 0 {
                    l5 |= 1 << e;
                }
            }
            let (r, b) = if self.exact { (st.red & l5, g.all & !l5) } else { canon(g.n, st.red & l5, g.all & !l5, &mut lab) };
            (r | (alice as u64) << 55, b)
        } else {
            // a free line in no live 4-clique and no live 5-clique can be given to Alice
            let mut dead = 0u64;
            let mut t = g.all & !(st.red | st.blue);
            while t != 0 {
                let e = t.trailing_zeros() as usize;
                t &= t - 1;
                if st.c4[e] == 0 && st.c5[e] == 0 {
                    dead |= 1 << e;
                }
            }
            let (r, b) = if self.exact { (st.red | dead, st.blue) } else { canon(g.n, st.red | dead, st.blue, &mut lab) };
            (r | (alice as u64) << 55, b)
        }
    }

    /// Key for the job tree (one name space for both phases).
    pub fn tree_key(&self, st: &CState, alice: bool) -> (u64, u64) {
        let (a, b) = self.key(st, alice);
        (a | (st.bob4 as u64) << 62, b)
    }

    /// Free lines that would finish a red 5-clique: (how many different ones, one of them).
    fn threats5(&self, st: &CState, free: u64) -> (u32, usize) {
        let (mut cnt, mut first) = (0u32, 0usize);
        let mut t = free;
        while t != 0 {
            let e = t.trailing_zeros() as usize;
            t &= t - 1;
            if st.w5[e] >= 512 && self.g.e5[e].iter().any(|&k| st.alive5(k as usize) && st.rc[k as usize] == 9) {
                if cnt == 0 {
                    first = e;
                }
                cnt += 1;
            }
        }
        (cnt, first)
    }

    #[inline]
    fn completes4(&self, st: &CState, e: usize) -> bool {
        st.w4[e] >= 32 && self.g.e4[e].iter().any(|&k| st.alive4(k as usize) && st.bc[k as usize] == 5)
    }

    /// Free lines that would finish a blue 4-clique: (how many different ones, one of them).
    fn threats4(&self, st: &CState, free: u64) -> (u32, usize) {
        let (mut cnt, mut first) = (0u32, 0usize);
        let mut t = free;
        while t != 0 {
            let e = t.trailing_zeros() as usize;
            t &= t - 1;
            if self.completes4(st, e) {
                if cnt == 0 {
                    first = e;
                }
                cnt += 1;
            }
        }
        (cnt, first)
    }

    /// Would blue on `e` leave two different lines that each finish a blue 4-clique?
    fn double4(&self, st: &CState, e: usize, free: u64) -> bool {
        let mut first = usize::MAX;
        for &k in &self.g.e4[e] {
            let k = k as usize;
            if st.alive4(k) && st.bc[k] == 4 {
                let f = (self.g.k4m[k] & free & !(1u64 << e)).trailing_zeros() as usize;
                if first == usize::MAX {
                    first = f;
                } else if f != first {
                    return true;
                }
            }
        }
        false
    }

    /// Would red on `e` leave two different lines that each finish a red 5-clique?
    fn double5(&self, st: &CState, e: usize, free: u64) -> bool {
        let mut first = usize::MAX;
        for &k in &self.g.e5[e] {
            let k = k as usize;
            if st.alive5(k) && st.rc[k] == 8 {
                let f = (self.g.k5m[k] & free & !(1u64 << e)).trailing_zeros() as usize;
                if first == usize::MAX {
                    first = f;
                } else if f != first {
                    return true;
                }
            }
        }
        false
    }

    /// Alice's line `e` is in no live 5-clique, so red there only blocks blue 4-cliques. If
    /// another free line sits in every live 4-clique through `e`, red there blocks at least as
    /// much, so `e` need not be tried.
    fn dom4(&self, st: &CState, e: usize, free: u64) -> bool {
        let mut inter = free & !(1u64 << e);
        for &k in &self.g.e4[e] {
            if st.alive4(k as usize) {
                inter &= self.g.k4m[k as usize];
                if inter == 0 {
                    return false;
                }
            }
        }
        while inter != 0 {
            let b = inter.trailing_zeros() as usize;
            inter &= inter - 1;
            if st.c4[b] > st.c4[e] || (st.c4[b] == st.c4[e] && (st.c5[b] > 0 || b < e)) {
                return true;
            }
        }
        false
    }

    /// The same for Bob's line `e` that is in no live 4-clique (or once he has his 4-clique):
    /// blue there only blocks red 5-cliques.
    fn dom5(&self, st: &CState, e: usize, free: u64) -> bool {
        let mut inter = free & !(1u64 << e);
        for &k in &self.g.e5[e] {
            if st.alive5(k as usize) {
                inter &= self.g.k5m[k as usize];
                if inter == 0 {
                    return false;
                }
            }
        }
        while inter != 0 {
            let b = inter.trailing_zeros() as usize;
            inter &= inter - 1;
            if st.c5[b] > st.c5[e] || (st.c5[b] == st.c5[e] && ((!st.bob4 && st.c4[b] > 0) || b < e)) {
                return true;
            }
        }
        false
    }

    /// Rules that need no search. Returns 1 (Alice wins), 0 (Bob wins), or -1 together with the
    /// moves worth trying, best first, in `mv[..nm]` (never empty in that case).
    fn analyse(&self, st: &CState, alice: bool, mv: &mut [u8; ME], nm: &mut usize) -> i8 {
        let g = self.g;
        *nm = 0;
        if st.alice5 {
            return 1;
        }
        let free = g.all & !(st.red | st.blue);
        let mut sc = [(0u32, 0u8); ME];
        let mut ns = 0usize;
        let (mut m4, mut m5) = (0u32, 0u32);
        let mut t = free;
        while t != 0 {
            let e = t.trailing_zeros() as usize;
            t &= t - 1;
            m4 = m4.max(st.w4[e] as u32);
            m5 = m5.max(st.w5[e]);
        }
        if st.bob4 {
            // Only red 5-cliques matter now.
            if st.phi5 == 0 {
                return 0;
            }
            if alice {
                if st.n5t > 0 {
                    return 1;
                }
                if st.phi5 + m5 < 1024 {
                    return 0;
                }
                let mut t = free;
                while t != 0 {
                    let e = t.trailing_zeros() as usize;
                    t &= t - 1;
                    if st.c5[e] == 0 {
                        continue;
                    }
                    let mut s = st.w5[e];
                    if st.w5[e] >= 512 && self.double5(st, e, free) {
                        s |= 1 << 30;
                    }
                    sc[ns] = (s, e as u8);
                    ns += 1;
                }
            } else {
                if st.phi5 < 1024 || st.phi5 - m5 < 512 {
                    return 0;
                }
                if st.n5t > 0 {
                    let (c, f) = self.threats5(st, free);
                    if c >= 2 {
                        return 1;
                    }
                    mv[0] = f as u8;
                    *nm = 1;
                    return -1;
                }
                let mut t = free;
                while t != 0 {
                    let e = t.trailing_zeros() as usize;
                    t &= t - 1;
                    if st.c5[e] == 0 || self.dom5(st, e, free) {
                        continue;
                    }
                    sc[ns] = (st.w5[e], e as u8);
                    ns += 1;
                }
            }
        } else {
            if st.phi4 == 0 {
                return 1;
            }
            if alice {
                if st.n5t > 0 {
                    return 1;
                }
                if st.phi4 < 64 || st.phi4 - m4 < 32 {
                    return 1;
                }
                let (wa, wb) = (self.wts[0].min(64), self.wts[1].min(64));
                if st.n4t > 0 {
                    // Bob is one line from his 4-clique. Any reply that neither blocks it nor
                    // lifts the 5-clique count to 512 loses at once: Bob finishes, and the
                    // 5-clique count is then too low for Alice ever to finish one.
                    let (c, f) = self.threats4(st, free);
                    let mut t = free;
                    while t != 0 {
                        let e = t.trailing_zeros() as usize;
                        t &= t - 1;
                        if st.c4[e] == 0 && st.c5[e] == 0 {
                            continue;
                        }
                        let block = c == 1 && e == f;
                        if !block && st.phi5 + st.w5[e] < 512 {
                            continue;
                        }
                        let mut s = wa * 16 * st.w4[e] as u32 + wb * st.w5[e];
                        if block {
                            s |= 1 << 30;
                        }
                        sc[ns] = (s, e as u8);
                        ns += 1;
                    }
                    if ns == 0 {
                        return 0;
                    }
                } else {
                    let mut t = free;
                    while t != 0 {
                        let e = t.trailing_zeros() as usize;
                        t &= t - 1;
                        if st.c4[e] == 0 && st.c5[e] == 0 {
                            continue;
                        }
                        if st.c5[e] == 0 && !self.nodom4 && self.dom4(st, e, free) {
                            continue;
                        }
                        let mut s = wa * 16 * st.w4[e] as u32 + wb * st.w5[e];
                        if st.w5[e] >= 512 && self.double5(st, e, free) {
                            s |= 1 << 30;
                        }
                        sc[ns] = (s, e as u8);
                        ns += 1;
                    }
                }
            } else {
                if st.phi4 + m4 < 64 {
                    return 1;
                }
                if st.n5t > 0 {
                    let (c, f) = self.threats5(st, free);
                    if c >= 2 {
                        return 1;
                    }
                    mv[0] = f as u8;
                    *nm = 1;
                    return -1;
                }
                let (wa, wb) = (self.wts[2].min(64), self.wts[3].min(64));
                let mut t = free;
                while t != 0 {
                    let e = t.trailing_zeros() as usize;
                    t &= t - 1;
                    if st.c4[e] == 0 && st.c5[e] == 0 {
                        continue;
                    }
                    let fin = st.n4t > 0 && self.completes4(st, e);
                    if fin && st.phi5 - st.w5[e] < 512 {
                        // finish the 4-clique; the 5-clique count is then below one half
                        return 0;
                    }
                    if st.c4[e] == 0 && self.dom5(st, e, free) {
                        continue;
                    }
                    let mut s = wa * 16 * st.w4[e] as u32 + wb * st.w5[e];
                    if fin {
                        s |= 1 << 30;
                    } else if st.w4[e] >= 32 && self.double4(st, e, free) {
                        s |= 1 << 29;
                    }
                    sc[ns] = (s, e as u8);
                    ns += 1;
                }
            }
        }
        debug_assert!(ns > 0);
        sc[..ns].sort_unstable_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        for i in 0..ns {
            mv[i] = sc[i].1;
        }
        *nm = ns;
        -1
    }

    /// The moves the search would try here (empty if the position is decided without search).
    pub fn moves(&self, st: &CState, alice: bool) -> Vec<u8> {
        let mut mv = [0u8; ME];
        let mut nm = 0;
        if self.analyse(st, alice, &mut mv, &mut nm) >= 0 {
            return Vec::new();
        }
        mv[..nm].to_vec()
    }

    /// 1 = Alice wins the combined game, 0 = Bob wins it, -1 = stopped (budget or stop flag).
    pub fn search(&mut self, st: &CState, alice: bool) -> i8 {
        let mut mv = [0u8; ME];
        let mut nm = 0;
        let v = self.analyse(st, alice, &mut mv, &mut nm);
        if v >= 0 {
            return v;
        }
        self.nodes += 1;
        if self.nodes >= self.limit || (self.nodes & 4095 == 0 && self.stop.load(Ordering::Relaxed)) {
            self.aborted = true;
            return -1;
        }
        let (ka, kb) = self.key(st, alice);
        let tt = if st.bob4 { self.tpost } else { self.tpre };
        if let Some(v) = tt.probe(ka, kb) {
            return v as i8;
        }
        let start = self.nodes;
        let mut res: i8 = if alice { 0 } else { 1 };
        for &e in &mv[..nm] {
            let mut c = st.clone();
            if alice {
                c.play_red(self.g, e as usize);
            } else {
                c.play_blue(self.g, e as usize);
            }
            let r = self.search(&c, !alice);
            if r < 0 {
                return -1;
            }
            if alice && r == 1 {
                res = 1;
                break;
            }
            if !alice && r == 0 {
                res = 0;
                break;
            }
        }
        let sub = self.nodes - start + 1;
        tt.store(ka, kb, res == 1, ((64 - sub.leading_zeros()) / 3) as u64);
        res
    }
}

/// Slow, obviously-correct solver for the combined game (tests only). true = Alice wins.
/// Plays every line until the board is full, then looks at the board.
pub fn brute_combo(g: &CGeom, red: u64, blue: u64, alice: bool, memo: &mut HashMap<(u64, u64, bool), bool>) -> bool {
    let free = g.all & !(red | blue);
    if free == 0 {
        let b4 = g.k4m.iter().any(|&k| k & blue == k);
        let r5 = g.k5m.iter().any(|&k| k & red == k);
        return !(b4 && !r5);
    }
    if let Some(&v) = memo.get(&(red, blue, alice)) {
        return v;
    }
    let mut res = !alice;
    let mut t = free;
    while t != 0 {
        let e = t.trailing_zeros();
        t &= t - 1;
        let v = if alice { brute_combo(g, red | 1 << e, blue, false, memo) } else { brute_combo(g, red, blue | 1 << e, true, memo) };
        if v == alice {
            res = alice;
            break;
        }
    }
    memo.insert((red, blue, alice), res);
    res
}

/// combo-test <n> <count> <seed> <maxfree> [keep]: random positions, fast solver against the
/// slow one. A third are random colourings, a third come from random play from the empty board,
/// a third from "greedy" play (tense positions). Of the positions the rules decide without any
/// search only 1 in `keep` is used.
pub fn combo_test(n: usize, count: u64, seed: u64, maxfree: usize, keep: u64) {
    let g = CGeom::new(n);
    let dummy = AtomicBool::new(false);
    let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    let mut next = || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x
    };
    let (mut bad, mut awins, mut statics, mut nodes, mut post) = (0u64, 0u64, 0u64, 0u64, 0u64);
    // On a tiny board the slow solver's notes can be kept for the whole test.
    let mut shared_memo: HashMap<(u64, u64, bool), bool> = HashMap::new();
    let mut it = 0u64;
    let mut tries = 0u64;
    while it < count && tries < count * 200 {
        tries += 1;
        let nfree = 1 + (next() as usize) % maxfree.min(g.m);
        let mut order: Vec<usize> = (0..g.m).collect();
        for i in (1..g.m).rev() {
            let j = (next() % (i as u64 + 1)) as usize;
            order.swap(i, j);
        }
        let (mut red, mut blue) = (0u64, 0u64);
        let alice;
        if tries % 3 == 2 {
            // play from the empty board where each side often picks a "greedy" line: gives
            // tense positions with real threats on both sides
            let mut st = CState::new(&g);
            let mut turn = true;
            let played = g.m - nfree;
            for _ in 0..played {
                let free = g.all & !(st.red | st.blue);
                let (mut b4, mut b5) = (usize::MAX, usize::MAX);
                let mut t = free;
                while t != 0 {
                    let e = t.trailing_zeros() as usize;
                    t &= t - 1;
                    if b4 == usize::MAX || st.w4[e] > st.w4[b4] {
                        b4 = e;
                    }
                    if b5 == usize::MAX || st.w5[e] > st.w5[b5] {
                        b5 = e;
                    }
                }
                let r = next() % 8;
                let e = if r < 3 {
                    if turn { b5 } else { b4 }
                } else if r < 5 {
                    if turn { b4 } else { b5 }
                } else {
                    let mut k = next() % free.count_ones() as u64;
                    let mut t = free;
                    while k > 0 {
                        t &= t - 1;
                        k -= 1;
                    }
                    t.trailing_zeros() as usize
                };
                if turn {
                    st.play_red(&g, e);
                } else {
                    st.play_blue(&g, e);
                }
                turn = !turn;
            }
            red = st.red;
            blue = st.blue;
            alice = turn;
        } else if tries % 3 == 0 {
            let pred = 30 + next() % 55;
            for &e in &order[nfree..] {
                if next() % 100 < pred {
                    red |= 1 << e;
                } else {
                    blue |= 1 << e;
                }
            }
            alice = next() & 1 == 0;
        } else {
            // random play: Alice, Bob, Alice, ...
            let played = g.m - nfree;
            for (i, &e) in order[..played].iter().enumerate() {
                if i % 2 == 0 {
                    red |= 1 << e;
                } else {
                    blue |= 1 << e;
                }
            }
            alice = played % 2 == 0;
        }
        let tpre = TT2::new(12);
        let tpost = TT2::new(12);
        let mut s = CSearch::new(&g, &tpre, &tpost, &dummy);
        s.wts = [1 + (it % 3) as u32, 1 + (it % 2) as u32, 1 + (it % 4) as u32, 1 + (it % 5) as u32];
        let st = CState::from_masks(&g, red, blue);
        if s.moves(&st, alice).is_empty() {
            // decided by the rules alone: keep only some of these, so that most of the test
            // goes to positions that need real search
            if keep > 1 && next() % keep != 0 {
                continue;
            }
            statics += 1;
        }
        it += 1;
        post += st.bob4 as u64;
        let fast = s.search(&st, alice);
        nodes += s.nodes;
        let mut own_memo = HashMap::new();
        let memo = if g.m <= 15 { &mut shared_memo } else { &mut own_memo };
        let slow = brute_combo(&g, red, blue, alice, memo);
        if fast != slow as i8 {
            bad += 1;
            if bad <= 5 {
                println!("MISMATCH red={red:#x} blue={blue:#x} alice_to_move={alice} fast={fast} slow={slow}");
            }
        }
        awins += slow as u64;
    }
    println!("combo-test n={n} count={it} maxfree={maxfree} alice_wins={awins} decided_without_search={statics} started_after_blue_k4={post} positions={nodes} mismatches={bad}");
}

/// combo <n> <prebits> <postbits> <secs>: the whole combined game from the empty board, one
/// thread, plain search (for small boards and for timing).
pub fn combo(n: usize, prebits: u32, postbits: u32, secs: u64) {
    let g = CGeom::new(n);
    let tpre = TT2::new(prebits);
    let tpost = TT2::new(postbits);
    let stop = AtomicBool::new(false);
    let t0 = Instant::now();
    let (v, nodes) = std::thread::scope(|sc| {
        let h = sc.spawn(|| {
            let mut s = CSearch::new(&g, &tpre, &tpost, &stop);
            let st = CState::new(&g);
            let v = s.search(&st, true);
            (v, s.nodes)
        });
        while !h.is_finished() {
            std::thread::sleep(std::time::Duration::from_millis(20));
            if t0.elapsed().as_secs() >= secs {
                stop.store(true, Ordering::Relaxed);
            }
        }
        h.join().unwrap()
    });
    let who = match v {
        1 => "ALICE wins the combined game (Bob cannot get blue 4-clique with no red 5-clique)",
        0 => "BOB wins the combined game (blue 4-clique, no red 5-clique)",
        _ => "undecided (time ran out)",
    };
    println!("combo n={n}: {who}  positions={nodes} time={:.1}s fill={:.4}/{:.4}", t0.elapsed().as_secs_f64(), tpre.fill(), tpost.fill());
}
