//! The shortcut game: Alice ("Maker") wants a red 4-clique, Bob ("Breaker") only wants to stop it.
//! A 4-clique is "live" while it has no blue line. A line is "live" while it lies in a live 4-clique.

use crate::canon::canon;
use crate::geom::{Geom, MAXE, MAXK4};
use crate::tt::TT;
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Clone)]
pub struct MbState {
    pub red: u64,
    pub blue: u64,
    pub live_edges: u64,
    pub alive: [u64; 2],
    pub rc: [u8; MAXK4],  // red lines in each 4-clique
    pub w: [u16; MAXE],   // per line: sum of 2^rc over live 4-cliques through it
    pub cnt: [u8; MAXE],  // per line: number of live 4-cliques through it
    pub phi: u32,         // sum of 2^rc over live 4-cliques (Erdos-Selfridge potential times 64)
    pub n4: u16,
    pub n5: u16,
    pub won: bool,
}

impl MbState {
    pub fn new(g: &Geom) -> MbState {
        let mut alive = [0u64; 2];
        for k in 0..g.nk4 {
            alive[k >> 6] |= 1 << (k & 63);
        }
        let mut w = [0u16; MAXE];
        let mut cnt = [0u8; MAXE];
        for e in 0..g.m {
            w[e] = g.ek_len as u16;
            cnt[e] = g.ek_len as u8;
        }
        MbState {
            red: 0,
            blue: 0,
            live_edges: if g.ek_len > 0 { g.all } else { 0 },
            alive,
            rc: [0; MAXK4],
            w,
            cnt,
            phi: g.nk4 as u32,
            n4: 0,
            n5: 0,
            won: false,
        }
    }

    pub fn from_masks(g: &Geom, red: u64, blue: u64) -> MbState {
        let mut s = MbState::new(g);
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

    pub fn play_red(&mut self, g: &Geom, e: usize) {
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

    pub fn play_blue(&mut self, g: &Geom, e: usize) {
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

pub struct MbSearch<'a> {
    pub g: &'a Geom,
    pub tt: &'a TT,
    pub stop: &'a AtomicBool,
    pub nodes: u64,
    pub limit: u64,
    pub aborted: bool,
    pub use_dom: bool,
}

impl<'a> MbSearch<'a> {
    pub fn new(g: &'a Geom, tt: &'a TT, stop: &'a AtomicBool) -> Self {
        MbSearch { g, tt, stop, nodes: 0, limit: u64::MAX, aborted: false, use_dom: true }
    }

    /// Table key: red lines that still matter, every dead line painted blue, relabelled canonically.
    pub fn key(&self, st: &MbState, maker: bool) -> u64 {
        let mut lab = [0u8; 9];
        let (cr, cb) = canon(self.g.n, st.red & st.live_edges, self.g.all & !st.live_edges, &mut lab);
        self.g.code3(cr, cb) | ((maker as u64) << 58)
    }

    /// Is free line e pointless because some other free line lies in every live 4-clique through e?
    #[inline]
    fn dominated(&self, st: &MbState, e: usize, fl: u64) -> bool {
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

    /// Maker to move: one move that makes two different winning threats at once?
    fn double_threat(&self, st: &MbState) -> bool {
        let g = self.g;
        let mut partner = [255u8; MAXE];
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

    pub fn solve_pos(&mut self, st: &MbState, maker: bool) -> i8 {
        if st.won {
            return 1;
        }
        self.search(st, maker)
    }

    /// 1 = Maker (Alice) gets a red 4-clique, 0 = Breaker (Bob) stops her, -1 = ran out of budget.
    pub fn search(&mut self, st: &MbState, maker: bool) -> i8 {
        self.nodes += 1;
        if self.nodes & 0x3ff == 0 {
            crate::tt::PROGRESS.store(self.nodes, Ordering::Relaxed);
            if self.nodes >= self.limit || self.stop.load(Ordering::Relaxed) {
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
        let key = self.key(st, maker);
        if let Some(v) = self.tt.probe(key) {
            return v as i8;
        }
        let n0 = self.nodes;
        let mut mv = [(0u16, 0u8); MAXE];
        let mut nm = 0;
        let mut t = fl;
        while t != 0 {
            let e = t.trailing_zeros() as usize;
            t &= t - 1;
            if self.use_dom && self.dominated(st, e, fl) {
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
        let mut res = !maker;
        for &(_, e) in &mv[..nm] {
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
        self.tt.store(key, res, ((64 - sub.leading_zeros()) / 3) as u64);
        res as i8
    }
}
