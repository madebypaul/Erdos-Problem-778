//! The RACE game: both players want a 4-clique.
//!
//! Rule of the race game: when every line is coloured, Alice wins if there is a red 4-clique
//! and NO blue 4-clique. Otherwise Bob wins.
//!
//! Why it matters: if Alice wins the race game she wins the real clique game (her biggest
//! clique is at least 4, Bob's is at most 3). If Bob wins the race game the real game is
//! still open only through red 5-cliques.
//!
//! Search rules used (each one is argued in the README):
//!   * a blue 4-clique needing one more line, Bob to move  -> Bob wins
//!   * the same with Alice to move -> she must take that line (two such lines -> Bob wins)
//!   * red danger score below 1 with Bob to move -> Bob wins by pure blocking
//!   * a finished red 4-clique -> the rest is the blocking game with colours swapped
//!   * no blue 4-clique possible any more -> the rest is the ordinary blocking game
//!   * lines that can no longer be part of any 4-clique of their own colour are "grey"

use crate::big::{canon, BGeom, BSearch, BState, BIGPROG, MAXN, ME, MK, TT2};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

#[derive(Clone)]
pub struct RState {
    pub red: u64,
    pub blue: u64,
    pub rc: [u8; MK],  // red lines in each 4-clique
    pub bc: [u8; MK],  // blue lines in each 4-clique
    pub wr: [u16; ME], // per line: sum of 2^rc over 4-cliques through it with no blue line
    pub wb: [u16; ME], // per line: sum of 2^bc over 4-cliques through it with no red line
    pub cr: [u8; ME],  // per line: number of 4-cliques through it with no blue line
    pub cb: [u8; ME],  // per line: number of 4-cliques through it with no red line
    pub phir: u32,
    pub phib: u32,
    pub r5: u16,
    pub b5: u16,
    pub red_won: bool,
    pub blue_won: bool,
}

impl RState {
    pub fn new(g: &BGeom) -> RState {
        let mut wr = [0u16; ME];
        let mut cr = [0u8; ME];
        for e in 0..g.m {
            wr[e] = g.ek_len as u16;
            cr[e] = g.ek_len as u8;
        }
        RState {
            red: 0,
            blue: 0,
            rc: [0; MK],
            bc: [0; MK],
            wr,
            wb: wr,
            cr,
            cb: cr,
            phir: g.nk4 as u32,
            phib: g.nk4 as u32,
            r5: 0,
            b5: 0,
            red_won: false,
            blue_won: false,
        }
    }

    pub fn play_red(&mut self, g: &BGeom, e: usize) {
        self.red |= 1 << e;
        for &k in &g.edge_k4[e][..g.ek_len] {
            let k = k as usize;
            let r = self.rc[k];
            let b = self.bc[k];
            if b == 0 {
                let w0 = 1u16 << r;
                self.phir += w0 as u32;
                for &x in &g.k4_edges[k] {
                    self.wr[x as usize] += w0;
                }
                match r + 1 {
                    5 => self.r5 += 1,
                    6 => {
                        self.r5 -= 1;
                        self.red_won = true;
                    }
                    _ => {}
                }
            }
            if r == 0 {
                let w0 = 1u16 << b;
                self.phib -= w0 as u32;
                for &x in &g.k4_edges[k] {
                    self.wb[x as usize] -= w0;
                    self.cb[x as usize] -= 1;
                }
                if b == 5 {
                    self.b5 -= 1;
                }
            }
            self.rc[k] = r + 1;
        }
    }

    pub fn play_blue(&mut self, g: &BGeom, e: usize) {
        self.blue |= 1 << e;
        for &k in &g.edge_k4[e][..g.ek_len] {
            let k = k as usize;
            let r = self.rc[k];
            let b = self.bc[k];
            if r == 0 {
                let w0 = 1u16 << b;
                self.phib += w0 as u32;
                for &x in &g.k4_edges[k] {
                    self.wb[x as usize] += w0;
                }
                match b + 1 {
                    5 => self.b5 += 1,
                    6 => {
                        self.b5 -= 1;
                        self.blue_won = true;
                    }
                    _ => {}
                }
            }
            if b == 0 {
                let w0 = 1u16 << r;
                self.phir -= w0 as u32;
                for &x in &g.k4_edges[k] {
                    self.wr[x as usize] -= w0;
                    self.cr[x as usize] -= 1;
                }
                if r == 5 {
                    self.r5 -= 1;
                }
            }
            self.bc[k] = b + 1;
        }
    }
}

impl RState {
    /// The same position seen as a blocking game: red builds, blue only blocks.
    pub fn red_maker(&self, g: &BGeom) -> BState {
        let mut alive = [0u64; 6];
        let mut n4 = 0u16;
        let mut live_edges = 0u64;
        for k in 0..g.nk4 {
            if self.bc[k] == 0 {
                alive[k >> 6] |= 1 << (k & 63);
                n4 += (self.rc[k] == 4) as u16;
            }
        }
        for e in 0..g.m {
            if self.cr[e] > 0 {
                live_edges |= 1 << e;
            }
        }
        BState { red: self.red, blue: self.blue, live_edges, alive, rc: self.rc, w: self.wr, cnt: self.cr, phi: self.phir, n4, n5: self.r5, won: self.red_won }
    }

    /// The same position seen as a blocking game with colours swapped: blue builds.
    pub fn blue_maker(&self, g: &BGeom) -> BState {
        let mut alive = [0u64; 6];
        let mut n4 = 0u16;
        let mut live_edges = 0u64;
        for k in 0..g.nk4 {
            if self.rc[k] == 0 {
                alive[k >> 6] |= 1 << (k & 63);
                n4 += (self.bc[k] == 4) as u16;
            }
        }
        for e in 0..g.m {
            if self.cb[e] > 0 {
                live_edges |= 1 << e;
            }
        }
        BState { red: self.blue, blue: self.red, live_edges, alive, rc: self.bc, w: self.wb, cnt: self.cb, phi: self.phib, n4, n5: self.b5, won: self.blue_won }
    }
}

/// Used by the tests: is the quick conversion the same as replaying the lines one by one?
fn same_bstate(g: &BGeom, a: &BState, b: &BState) -> bool {
    let mut ok = a.red == b.red && a.blue == b.blue && a.live_edges == b.live_edges && a.alive == b.alive && a.phi == b.phi && a.n4 == b.n4 && a.n5 == b.n5 && a.won == b.won;
    for e in 0..g.m {
        ok &= a.w[e] == b.w[e] && a.cnt[e] == b.cnt[e];
    }
    for k in 0..g.nk4 {
        if a.is_alive(k) {
            ok &= a.rc[k] == b.rc[k];
        }
    }
    ok
}

pub static RACEPROG: AtomicU64 = AtomicU64::new(0);

pub struct RSearch<'a> {
    pub g: &'a BGeom,
    pub tt: &'a TT2,
    pub mb: BSearch<'a>,
    pub stop: &'a AtomicBool,
    pub nodes: u64,
    pub mbcalls: u64,
    pub aborted: bool,
    /// move-order weights: [Alice own, Alice block, Bob own, Bob block]
    pub wts: [u32; 4],
    /// position budget for the "can Bob force a blue 4-clique outright?" side check (0 = off)
    pub pre2: u64,
    /// position budget for the "can Bob block every red 4-clique?" side check (0 = no limit)
    pub pre1: u64,
    /// give up (answer "don't know") once race + blocking positions reach this number
    pub budget_end: u64,
    pub cut1: u64,
    pub cut2: u64,
}

impl RState {
    pub fn from_masks(g: &BGeom, red: u64, blue: u64) -> RState {
        let mut s = RState::new(g);
        let mut t = red;
        while t != 0 {
            s.play_red(g, t.trailing_zeros() as usize);
            t &= t - 1;
        }
        let mut t = blue;
        while t != 0 {
            s.play_blue(g, t.trailing_zeros() as usize);
            t &= t - 1;
        }
        s
    }
}

impl<'a> RSearch<'a> {
    pub fn new(g: &'a BGeom, tt: &'a TT2, ttmb: &'a TT2, stop: &'a AtomicBool) -> Self {
        RSearch { g, tt, mb: BSearch::new(g, ttmb, stop), stop, nodes: 0, mbcalls: 0, aborted: false, wts: [1, 1, 1, 1], pre2: 0, pre1: 0, budget_end: u64::MAX, cut1: 0, cut2: 0 }
    }

    /// Table key. A coloured line that is in no 4-clique its own colour could still finish
    /// only blocks, so it is recorded as grey (both marks). An empty line that is in no
    /// 4-clique either colour could still finish is grey too.
    pub fn key(&self, st: &RState, alice: bool) -> (u64, u64) {
        let g = self.g;
        let mut lr = 0u64;
        let mut lb = 0u64;
        for e in 0..g.m {
            if st.cr[e] > 0 {
                lr |= 1 << e;
            }
            if st.cb[e] > 0 {
                lb |= 1 << e;
            }
        }
        let rp = st.red & lr;
        let bp = st.blue & lb;
        let open = g.all & !(st.red | st.blue) & (lr | lb);
        let grey = g.all & !(rp | bp | open);
        let mut lab = [0u8; MAXN];
        let (c1, c2) = canon(g.n, rp | grey, bp | grey, &mut lab);
        (c1 | ((alice as u64) << 55), c2)
    }

    /// The ordinary blocking game with `maker` lines trying for a 4-clique.
    fn blocking(&mut self, bs: &BState, maker_to_move: bool) -> i8 {
        match self.mb_call(bs, maker_to_move, u64::MAX) {
            Some(v) => v,
            None => {
                self.aborted = true;
                -1
            }
        }
    }

    /// A blocking-game question limited to `cap` positions (and to the job budget).
    /// None = ran out; `self.aborted` is set when it was the job budget or a stop request.
    fn mb_call(&mut self, bs: &BState, maker_to_move: bool, cap: u64) -> Option<i8> {
        self.mbcalls += 1;
        let job = self.budget_end.saturating_sub(self.nodes);
        self.mb.limit = job.min(self.mb.nodes.saturating_add(cap));
        let v = self.mb.solve_pos(bs, maker_to_move);
        self.mb.limit = u64::MAX;
        if v >= 0 {
            return Some(v);
        }
        self.mb.aborted = false;
        if self.stop.load(Ordering::Relaxed) || self.nodes.saturating_add(self.mb.nodes) >= self.budget_end {
            self.aborted = true;
        }
        None
    }

    /// The moves worth trying here, best guess first (the same list the search uses).
    pub fn moves(&self, st: &RState, alice: bool) -> Vec<u8> {
        let g = self.g;
        if alice && st.b5 > 0 {
            for k in 0..g.nk4 {
                if st.bc[k] == 5 && st.rc[k] == 0 {
                    return vec![(g.k4_mask[k] & !st.blue).trailing_zeros() as u8];
                }
            }
        }
        let (wo, wx) = if alice { (self.wts[0], self.wts[1]) } else { (self.wts[2], self.wts[3]) };
        let mut mv: Vec<(u32, u8)> = Vec::new();
        let mut t = g.all & !(st.red | st.blue);
        while t != 0 {
            let e = t.trailing_zeros() as usize;
            t &= t - 1;
            if st.cb[e] == 0 && (st.cr[e] == 0 || st.red_won) {
                continue;
            }
            let (own, opp) = if alice { (st.wr[e], st.wb[e]) } else { (st.wb[e], st.wr[e]) };
            mv.push((wo * own as u32 + wx * opp as u32, e as u8));
        }
        mv.sort_by(|a, b| b.0.cmp(&a.0));
        mv.into_iter().map(|m| m.1).collect()
    }

    /// 1 = Alice wins the race game, 0 = Bob wins it, -1 = stopped early.
    pub fn search(&mut self, st: &RState, alice: bool) -> i8 {
        self.nodes += 1;
        if self.nodes.saturating_add(self.mb.nodes) >= self.budget_end {
            self.aborted = true;
        }
        if self.nodes & 0x3ff == 0 {
            RACEPROG.fetch_add(1024, Ordering::Relaxed);
            if self.stop.load(Ordering::Relaxed) {
                self.aborted = true;
            }
        }
        if self.aborted {
            return -1;
        }
        let g = self.g;
        if st.blue_won {
            return 0;
        }
        if st.red_won {
            // Bob is now the builder (blue), Alice the blocker.
            let v = self.blocking(&st.blue_maker(g), !alice);
            return if v < 0 { -1 } else { 1 - v };
        }
        let free = g.all & !(st.red | st.blue);
        if alice {
            if st.b5 > 0 {
                let mut first = usize::MAX;
                for k in 0..g.nk4 {
                    if st.bc[k] == 5 && st.rc[k] == 0 {
                        let f = (g.k4_mask[k] & !st.blue).trailing_zeros() as usize;
                        if first == usize::MAX {
                            first = f;
                        } else if f != first {
                            return 0;
                        }
                    }
                }
                let mut c = st.clone();
                c.play_red(g, first);
                return self.search(&c, false);
            }
            let mut maxw = 0u32;
            let mut t = free;
            while t != 0 {
                maxw = maxw.max(st.wr[t.trailing_zeros() as usize] as u32);
                t &= t - 1;
            }
            if st.phir + maxw < 64 {
                return 0;
            }
        } else {
            if st.b5 > 0 {
                return 0;
            }
            if st.phir < 64 {
                return 0;
            }
        }
        if st.phib == 0 {
            return self.blocking(&st.red_maker(g), alice);
        }
        let (ka, kb) = self.key(st, alice);
        if let Some(v) = self.tt.probe(ka, kb) {
            return v as i8;
        }
        // Side check 1: if Bob can stop every red 4-clique by blocking alone, Bob wins.
        let cap1 = if self.pre1 == 0 { u64::MAX } else { self.pre1 };
        match self.mb_call(&st.red_maker(g), alice, cap1) {
            Some(0) => {
                self.cut1 += 1;
                self.tt.store(ka, kb, false, 1);
                return 0;
            }
            Some(_) => {}
            None => {
                if self.aborted {
                    return -1;
                }
            }
        }
        // Side check 2 (within a budget): if Bob can force a blue 4-clique whatever Alice
        // does, Bob wins. Running out of budget only means "don't know".
        if self.pre2 > 0 {
            match self.mb_call(&st.blue_maker(g), !alice, self.pre2) {
                Some(1) => {
                    self.cut2 += 1;
                    self.tt.store(ka, kb, false, 1);
                    return 0;
                }
                Some(_) => {}
                None => {
                    if self.aborted {
                        return -1;
                    }
                }
            }
        }
        let n0 = self.nodes + self.mb.nodes;
        let (wo, wx) = if alice { (self.wts[0], self.wts[1]) } else { (self.wts[2], self.wts[3]) };
        let mut mv = [(0u32, 0u8); ME];
        let mut nm = 0;
        let mut t = free;
        while t != 0 {
            let e = t.trailing_zeros() as usize;
            t &= t - 1;
            if st.cr[e] == 0 && st.cb[e] == 0 {
                continue;
            }
            let (own, opp) = if alice { (st.wr[e], st.wb[e]) } else { (st.wb[e], st.wr[e]) };
            let item = (wo * own as u32 + wx * opp as u32, e as u8);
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
            let mut c = st.clone();
            if alice {
                c.play_red(g, e as usize);
            } else {
                c.play_blue(g, e as usize);
            }
            let v = self.search(&c, !alice);
            if v < 0 {
                return -1;
            }
            if (v == 1) == alice {
                res = alice;
                break;
            }
        }
        let sub = self.nodes + self.mb.nodes - n0 + 1;
        self.tt.store(ka, kb, res, ((64 - sub.leading_zeros()) / 3) as u64);
        res as i8
    }
}

fn who(v: i8) -> &'static str {
    match v {
        1 => "ALICE wins the race (red 4-clique, no blue 4-clique)",
        0 => "BOB wins the race",
        _ => "undecided (stopped)",
    }
}

/// race <n> <ttbits> <secs> [wA_own wA_block wB_own wB_block]
pub fn race(n: usize, bits: u32, secs: u64, wts: [u32; 4], pre2: u64) {
    let g = BGeom::new(n);
    let tt = TT2::new(bits);
    let ttmb = TT2::new(bits);
    let stop = AtomicBool::new(false);
    let done = AtomicBool::new(false);
    let t0 = std::time::Instant::now();
    let (v, nodes, mbn, mbc) = std::thread::scope(|sc| {
        let (stop, done) = (&stop, &done);
        sc.spawn(move || {
            let mut next = 30;
            while !done.load(Ordering::Relaxed) {
                let el = t0.elapsed().as_secs();
                if el >= secs {
                    stop.store(true, Ordering::Relaxed);
                }
                if el >= next {
                    next += 30;
                    eprintln!("  ..{}s race_positions={} blocking_positions={}", el, RACEPROG.load(Ordering::Relaxed), BIGPROG.load(Ordering::Relaxed));
                }
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
        });
        let mut s = RSearch::new(&g, &tt, &ttmb, stop);
        s.wts = wts;
        s.pre2 = pre2;
        let v = s.search(&RState::new(&g), true);
        done.store(true, Ordering::Relaxed);
        eprintln!("  cuts: bob_blocks_all={} bob_forces_blue={}", s.cut1, s.cut2);
        (v, s.nodes, s.mb.nodes, s.mbcalls)
    });
    println!(
        "race n={n}: {}  race_positions={nodes} blocking_positions={mbn} blocking_calls={mbc} time={:.2}s fill={:.4}/{:.4}",
        who(v),
        t0.elapsed().as_secs_f64(),
        tt.fill(),
        ttmb.fill()
    );
}

// ------------------------------------------------------------------ slow reference solver

pub(crate) fn has_k4(g: &BGeom, m: u64) -> bool {
    (0..g.nk4).any(|k| g.k4_mask[k] & !m == 0)
}

pub(crate) fn brute(g: &BGeom, red: u64, blue: u64, alice: bool, memo: &mut HashMap<(u64, u64, bool), bool>) -> bool {
    let free = g.all & !(red | blue);
    if free == 0 {
        return has_k4(g, red) && !has_k4(g, blue);
    }
    if let Some(&v) = memo.get(&(red, blue, alice)) {
        return v;
    }
    let mut res = !alice;
    let mut t = free;
    while t != 0 {
        let e = t.trailing_zeros();
        t &= t - 1;
        let v = if alice { brute(g, red | 1 << e, blue, false, memo) } else { brute(g, red, blue | 1 << e, true, memo) };
        if v == alice {
            res = alice;
            break;
        }
    }
    memo.insert((red, blue, alice), res);
    res
}

/// race-test <n> <count> <seed> <maxfree>: random positions, fast solver against the slow one.
pub fn race_test(n: usize, count: u64, seed: u64, maxfree: usize) {
    let g = BGeom::new(n);
    let tt = TT2::new(20);
    let ttmb = TT2::new(20);
    let stop = AtomicBool::new(false);
    let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    let mut next = || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x
    };
    let (mut bad, mut awins) = (0u64, 0u64);
    let mut s = RSearch::new(&g, &tt, &ttmb, &stop);
    for it in 0..count {
        let nfree = 1 + (next() as usize) % maxfree.min(g.m);
        let pred = 30 + next() % 50; // percent of coloured lines that are red
        let mut order: Vec<usize> = (0..g.m).collect();
        for i in (1..g.m).rev() {
            let j = (next() % (i as u64 + 1)) as usize;
            order.swap(i, j);
        }
        let mut st = RState::new(&g);
        for &e in &order[nfree..] {
            if next() % 100 < pred {
                st.play_red(&g, e);
            } else {
                st.play_blue(&g, e);
            }
        }
        let alice = next() & 1 == 0;
        s.wts = [1 + (it % 3) as u32, 1, 1, 1 + (it % 2) as u32];
        s.pre2 = if it % 4 == 0 { 0 } else { 2000 };
        if !same_bstate(&g, &st.red_maker(&g), &BState::from_masks(&g, st.red, st.blue)) || !same_bstate(&g, &st.blue_maker(&g), &BState::from_masks(&g, st.blue, st.red)) {
            bad += 1;
            println!("CONVERSION MISMATCH red={:#x} blue={:#x}", st.red, st.blue);
        }
        let fast = s.search(&st, alice);
        let mut memo = HashMap::new();
        let slow = brute(&g, st.red, st.blue, alice, &mut memo);
        if fast != slow as i8 {
            bad += 1;
            if bad <= 5 {
                println!("MISMATCH red={:#x} blue={:#x} alice_to_move={alice} fast={fast} slow={slow}", st.red, st.blue);
            }
        }
        awins += slow as u64;
    }
    println!("race-test n={n} count={count} maxfree={maxfree} alice_wins={awins} mismatches={bad}");
}
