//! The real game: Alice wins iff her biggest red clique is strictly bigger than Bob's biggest blue one.

use crate::canon::canon;
use crate::geom::{Geom, MAXE};
use crate::tt::TT;
use std::sync::atomic::{AtomicBool, Ordering};

const T: u64 = 1 << 36;

pub struct FullSearch<'a> {
    pub g: &'a Geom,
    pub tt: &'a TT,
    pub stop: &'a AtomicBool,
    pub nodes: u64,
    pub limit: u64,
    pub aborted: bool,
}

impl<'a> FullSearch<'a> {
    pub fn new(g: &'a Geom, tt: &'a TT, stop: &'a AtomicBool) -> Self {
        FullSearch { g, tt, stop, nodes: 0, limit: u64::MAX, aborted: false }
    }

    /// Size of the biggest clique all of whose lines are in x (1 if x is empty).
    fn omega(&self, x: u64) -> usize {
        for k in (2..=self.g.n).rev() {
            if self.g.cliques[k].iter().any(|&c| c & x == c) {
                return k;
            }
        }
        1
    }

    /// Biggest clique `own` could still finish: no line of `opp`, at most `left` lines missing.
    fn reach(&self, own: u64, opp: u64, left: u32) -> usize {
        for k in (2..=self.g.n).rev() {
            if self.g.cliques[k].iter().any(|&c| c & opp == 0 && (c & !own).count_ones() <= left) {
                return k;
            }
        }
        1
    }

    /// Erdos-Selfridge potential (times 2^36) of the k-cliques not yet blocked by `opp`.
    fn pot(&self, k: usize, own: u64, opp: u64, w: &mut [u64; MAXE]) -> u64 {
        let mut phi = 0;
        for &c in &self.g.cliques[k] {
            if c & opp != 0 {
                continue;
            }
            let mut fm = c & !own;
            let wt = T >> fm.count_ones();
            phi += wt;
            while fm != 0 {
                w[fm.trailing_zeros() as usize] += wt;
                fm &= fm - 1;
            }
        }
        phi
    }

    /// 1 = Alice wins, 0 = Bob wins, -1 = ran out of budget.
    pub fn search(&mut self, r: u64, b: u64) -> i8 {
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
        let free = g.all & !(r | b);
        let nf = free.count_ones();
        let alice = r.count_ones() == b.count_ones();
        let wr = self.omega(r);
        let wb = self.omega(b);
        if nf == 0 {
            return (wr > wb) as i8;
        }
        let (la, lb) = if alice { ((nf + 1) / 2, nf / 2) } else { (nf / 2, (nf + 1) / 2) };
        let max_r = self.reach(r, b, la);
        let max_b = self.reach(b, r, lb);
        // what each side is already sure to end with
        let fb = if lb > 0 { wb.max(2) } else { wb };
        let fa = if la > 0 { wr.max(2) } else { wr };
        let mut need = fb + 1;
        if g.n >= 9 {
            need = need.max(4); // R(3,4) = 9: without a red 4-clique Bob has a blue triangle
        }
        if max_r < need {
            return 0;
        }
        if fa > max_b {
            return 1;
        }
        let mut wa = [0u64; MAXE];
        let mut wbl = [0u64; MAXE];
        let phia = self.pot(need, r, b, &mut wa);
        let phib = if fa >= 2 { self.pot(fa, b, r, &mut wbl) } else { T };
        let mut maxa = 0;
        let mut maxb = 0;
        let mut t = free;
        while t != 0 {
            let e = t.trailing_zeros() as usize;
            t &= t - 1;
            maxa = maxa.max(wa[e]);
            maxb = maxb.max(wbl[e]);
        }
        if alice {
            if phia + maxa < T {
                return 0; // Bob can block every clique of the size Alice needs
            }
            if phib < T {
                return 1; // Alice can block every clique of the size Bob needs
            }
        } else {
            if phia < T {
                return 0;
            }
            if phib + maxb < T {
                return 1;
            }
        }
        let mut lab = [0u8; 9];
        let (cr, cb) = canon(g.n, r, b, &mut lab);
        let key = g.code3(cr, cb);
        if let Some(v) = self.tt.probe(key) {
            return v as i8;
        }
        let n0 = self.nodes;
        let mut mv = [(0u64, 0u8); MAXE];
        let mut nm = 0;
        let mut t = free;
        while t != 0 {
            let e = t.trailing_zeros() as usize;
            t &= t - 1;
            let item = (wa[e] + wbl[e], e as u8);
            let mut p = nm;
            while p > 0 && mv[p - 1].0 < item.0 {
                mv[p] = mv[p - 1];
                p -= 1;
            }
            mv[p] = item;
            nm += 1;
        }
        let mut res = !alice;
        for &(_, e) in &mv[..nm] {
            let bit = 1u64 << e;
            let v = if alice { self.search(r | bit, b) } else { self.search(r, b | bit) };
            if v < 0 {
                return -1;
            }
            if (v == 1) == alice {
                res = alice;
                break;
            }
        }
        let sub = self.nodes - n0 + 1;
        self.tt.store(key, res, ((64 - sub.leading_zeros()) / 3) as u64);
        res as i8
    }
}
