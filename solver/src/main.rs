mod big;
mod brute;
mod canon;
mod combo;
mod full;
mod geom;
mod mb;
mod pn;
mod race;
mod run;
mod tt;

use brute::Brute;
use full::FullSearch;
use geom::{eidx, Geom};
use mb::{MbSearch, MbState};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use tt::TT;

static STOP: AtomicBool = AtomicBool::new(false);

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

fn decode(mut c: u64, m: usize) -> (u64, u64) {
    let (mut r, mut b) = (0u64, 0u64);
    for e in 0..m {
        match c % 3 {
            1 => r |= 1 << e,
            2 => b |= 1 << e,
            _ => {}
        }
        c /= 3;
    }
    (r, b)
}

fn stop_after(secs: u64) {
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(secs));
        STOP.store(true, Ordering::Relaxed);
    });
}

fn selftest_canon(n: usize, count: u64, seed: u64) {
    let g = Geom::new(n);
    let mut rng = Rng(seed);
    let mut bad = 0u64;
    for _ in 0..count {
        let (pr, pb) = (rng.below(5), rng.below(5));
        let (mut r, mut b) = (0u64, 0u64);
        for e in 0..g.m {
            let x = rng.below(10);
            if x < pr {
                r |= 1 << e;
            } else if x < pr + pb {
                b |= 1 << e;
            }
        }
        let mut p: Vec<usize> = (0..n).collect();
        for i in (1..n).rev() {
            p.swap(i, rng.below(i as u64 + 1) as usize);
        }
        let (mut r2, mut b2) = (0u64, 0u64);
        for e in 0..g.m {
            let (i, j) = g.ends[e];
            let f = eidx(p[i as usize], p[j as usize]);
            r2 |= (r >> e & 1) << f;
            b2 |= (b >> e & 1) << f;
        }
        let mut l1 = [0u8; 9];
        let mut l2 = [0u8; 9];
        let c1 = canon(n, r, b, &mut l1);
        let c2 = canon(n, r2, b2, &mut l2);
        let mut ok = c1 == c2;
        // the canonical form must be an honest relabelling of the input
        for e in 0..g.m {
            let (i, j) = g.ends[e];
            let f = eidx(l1[i as usize] as usize, l1[j as usize] as usize);
            ok &= (c1.0 >> e & 1) == (r >> f & 1) && (c1.1 >> e & 1) == (b >> f & 1);
        }
        if !ok {
            bad += 1;
        }
    }
    println!("selftest-canon n={n} positions={count} failures={bad}");
}
use canon::canon;

fn run_full(n: usize, bits: u32, secs: u64) {
    let g = Geom::new(n);
    let tt = TT::new(bits);
    stop_after(secs);
    let t0 = Instant::now();
    let mut s = FullSearch::new(&g, &tt, &STOP);
    let v = s.search(0, 0);
    let who = match v {
        1 => "ALICE wins",
        0 => "BOB wins",
        _ => "undecided (stopped)",
    };
    println!("full n={n}: {who}  nodes={} time={:.2}s table_fill={:.3}", s.nodes, t0.elapsed().as_secs_f64(), tt.fill());
}

fn run_mb(n: usize, bits: u32, secs: u64, dom: bool) {
    let g = Geom::new(n);
    let tt = TT::new(bits);
    stop_after(secs);
    let t0 = Instant::now();
    let mut s = MbSearch::new(&g, &tt, &STOP);
    s.use_dom = dom;
    let v = s.solve_pos(&MbState::new(&g), true);
    let who = match v {
        1 => "ALICE gets a red 4-clique",
        0 => "BOB stops every red 4-clique",
        _ => "undecided (stopped)",
    };
    println!("shortcut n={n}: {who}  nodes={} time={:.2}s table_fill={:.3}", s.nodes, t0.elapsed().as_secs_f64(), tt.fill());
}

fn test_mb_brute(n: usize) {
    assert!(n <= 6, "exhaustive test only for n <= 6");
    let g = Geom::new(n);
    let tt = TT::new(22);
    let br = Brute::new(n);
    let total = 3u64.pow(g.m as u32);
    let mut memo = vec![0u8; 2 * total as usize];
    let mut s = MbSearch::new(&g, &tt, &STOP);
    let t0 = Instant::now();
    let (mut bad, mut mw) = (0u64, 0u64);
    for code in 0..total {
        let (r, b) = decode(code, g.m);
        for maker in [true, false] {
            let bv = brute::mb_val(&br, &mut memo, r, b, code, maker);
            let sv = s.solve_pos(&MbState::from_masks(&g, r, b), maker);
            mw += bv as u64;
            if (sv == 1) != bv || sv < 0 {
                bad += 1;
                if bad <= 5 {
                    println!("MISMATCH r={r:#x} b={b:#x} maker={maker} brute={bv} solver={sv}");
                }
            }
        }
    }
    println!("test-mb-brute n={n}: positions={} (alice-wins {mw}) mismatches={bad} time={:.1}s", 2 * total, t0.elapsed().as_secs_f64());
}

fn test_full_brute(n: usize) {
    assert!(n <= 6, "exhaustive test only for n <= 6");
    let g = Geom::new(n);
    let tt = TT::new(22);
    let br = Brute::new(n);
    let total = 3u64.pow(g.m as u32);
    let mut memo = vec![0u8; total as usize];
    let mut s = FullSearch::new(&g, &tt, &STOP);
    let t0 = Instant::now();
    let (mut bad, mut cnt, mut aw) = (0u64, 0u64, 0u64);
    for code in 0..total {
        let (r, b) = decode(code, g.m);
        let (pr, pb) = (r.count_ones(), b.count_ones());
        if pr != pb && pr != pb + 1 {
            continue;
        }
        cnt += 1;
        let bv = brute::full_val(&br, &mut memo, r, b, code);
        let sv = s.search(r, b);
        aw += bv as u64;
        if (sv == 1) != bv || sv < 0 {
            bad += 1;
            if bad <= 5 {
                println!("MISMATCH r={r:#x} b={b:#x} brute={bv} solver={sv}");
            }
        }
    }
    println!("test-full-brute n={n}: positions={cnt} (alice-wins {aw}) mismatches={bad} time={:.1}s", t0.elapsed().as_secs_f64());
}

/// Random late positions on a bigger board, checked against brute force.
fn test_random(n: usize, count: u64, seed: u64, full: bool) {
    let g = Geom::new(n);
    let tt = TT::new(22);
    let br = Brute::new(n);
    let mut rng = Rng(seed);
    let t0 = Instant::now();
    let (mut bad, mut aw, mut checked) = (0u64, 0u64, 0u64);
    for _ in 0..count {
        let nfree = 6 + rng.below(7) as usize;
        let mut edges: Vec<usize> = (0..g.m).collect();
        for i in (1..g.m).rev() {
            edges.swap(i, rng.below(i as u64 + 1) as usize);
        }
        let col = g.m - nfree.min(g.m);
        let nred = if full { (col + 1) / 2 } else { (col as u64 * (3 + rng.below(5)) / 10) as usize };
        let (mut r, mut b) = (0u64, 0u64);
        for (i, &e) in edges[..col].iter().enumerate() {
            if i < nred {
                r |= 1 << e;
            } else {
                b |= 1 << e;
            }
        }
        let mut memo: HashMap<u64, u8> = HashMap::new();
        let code = br.code(r, b);
        if full {
            let bv = brute::full_val(&br, &mut memo, r, b, code);
            let sv = FullSearch::new(&g, &tt, &STOP).search(r, b);
            aw += bv as u64;
            checked += 1;
            if (sv == 1) != bv || sv < 0 {
                bad += 1;
                println!("MISMATCH r={r:#x} b={b:#x} brute={bv} solver={sv}");
            }
        } else {
            for maker in [true, false] {
                let bv = brute::mb_val(&br, &mut memo, r, b, code, maker);
                let sv = MbSearch::new(&g, &tt, &STOP).solve_pos(&MbState::from_masks(&g, r, b), maker);
                aw += bv as u64;
                checked += 1;
                if (sv == 1) != bv || sv < 0 {
                    bad += 1;
                    println!("MISMATCH r={r:#x} b={b:#x} maker={maker} brute={bv} solver={sv}");
                }
            }
        }
    }
    let name = if full { "test-full-random" } else { "test-mb-random" };
    println!("{name} n={n}: positions={checked} (alice-wins {aw}) mismatches={bad} time={:.1}s", t0.elapsed().as_secs_f64());
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let cmd = a.get(1).map(|s| s.as_str()).unwrap_or("");
    let num = |i: usize, d: u64| -> u64 { a.get(i).and_then(|s| s.parse().ok()).unwrap_or(d) };
    match cmd {
        "selftest-canon" => selftest_canon(num(2, 9) as usize, num(3, 100000), num(4, 1)),
        "full" => run_full(num(2, 8) as usize, num(3, 24) as u32, num(4, 540)),
        "mb" => run_mb(num(2, 8) as usize, num(3, 24) as u32, num(4, 540), num(5, 1) != 0),
        "run" => run::run(
            a.get(2).map(|s| s.as_str()).unwrap_or("mb"),
            num(3, 9) as usize,
            num(4, 24) as u32,
            a.get(5).and_then(|s| s.parse().ok()).unwrap_or(600.0),
            std::path::Path::new(a.get(6).map(|s| s.as_str()).unwrap_or("run")),
        ),
        "cert" => run::cert(
            num(2, 9) as usize,
            num(3, 24) as u32,
            std::path::Path::new(a.get(4).map(|s| s.as_str()).unwrap_or("run")),
            std::path::Path::new(a.get(5).map(|s| s.as_str()).unwrap_or("strategy.txt")),
        ),
        "mb2" => big::mb2(num(2, 10) as usize, num(3, 24) as u32, num(4, 540), num(5, 1) != 0),
        "race" => race::race(num(2, 10) as usize, num(3, 24) as u32, num(4, 540), [num(5, 1) as u32, num(6, 1) as u32, num(7, 1) as u32, num(8, 1) as u32], num(9, 0)),
        "race-pn" => pn::race_pn(
            num(2, 10) as usize,
            std::path::Path::new(a.get(3).map(|s| s.as_str()).unwrap_or("run-pn")),
            num(4, 24) as u32,
            num(5, 7) as usize,
            num(6, 200000),
            a.get(7).and_then(|s| s.parse::<f64>().ok()).unwrap_or(0.1),
            num(8, 20000),
            num(9, 20000),
            [num(10, 2) as u32, num(11, 1) as u32, num(12, 1) as u32, num(13, 2) as u32],
            num(14, 600),
            num(15, num(4, 24)) as u32,
            0,
        ),
        "build-pn" => pn::race_pn(
            num(2, 10) as usize,
            std::path::Path::new(a.get(3).map(|s| s.as_str()).unwrap_or("run-build")),
            10,
            num(5, 7) as usize,
            num(6, 200000),
            a.get(7).and_then(|s| s.parse::<f64>().ok()).unwrap_or(0.1),
            0,
            0,
            [1, 1, 1, 1],
            num(8, 600),
            num(4, 24) as u32,
            1,
        ),
        "build-cert" => pn::build_cert(
            num(2, 10) as usize,
            std::path::Path::new(a.get(3).map(|s| s.as_str()).unwrap_or("run-build")),
            a.get(4).filter(|s| s.as_str() != "-").map(|s| std::path::Path::new(s.as_str())),
            num(5, 26) as u32,
            num(6, 1) != 0,
            num(7, 540),
        ),
        "build-eval" => pn::build_eval(num(2, 10) as usize, a.get(3).map(|s| s.as_str()).unwrap_or(""), num(4, 24) as u32),
        // combo-cert <n> <run dir> <out file>
        "combo-cert" => pn::combo_cert(num(2, 10) as usize, std::path::Path::new(a.get(3).map(|s| s.as_str()).unwrap_or("run-combo")), std::path::Path::new(a.get(4).map(|s| s.as_str()).unwrap_or("skeleton.txt"))),
        // combo-leaves <n> <run dir> <threads> <budget> <bits> <seconds> [nodom4 0/1] [step]
        "combo-leaves" => pn::combo_leaves(
            num(2, 10) as usize,
            std::path::Path::new(a.get(3).map(|s| s.as_str()).unwrap_or("run-combo")),
            num(4, 7) as usize,
            num(5, 200000),
            num(6, 22) as u32,
            num(7, 300),
            num(8, 0) != 0,
            num(9, 1) as usize,
        ),
        "pn-stat" => pn::pn_stat(num(2, 10) as usize, std::path::Path::new(a.get(3).map(|s| s.as_str()).unwrap_or("run-pn"))),
        // combo-test <n> <count> <seed> <maxfree> [keep: use only 1 in <keep> of the positions the rules decide at once]
        "combo-test" => combo::combo_test(num(2, 6) as usize, num(3, 500), num(4, 1), num(5, 12) as usize, num(6, 1)),
        // combo <n> <prebits> <postbits> <secs>
        "combo" => combo::combo(num(2, 6) as usize, num(3, 20) as u32, num(4, 20) as u32, num(5, 60)),
        // combo-pn <n> <dir> <prebits> <threads> <budget> <hours> [postbits wA4 wA5 wB4 wB5 save_secs]
        "combo-pn" => pn::race_pn(
            num(2, 10) as usize,
            std::path::Path::new(a.get(3).map(|s| s.as_str()).unwrap_or("run-combo")),
            num(8, 24) as u32,
            num(5, 7) as usize,
            num(6, 200000),
            a.get(7).and_then(|s| s.parse::<f64>().ok()).unwrap_or(0.1),
            0,
            0,
            [num(9, 1) as u32, num(10, 1) as u32, num(11, 1) as u32, num(12, 1) as u32],
            num(13, 600),
            num(4, 24) as u32,
            2,
        ),
        "pn-test" => pn::pn_test(num(2, 6) as usize, num(3, 500), num(4, 1), num(5, 12) as usize, num(6, 4), num(7, 2) as usize, num(8, 0) as u8),
        "race-test" => race::race_test(num(2, 6) as usize, num(3, 1000), num(4, 1), num(5, 12) as usize),
        "selftest-canon2" => big::selftest_canon(num(2, 10) as usize, num(3, 100000), num(4, 1)),
        "test-mb-brute" => test_mb_brute(num(2, 5) as usize),
        "test-full-brute" => test_full_brute(num(2, 5) as usize),
        "test-mb-random" => test_random(num(2, 9) as usize, num(3, 1000), num(4, 1), false),
        "test-full-random" => test_random(num(2, 9) as usize, num(3, 1000), num(4, 1), true),
        _ => eprintln!("commands: run mb|full n ttbits save_every_secs dir | cert n ttbits dir outfile | selftest-canon n count seed | full n ttbits secs | mb n ttbits secs dom | test-mb-brute n | test-full-brute n | test-mb-random n count seed | test-full-random n count seed"),
    }
}
