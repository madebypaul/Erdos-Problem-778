#!/usr/bin/env node
// Independent checker for Bob's strategy in the "Bob builds" game on 10 points.
// Written in JavaScript; it shares no code with the Rust solver and never asks it anything.
//
// The "Bob builds" game: Alice colours a line red, Bob colours a line blue, in turn, Alice first.
// Bob wins as soon as four points have all six lines between them blue (a blue 4-clique).
// Red cliques play no part. Alice wins if the board fills up with no blue 4-clique.
//
//   node checker/check10.js <strategy file (.txt or .txt.gz)>
//       starts from the empty board, follows EVERY move Alice could make, and after each one
//       confirms that Bob (a) can finish a blue 4-clique at once, or (b) wins by threats only
//       (worked out here, see below), or (c) has a stored reply, which is then played and the
//       resulting position followed in the same way.
//       exit code 0 and the word PASS only if everything holds; otherwise REJECTED and exit code 1
//   node checker/check10.js --selftest
//       brute-forces the lemmas the check leans on, on every position of the 5- and 6-point boards
//
// Words used below.  A 4-clique is LIVE while it has no red line.  A line is LIVE while it lies in
// a live 4-clique.  A THREAT is a live 4-clique with five blue lines; its sixth line is free.
// What the check leans on:
//   B2  lines that are not live do not matter: painting them all red does not change who wins
//       (docs/n9.md, Lemma 2 (Fact 2), with the two colours swapped; --selftest confirms it by brute force)
//   relabelling the points does not change who wins
//   "wins by threats only" needs no lemma: it is an explicit line of play, tried move by move.
//   Bob colours a line that makes a threat. Two different sixth lines: Alice can take only one,
//   Bob finishes the other. One sixth line: Alice must take it (or Bob finishes), and we go on.
'use strict';
const fs = require('fs'), zlib = require('zlib');

// ---------- the board ----------
function board(n) {
  const m = n * (n - 1) / 2;
  const line = (i, j) => (i < j ? j * (j - 1) / 2 + i : i * (i - 1) / 2 + j); // line number of points i,j
  const ends = [];
  for (let j = 1; j < n; j++) for (let i = 0; i < j; i++) ends[line(i, j)] = [i, j];
  const k4 = [];
  for (let a = 0; a < n; a++) for (let b = a + 1; b < n; b++) for (let c = b + 1; c < n; c++)
    for (let d = c + 1; d < n; d++) k4.push([line(a, b), line(a, c), line(a, d), line(b, c), line(b, d), line(c, d)]);
  const at = Array.from({ length: m }, () => []); // 4-cliques through each line
  k4.forEach((q, k) => q.forEach((e) => at[e].push(k)));
  return { n, m, line, ends, k4, K: Uint8Array.from(k4.flat()), at, nk: k4.length };
}

// Colours: 0 free, 1 red (Alice), 2 blue (Bob).
// Marks the live lines; sets blueK4 if some 4-clique is completely blue; threats = number of
// different free lines that would complete a blue 4-clique (counted up to 2).
let blueK4 = false, threats = 0;
function analyse(B, col, live) {
  const K = B.K;
  let first = -1;
  blueK4 = false; threats = 0;
  live.fill(0);
  for (let p = 0; p < K.length; p += 6) {
    let blue = 0, dead = false, fr = -1;
    for (let t = 0; t < 6; t++) {
      const c = col[K[p + t]];
      if (c === 1) { dead = true; break; }
      if (c === 2) blue++; else fr = K[p + t];
    }
    if (dead) continue;
    if (blue === 6) blueK4 = true;
    if (blue === 5) { if (first < 0) { first = fr; threats = 1; } else if (fr !== first) threats = 2; }
    for (let t = 0; t < 6; t++) live[K[p + t]] = 1;
  }
}
function paintDeadRed(col, live) { // lemma B2
  for (let e = 0; e < col.length; e++) if (!live[e]) col[e] = 1;
}

// ---------- Bob to move: can he win by threats only? (every way tried) ----------
function makeThreatSearch(B) {
  const nb = new Int8Array(B.nk), nr = new Int8Array(B.nk), K = B.K, at = B.at;
  let col = null, memo = null;
  function put(e, c) { col[e] = c; const a = at[e]; if (c === 2) for (let i = 0; i < a.length; i++) nb[a[i]]++; else for (let i = 0; i < a.length; i++) nr[a[i]]++; }
  function take(e) { const c = col[e], a = at[e]; col[e] = 0; if (c === 2) for (let i = 0; i < a.length; i++) nb[a[i]]--; else for (let i = 0; i < a.length; i++) nr[a[i]]--; }
  function go(depth) {
    const cand = [];
    for (let k = 0; k < B.nk; k++) if (nb[k] === 4 && nr[k] === 0)
      for (let t = 0; t < 6; t++) { const e = K[k * 6 + t]; if (col[e] === 0 && !cand.includes(e)) cand.push(e); }
    if (!cand.length) return false;
    let key = null;
    if (depth > 0) { key = keyOf(col); const v = memo.get(key); if (v !== undefined) return v; }
    let res = false;
    for (const e of cand) {
      put(e, 2);                               // Bob colours e: at least one threat appears
      let f1 = -1, two = false;
      for (const k of at[e]) if (nb[k] === 5 && nr[k] === 0) {
        let f = -1;
        for (let t = 0; t < 6; t++) if (col[K[k * 6 + t]] === 0) f = K[k * 6 + t];
        if (f1 < 0) f1 = f; else if (f !== f1) two = true;
      }
      if (two) res = true;                     // two different sixth lines: Alice cannot take both
      else { put(f1, 1); res = go(depth + 1); take(f1); } // Alice has to take the only sixth line
      take(e);
      if (res) break;
    }
    if (key !== null) memo.set(key, res);
    return res;
  }
  // col must have no threat already on the board (the caller deals with that case first)
  return function byThreats(c) {
    col = c; memo = new Map();
    nb.fill(0); nr.fill(0);
    for (let k = 0; k < B.nk; k++) for (let t = 0; t < 6; t++) { const x = col[K[k * 6 + t]]; if (x === 2) nb[k]++; else if (x === 1) nr[k]++; }
    return go(0);
  };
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

// ---------- the main check ----------
function checkStrategy(file) {
  const t0 = Date.now();
  let buf = fs.readFileSync(file);
  if (file.endsWith('.gz')) buf = zlib.gunzipSync(buf);
  const rows = buf.toString('latin1').split('\n');
  const firstRow = rows.find((r) => r !== '' && r[0] !== '#');
  if (!firstRow) reject('the file holds no stored replies');
  const M = firstRow.indexOf(' ');
  const N = Math.round((1 + Math.sqrt(1 + 8 * M)) / 2);
  if (M < 6 || N * (N - 1) / 2 !== M || N > 10) reject('cannot tell the board size from the file');
  const B = board(N), canon = makeCanon(B), byThreats = makeThreatSearch(B);
  const rowOk = new RegExp(`^[012]{${M}} \\d{1,2}$`);

  // load the strategy, relabel every entry into this program's own standard form
  const map = new Map(), col = new Uint8Array(M), out = new Uint8Array(M), perm = new Int32Array(N), inv = new Int32Array(N);
  let entries = 0;
  for (let ln = 0; ln < rows.length; ln++) {
    const row = rows[ln].replace(/\r$/, '');
    if (row === '' || row[0] === '#') continue;
    if (!rowOk.test(row)) reject(`line ${ln + 1} of the file is malformed`);
    for (let e = 0; e < M; e++) col[e] = row.charCodeAt(e) - 48;
    const mv = Number(row.slice(M + 1));
    if (mv >= M || col[mv] !== 0) reject(`line ${ln + 1}: Bob's stored reply ${mv} is not a free line`);
    canon(col, out, perm);
    for (let p = 0; p < N; p++) inv[perm[p]] = p;
    const mv2 = B.line(inv[B.ends[mv][0]], inv[B.ends[mv][1]]);
    const k = keyOf(out);
    if (map.has(k)) reject(`line ${ln + 1}: the same position is listed twice`);
    map.set(k, mv2);
    entries++;
  }
  console.log(`board: ${N} points, ${M} lines, ${B.nk} four-cliques.  loaded ${entries} stored replies`);

  // walk the whole game tree from the empty board
  const S = new Uint8Array(M), Q = new Uint8Array(M), C = new Uint8Array(M), C2 = new Uint8Array(M);
  const liveS = new Uint8Array(M), live = new Uint8Array(M);
  let moves = 0, atOnce = 0, threatWins = 0, stored = 0, usedEntries = 0, finishedByReply = 0;
  S.fill(0);
  analyse(B, S, liveS); paintDeadRed(S, liveS); canon(S, C);
  const root = keyOf(C), seen = new Set([root]), stack = [root];
  while (stack.length) {
    unKey(stack.pop(), S);
    analyse(B, S, liveS);
    if (blueK4) continue;                      // Bob has already won here
    let any = false;
    for (let a = 0; a < M; a++) {
      if (S[a] !== 0 || !liveS[a]) continue;   // after painting, every free line is live
      any = true; moves++;
      Q.set(S); Q[a] = 1;                      // Alice colours line a red
      analyse(B, Q, live);
      if (threats > 0) { atOnce++; continue; } // Bob finishes a blue 4-clique with his next line
      if (byThreats(Q)) { threatWins++; continue; }
      paintDeadRed(Q, live);
      canon(Q, C);
      const kq = keyOf(C);
      let mv = map.get(kq);
      if (mv === undefined) reject(`no reply stored for a position Bob can be put in: ${digits(C)}`);
      if (mv >= 64) mv -= 64; else { map.set(kq, mv + 64); usedEntries++; }
      if (C[mv] !== 0) reject(`stored reply ${mv} is not a free line in ${digits(C)}`);
      stored++;
      C[mv] = 2;                               // Bob colours his stored reply blue
      analyse(B, C, live);
      if (blueK4) { finishedByReply++; continue; }
      paintDeadRed(C, live); canon(C, C2);
      const ks = keyOf(C2);
      if (!seen.has(ks)) { seen.add(ks); stack.push(ks); }
    }
    if (!any) reject(`Alice to move, no blue 4-clique on the board and none can be made any more: ${digits(S)}`);
  }
  console.log(`positions with Alice to move: ${seen.size}   Alice moves followed: ${moves}`);
  console.log(`  Bob finishes a blue 4-clique at once: ${atOnce}   Bob wins by threats only: ${threatWins}   answered by a stored reply: ${stored}`);
  console.log(`stored replies used: ${usedEntries} of ${entries}`);
  console.log(`time: ${((Date.now() - t0) / 1000).toFixed(0)} s   peak memory: ${Math.round(process.resourceUsage().maxRSS / 1024)} MB`);
  console.log(`PASS: on ${N} points Bob, moving second, always completes a blue 4-clique ("Bob builds" game only; this is not the full clique game).`);
}

// ---------- brute-force confirmation of the lemmas on small boards ----------
function selftest(n) {
  const B = board(n), m = B.m, total = 3 ** m, byThreats = makeThreatSearch(B);
  const WA = new Uint8Array(total), WB = new Uint8Array(total); // 1 = Bob gets a blue 4-clique (Alice / Bob to move)
  const col = new Uint8Array(m).fill(2), live = new Uint8Array(m), pow = [];
  for (let e = 0; e < m; e++) pow.push(3 ** e);
  const next = () => { for (let e = 0; e < m; e++) { if (col[e] > 0) { col[e]--; break; } col[e] = 2; } };
  for (let c = total - 1; c >= 0; c--) { // a move only ever raises the code, so go from the top down
    analyse(B, col, live);
    let wa = 0, wb = 0;
    if (blueK4) wa = wb = 1;
    else {
      let free = 0;
      wa = 1;
      for (let e = 0; e < m; e++) if (col[e] === 0) {
        free++;
        if (!WB[c + pow[e]]) wa = 0;
        if (WA[c + 2 * pow[e]]) wb = 1;
      }
      if (!free) wa = 0;
    }
    WA[c] = wa; WB[c] = wb;
    next();
  }
  let f1 = 0, f2 = 0, f3 = 0, f4 = 0, dead = 0, th = 0, thr = 0;
  col.fill(2);
  for (let c = total - 1; c >= 0; c--) {
    analyse(B, col, live);
    const wa = WA[c], wb = WB[c];
    let nc = c;
    if (wa > wb) f1++;                                             // B1: having the move never hurts Bob
    for (let e = 0; e < m; e++) {
      if (col[e] === 0 && (WA[c + 2 * pow[e]] < wa || WB[c + 2 * pow[e]] < wb)) f1++; // B1: extra blue line
      if (!live[e]) nc += (1 - col[e]) * pow[e];
    }
    if (nc !== c) { dead++; if (WA[nc] !== wa || WB[nc] !== wb) f2++; } // B2
    if (!blueK4) {
      if (threats > 0) { thr++; if (!wb) f3++; }                   // a threat on the board, Bob to move
      else if (byThreats(col)) { th++; if (!wb) f4++; }            // "wins by threats only" really wins
    }
    next();
  }
  console.log(`${n} points: all ${total} colourings x both players to move, "Bob builds" game solved by plain brute force`);
  console.log(`  B1 (extra blue line / having the move never hurts Bob): ${f1} counterexamples`);
  console.log(`  B2 (painting non-live lines red changes nothing): ${dead} positions with such lines, ${f2} counterexamples`);
  console.log(`  threat on the board, Bob to move => Bob wins: ${thr} such positions, ${f3} counterexamples`);
  console.log(`  "wins by threats only" => Bob really wins: ${th} such positions, ${f4} counterexamples`);
  return f1 + f2 + f3 + f4;
}

function canonSelftest(n) { // relabelled copies of a position must get the same standard form
  const B = board(n), m = B.m, canon = makeCanon(B), a = new Uint8Array(m), b = new Uint8Array(m), o1 = new Uint8Array(m), o2 = new Uint8Array(m);
  let seed = 12345, bad = 0;
  const rnd = (k) => { seed = (Math.imul(seed, 1103515245) + 12345) >>> 0; return (seed >>> 8) % k; };
  for (let it = 0; it < 200000; it++) {
    const pr = rnd(5), pb = rnd(5);
    for (let e = 0; e < m; e++) { const x = rnd(10); a[e] = x < pr ? 1 : x < pr + pb ? 2 : 0; }
    const p = Array.from({ length: n }, (_, i) => i);
    for (let i = n - 1; i > 0; i--) { const j = rnd(i + 1); [p[i], p[j]] = [p[j], p[i]]; }
    for (let j = 1; j < n; j++) for (let i = 0; i < j; i++) b[B.line(p[i], p[j])] = a[B.line(i, j)];
    canon(a, o1); canon(b, o2);
    if (keyOf(o1) !== keyOf(o2)) bad++;
  }
  console.log(`relabelling: 200000 random ${n}-point positions, each compared with a shuffled copy: ${bad} mismatches`);
  return bad;
}

const args = process.argv.slice(2);
if (args[0] === '--selftest') {
  const bad = canonSelftest(10) + selftest(5) + selftest(6);
  console.log(bad === 0 ? 'SELFTEST PASS' : 'SELFTEST FAIL');
  process.exit(bad === 0 ? 0 : 1);
} else if (args[0]) {
  checkStrategy(args[0]);
} else {
  console.log('usage: node checker/check10.js <strategy file>   |   node checker/check10.js --selftest');
  process.exit(2);
}
