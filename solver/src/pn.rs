//! Proof-number search over the race game, done as many small jobs.
//!
//! The plain race solver (race.rs) can sink all its time into one unlucky branch. This layer
//! keeps an explicit tree of positions in memory. Each job takes one open position, gives the
//! race solver a small budget on it, and either records the answer or splits the position into
//! its child positions. Two numbers per position say how much work is still needed to show
//! "Alice wins" (pn) or "Bob wins" (dn); jobs always go where those numbers say the proof is
//! cheapest. Several workers run jobs at once.
//!
//! Every answer stored in the tree is exact (it comes from a finished search or from the
//! answers of the child positions), so budgets, move-ordering weights and thread counts only
//! change speed, never the result. That also makes it safe to stop, change them, and resume.

use crate::big::{canon, eidx, BGeom, BSearch, BState, MAXN, TT2};
use crate::combo::{brute_combo, CGeom, CSearch, CState};
use crate::race::{brute, has_k4, RSearch, RState};
use std::collections::{HashMap, HashSet};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Condvar, Mutex};
use std::time::{Duration, Instant};

const INF: u32 = 1_000_000_000;
const NEW: u8 = 0;
const BUSY: u8 = 1;
const INNER: u8 = 2;
const DONE: u8 = 3;
const MAGIC: &[u8; 8] = b"CLQPN001";
const ENDMARK: &[u8; 8] = b"CLQPNEND";

struct Node {
    red: u64,
    blue: u64,
    ka: u64,
    kb: u64,
    pn: u32,
    dn: u32,
    alice: bool,
    state: u8,
    /// some not-yet-started open position sits at or below this one
    avail: bool,
    kids: Vec<u32>,
    parents: Vec<u32>,
}

pub struct Tree {
    n: usize,
    nodes: Vec<Node>,
    map: HashMap<(u64, u64), u32>,
    jobs: u64,
    solved_jobs: u64,
    open: u64,
    busy: u64,
    /// seconds of search already spent in earlier sessions
    prev_secs: u64,
}

fn sat(a: u32, b: u32) -> u32 {
    (a as u64 + b as u64).min(INF as u64) as u32
}

impl Tree {
    fn new(n: usize, red: u64, blue: u64, alice: bool, key: (u64, u64)) -> Tree {
        let mut t = Tree { n, nodes: Vec::new(), map: HashMap::new(), jobs: 0, solved_jobs: 0, open: 1, busy: 0, prev_secs: 0 };
        t.nodes.push(Node { red, blue, ka: key.0, kb: key.1, pn: 1, dn: 1, alice, state: NEW, avail: true, kids: Vec::new(), parents: Vec::new() });
        t.map.insert(key, 0);
        t
    }

    fn root_value(&self) -> i8 {
        let r = &self.nodes[0];
        if r.pn == 0 {
            1
        } else if r.dn == 0 {
            0
        } else {
            -1
        }
    }

    /// What pn, dn and avail should be, from the position's own state and its children.
    fn compute(&self, i: usize) -> (u32, u32, bool) {
        let nd = &self.nodes[i];
        match nd.state {
            NEW => (nd.pn, nd.dn, true),
            INNER => {
                let (mut pn, mut dn) = if nd.alice { (INF, 0u32) } else { (0u32, INF) };
                let mut av = false;
                for &k in &nd.kids {
                    let c = &self.nodes[k as usize];
                    if nd.alice {
                        pn = pn.min(c.pn);
                        dn = sat(dn, c.dn);
                    } else {
                        pn = sat(pn, c.pn);
                        dn = dn.min(c.dn);
                    }
                    av |= c.avail;
                }
                (pn, dn, av && pn != 0 && dn != 0)
            }
            _ => (nd.pn, nd.dn, false),
        }
    }

    /// Recompute the ancestors of `start` until nothing changes.
    fn propagate(&mut self, start: u32) {
        let mut stack: Vec<u32> = self.nodes[start as usize].parents.clone();
        while let Some(i) = stack.pop() {
            let (pn, dn, av) = self.compute(i as usize);
            let nd = &mut self.nodes[i as usize];
            if pn != nd.pn || dn != nd.dn || av != nd.avail {
                nd.pn = pn;
                nd.dn = dn;
                nd.avail = av;
                stack.extend_from_slice(&nd.parents);
            }
        }
    }

    /// The open position that the proof numbers say is most worth a job right now.
    fn select(&mut self) -> Option<u32> {
        if !self.nodes[0].avail {
            return None;
        }
        let mut i = 0u32;
        loop {
            let nd = &self.nodes[i as usize];
            if nd.state == NEW {
                break;
            }
            let mut best = u32::MAX;
            let mut bv = u32::MAX;
            for &k in &nd.kids {
                let c = &self.nodes[k as usize];
                if !c.avail {
                    continue;
                }
                let v = if nd.alice { c.pn } else { c.dn };
                if v < bv {
                    bv = v;
                    best = k;
                }
            }
            assert!(best != u32::MAX, "tree bookkeeping broken: no open child");
            i = best;
        }
        let nd = &mut self.nodes[i as usize];
        nd.state = BUSY;
        nd.avail = false;
        self.open -= 1;
        self.busy += 1;
        self.propagate(i);
        Some(i)
    }

    /// A job finished with a definite answer.
    fn finish(&mut self, i: u32, alice_wins: bool) {
        let nd = &mut self.nodes[i as usize];
        nd.state = DONE;
        nd.avail = false;
        if alice_wins {
            nd.pn = 0;
            nd.dn = INF;
        } else {
            nd.pn = INF;
            nd.dn = 0;
        }
        self.busy -= 1;
        self.jobs += 1;
        self.solved_jobs += 1;
        self.propagate(i);
    }

    /// A job was cut short by a stop request: the position goes back to "open".
    fn give_back(&mut self, i: u32) {
        let nd = &mut self.nodes[i as usize];
        nd.state = NEW;
        nd.avail = true;
        self.busy -= 1;
        self.open += 1;
        self.propagate(i);
    }

    /// A job ran out of budget: split the position into its child positions.
    fn expand(&mut self, i: u32, kids: &[(u64, u64, (u64, u64))]) {
        let alice = self.nodes[i as usize].alice;
        let mut list: Vec<u32> = Vec::with_capacity(kids.len());
        for &(red, blue, key) in kids {
            let id = match self.map.get(&key) {
                Some(&id) => id,
                None => {
                    let id = self.nodes.len() as u32;
                    self.nodes.push(Node { red, blue, ka: key.0, kb: key.1, pn: 1, dn: 1, alice: !alice, state: NEW, avail: true, kids: Vec::new(), parents: Vec::new() });
                    self.map.insert(key, id);
                    self.open += 1;
                    id
                }
            };
            if !list.contains(&id) {
                list.push(id);
                self.nodes[id as usize].parents.push(i);
            }
        }
        let nd = &mut self.nodes[i as usize];
        nd.kids = list;
        nd.state = INNER;
        self.busy -= 1;
        self.jobs += 1;
        let (pn, dn, av) = self.compute(i as usize);
        let nd = &mut self.nodes[i as usize];
        nd.pn = pn;
        nd.dn = dn;
        nd.avail = av;
        self.propagate(i);
    }

    // -------------------------------------------------------------- save / load

    fn serialise(&self, elapsed: u64) -> Vec<u8> {
        let mut out: Vec<u8> = Vec::with_capacity(self.nodes.len() * 48 + 64);
        out.extend_from_slice(MAGIC);
        out.extend_from_slice(&(self.n as u32).to_le_bytes());
        out.extend_from_slice(&(self.nodes.len() as u32).to_le_bytes());
        out.extend_from_slice(&elapsed.to_le_bytes());
        out.extend_from_slice(&self.jobs.to_le_bytes());
        out.extend_from_slice(&self.solved_jobs.to_le_bytes());
        for nd in &self.nodes {
            out.extend_from_slice(&nd.red.to_le_bytes());
            out.extend_from_slice(&nd.blue.to_le_bytes());
            out.extend_from_slice(&nd.ka.to_le_bytes());
            out.extend_from_slice(&nd.kb.to_le_bytes());
            out.extend_from_slice(&nd.pn.to_le_bytes());
            out.extend_from_slice(&nd.dn.to_le_bytes());
            let st = if nd.state == BUSY { NEW } else { nd.state };
            out.push((nd.alice as u8) | (st << 1));
            out.extend_from_slice(&(nd.kids.len() as u16).to_le_bytes());
            for &k in &nd.kids {
                out.extend_from_slice(&k.to_le_bytes());
            }
        }
        out.extend_from_slice(ENDMARK);
        out
    }

    fn load(path: &Path, n: usize) -> Result<Tree, String> {
        let buf = std::fs::read(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
        Tree::parse(&buf, n, &path.display().to_string())
    }

    fn parse(buf: &[u8], n: usize, name: &str) -> Result<Tree, String> {
        let bad = |what: &str| format!("{name} is damaged ({what})");
        if buf.len() < 48 || &buf[..8] != MAGIC || &buf[buf.len() - 8..] != ENDMARK {
            return Err(bad("wrong start or end marker"));
        }
        let u32at = |p: usize| u32::from_le_bytes(buf[p..p + 4].try_into().unwrap());
        let u64at = |p: usize| u64::from_le_bytes(buf[p..p + 8].try_into().unwrap());
        if u32at(8) as usize != n {
            return Err(format!("{name} is for {} points, not {n}", u32at(8)));
        }
        let count = u32at(12) as usize;
        let mut t = Tree { n, nodes: Vec::with_capacity(count), map: HashMap::with_capacity(count), jobs: u64at(24), solved_jobs: u64at(32), open: 0, busy: 0, prev_secs: u64at(16) };
        let end = buf.len() - 8;
        let mut p = 40;
        for id in 0..count {
            if p + 43 > end {
                return Err(bad("cut short"));
            }
            let fl = buf[p + 40];
            let nk = u16::from_le_bytes(buf[p + 41..p + 43].try_into().unwrap()) as usize;
            let mut nd = Node { red: u64at(p), blue: u64at(p + 8), ka: u64at(p + 16), kb: u64at(p + 24), pn: u32at(p + 32), dn: u32at(p + 36), alice: fl & 1 != 0, state: fl >> 1, avail: false, kids: Vec::with_capacity(nk), parents: Vec::new() };
            p += 43;
            if p + 4 * nk > end || nd.state == BUSY || nd.state > DONE {
                return Err(bad("cut short or bad entry"));
            }
            for j in 0..nk {
                let k = u32at(p + 4 * j);
                if k as usize >= count {
                    return Err(bad("bad child number"));
                }
                nd.kids.push(k);
            }
            p += 4 * nk;
            if nd.state == NEW {
                nd.pn = 1;
                nd.dn = 1;
                t.open += 1;
            }
            t.map.insert((nd.ka, nd.kb), id as u32);
            t.nodes.push(nd);
        }
        if p != end || count == 0 {
            return Err(bad("length does not match"));
        }
        for i in 0..count {
            for j in 0..t.nodes[i].kids.len() {
                let k = t.nodes[i].kids[j] as usize;
                t.nodes[k].parents.push(i as u32);
            }
        }
        // Children always have fewer open lines than their parent, so going through the
        // positions from fewest open lines to most recomputes everything bottom-up.
        let all: u64 = (1u64 << (n * (n - 1) / 2)) - 1;
        let mut order: Vec<u32> = (0..count as u32).collect();
        order.sort_by_key(|&i| (all & !(t.nodes[i as usize].ka | t.nodes[i as usize].kb)).count_ones());
        for &i in &order {
            let (pn, dn, av) = t.compute(i as usize);
            let nd = &mut t.nodes[i as usize];
            nd.pn = pn;
            nd.dn = dn;
            nd.avail = av;
        }
        Ok(t)
    }
}

// ------------------------------------------------------------------ the driver

pub struct PnCfg {
    pub threads: usize,
    pub budget: u64,
    pub pre1: u64,
    pub pre2: u64,
    pub wts: [u32; 4],
    pub secs: u64,
    /// seconds between progress saves
    pub save_secs: u64,
    pub quiet: bool,
    /// 0 = the race game. 1 = the "Bob builds" game: Bob wins if a blue 4-clique appears,
    /// Alice wins if it never does (red 4-cliques do not matter).
    pub mode: u8,
}

/// Table key of a position in the chosen game.
fn node_key(g: &BGeom, s: &RSearch, st: &RState, alice: bool, mode: u8) -> (u64, u64) {
    if mode == 1 {
        s.mb.key(&st.blue_maker(g), !alice)
    } else {
        s.key(st, alice)
    }
}

/// "Bob builds" game: the lines that can still be part of a blue 4-clique.
fn build_moves(g: &BGeom, st: &RState) -> Vec<u8> {
    let mut v = Vec::new();
    if st.blue_won {
        return v;
    }
    let mut t = g.all & !(st.red | st.blue);
    while t != 0 {
        let e = t.trailing_zeros() as usize;
        t &= t - 1;
        if st.cb[e] > 0 {
            v.push(e as u8);
        }
    }
    v
}

/// Slow, obviously-correct solver for the "Bob builds" game (tests only). true = Alice wins.
fn brute_build(g: &BGeom, red: u64, blue: u64, alice: bool, memo: &mut HashMap<(u64, u64, bool), bool>) -> bool {
    let free = g.all & !(red | blue);
    if free == 0 {
        return !has_k4(g, blue);
    }
    if let Some(&v) = memo.get(&(red, blue, alice)) {
        return v;
    }
    let mut res = !alice;
    let mut t = free;
    while t != 0 {
        let e = t.trailing_zeros();
        t &= t - 1;
        let v = if alice { brute_build(g, red | 1 << e, blue, false, memo) } else { brute_build(g, red, blue | 1 << e, true, memo) };
        if v == alice {
            res = alice;
            break;
        }
    }
    memo.insert((red, blue, alice), res);
    res
}

pub struct PnOut {
    pub value: i8,
    pub tree_nodes: usize,
    pub jobs: u64,
    pub solved_jobs: u64,
    pub positions: u64,
    pub secs: u64,
}

fn status_line(t: &Tree, elapsed: u64, positions: u64, state: &str) -> String {
    let r = &t.nodes[0];
    format!(
        "elapsed={}s tree={} open={} running={} jobs={} answered={} positions_this_session={} root_pn={} root_dn={} state={}",
        elapsed,
        t.nodes.len(),
        t.open,
        t.busy,
        t.jobs,
        t.solved_jobs,
        positions,
        r.pn,
        r.dn,
        state
    )
}

fn write_atomic(path: &Path, data: &[u8]) -> std::io::Result<()> {
    let tmp = path.with_extension("tmp");
    {
        let mut f = std::fs::File::create(&tmp)?;
        f.write_all(data)?;
        f.sync_all()?;
    }
    std::fs::rename(&tmp, path)
}

/// Run the search on `tree` until it is decided, the time is up, or a stop is requested.
pub fn run_pn(g: &BGeom, tt: &TT2, ttmb: &TT2, tree: Tree, cfg: &PnCfg, dir: Option<&Path>) -> (PnOut, Tree) {
    let prev = tree.prev_secs;
    let shared = Mutex::new(tree);
    let cv = Condvar::new();
    let stop = AtomicBool::new(false);
    let finished = AtomicBool::new(false);
    let positions = AtomicU64::new(0);
    let t0 = Instant::now();
    // mode 2 (combined game) has its own board bookkeeping; `ttmb` is then the table for
    // positions before Bob's 4-clique and `tt` the table for positions after it.
    let cg: Option<CGeom> = if cfg.mode == 2 { Some(CGeom::new(g.n)) } else { None };
    std::thread::scope(|sc| {
        for _ in 0..cfg.threads.max(1) {
            sc.spawn(|| {
                let mut s = RSearch::new(g, tt, ttmb, &stop);
                s.wts = cfg.wts;
                s.pre1 = cfg.pre1;
                s.pre2 = cfg.pre2;
                let mut cs = cg.as_ref().map(|cg| {
                    let mut c = CSearch::new(cg, ttmb, tt, &stop);
                    c.wts = cfg.wts;
                    c
                });
                loop {
                    let (id, red, blue, alice) = {
                        let mut t = shared.lock().unwrap();
                        loop {
                            if stop.load(Ordering::Relaxed) || finished.load(Ordering::Relaxed) {
                                return;
                            }
                            if t.root_value() >= 0 {
                                finished.store(true, Ordering::Relaxed);
                                cv.notify_all();
                                return;
                            }
                            if let Some(id) = t.select() {
                                let nd = &t.nodes[id as usize];
                                break (id, nd.red, nd.blue, nd.alice);
                            }
                            t = cv.wait_timeout(t, Duration::from_millis(50)).unwrap().0;
                        }
                    };
                    if let Some(cs) = cs.as_mut() {
                        let cst = CState::from_masks(cs.g, red, blue);
                        let before = cs.nodes;
                        cs.limit = before.saturating_add(cfg.budget.max(2));
                        cs.aborted = false;
                        let v = cs.search(&cst, alice);
                        cs.limit = u64::MAX;
                        cs.aborted = false;
                        positions.fetch_add(cs.nodes - before, Ordering::Relaxed);
                        if v >= 0 {
                            shared.lock().unwrap().finish(id, v == 1);
                        } else if stop.load(Ordering::Relaxed) {
                            shared.lock().unwrap().give_back(id);
                        } else {
                            // not answered within the budget: split it into its replies
                            let mv = cs.moves(&cst, alice);
                            let mut kids = Vec::with_capacity(mv.len());
                            for e in mv {
                                let mut c = cst.clone();
                                if alice {
                                    c.play_red(cs.g, e as usize);
                                } else {
                                    c.play_blue(cs.g, e as usize);
                                }
                                kids.push((c.red, c.blue, cs.tree_key(&c, !alice)));
                            }
                            shared.lock().unwrap().expand(id, &kids);
                        }
                        cv.notify_all();
                        continue;
                    }
                    let st = RState::from_masks(g, red, blue);
                    let before = s.nodes + s.mb.nodes;
                    let v = if cfg.mode == 1 {
                        let bs = st.blue_maker(g);
                        s.mb.limit = s.mb.nodes.saturating_add(cfg.budget.max(2));
                        let r = s.mb.solve_pos(&bs, !alice);
                        s.mb.limit = u64::MAX;
                        match r {
                            1 => 0,
                            0 => 1,
                            _ => -1,
                        }
                    } else {
                        s.budget_end = before.saturating_add(cfg.budget.max(2));
                        s.aborted = false;
                        s.search(&st, alice)
                    };
                    s.aborted = false;
                    s.mb.aborted = false;
                    positions.fetch_add(s.nodes + s.mb.nodes - before, Ordering::Relaxed);
                    if v >= 0 {
                        shared.lock().unwrap().finish(id, v == 1);
                    } else if stop.load(Ordering::Relaxed) {
                        shared.lock().unwrap().give_back(id);
                    } else if (if cfg.mode == 1 { build_moves(g, &st) } else { s.moves(&st, alice) }).is_empty() {
                        // No line can complete a 4-clique for anyone any more: the result is
                        // already on the board.
                        let a = if cfg.mode == 1 { !st.blue_won } else { st.red_won && !st.blue_won };
                        shared.lock().unwrap().finish(id, a);
                    } else {
                        let mv = if cfg.mode == 1 { build_moves(g, &st) } else { s.moves(&st, alice) };
                        let mut kids = Vec::with_capacity(mv.len());
                        for e in mv {
                            let mut c = st.clone();
                            if alice {
                                c.play_red(g, e as usize);
                            } else {
                                c.play_blue(g, e as usize);
                            }
                            kids.push((c.red, c.blue, node_key(g, &s, &c, !alice, cfg.mode)));
                        }
                        shared.lock().unwrap().expand(id, &kids);
                    }
                    cv.notify_all();
                }
            });
        }
        // This thread: clock, status line, checkpoints, stop file.
        let stop_file: Option<PathBuf> = dir.map(|d| d.join("STOP"));
        let mut next_status = 0u64;
        let mut next_save = cfg.save_secs.max(1);
        loop {
            std::thread::sleep(Duration::from_millis(if dir.is_some() { 200 } else { 2 }));
            let el = t0.elapsed().as_secs();
            let done = finished.load(Ordering::Relaxed) || shared.lock().unwrap().root_value() >= 0;
            if done {
                finished.store(true, Ordering::Relaxed);
            }
            if el >= cfg.secs || stop_file.as_ref().is_some_and(|f| f.exists()) {
                stop.store(true, Ordering::Relaxed);
            }
            if let Some(d) = dir {
                if el >= next_status {
                    next_status = el + 60;
                    let line = status_line(&shared.lock().unwrap(), prev + el, positions.load(Ordering::Relaxed), "running");
                    let _ = write_atomic(&d.join("status.txt"), format!("{line}\n").as_bytes());
                    if !cfg.quiet {
                        eprintln!("  {line}");
                    }
                }
                if el >= next_save {
                    next_save = el + cfg.save_secs.max(1);
                    let data = shared.lock().unwrap().serialise(prev + el);
                    if let Err(e) = write_atomic(&d.join("tree.bin"), &data) {
                        eprintln!("  WARNING: could not save progress: {e}");
                    }
                }
            }
            if done || stop.load(Ordering::Relaxed) {
                break;
            }
        }
        cv.notify_all();
    });
    let el = t0.elapsed().as_secs();
    let mut tree = shared.into_inner().unwrap();
    tree.prev_secs = prev + el;
    let value = tree.root_value();
    let pos = positions.load(Ordering::Relaxed);
    if let Some(d) = dir {
        let state = match (value, cfg.mode) {
            (1, 1) => "ALICE_STOPS_BLUE_4CLIQUE",
            (0, 1) => "BOB_BUILDS_BLUE_4CLIQUE",
            (1, 2) => "ALICE_WINS_COMBINED",
            (0, 2) => "BOB_WINS_COMBINED",
            (1, _) => "ALICE_WINS_RACE",
            (0, _) => "BOB_WINS_RACE",
            _ => "stopped",
        };
        if let Err(e) = write_atomic(&d.join("tree.bin"), &tree.serialise(prev + el)) {
            eprintln!("  WARNING: could not save progress: {e}");
        }
        let line = status_line(&tree, prev + el, pos, state);
        let _ = write_atomic(&d.join("status.txt"), format!("{line}\n").as_bytes());
        if !cfg.quiet {
            eprintln!("  {line}");
        }
    }
    (PnOut { value, tree_nodes: tree.nodes.len(), jobs: tree.jobs, solved_jobs: tree.solved_jobs, positions: pos, secs: prev + el }, tree)
}

/// race-pn <n> <dir> <ttbits> <threads> <budget> <hours> [pre1 pre2 wA_own wA_block wB_own wB_block save_secs mbbits]
/// build-pn <n> <dir> <ttbits> <threads> <budget> <hours> [save_secs]   (mode 1, the "Bob builds" game)
#[allow(clippy::too_many_arguments)]
pub fn race_pn(n: usize, dir: &Path, bits: u32, threads: usize, budget: u64, hours: f64, pre1: u64, pre2: u64, wts: [u32; 4], save_secs: u64, mbbits: u32, mode: u8) {
    let g = BGeom::new(n);
    std::fs::create_dir_all(dir).expect("cannot create the run folder");
    let stop_file = dir.join("STOP");
    if stop_file.exists() {
        let _ = std::fs::remove_file(&stop_file);
    }
    let tree_path = dir.join("tree.bin");
    // A folder holds one kind of search; never mix them.
    let mode_path = dir.join("mode.txt");
    let want = match mode {
        1 => "build",
        2 => "combo",
        _ => "race",
    };
    let have = std::fs::read_to_string(&mode_path).map(|s| s.trim().to_string()).unwrap_or_else(|_| if tree_path.exists() { "race".to_string() } else { String::new() });
    if !have.is_empty() && have != want {
        eprintln!("STOPPED: this folder holds a '{have}' search, not a '{want}' search. Nothing was changed.");
        std::process::exit(2);
    }
    let _ = std::fs::write(&mode_path, format!("{want}\n"));
    let tt = TT2::new(if mode == 1 { 10 } else { bits });
    let ttmb = TT2::new(mbbits);
    let dummy = AtomicBool::new(false);
    let tree = if tree_path.exists() {
        match Tree::load(&tree_path, n) {
            Ok(t) => {
                eprintln!("  resuming: {} positions in the tree, {} still open, {}s already spent", t.nodes.len(), t.open, t.prev_secs);
                t
            }
            Err(e) => {
                eprintln!("STOPPED: {e}. Nothing was changed. Move that file away to start afresh.");
                std::process::exit(2);
            }
        }
    } else if mode == 2 {
        let cg = CGeom::new(n);
        let cs = CSearch::new(&cg, &ttmb, &tt, &dummy);
        Tree::new(n, 0, 0, true, cs.tree_key(&CState::new(&cg), true))
    } else {
        let s = RSearch::new(&g, &tt, &ttmb, &dummy);
        let st = RState::new(&g);
        Tree::new(n, 0, 0, true, node_key(&g, &s, &st, true, mode))
    };
    let cfg = PnCfg { threads, budget, pre1, pre2, wts, secs: (hours * 3600.0) as u64, save_secs, quiet: false, mode };
    let (out, _) = run_pn(&g, &tt, &ttmb, tree, &cfg, Some(dir));
    let who = match (out.value, mode) {
        (1, 1) => "ALICE can stop every blue 4-clique",
        (0, 1) => "BOB can always build a blue 4-clique (moving second)",
        (1, 2) => "ALICE wins the combined game (Bob cannot force blue 4-clique with no red 5-clique)",
        (0, 2) => "BOB wins the combined game (blue 4-clique and no red 5-clique)",
        (1, _) => "ALICE wins the race (red 4-clique, no blue 4-clique)",
        (0, _) => "BOB wins the race",
        _ => "undecided (stopped, progress saved)",
    };
    let name = match mode {
        1 => "build-pn",
        2 => "combo-pn",
        _ => "race-pn",
    };
    println!(
        "{name} n={n}: {who}  tree={} jobs={} answered={} positions_this_session={} total_time={}s fill={:.4}/{:.4}",
        out.tree_nodes,
        out.jobs,
        out.solved_jobs,
        out.positions,
        out.secs,
        tt.fill(),
        ttmb.fill()
    );
}

/// pn-test <n> <count> <seed> <maxfree> <budget> <threads>: random positions, the job tree
/// (with a tiny budget so that it really has to split positions) against the slow solver.
/// Every third position is also stopped half-way, saved, loaded and finished.
pub fn pn_test(n: usize, count: u64, seed: u64, maxfree: usize, budget: u64, threads: usize, mode: u8) {
    let g = BGeom::new(n);
    let cg = CGeom::new(n);
    let dummy = AtomicBool::new(false);
    let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    let mut next = || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x
    };
    let (mut bad, mut awins, mut maxtree, mut jobs, mut reloads) = (0u64, 0u64, 0usize, 0u64, 0u64);
    for it in 0..count {
        let nfree = 1 + (next() as usize) % maxfree.min(g.m);
        let pred = 30 + next() % 50;
        let mut order: Vec<usize> = (0..g.m).collect();
        for i in (1..g.m).rev() {
            let j = (next() % (i as u64 + 1)) as usize;
            order.swap(i, j);
        }
        let (mut red, mut blue) = (0u64, 0u64);
        for &e in &order[nfree..] {
            if next() % 100 < pred {
                red |= 1 << e;
            } else {
                blue |= 1 << e;
            }
        }
        let alice = next() & 1 == 0;
        let tt = TT2::new(12);
        let ttmb = TT2::new(12);
        let key = if mode == 2 {
            CSearch::new(&cg, &ttmb, &tt, &dummy).tree_key(&CState::from_masks(&cg, red, blue), alice)
        } else {
            node_key(&g, &RSearch::new(&g, &tt, &ttmb, &dummy), &RState::from_masks(&g, red, blue), alice, mode)
        };
        let mut cfg = PnCfg { threads, budget: budget + it % 5, pre1: if it % 2 == 0 { 0 } else { 3 + it % 7 }, pre2: if it % 3 == 0 { 0 } else { 2 + it % 9 }, wts: [1 + (it % 3) as u32, 1, 1, 1 + (it % 2) as u32], secs: 600, save_secs: 600, quiet: true, mode };
        let mut tree = Tree::new(n, red, blue, alice, key);
        if it % 3 == 0 {
            // stop almost at once, save, load, carry on
            cfg.secs = 0;
            let (_, t) = run_pn(&g, &tt, &ttmb, tree, &cfg, None);
            tree = Tree::parse(&t.serialise(0), n, "test copy").expect("saved tree did not load");
            if tree.nodes.len() != t.nodes.len() {
                bad += 1;
                println!("RELOAD MISMATCH red={red:#x} blue={blue:#x}");
            }
            reloads += 1;
            cfg.secs = 600;
        }
        let (out, _) = run_pn(&g, &tt, &ttmb, tree, &cfg, None);
        let mut memo = HashMap::new();
        let slow = match mode {
            1 => brute_build(&g, red, blue, alice, &mut memo),
            2 => brute_combo(&cg, red, blue, alice, &mut memo),
            _ => brute(&g, red, blue, alice, &mut memo),
        };
        if out.value != slow as i8 {
            bad += 1;
            if bad <= 5 {
                println!("MISMATCH red={red:#x} blue={blue:#x} alice_to_move={alice} tree={} slow={slow}", out.value);
            }
        }
        awins += slow as u64;
        maxtree = maxtree.max(out.tree_nodes);
        jobs += out.jobs;
    }
    println!("pn-test mode={mode} n={n} count={count} maxfree={maxfree} budget={budget} threads={threads} alice_wins={awins} jobs={jobs} biggest_tree={maxtree} reloads={reloads} mismatches={bad}");
}

/// pn-stat <n> <dir>: read a saved tree and say where the work is going.
pub fn pn_stat(n: usize, dir: &Path) {
    let t = match Tree::load(&dir.join("tree.bin"), n) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("STOPPED: {e}");
            std::process::exit(2);
        }
    };
    // per number of coloured lines: open, inner, answered for Alice, answered for Bob
    let mut rows = vec![[0u64; 4]; 64];
    for nd in &t.nodes {
        let d = (nd.red.count_ones() + nd.blue.count_ones()) as usize;
        let c = match nd.state {
            INNER => 1,
            DONE => {
                if nd.pn == 0 {
                    2
                } else {
                    3
                }
            }
            _ => 0,
        };
        rows[d][c] += 1;
    }
    println!("lines_coloured open inner alice_wins bob_wins");
    for (d, r) in rows.iter().enumerate() {
        if r.iter().sum::<u64>() > 0 {
            println!("{d:>3} {:>8} {:>8} {:>8} {:>8}", r[0], r[1], r[2], r[3]);
        }
    }
    let r = &t.nodes[0];
    println!("root: pn={} dn={} children={}", r.pn, r.dn, r.kids.len());
    // the path the search would follow next
    let mut i = 0usize;
    let mut line = String::new();
    loop {
        let nd = &t.nodes[i];
        line.push_str(&format!("[{} {} pn={} dn={} kids={}] ", if nd.alice { "A" } else { "B" }, nd.red.count_ones() + nd.blue.count_ones(), nd.pn, nd.dn, nd.kids.len()));
        if nd.state != INNER {
            break;
        }
        let mut best = usize::MAX;
        let mut bv = u32::MAX;
        for &k in &nd.kids {
            let c = &t.nodes[k as usize];
            if c.pn == 0 || c.dn == 0 {
                continue;
            }
            let v = if nd.alice { c.pn } else { c.dn };
            if v < bv {
                bv = v;
                best = k as usize;
            }
        }
        if best == usize::MAX {
            break;
        }
        i = best;
    }
    println!("next path: {line}");
}

// ---------------------------------------------------------------- saving Bob's strategy

/// "Bob builds" game, Bob (the maker in `st`) to move: can he win using threats only?
/// A threat is a blue line that leaves some 4-clique with five blue lines and its sixth line
/// free. Alice has to take that sixth line at once, so every reply of hers is forced.
fn vcf(g: &BGeom, st: &BState, memo: &mut HashMap<(u64, u64), bool>) -> bool {
    if st.won || st.n5 > 0 {
        return true;
    }
    if st.n4 == 0 {
        return false;
    }
    if let Some(&v) = memo.get(&(st.red, st.blue)) {
        return v;
    }
    let mut cand = 0u64;
    for k in 0..g.nk4 {
        if st.rc[k] == 4 && st.is_alive(k) {
            cand |= g.k4_mask[k] & !st.red;
        }
    }
    let mut res = false;
    while cand != 0 {
        let e = cand.trailing_zeros() as usize;
        cand &= cand - 1;
        let mut c = st.clone();
        c.play_red(g, e);
        let mut th = 0u64;
        for &k in &g.edge_k4[e][..g.ek_len] {
            let k = k as usize;
            if c.rc[k] == 5 && c.is_alive(k) {
                th |= g.k4_mask[k] & !c.red;
            }
        }
        if th.count_ones() >= 2 {
            res = true;
            break;
        }
        c.play_blue(g, th.trailing_zeros() as usize);
        if vcf(g, &c, memo) {
            res = true;
            break;
        }
    }
    memo.insert((st.red, st.blue), res);
    res
}

/// Lines that matter with Bob's kept blue, every line in no live 4-clique painted red, relabelled.
fn norm(g: &BGeom, st: &BState, lab: &mut [u8; MAXN]) -> (u64, u64) {
    canon(g.n, st.red & st.live_edges, g.all & !st.live_edges, lab)
}

/// build-cert <n> <run dir> <out file or -> [ttbits] [vcf 0/1] [seconds]
/// Walks every move Alice could make against the strategy the finished "Bob builds" search
/// found and writes one line per position where Bob needs to be told his reply:
///   <digits, one per line of the board: 0 free, 1 red, 2 blue> <Bob's reply>
/// No entry is written where Bob can finish a blue 4-clique at once or (vcf=1) wins by threats only.
pub fn build_cert(n: usize, dir: &Path, out: Option<&Path>, bits: u32, use_vcf: bool, secs: u64) {
    let g = BGeom::new(n);
    let tree = match Tree::load(&dir.join("tree.bin"), n) {
        Ok(t) => t,
        Err(e) => {
            println!("{e}");
            std::process::exit(1);
        }
    };
    if tree.nodes[0].dn != 0 {
        println!("the saved search does not say Bob wins (root pn={} dn={})", tree.nodes[0].pn, tree.nodes[0].dn);
        std::process::exit(1);
    }
    let mut ends = [(0usize, 0usize); 64];
    for j in 1..n {
        for i in 0..j {
            ends[eidx(i, j)] = (i, j);
        }
    }
    let tt = TT2::new(bits);
    let stop = AtomicBool::new(false);
    let mut s = BSearch::new(&g, &tt, &stop);
    let t0 = Instant::now();
    let mut seen: HashSet<(u64, u64)> = HashSet::new();
    let mut entries: HashMap<(u64, u64), u8> = HashMap::new();
    let mut memo: HashMap<(u64, u64), bool> = HashMap::new();
    let mut stack: Vec<(u64, u64)> = vec![(0, 0)];
    seen.insert((0, 0));
    let (mut done, mut imm, mut nv, mut by_tree, mut by_search, mut hard, mut snodes) = (0u64, 0u64, 0u64, 0u64, 0u64, 0u64, 0u64);
    let mut maxsearch = 0u64;
    let mut lab = [0u8; MAXN];
    let mut finished = true;
    while let Some((mk, bl)) = stack.pop() {
        if done & 0x3ff == 0 && t0.elapsed().as_secs() >= secs {
            stack.push((mk, bl));
            finished = false;
            break;
        }
        done += 1;
        if done % 200_000 == 0 {
            eprintln!("  {}s alice_positions={done} waiting={} entries={} tree={by_tree} search={by_search}", t0.elapsed().as_secs(), stack.len(), entries.len());
        }
        let p = BState::from_masks(&g, mk, bl);
        let fl = p.live_edges & !p.red;
        if fl == 0 {
            println!("FAILED: Alice to move, no blue 4-clique and none possible any more: maker={mk:x} blocker={bl:x}");
            std::process::exit(1);
        }
        let mut t = fl;
        while t != 0 {
            let f = t.trailing_zeros() as usize;
            t &= t - 1;
            let mut q = p.clone();
            q.play_blue(&g, f);
            if q.n5 > 0 {
                imm += 1;
                continue;
            }
            if use_vcf {
                memo.clear();
                if vcf(&g, &q, &mut memo) {
                    nv += 1;
                    continue;
                }
            }
            let (nr, nb) = (q.red & q.live_edges, g.all & !q.live_edges);
            let (cr, cb) = canon(n, nr, nb, &mut lab);
            if entries.contains_key(&(cr, cb)) {
                continue;
            }
            let mut pos = [0usize; MAXN];
            for k in 0..n {
                pos[lab[k] as usize] = k;
            }
            let (mut xr, mut xb) = (0u64, 0u64);
            for x in 0..g.m {
                let y = eidx(pos[ends[x].0], pos[ends[x].1]);
                xr |= (nr >> x & 1) << y;
                xb |= (nb >> x & 1) << y;
            }
            assert_eq!((xr, xb), (cr, cb), "relabelling does not match");
            // Bob's reply: first from the saved search tree, otherwise by searching
            let ql = q.live_edges & !q.red;
            let mut best = usize::MAX;
            let mut u = ql;
            while u != 0 {
                let e = u.trailing_zeros() as usize;
                u &= u - 1;
                let mut c = q.clone();
                c.play_red(&g, e);
                let key = norm(&g, &c, &mut lab);
                if let Some(&i) = tree.map.get(&key) {
                    let nd = &tree.nodes[i as usize];
                    if nd.alice && nd.dn == 0 {
                        best = e;
                        break;
                    }
                }
            }
            if best != usize::MAX {
                by_tree += 1;
            } else {
                s.nodes = 0;
                s.aborted = false;
                s.limit = 2_000_000_000;
                let v = s.solve_pos(&q, true);
                if v != 1 {
                    println!("FAILED: search says {} for a position Bob should win: maker={:x} blocker={:x}", if v == 0 { "Alice stops him" } else { "too hard" }, q.red, q.blue);
                    std::process::exit(1);
                }
                let mut order: Vec<(bool, u16, usize)> = Vec::new();
                let mut u = ql;
                while u != 0 {
                    let e = u.trailing_zeros() as usize;
                    u &= u - 1;
                    order.push((s.dominated(&q, e, ql), u16::MAX - q.w[e], e));
                }
                order.sort();
                for &(_, _, e) in &order {
                    let mut c = q.clone();
                    c.play_red(&g, e);
                    if s.solve_pos(&c, false) == 1 {
                        best = e;
                        break;
                    }
                }
                if best == usize::MAX {
                    println!("FAILED: no winning reply found: maker={:x} blocker={:x}", q.red, q.blue);
                    std::process::exit(1);
                }
                by_search += 1;
                snodes += s.nodes;
                maxsearch = maxsearch.max(s.nodes);
                if s.nodes > 1_000_000 {
                    hard += 1;
                }
            }
            let ce = eidx(pos[ends[best].0], pos[ends[best].1]);
            entries.insert((cr, cb), ce as u8);
            let mut c = q.clone();
            c.play_red(&g, best);
            if c.won {
                continue;
            }
            let key = norm(&g, &c, &mut lab);
            if seen.insert(key) {
                stack.push(key);
            }
        }
    }
    println!(
        "{} after {}s: alice_positions={done} waiting={} entries={} bob_finishes_at_once={imm} bob_wins_by_threats={nv} reply_from_tree={by_tree} reply_from_search={by_search} search_positions={snodes} biggest_search={maxsearch} searches_over_1M={hard}",
        if finished { "DONE" } else { "STOPPED (time cap)" },
        t0.elapsed().as_secs(),
        stack.len(),
        entries.len()
    );
    if !finished {
        std::process::exit(2);
    }
    if let Some(out) = out {
        let mut keys: Vec<(u64, u64)> = entries.keys().copied().collect();
        keys.sort();
        let f = std::fs::File::create(out).expect("cannot create the output file");
        let mut w = std::io::BufWriter::new(f);
        writeln!(w, "# Bob's strategy for the \"Bob builds\" game on {n} points (Bob = blue, moves second).").unwrap();
        writeln!(w, "# Each line: one digit per line of the board (0 free, 1 red, 2 blue), then Bob's reply.").unwrap();
        writeln!(w, "# The line joining points i<j is number j*(j-1)/2+i. Lines in no 4-clique free of red are shown red.").unwrap();
        writeln!(w, "# No entry where Bob can finish a blue 4-clique at once{}.", if use_vcf { " or wins by threats only" } else { "" }).unwrap();
        writeln!(w, "# entries={} threats_rule={}", keys.len(), use_vcf as u8).unwrap();
        for (cr, cb) in keys {
            let d: String = (0..g.m).map(|e| if cr >> e & 1 != 0 { '2' } else if cb >> e & 1 != 0 { '1' } else { '0' }).collect();
            writeln!(w, "{d} {}", entries[&(cr, cb)]).unwrap();
        }
        w.flush().unwrap();
        println!("wrote {}", out.display());
    }
}

/// "Bob builds" game, Bob to move in the given position (digits: 0 free, 1 red, 2 blue):
/// for every free line, does Bob still win after colouring it? Only used to pick test cases
/// for the checker's corruption test (a reply the solver says loses must be rejected there).
pub fn build_eval(n: usize, digits: &str, bits: u32) {
    let g = BGeom::new(n);
    let m = n * (n - 1) / 2;
    let d = digits.as_bytes();
    if d.len() != m {
        println!("need {m} digits");
        std::process::exit(2);
    }
    let (mut mk, mut bl) = (0u64, 0u64);
    for e in 0..m {
        match d[e] {
            b'2' => mk |= 1 << e,
            b'1' => bl |= 1 << e,
            _ => {}
        }
    }
    let tt = TT2::new(bits);
    let stop = AtomicBool::new(false);
    let mut s = BSearch::new(&g, &tt, &stop);
    s.limit = 2_000_000_000;
    let q = BState::from_masks(&g, mk, bl);
    let (mut win, mut lose, mut unk) = (Vec::new(), Vec::new(), Vec::new());
    for e in 0..m {
        if ((mk | bl) >> e) & 1 != 0 {
            continue;
        }
        let mut c = q.clone();
        c.play_red(&g, e);
        s.nodes = 0;
        s.aborted = false;
        let v = if c.won { 1 } else { s.solve_pos(&c, false) };
        match v {
            1 => win.push(e),
            0 => lose.push(e),
            _ => unk.push(e),
        }
    }
    println!("bob_wins_after={:?}", win);
    println!("alice_stops_him_after={:?}", lose);
    println!("undecided={:?}", unk);
}

/// The positions the finished combined-game search settled by direct search and that Bob's
/// strategy actually needs: follow every Alice move and one winning Bob reply from the start.
fn combo_proof(tree: &Tree, cg: &CGeom) -> (Vec<(u64, u64, bool)>, Vec<(u64, u64, u8)>, u64) {
    let (t1, t2) = (TT2::new(4), TT2::new(4));
    let stop = AtomicBool::new(false);
    let cs = CSearch::new(cg, &t1, &t2, &stop);
    let mut seen = vec![false; tree.nodes.len()];
    let mut stack = vec![0u32];
    seen[0] = true;
    let mut leaves = Vec::new();
    let mut replies = Vec::new();
    let mut inner_a = 0u64;
    while let Some(id) = stack.pop() {
        let nd = &tree.nodes[id as usize];
        assert!(nd.dn == 0, "proof walk reached a position not settled for Bob");
        if nd.state == DONE {
            leaves.push((nd.red, nd.blue, nd.alice));
            continue;
        }
        let st = CState::from_masks(cg, nd.red, nd.blue);
        let mv = cs.moves(&st, nd.alice);
        let mut found = false;
        for e in mv {
            let mut c = st.clone();
            if nd.alice {
                c.play_red(cg, e as usize);
            } else {
                c.play_blue(cg, e as usize);
            }
            let kid = *tree.map.get(&cs.tree_key(&c, !nd.alice)).expect("child missing from the saved tree");
            let kd = &tree.nodes[kid as usize];
            if nd.alice {
                assert!(kd.dn == 0, "an Alice move is not answered in the saved tree");
            } else if kd.dn != 0 {
                continue;
            }
            if !seen[kid as usize] {
                seen[kid as usize] = true;
                stack.push(kid);
            }
            if !nd.alice {
                replies.push((nd.red, nd.blue, e));
                found = true;
                break;
            }
        }
        if nd.alice {
            inner_a += 1;
        } else {
            assert!(found, "no winning reply in the saved tree");
        }
    }
    (leaves, replies, inner_a)
}

/// combo-leaves <n> <run dir> <threads> <budget> <bits> <seconds> [nodom4 0/1] [step]
/// Measurement: how much plain search (no renumbering of points) each of those positions needs.
pub fn combo_leaves(n: usize, dir: &Path, threads: usize, budget: u64, bits: u32, secs: u64, nodom4: bool, step: usize) {
    let cg = CGeom::new(n);
    let tree = match Tree::load(&dir.join("tree.bin"), n) {
        Ok(t) => t,
        Err(e) => {
            println!("{e}");
            std::process::exit(1);
        }
    };
    if tree.nodes[0].dn != 0 {
        println!("the saved search does not say Bob wins");
        std::process::exit(1);
    }
    let (leaves, replies, inner_a) = combo_proof(&tree, &cg);
    let la = leaves.iter().filter(|l| l.2).count();
    println!("proof: stored replies={} alice inner={} leaves={} (alice to move {}, bob to move {})", replies.len(), inner_a, leaves.len(), la, leaves.len() - la);
    let step = step.max(1);
    let next = AtomicUsize::new(0);
    let stop = AtomicBool::new(false);
    let t0 = Instant::now();
    let res: Mutex<Vec<(u64, i8)>> = Mutex::new(Vec::new());
    std::thread::scope(|sc| {
        for _ in 0..threads {
            sc.spawn(|| {
                let (tpre, tpost) = (TT2::new(bits), TT2::new(bits.saturating_sub(2).max(4)));
                let mut cs = CSearch::new(&cg, &tpre, &tpost, &stop);
                cs.exact = true;
                cs.nodom4 = nodom4;
                loop {
                    let i = next.fetch_add(step, Ordering::Relaxed);
                    if i >= leaves.len() || t0.elapsed().as_secs() >= secs {
                        break;
                    }
                    let (r, b, alice) = leaves[i];
                    let st = CState::from_masks(&cg, r, b);
                    let before = cs.nodes;
                    cs.limit = before.saturating_add(budget.max(2));
                    cs.aborted = false;
                    let v = cs.search(&st, alice);
                    res.lock().unwrap().push((cs.nodes - before, v));
                }
            });
        }
    });
    let res = res.into_inner().unwrap();
    let (mut tot, mut mx, mut ab, mut wrong) = (0u64, 0u64, 0u64, 0u64);
    let mut hist = [0u64; 10];
    for &(nn, v) in &res {
        tot += nn;
        mx = mx.max(nn);
        if v < 0 {
            ab += 1;
        } else if v != 0 {
            wrong += 1;
        }
        hist[(nn.max(1) as f64).log10() as usize] += 1;
    }
    println!("tried={} of {} total_nodes={} max={} over_budget={} WRONG={} time={}s", res.len(), leaves.len(), tot, mx, ab, wrong, t0.elapsed().as_secs());
    println!("nodes per position, by power of ten: {:?}", hist);
}

/// combo-cert <n> <run dir> <out file>
/// Writes the top of Bob's strategy from a finished combined-game search: one row per position
/// where Bob's reply is stored, `<digits, one per line: 0 free, 1 red, 2 blue> <reply line>`.
/// Positions are written after folding away lines that can no longer matter. Everything below
/// these rows is left for the checker to work out by its own search.
pub fn combo_cert(n: usize, dir: &Path, out: &Path) {
    use std::io::Write;
    let cg = CGeom::new(n);
    let tree = match Tree::load(&dir.join("tree.bin"), n) {
        Ok(t) => t,
        Err(e) => {
            println!("{e}");
            std::process::exit(1);
        }
    };
    if tree.nodes[0].dn != 0 {
        println!("the saved search does not say Bob wins");
        std::process::exit(1);
    }
    let (leaves, replies, inner_a) = combo_proof(&tree, &cg);
    let (t1, t2) = (TT2::new(4), TT2::new(4));
    let stop = AtomicBool::new(false);
    let mut cs = CSearch::new(&cg, &t1, &t2, &stop);
    cs.exact = true;
    let mut rows: Vec<String> = Vec::new();
    for &(red, blue, e) in &replies {
        let st = CState::from_masks(&cg, red, blue);
        let (r, b) = cs.key(&st, false);
        assert!((r | b) >> e & 1 == 0, "stored reply is not a free line");
        let mut s = String::with_capacity(cg.m + 4);
        for l in 0..cg.m {
            s.push(if r >> l & 1 == 1 { '1' } else if b >> l & 1 == 1 { '2' } else { '0' });
        }
        rows.push(format!("{s} {e}"));
    }
    rows.sort();
    rows.dedup();
    let mut f = std::io::BufWriter::new(std::fs::File::create(out).expect("cannot create the output file"));
    writeln!(f, "# Bob's stored replies, combined game (blue 4-clique and no red 5-clique), {n} points").unwrap();
    writeln!(f, "# row: <one digit per line of the board: 0 free, 1 red, 2 blue> <Bob's reply, a line number>").unwrap();
    writeln!(f, "# line number of points i<j is j*(j-1)/2+i. Positions not listed are left to the checker's own search.").unwrap();
    for r in &rows {
        writeln!(f, "{r}").unwrap();
    }
    println!("wrote {} rows to {} (alice inner={}, positions left to search={})", rows.len(), out.display(), inner_a, leaves.len());
}
