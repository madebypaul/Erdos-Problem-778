//! Long runs: regular saves, automatic resume, a one-line status file. And the writer of
//! Bob's strategy file for the shortcut game.

use crate::canon::canon;
use crate::full::FullSearch;
use crate::geom::Geom;
use crate::mb::{MbSearch, MbState};
use crate::tt::{PROGRESS, TT};
use std::collections::{HashMap, HashSet};
use std::io::Write;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

fn utc_now() -> String {
    let t = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) as i64;
    let (days, s) = (t.div_euclid(86400), t.rem_euclid(86400));
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + (m <= 2) as i64;
    format!("{y:04}-{m:02}-{d:02} {:02}:{:02}:{:02} UTC", s / 3600, s % 3600 / 60, s % 60)
}

fn write_atomic(path: &Path, text: &str) {
    let tmp = path.with_extension("tmp");
    if std::fs::write(&tmp, text).is_ok() {
        let _ = std::fs::rename(&tmp, path);
    }
}

fn tag(game: &str, n: usize) -> u64 {
    (((game == "full") as u64) << 8) | n as u64
}

fn load_save(tt: &TT, ck: &Path, t: u64) -> u64 {
    if !ck.exists() {
        return 0;
    }
    match tt.load(ck, t) {
        Ok(c) => {
            println!("resumed: loaded {c} solved positions from {}", ck.display());
            c
        }
        Err(e) => {
            println!("save file {} not usable ({e}); starting from scratch", ck.display());
            0
        }
    }
}

/// run <mb|full> <n> <ttbits> <save_every_secs> <dir>
pub fn run(game: &str, n: usize, bits: u32, save_secs: f64, dir: &Path) {
    assert!(game == "mb" || game == "full", "game must be mb or full");
    std::fs::create_dir_all(dir).expect("cannot create run folder");
    let g = Geom::new(n);
    let tt = TT::new(bits);
    let ck = dir.join(format!("checkpoint-{game}-{n}.bin"));
    let t = tag(game, n);
    let resumed = load_save(&tt, &ck, t);
    let saved = AtomicU64::new(resumed);
    let done = AtomicBool::new(false);
    let never = AtomicBool::new(false);
    let t0 = Instant::now();
    let status_secs = save_secs.min(120.0);
    let label = if game == "mb" { "shortcut" } else { "full" };
    let status = |state: &str, last: &str| {
        let line = format!(
            "{} | game={label} n={n} | {state} | this_session={:.0}s positions_looked_at={} | saved_positions={} last_save={last}\n",
            utc_now(),
            t0.elapsed().as_secs_f64(),
            PROGRESS.load(Ordering::Relaxed),
            saved.load(Ordering::Relaxed)
        );
        write_atomic(&dir.join("status.txt"), &line);
    };
    let (v, nodes) = std::thread::scope(|sc| {
        sc.spawn(|| {
            let mut last_save = Instant::now();
            let mut last_status: Option<Instant> = None;
            let mut stamp = String::from(if resumed > 0 { "(resumed from file)" } else { "(none yet)" });
            while !done.load(Ordering::Relaxed) {
                if last_save.elapsed().as_secs_f64() >= save_secs {
                    match tt.dump(&ck, t) {
                        Ok(c) => {
                            saved.store(c, Ordering::Relaxed);
                            stamp = utc_now();
                        }
                        Err(e) => eprintln!("save failed: {e}"),
                    }
                    last_save = Instant::now();
                    last_status = None;
                }
                if last_status.map_or(true, |x| x.elapsed().as_secs_f64() >= status_secs) {
                    status("state=running", &stamp);
                    last_status = Some(Instant::now());
                }
                std::thread::sleep(Duration::from_millis(20));
            }
        });
        let r = if game == "mb" {
            let mut s = MbSearch::new(&g, &tt, &never);
            (s.solve_pos(&MbState::new(&g), true), s.nodes)
        } else {
            let mut s = FullSearch::new(&g, &tt, &never);
            (s.search(0, 0), s.nodes)
        };
        done.store(true, Ordering::Relaxed);
        r
    });
    PROGRESS.store(nodes, Ordering::Relaxed);
    match tt.dump(&ck, t) {
        Ok(c) => saved.store(c, Ordering::Relaxed),
        Err(e) => eprintln!("final save failed: {e}"),
    }
    let who = match (game, v) {
        ("mb", 1) => "ALICE gets a red 4-clique",
        ("mb", 0) => "BOB stops every red 4-clique",
        (_, 1) => "ALICE wins",
        (_, 0) => "BOB wins",
        _ => "undecided",
    };
    let line = format!("{label} n={n}: {who}");
    status(&format!("state=finished result=\"{who}\""), &utc_now());
    write_atomic(&dir.join(format!("result-{game}-{n}.txt")), &format!("{line}\n"));
    println!(
        "{line}  positions_looked_at_this_session={nodes} loaded_at_start={resumed} saved={} time={:.2}s",
        saved.load(Ordering::Relaxed),
        t0.elapsed().as_secs_f64()
    );
}

fn digits(g: &Geom, r: u64, b: u64) -> String {
    (0..g.m).map(|e| if r >> e & 1 != 0 { '1' } else if b >> e & 1 != 0 { '2' } else { '0' }).collect()
}

/// cert <n> <ttbits> <dir> <outfile>: write Bob's reply for every position he can be put in
/// (shortcut game), following EVERY move Alice could make. Positions where the danger score
/// is already below 1 need no entry: there Bob wins by the danger-score rule.
pub fn cert(n: usize, bits: u32, dir: &Path, out: &Path) {
    let g = Geom::new(n);
    let tt = TT::new(bits);
    load_save(&tt, &dir.join(format!("checkpoint-mb-{n}.bin")), tag("mb", n));
    let never = AtomicBool::new(false);
    let mut s = MbSearch::new(&g, &tt, &never);
    let t0 = Instant::now();
    if s.solve_pos(&MbState::new(&g), true) != 0 {
        println!("cert n={n}: Bob does NOT stop every red 4-clique, so there is no Bob strategy to write");
        return;
    }
    let mut entries: HashMap<u64, (u64, u64, u8)> = HashMap::new();
    let mut seen: HashSet<u64> = HashSet::new();
    let mut stack = vec![(MbState::new(&g), 0u32)];
    seen.insert(0);
    let (mut leaves, mut forced, mut maxdepth) = (0u64, 0u64, 0u32);
    let mut lab = [0u8; 9];
    while let Some((st, depth)) = stack.pop() {
        maxdepth = maxdepth.max(depth);
        let mut t = st.live_edges & !st.red;
        while t != 0 {
            let a = t.trailing_zeros() as usize;
            t &= t - 1;
            let mut q = st.clone();
            q.play_red(&g, a);
            assert!(!q.won, "Alice completed a red 4-clique: solver inconsistent");
            if q.phi < 64 {
                leaves += 1;
                continue;
            }
            let (cr, cb) = canon(n, q.red & q.live_edges, g.all & !q.live_edges, &mut lab);
            let kq = g.code3(cr, cb);
            if entries.contains_key(&kq) {
                continue;
            }
            let qc = MbState::from_masks(&g, cr, cb);
            let fl = qc.live_edges & !qc.red;
            let mut cand: Vec<usize> = Vec::new();
            if qc.n5 > 0 {
                for k in 0..g.nk4 {
                    if qc.rc[k] == 5 && qc.is_alive(k) {
                        let f = (g.k4_mask[k] & !qc.red).trailing_zeros() as usize;
                        if !cand.contains(&f) {
                            cand.push(f);
                        }
                    }
                }
                assert!(cand.len() == 1, "two threats at once: solver inconsistent");
                forced += 1;
            } else {
                let mut u = fl;
                while u != 0 {
                    cand.push(u.trailing_zeros() as usize);
                    u &= u - 1;
                }
                cand.sort_by_key(|&e| (std::cmp::Reverse(qc.w[e]), e));
            }
            let mut chosen = None;
            for &b in &cand {
                let mut c = qc.clone();
                c.play_blue(&g, b);
                if s.search(&c, true) == 0 {
                    chosen = Some((b, c));
                    break;
                }
            }
            let (b, c) = chosen.expect("no winning reply for Bob: solver inconsistent");
            entries.insert(kq, (cr, cb, b as u8));
            let (r2, b2) = canon(n, c.red & c.live_edges, g.all & !c.live_edges, &mut lab);
            if seen.insert(g.code3(r2, b2)) {
                stack.push((MbState::from_masks(&g, r2, b2), depth + 1));
            }
        }
    }
    let mut lines: Vec<String> = entries.values().map(|&(r, b, m)| format!("{} {}", digits(&g, r, b), m)).collect();
    lines.sort();
    let mut f = std::io::BufWriter::new(std::fs::File::create(out).expect("cannot create strategy file"));
    writeln!(f, "# Bob's strategy, shortcut game (Alice must never complete a red 4-clique), {n} points").unwrap();
    writeln!(f, "# each line: {} digits = colour of line 0,1,2,... (0 free, 1 red, 2 blue), then Bob's reply (a line number)", g.m).unwrap();
    writeln!(f, "# the line joining points i<j (points numbered from 0) has number j*(j-1)/2+i").unwrap();
    writeln!(f, "# positions with danger score below 1 have no entry (Bob wins there by the danger-score rule)").unwrap();
    for l in &lines {
        writeln!(f, "{l}").unwrap();
    }
    f.flush().unwrap();
    println!(
        "cert n={n}: entries={} alice_to_move_positions={} danger_leaves={leaves} forced_replies={forced} max_depth={maxdepth} extra_search={} time={:.1}s -> {}",
        lines.len(),
        seen.len(),
        s.nodes,
        t0.elapsed().as_secs_f64(),
        out.display()
    );
}
