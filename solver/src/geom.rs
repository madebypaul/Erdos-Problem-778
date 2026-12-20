//! Board geometry: points 0..n-1, lines (edges) numbered e(i<j) = j(j-1)/2 + i.
//! With this numbering the lines of the n-point board are exactly numbers 0..n(n-1)/2-1,
//! so every board size shares one numbering.

pub const MAXE: usize = 36;
pub const MAXK4: usize = 126;

#[inline]
pub fn eidx(i: usize, j: usize) -> usize {
    if i < j {
        j * (j - 1) / 2 + i
    } else {
        i * (i - 1) / 2 + j
    }
}

pub struct Geom {
    pub n: usize,
    pub m: usize,
    pub all: u64,
    pub ends: [(u8, u8); MAXE],
    pub nk4: usize,
    pub k4_mask: [u64; MAXK4],
    pub k4_edges: [[u8; 6]; MAXK4],
    pub edge_k4: [[u8; 21]; MAXE],
    pub ek_len: usize,
    /// cliques[k] = line-masks of all k-point cliques (k = 2..=n)
    pub cliques: Vec<Vec<u64>>,
    t3: Vec<[u64; 512]>,
}

impl Geom {
    pub fn new(n: usize) -> Geom {
        assert!((2..=9).contains(&n));
        let m = n * (n - 1) / 2;
        let all = (1u64 << m) - 1;
        let mut ends = [(0u8, 0u8); MAXE];
        for j in 1..9 {
            for i in 0..j {
                ends[eidx(i, j)] = (i as u8, j as u8);
            }
        }
        let mut cliques: Vec<Vec<u64>> = vec![Vec::new(); n + 1];
        for s in 0u32..(1 << n) {
            let k = s.count_ones() as usize;
            if k < 2 {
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
            cliques[k].push(mask);
        }
        let mut k4_mask = [0u64; MAXK4];
        let mut k4_edges = [[0u8; 6]; MAXK4];
        let mut edge_k4 = [[0u8; 21]; MAXE];
        let mut ecount = [0usize; MAXE];
        let nk4 = if n >= 4 { cliques[4].len() } else { 0 };
        for k in 0..nk4 {
            let mk = cliques[4][k];
            k4_mask[k] = mk;
            let mut t = mk;
            let mut q = 0;
            while t != 0 {
                let e = t.trailing_zeros() as usize;
                t &= t - 1;
                k4_edges[k][q] = e as u8;
                q += 1;
                edge_k4[e][ecount[e]] = k as u8;
                ecount[e] += 1;
            }
        }
        let ek_len = if n >= 4 { (n - 2) * (n - 3) / 2 } else { 0 };
        let mut t3 = vec![[0u64; 512]; 4];
        let mut p = 1u64;
        let mut pow3 = [0u64; 36];
        for x in pow3.iter_mut() {
            *x = p;
            p *= 3;
        }
        for g in 0..4 {
            for bits in 0..512usize {
                let mut s = 0u64;
                for i in 0..9 {
                    if bits >> i & 1 != 0 {
                        s += pow3[9 * g + i];
                    }
                }
                t3[g][bits] = s;
            }
        }
        Geom { n, m, all, ends, nk4, k4_mask, k4_edges, edge_k4, ek_len, cliques, t3 }
    }

    /// Base-3 code of a position: digit e is 0 (free), 1 (red), 2 (blue). Fits in 58 bits.
    #[inline]
    pub fn code3(&self, r: u64, b: u64) -> u64 {
        let mut s = 0u64;
        for g in 0..4 {
            s += self.t3[g][(r >> (9 * g)) as usize & 511];
            s += 2 * self.t3[g][(b >> (9 * g)) as usize & 511];
        }
        s
    }
}
