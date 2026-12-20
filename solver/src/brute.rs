//! Plain brute force with no shortcuts at all: play every move to the end of the game.
//! Only used to test the real solvers. It builds its own clique lists and shares no search code.

use std::collections::HashMap;

pub trait Memo {
    fn get(&self, k: u64) -> u8;
    fn set(&mut self, k: u64, v: u8);
}
impl Memo for Vec<u8> {
    fn get(&self, k: u64) -> u8 {
        self[k as usize]
    }
    fn set(&mut self, k: u64, v: u8) {
        self[k as usize] = v;
    }
}
impl Memo for HashMap<u64, u8> {
    fn get(&self, k: u64) -> u8 {
        HashMap::get(self, &k).copied().unwrap_or(0)
    }
    fn set(&mut self, k: u64, v: u8) {
        self.insert(k, v);
    }
}

pub struct Brute {
    pub n: usize,
    pub m: usize,
    pub all: u64,
    pub pow3: [u64; 36],
    k4: Vec<u64>,
}

impl Brute {
    pub fn new(n: usize) -> Brute {
        let id = |i: usize, j: usize| j * (j - 1) / 2 + i; // line between points i < j
        let mut k4 = Vec::new();
        for d in 0..n {
            for c in 0..d {
                for b in 0..c {
                    for a in 0..b {
                        k4.push(
                            1u64 << id(a, b) | 1 << id(a, c) | 1 << id(a, d) | 1 << id(b, c) | 1 << id(b, d) | 1 << id(c, d),
                        );
                    }
                }
            }
        }
        let mut pow3 = [1u64; 36];
        for i in 1..36 {
            pow3[i] = pow3[i - 1] * 3;
        }
        let m = n * (n - 1) / 2;
        Brute { n, m, all: (1u64 << m) - 1, pow3, k4 }
    }

    pub fn code(&self, r: u64, b: u64) -> u64 {
        let mut s = 0;
        for e in 0..self.m {
            if r >> e & 1 != 0 {
                s += self.pow3[e];
            } else if b >> e & 1 != 0 {
                s += 2 * self.pow3[e];
            }
        }
        s
    }

    /// Biggest set of points with every pair joined by a line of x.
    pub fn omega(&self, x: u64) -> u32 {
        let mut best = 1;
        for s in 1u32..(1 << self.n) {
            let k = s.count_ones();
            if k <= best {
                continue;
            }
            let mut ok = true;
            'p: for j in 1..self.n {
                if s >> j & 1 == 0 {
                    continue;
                }
                for i in 0..j {
                    if s >> i & 1 != 0 && x >> (j * (j - 1) / 2 + i) & 1 == 0 {
                        ok = false;
                        break 'p;
                    }
                }
            }
            if ok {
                best = k;
            }
        }
        best
    }
}

/// Shortcut game, plain minimax: does Alice get a red 4-clique?
pub fn mb_val<M: Memo>(br: &Brute, memo: &mut M, r: u64, b: u64, code: u64, maker: bool) -> bool {
    let key = code * 2 + maker as u64;
    let c = memo.get(key);
    if c != 0 {
        return c == 2;
    }
    let v = if br.k4.iter().any(|&k| k & r == k) {
        true
    } else {
        let mut free = br.all & !(r | b);
        // board full and no red 4-clique: Bob has stopped her, whoever's turn it is
        let mut v = if free == 0 { false } else { !maker };
        while free != 0 {
            let e = free.trailing_zeros() as usize;
            free &= free - 1;
            let x = if maker {
                mb_val(br, memo, r | 1 << e, b, code + br.pow3[e], false)
            } else {
                mb_val(br, memo, r, b | 1 << e, code + 2 * br.pow3[e], true)
            };
            if x == maker {
                v = maker;
                break;
            }
        }
        v
    };
    memo.set(key, if v { 2 } else { 1 });
    v
}

/// Real game, plain minimax to a full board: does Alice win?
pub fn full_val<M: Memo>(br: &Brute, memo: &mut M, r: u64, b: u64, code: u64) -> bool {
    let c = memo.get(code);
    if c != 0 {
        return c == 2;
    }
    let mut free = br.all & !(r | b);
    let alice = r.count_ones() == b.count_ones();
    let v = if free == 0 {
        br.omega(r) > br.omega(b)
    } else {
        let mut v = !alice;
        while free != 0 {
            let e = free.trailing_zeros() as usize;
            free &= free - 1;
            let x = if alice {
                full_val(br, memo, r | 1 << e, b, code + br.pow3[e])
            } else {
                full_val(br, memo, r, b | 1 << e, code + 2 * br.pow3[e])
            };
            if x == alice {
                v = alice;
                break;
            }
        }
        v
    };
    memo.set(code, if v { 2 } else { 1 });
    v
}
