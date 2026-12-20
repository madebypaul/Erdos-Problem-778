//! Canonical form of a red/blue-coloured board under relabelling of the points.
//! Two positions get the same canonical form if and only if one is a relabelling of the other.
//! (Soundness of the solver only needs the "only if" direction: the canonical form is always
//! an honest relabelling of the input, which `selftest canon` checks.)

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
    rr: [u16; 9],
    br: [u16; 9],
    order: [u8; 9],
    cstart: [u8; 9],
    cend: [u8; 9],
    used: u16,
    cur: [u8; 9],
    cur_row: [u32; 9],
    best: [u8; 9],
    best_row: [u32; 9],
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
        let mut tried = [0u8; 9];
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
            let key = (pb << 9) | pr;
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
pub fn canon(n: usize, r: u64, b: u64, lab: &mut [u8; 9]) -> (u64, u64) {
    let mut rr = [0u16; 9];
    let mut br = [0u16; 9];
    let mut e = 0;
    for j in 1..n {
        for i in 0..j {
            if r >> e & 1 != 0 {
                rr[i] |= 1 << j;
                rr[j] |= 1 << i;
            } else if b >> e & 1 != 0 {
                br[i] |= 1 << j;
                br[j] |= 1 << i;
            }
            e += 1;
        }
    }
    // point invariants: (red degree, blue degree), refined by neighbours' invariants
    let mut inv = [0u64; 9];
    for v in 0..n {
        inv[v] = (rr[v].count_ones() as u64) * 16 + br[v].count_ones() as u64;
    }
    for round in 0..3 {
        let mut nx = [0u64; 9];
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
        // stop early when all invariants are distinct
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
    let mut order = [0u8; 9];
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
    let mut cstart = [0u8; 9];
    let mut cend = [0u8; 9];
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
        cur: [0; 9],
        cur_row: [0; 9],
        best: [0; 9],
        best_row: [0; 9],
        commits: 0,
    };
    cs.rec(0, true);
    *lab = cs.best;
    let mut cr = 0u64;
    let mut cb = 0u64;
    for k in 1..n {
        let row = cs.best_row[k] as u64;
        let sh = k * (k - 1) / 2;
        cr |= (row & 511) << sh;
        cb |= (row >> 9) << sh;
    }
    (cr, cb)
}
