#!/usr/bin/env node
// Independent checker for Bob's strategy in the clique game on 9 points.
// Written in JavaScript; it shares no code with the Rust solver and never asks it anything.
//
//   node checker/check.js <strategy file (.txt or .txt.gz)> [--leafsample=N]
//       1. proves by exhaustive search that 9 points always contain a blue triangle or a red 4-clique
//       2. starts from the empty board, follows EVERY move Alice could make, looks up Bob's stored
//          reply each time, and confirms Alice never completes a red 4-clique
//       exit code 0 and the word PASS only if everything holds; otherwise REJECTED and exit code 1
//   node checker/check.js --selftest
//       brute-forces the three pen-and-paper lemmas the check leans on, on every position of the
//       5-point and 6-point boards
//
// Words used below.  A 4-clique is LIVE while it has no blue line.  A line is LIVE while it lies in
// a live 4-clique.  DANGER = sum over live 4-cliques of 2^(red lines in it) / 64.
// Lemmas leaned on (they are Lemmas 1, 2 and 3 in docs/n9.md, proved there by hand; --selftest
// confirms them by brute force on small boards):
//   L1  an extra blue line, or having the move instead of Alice, never hurts Bob
//   L2  lines that are not live do not matter: painting them all blue does not change who wins
//   L3  Bob to move with danger < 1  =>  Bob stops every red 4-clique (Erdos-Selfridge 1973)
// plus: relabelling the points does not change who wins.
'use strict';
const fs = require('fs'), zlib = require('zlib');

// ---------- the board ----------
function board(n) {
  const m = n * (n - 1) / 2;
  const line = (i, j) => (i < j ? j * (j - 1) / 2 + i : i * (i - 1) / 2 + j); // line number of points i,j
  const ends = [];
  for (let j = 1; j < n; j++) for (let i = 0; i < j; i++) ends[line(i, j)] = [i, j];
  const k4 = [], tri = [];
  for (let a = 0; a < n; a++) for (let b = a + 1; b < n; b++) for (let c = b + 1; c < n; c++) {
    tri.push([line(a, b), line(a, c), line(b, c)]);
    for (let d = c + 1; d < n; d++) k4.push([line(a, b), line(a, c), line(a, d), line(b, c), line(b, d), line(c, d)]);
  }
  return { n, m, line, ends, k4, tri, K: Uint8Array.from(k4.flat()) };
}

// Colours: 0 free, 1 red (Alice), 2 blue (Bob).
// Returns 64 x danger, marks the live lines, and sets redK4 if some 4-clique is completely red.
// Sets threat to a free line that would complete a red 4-clique (five red lines, no blue), or -1.
let redK4 = false, threat = -1;
function analyse(B, col, live) {
  const K = B.K;
  let phi = 0;
  redK4 = false; threat = -1;
  live.fill(0);
  for (let p = 0; p < K.length; p += 6) {
    let red = 0, dead = false;
    for (let t = 0; t < 6; t++) {
      const c = col[K[p + t]];
      if (c === 2) { dead = true; break; }
      if (c === 1) red++;
    }
    if (dead) continue;
    phi += 1 << red;
    if (red === 6) redK4 = true;
    if (red === 5) for (let t = 0; t < 6; t++) if (col[K[p + t]] === 0) threat = K[p + t];
    for (let t = 0; t < 6; t++) live[K[p + t]] = 1;
  }
  return phi;
}
function paintDeadBlue(col, live) { // lemma L2
  for (let e = 0; e < col.length; e++) if (!live[e]) col[e] = 2;
}

// ---------- relabelling the points into one standard form ----------
// The answer is always produced by explicitly applying a permutation of the points to the input,
// so whatever happens inside, the output is an honest relabelling of the input position.
function makeCanon(B) {
  const n = B.n, m = B.m;
  const L = [];
  for (let i = 0; i < n; i++) { L.push(new Int32Array(n)); for (let j = 0; j < n; j++) L[i][j] = i === j ? 0 : B.line(i, j); }
  const cls = new Int32Array(n), val = new Float64Array(n), order = new Int32Array(n);
  const perm = new Int32Array(n), bestPerm = new Int32Array(n), used = new Uint8Array(n);
  const cur = new Uint8Array(m), best = new Uint8Array(m), twin = new Uint8Array(n * n);
  let col = null, version = 0;

  function rank() { // points sorted by val; cls = rank among distinct values; returns number of classes
    for (let i = 0; i < n; i++) {
      let p = i;
      while (p > 0 && val[order[p - 1]] > val[i]) { order[p] = order[p - 1]; p--; }
      order[p] = i;
    }
    let k = 0;
    for (let i = 0; i < n; i++) {
      if (i > 0 && val[order[i]] !== val[order[i - 1]]) k++;
      cls[order[i]] = k;
    }
    return k + 1;
  }
  function refine() { // sort points into classes by what they look like (does not depend on labels)
    for (let v = 0; v < n; v++) {
      let r = 0, b = 0;
      for (let u = 0; u < n; u++) if (u !== v) { const c = col[L[v][u]]; if (c === 1) r++; else if (c === 2) b++; }
      val[v] = r * 16 + b;
    }
    let k = rank();
    while (k < n) {
      for (let v = 0; v < n; v++) {
        let s = 0;
        for (let u = 0; u < n; u++) if (u !== v) s += Math.imul(cls[u] * 3 + col[L[v][u]] + 1, 0x9e3779b1) >>> 0;
        val[v] = cls[v] * 68719476736 + s; // 2^36, exact in a double
      }
      const k2 = rank();
      if (k2 === k) break;
      k = k2;
    }
    return k;
  }
  // Try every order of the points that respects the classes; keep the smallest colour string.
  function rec(p, state) { // state 0: equal to the best so far; 1: already smaller, or no best yet
    if (p === n) {
      if (state === 1) { best.set(cur); bestPerm.set(perm); version++; }
      return;
    }
    const want = cls[order[p]], base = p * (p - 1) / 2;
    for (let v = 0; v < n; v++) {
      if (used[v] || cls[v] !== want) continue;
      let skip = false; // interchangeable points: only try the lowest-numbered one
      for (let u = 0; u < v; u++) if (!used[u] && twin[u * n + v]) { skip = true; break; }
      if (skip) continue;
      for (let i = 0; i < p; i++) cur[base + i] = col[L[perm[i]][v]];
      let st = state;
      if (st === 0) {
        let d = 0;
        for (let i = 0; i < p && d === 0; i++) d = cur[base + i] - best[base + i];
        if (d > 0) continue;
        if (d < 0) st = 1;
      }
      used[v] = 1; perm[p] = v;
      const ver = version;
      rec(p + 1, st);
      used[v] = 0;
      if (version !== ver) state = 0;
    }
  }
  return function canon(c, out, permOut) {
    col = c;
    const k = refine();
    if (k === n) bestPerm.set(order);
    else {
      for (let u = 0; u < n; u++) for (let v = u + 1; v < n; v++) {
        let t = 1;
        for (let w = 0; w < n && t; w++) if (w !== u && w !== v && col[L[u][w]] !== col[L[v][w]]) t = 0;
        twin[u * n + v] = t;
      }
      used.fill(0);
      rec(0, 1);
    }
    let all = 0;
    for (let i = 0; i < n; i++) all |= 1 << bestPerm[i];
    if (all !== (1 << n) - 1) throw new Error('internal: not a permutation');
    for (let j = 1; j < n; j++) for (let i = 0; i < j; i++) out[j * (j - 1) / 2 + i] = col[L[bestPerm[i]][bestPerm[j]]];
    if (permOut) permOut.set(bestPerm);
  };
}

// a position packed into a short string (6 lines per character), used as a dictionary key
function keyOf(col) {
  let s = '';
  for (let g = 0; g < col.length; g += 6) {
    let v = 0;
    for (let t = Math.min(g + 6, col.length) - 1; t >= g; t--) v = v * 3 + col[t];
    s += String.fromCharCode(v);
  }
  return s;
}
function unKey(s, col) {
  for (let g = 0; g < col.length; g += 6) {
    let v = s.charCodeAt(g / 6);
    for (let t = g; t < Math.min(g + 6, col.length); t++) { col[t] = v % 3; v = (v - col[t]) / 3; }
  }
}
const digits = (col) => Array.from(col).join('');

function reject(msg) {
  console.log('REJECTED: ' + msg);
  process.exit(1);
}

// ---------- fact A: 9 points always hold a blue triangle or a red 4-clique ----------
// Colours the lines one by one, both ways, backing off as soon as a red 4-clique or a blue triangle
// appears. Returns true if some complete colouring avoids both.
function avoidable(n) {
  const B = board(n), col = new Uint8Array(B.m);
  const k4At = Array.from({ length: B.m }, () => []), triAt = Array.from({ length: B.m }, () => []);
  for (const q of B.k4) for (const e of q) k4At[e].push(q);
  for (const t of B.tri) for (const e of t) triAt[e].push(t);
  let nodes = 0;
  function go(e) {
    if (e === B.m) return true;
    for (let c = 1; c <= 2; c++) {
      col[e] = c; nodes++;
      let bad = false;
      if (c === 1) { for (const q of k4At[e]) if (q.every((x) => col[x] === 1)) { bad = true; break; } }
      else { for (const t of triAt[e]) if (t.every((x) => col[x] === 2)) { bad = true; break; } }
      if (!bad && go(e + 1)) return true;
    }
    col[e] = 0;
    return false;
  }
  const found = go(0);
  return { found, nodes, example: found ? digits(col) : null };
}

// ---------- the main check ----------
function checkStrategy(file, leafSample) {
  const t0 = Date.now();
  const B = board(9), canon = makeCanon(B), M = 36;

  const r8 = avoidable(8), r9 = avoidable(9);
  if (!r8.found) reject('sanity: the search found no 8-point colouring without blue triangle and red 4-clique, but one exists');
  if (r9.found) reject('9 points CAN be coloured with no blue triangle and no red 4-clique: ' + r9.example);
  console.log(`fact A: no way to colour all 36 lines without a blue triangle or a red 4-clique (every way tried and ruled out, ${r9.nodes} steps; on 8 points the same search does find one, as it should)`);

  // load the strategy, relabel every entry into this program's own standard form
  let buf = fs.readFileSync(file);
  if (file.endsWith('.gz')) buf = zlib.gunzipSync(buf);
  const rows = buf.toString('latin1').split('\n');
  const map = new Map(), col = new Uint8Array(M), out = new Uint8Array(M), perm = new Int32Array(9), inv = new Int32Array(9);
  let entries = 0;
  for (let ln = 0; ln < rows.length; ln++) {
    const row = rows[ln].replace(/\r$/, '');
    if (row === '' || row[0] === '#') continue;
    if (!/^[012]{36} \d{1,2}$/.test(row)) reject(`line ${ln + 1} of the file is malformed`);
    for (let e = 0; e < M; e++) col[e] = row.charCodeAt(e) - 48;
    const mv = Number(row.slice(37));
    if (mv >= M || col[mv] !== 0) reject(`line ${ln + 1}: Bob's stored reply ${mv} is not a free line`);
    canon(col, out, perm);
    for (let p = 0; p < 9; p++) inv[perm[p]] = p;
    const mv2 = B.line(inv[B.ends[mv][0]], inv[B.ends[mv][1]]);
    const k = keyOf(out);
    if (map.has(k)) reject(`line ${ln + 1}: the same position is listed twice`);
    map.set(k, mv2);
    entries++;
  }
  console.log(`loaded ${entries} stored replies (${((Date.now() - t0) / 1000).toFixed(0)} s)`);

  // walk the whole game tree from the empty board
  const S = new Uint8Array(M), Q = new Uint8Array(M), C = new Uint8Array(M), C2 = new Uint8Array(M);
  const liveS = new Uint8Array(M), live = new Uint8Array(M);
  let moves = 0, leaves = 0, usedEntries = 0, ends = 0, sampled = 0, sampleSkipped = 0;
  S.fill(0);
  analyse(B, S, liveS); paintDeadBlue(S, liveS); canon(S, C);
  const root = keyOf(C), seen = new Set([root]), stack = [root];
  while (stack.length) {
    unKey(stack.pop(), S);
    analyse(B, S, liveS);
    if (redK4) reject('a red 4-clique is on the board: ' + digits(S));
    if (threat >= 0) reject(`Alice completes a red 4-clique by colouring line ${threat} in position ${digits(S)} (Bob did not block it)`);
    let any = false;
    for (let a = 0; a < M; a++) {
      if (S[a] !== 0 || !liveS[a]) continue; // lines that are not live: lemmas L1, L2
      any = true; moves++;
      Q.set(S); Q[a] = 1;                    // Alice colours line a red
      const phi = analyse(B, Q, live);
      if (redK4) reject(`Alice completes a red 4-clique by colouring line ${a} in position ${digits(S)}`);
      if (phi < 64) {                        // danger < 1 with Bob to move: lemma L3
        leaves++;
        if (leafSample && leaves % leafSample === 0) {
          const r = greedyHolds(B, Q, { left: 300000 });
          if (r === false) reject('danger-score rule failed below position ' + digits(Q));
          if (r === null) sampleSkipped++; else sampled++;
        }
        continue;
      }
      paintDeadBlue(Q, live);
      canon(Q, C);
      const kq = keyOf(C);
      let mv = map.get(kq);
      if (mv === undefined) reject(`no reply stored for a position Bob can be put in: ${digits(C)}`);
      if (mv >= 64) mv -= 64; else { map.set(kq, mv + 64); usedEntries++; }
      if (C[mv] !== 0) reject(`stored reply ${mv} is not a free line in ${digits(C)}`);
      C[mv] = 2;                             // Bob colours his stored reply blue
      analyse(B, C, live); paintDeadBlue(C, live); canon(C, C2);
      const ks = keyOf(C2);
      if (!seen.has(ks)) { seen.add(ks); stack.push(ks); }
    }
    if (!any) ends++;
  }
  console.log(`positions with Alice to move: ${seen.size}   Alice moves followed: ${moves}`);
  console.log(`  answered by a stored reply: ${moves - leaves}   ended by danger score below 1: ${leaves}   no line left that matters: ${ends}`);
  console.log(`stored replies used: ${usedEntries} of ${entries}`);
  if (leafSample) console.log(`extra: ${sampled} danger-score endings replayed to the very end against every Alice move, all held (${sampleSkipped} too big to replay)`);
  console.log(`time: ${((Date.now() - t0) / 1000).toFixed(0)} s   peak memory: ${Math.round(process.resourceUsage().maxRSS / 1024)} MB`);
  console.log('PASS: on 9 points Bob stops every red 4-clique, and a blue triangle always appears, so Alice never has the bigger clique.');
}

// Extra, not needed for the proof: from a danger<1 position let Bob always take the line with the
// largest danger share, try EVERY Alice answer, to the end. true = Alice never completes a 4-clique.
function greedyHolds(B, col, budget) {
  if (--budget.left < 0) return null;
  const K = B.K, w = new Int32Array(B.m);
  for (let p = 0; p < K.length; p += 6) {
    let red = 0, dead = false;
    for (let t = 0; t < 6; t++) { const c = col[K[p + t]]; if (c === 2) dead = true; else if (c === 1) red++; }
    if (dead) continue;
    if (red === 6) return false;
    for (let t = 0; t < 6; t++) if (col[K[p + t]] === 0) w[K[p + t]] += 1 << red;
  }
  let b = -1;
  for (let e = 0; e < B.m; e++) if (w[e] > 0 && (b < 0 || w[e] > w[b])) b = e;
  if (b < 0) return true;
  col[b] = 2;
  const live = new Uint8Array(B.m);
  analyse(B, col, live);
  let ok = true;
  for (let a = 0; a < B.m && ok === true; a++) {
    if (col[a] !== 0 || !live[a]) continue;
    col[a] = 1;
    ok = greedyHolds(B, col, budget);
    col[a] = 0;
  }
  col[b] = 0;
  return ok;
}

// ---------- brute-force confirmation of lemmas L1, L2, L3 on small boards ----------
function selftest(n) {
  const B = board(n), m = B.m, total = 3 ** m;
  const WA = new Uint8Array(total), WB = new Uint8Array(total); // 1 = Alice gets a red 4-clique (Alice / Bob to move)
  const col = new Uint8Array(m).fill(2), live = new Uint8Array(m), pow = [];
  for (let e = 0; e < m; e++) pow.push(3 ** e);
  let low = 0, dead = 0, f1 = 0, f2 = 0, f3 = 0;
  for (let c = total - 1; c >= 0; c--) { // a move only ever raises the code, so go from the top down
    const phi = analyse(B, col, live);
    let wa = 0, wb = 0, nc = c;
    if (redK4) wa = wb = 1;
    else {
      let free = 0;
      wb = 1;
      for (let e = 0; e < m; e++) if (col[e] === 0) {
        free++;
        if (WB[c + pow[e]]) wa = 1;
        if (!WA[c + 2 * pow[e]]) wb = 0;
      }
      if (!free) wb = 0;
      if (phi < 64) { low++; if (wb) f3++; }                       // L3
    }
    WA[c] = wa; WB[c] = wb;
    if (wb > wa) f1++;                                             // L1: having the move never hurts Bob
    for (let e = 0; e < m; e++) {
      if (col[e] === 0 && (WA[c + 2 * pow[e]] > wa || WB[c + 2 * pow[e]] > wb)) f1++; // L1: extra blue line
      if (!live[e]) nc += (2 - col[e]) * pow[e];
    }
    if (nc !== c) { dead++; if (WA[nc] !== wa || WB[nc] !== wb) f2++; } // L2
    for (let e = 0; e < m; e++) { if (col[e] > 0) { col[e]--; break; } col[e] = 2; }
  }
  console.log(`${n} points: all ${total} colourings x both players to move, solved by plain brute force`);
  console.log(`  L1 (extra blue line / having the move never hurts Bob): ${f1} counterexamples`);
  console.log(`  L2 (painting non-live lines blue changes nothing): ${dead} positions with such lines, ${f2} counterexamples`);
  console.log(`  L3 (Bob to move, danger < 1 => Bob wins): ${low} such positions, ${f3} counterexamples`);
  return f1 + f2 + f3;
}

function canonSelftest() { // relabelled copies of a position must get the same standard form
  const B = board(9), canon = makeCanon(B), a = new Uint8Array(36), b = new Uint8Array(36), o1 = new Uint8Array(36), o2 = new Uint8Array(36);
  let seed = 12345, bad = 0;
  const rnd = (k) => { seed = (Math.imul(seed, 1103515245) + 12345) >>> 0; return (seed >>> 8) % k; };
  for (let it = 0; it < 200000; it++) {
    const pr = rnd(5), pb = rnd(5);
    for (let e = 0; e < 36; e++) { const x = rnd(10); a[e] = x < pr ? 1 : x < pr + pb ? 2 : 0; }
    const p = [0, 1, 2, 3, 4, 5, 6, 7, 8];
    for (let i = 8; i > 0; i--) { const j = rnd(i + 1); [p[i], p[j]] = [p[j], p[i]]; }
    for (let j = 1; j < 9; j++) for (let i = 0; i < j; i++) b[B.line(p[i], p[j])] = a[B.line(i, j)];
    canon(a, o1); canon(b, o2);
    if (keyOf(o1) !== keyOf(o2)) bad++;
  }
  console.log(`relabelling: 200000 random 9-point positions, each compared with a shuffled copy: ${bad} mismatches`);
  return bad;
}

const args = process.argv.slice(2);
if (args[0] === '--selftest') {
  const bad = canonSelftest() + selftest(5) + selftest(6);
  console.log(bad === 0 ? 'SELFTEST PASS' : 'SELFTEST FAIL');
  process.exit(bad === 0 ? 0 : 1);
} else if (args[0]) {
  const ls = args.find((x) => x.startsWith('--leafsample='));
  checkStrategy(args[0], ls ? Number(ls.split('=')[1]) : 0);
} else {
  console.log('usage: node checker/check.js <strategy file> [--leafsample=N]   |   node checker/check.js --selftest');
  process.exit(2);
}
