#!/usr/bin/env node
// Sabotage tests for check10c.js: feed it broken strategy files and see that it refuses them.
//
// Part 0 (5 points): every one of the 59,049 colourings of the board is handed to the checker as a
//   starting position with Alice to move and an empty strategy file. The checker must say "Bob wins"
//   exactly when the truth table (worked out here straight from the rules) says so. This covers
//   boards where Bob is already beaten or stuck, which a checker must refuse and not wave through.
// Part 1 (5 and 6 points, small enough to know the truth): the true winner of every position is
//   worked out here straight from the rules. A correct strategy file is built from that table, then
//   every reply in it is swapped for every other possible reply. The table says which swaps lose.
//   The checker must reject every losing swap of a row it uses, and accept the rest.
//   (A row the checker never needs, because it can see the win without it, is never read.)
//   Games start from the empty board or from a random early board where Bob can still win.
// Part 2 (10 points, the real file): damaged rows must be rejected on reading; changed replies are
//   tried within a budget and the outcome is reported as it is.
//
// usage: node checker/corrupt_test10c.js [strategy file] [search steps per changed reply] [how many changed replies]
'use strict';
const fs = require('fs'), path = require('path');
const C = require('./check10c.js');
const dir = path.join(__dirname, '..', 'runs', 'corrupt10c');
fs.mkdirSync(dir, { recursive: true });
const tmp = path.join(dir, 'bad.txt');
let failures = 0;

// Run the checker's own steps on a list of rows. known: positions already proved (true whatever the file says).
function judge(lines, G, S, canon, known, skip, budget, start) {
  fs.writeFileSync(tmp, lines.join('\n') + '\n');
  let W;
  try { W = C.walk(G, S, canon, C.loadStrategy(tmp, G, S, canon), start); } catch (e) {
    if (!(e instanceof C.Reject)) throw e;
    return { v: 'REJECT', how: 'reading', why: e.message };
  }
  const todo = W.groups.flat().filter((id) => !known.has(id) && !(skip && skip.has(id)));
  let open = 0, steps = 0;
  for (const lim of budget === Infinity ? [Infinity] : [20000, budget]) {
    open = 0;
    for (const id of todo) {
      const r = C.runTask(S, id, lim);
      steps += S.nodes();
      if (S.aborted()) { open++; continue; }
      if (r === 0) return { v: 'REJECT', how: 'search', steps, why: `cannot prove that Bob wins from ${id.slice(1)} with ${id[0] === 'A' ? 'Alice' : 'Bob'} to move` };
      if (budget === Infinity) known.add(id);
    }
    if (!open) break;
  }
  return { v: open ? 'UNDECIDED' : 'PASS', tasks: todo.length, open, steps, used: W.usedKeys };
}

// ---------- Part 0 ----------
function everyStart(n, a, b) {
  const G = C.geom(n, a, b), m = G.m, N = 3 ** m, S = C.makeState(G, 16), canon = C.makeCanon(G);
  const pw = Array.from({ length: m }, (_, i) => 3 ** i);
  const VA = new Uint8Array(N), VB = new Uint8Array(N), col = new Uint8Array(m);
  const decode = (idx) => { let v = idx, free = 0; for (let e = 0; e < m; e++) { col[e] = v % 3; v = (v - col[e]) / 3; if (!col[e]) free++; } return free; };
  for (let idx = N - 1; idx >= 0; idx--) { // true winner of every position, from the rules alone
    if (!decode(idx)) { VA[idx] = VB[idx] = C.plainVerdict(G, col); continue; }
    let x = 1, y = 0;
    for (let e = 0; e < m; e++) if (!col[e]) { if (!VB[idx + pw[e]]) x = 0; if (VA[idx + 2 * pw[e]]) y = 1; }
    VA[idx] = x; VB[idx] = y;
  }
  const empty = new Map(), known = new Set();
  let bob = 0, wrongAccept = 0, wrongReject = 0, stuck = 0;
  for (let idx = 0; idx < N; idx++) {
    decode(idx);
    let got = 1;
    try {
      const W = C.walk(G, S, canon, empty, col);
      for (const id of W.groups.flat()) {
        if (known.has(id)) continue;
        if (C.runTask(S, id, Infinity) === 0) { got = 0; break; }
        known.add(id);
      }
    } catch (e) {
      if (!(e instanceof C.Reject)) throw e;
      got = 0;
      if (/stuck/.test(e.message)) stuck++;
    }
    if (VA[idx]) { bob++; if (!got) wrongReject++; } else if (got) wrongAccept++;
  }
  console.log(`${n} points, blue ${a}-clique and no red ${b}-clique, every board as a start: Bob truly wins ${bob} of ${N}; checker accepted ${wrongAccept} boards it should refuse, refused ${wrongReject} it should accept (${stuck} refused because Bob was stuck)`);
  failures += wrongAccept + wrongReject;
  return N - bob;
}

// ---------- Part 1 ----------
function small(n, a, b, minFree, files) {
  const G = C.geom(n, a, b), m = G.m, N = 3 ** m, S = C.makeState(G, 16), canon = C.makeCanon(G);
  const pw = Array.from({ length: m }, (_, i) => 3 ** i);
  const VA = new Uint8Array(N), VB = new Uint8Array(N), col = new Uint8Array(m), nc = new Uint8Array(m), out = new Uint8Array(m);
  for (let idx = N - 1; idx >= 0; idx--) { // true winner of every position, from the rules alone
    let v = idx, free = 0;
    for (let e = 0; e < m; e++) { col[e] = v % 3; v = (v - col[e]) / 3; if (!col[e]) free++; }
    if (!free) { VA[idx] = VB[idx] = C.plainVerdict(G, col); continue; }
    let x = 1, y = 0;
    for (let e = 0; e < m; e++) if (!col[e]) { if (!VB[idx + pw[e]]) x = 0; if (VA[idx + 2 * pw[e]]) y = 1; }
    VA[idx] = x; VB[idx] = y;
  }
  const index = (s) => { let j = 0; for (let e = 0; e < m; e++) j += (s.charCodeAt(e) - 48) * pw[e]; return j; };
  const key = (c) => { S.load(c); S.norm(nc); canon(nc, out, null); return out.join(''); };
  let seed = n * 1000 + a * 10 + b;
  const next = () => { seed ^= seed << 13; seed >>>= 0; seed ^= seed >>> 17; seed ^= seed << 5; seed >>>= 0; return seed; };
  const known = new Set();
  let made = 0, nrows = 0, tried = 0, must = 0, wrongAccept = 0, wrongReject = 0, baseBad = 0;
  for (let t = 0; t < 20000 && made < files; t++) {
    // a start board: empty, or a few random red and blue lines, Alice to move, Bob able to win
    const start = new Uint8Array(m), pairs = t === 0 ? 0 : 1 + next() % 4;
    for (const c of [1, 2]) for (let i = 0; i < pairs;) { const e = next() % m; if (!start[e]) { start[e] = c; i++; } }
    if (!VA[index(start.join(''))]) continue;
    // a correct strategy file for the early part of the game from there
    const rows = new Map(), stack = [start.slice()];
    while (stack.length) {
      const p = stack.pop();
      for (let e = 0; e < m; e++) {
        if (p[e]) continue;
        p[e] = 1; const q = key(p); p[e] = 0;
        if (rows.has(q)) continue;
        const qi = index(q);
        let free = 0, r = -1;
        for (let f = 0; f < m; f++) if (q[f] === '0') { free++; if (r < 0 && VA[qi + 2 * pw[f]]) r = f; }
        if (free < minFree || r < 0) continue;
        rows.set(q, r);
        const nx = Uint8Array.from(q, (ch) => +ch); nx[r] = 2;
        stack.push(nx);
      }
    }
    if (rows.size < 4) continue;
    const list = [...rows].map(([q, r]) => `${q} ${r}`);
    const base = judge(list, G, S, canon, known, null, Infinity, start);
    if (base.v !== 'PASS') { baseBad++; continue; }
    made++; nrows += list.length;
    for (let i = 0; i < list.length; i++) {
      const q = list[i].slice(0, m), r0 = +list[i].slice(m + 1), qi = index(q), used = base.used.has(q);
      for (let f = 0; f < m; f++) {
        if (q[f] !== '0' || f === r0) continue;
        const alt = list.slice(); alt[i] = `${q} ${f}`;
        const loses = used && !VA[qi + 2 * pw[f]], got = judge(alt, G, S, canon, known, null, Infinity, start).v;
        tried++;
        if (loses) { must++; if (got !== 'REJECT') wrongAccept++; } else if (got !== 'PASS') wrongReject++;
      }
    }
  }
  console.log(`${n} points, blue ${a}-clique and no red ${b}-clique: ${made} correct files (${nrows} rows) pass; ${tried} single replies changed: ${must} lose and must be rejected, ${wrongAccept} of them accepted; ${tried - must} must still pass, ${wrongReject} of them rejected${baseBad ? `; ${baseBad} CORRECT FILES REJECTED` : ''}`);
  failures += wrongAccept + wrongReject + baseBad;
  return must;
}

// ---------- Part 2 ----------
function real(file, budget, count) {
  const G = C.geom(10, 4, 5), m = G.m, S = C.makeState(G, 21), canon = C.makeCanon(G);
  const rows = fs.readFileSync(file, 'latin1').split('\n').map((s) => s.replace(/\r$/, '')).filter((s) => s && s[0] !== '#');
  const good = new Set(C.walk(G, S, canon, C.loadStrategy(file, G, S, canon)).groups.flat());
  const none = new Set();
  const row = (i) => ({ q: rows[i].slice(0, m), r: +rows[i].slice(m + 1) });
  const withRow = (i, s) => { const x = rows.slice(); x[i] = s; return x; };
  const tests = [];
  { const { q, r } = row(10); tests.push(['a row one digit short', withRow(10, `${q.slice(1)} ${r}`)]); }
  { const { q, r } = row(20); tests.push(['a digit 3 in a position', withRow(20, `3${q.slice(1)} ${r}`)]); }
  { const { q } = row(30); tests.push(['reply number 45 (no such line)', withRow(30, `${q} 45`)]); }
  { const { q } = row(40); tests.push(['reply on a line that is already coloured', withRow(40, `${q} ${q.search(/[12]/)}`)]); }
  { const { q } = row(50); tests.push(['a row with no reply', withRow(50, q)]); }
  tests.push(['a line of text in the middle', rows.slice(0, 60).concat(['hello'], rows.slice(60))]);
  tests.push(['the same row twice', rows.concat([rows[70]])]);
  { // the same position with the points renamed, and a different reply
    const { q, r } = row(80), p = [3, 7, 0, 9, 1, 8, 2, 6, 4, 5], c = Array(m).fill('0');
    for (let j = 1; j < G.n; j++) for (let i = 0; i < j; i++) c[G.line(p[i], p[j])] = q[G.line(i, j)];
    const r2 = G.line(p[G.ends[r][0]], p[G.ends[r][1]]);
    tests.push(['a renamed copy of a row with a different reply', rows.concat([`${c.join('')} ${c.findIndex((ch, e) => ch === '0' && e !== r2)}`])]);
  }
  { // an extra row for a position the game never reaches: harmless, must still pass
    const c = Array(m).fill('0');
    for (let j = 1; j < 5; j++) for (let i = 0; i < j; i++) c[G.line(i, j)] = '1';
    c[G.line(3, 4)] = '0';
    tests.push(['an extra row for a position that never comes up (harmless, must not be rejected)', rows.concat([`${c.join('')} ${G.line(8, 9)}`]), true]);
  }
  let rejected = 0, must = 0;
  for (const [what, lines, control] of tests) {
    const res = judge(lines, G, S, canon, none, good, 20000);
    if (control) { console.log(`control   ${what}: ${res.v}`); if (res.v !== 'PASS') failures++; continue; }
    must++;
    if (res.v === 'REJECT') rejected++; else failures++;
    console.log(`${res.v === 'REJECT' ? 'REJECTED ' : 'ACCEPTED!'} ${what}${res.why ? ' -- ' + res.why : ''}`);
  }
  console.log(`damaged files: ${rejected} of ${must} rejected`);
  // changed replies: rows where the stored reply blocks the most, reply moved to the line that helps Bob least
  const cols = new Uint8Array(m), tally = { REJECT: 0, PASS: 0, UNDECIDED: 0 }, order = [];
  for (let i = 0; i < rows.length; i++) {
    const { q, r } = row(i);
    for (let e = 0; e < m; e++) cols[e] = q.charCodeAt(e) - 48;
    S.load(cols);
    order.push([S.wB[r], i]);
  }
  order.sort((x, y) => y[0] - x[0] || x[1] - y[1]);
  for (let t = 0; t < count; t++) {
    const i = order[t][1], { q, r } = row(i);
    for (let e = 0; e < m; e++) cols[e] = q.charCodeAt(e) - 48;
    S.load(cols);
    let f = -1, low = Infinity;
    for (let e = 0; e < m; e++) if (cols[e] === 0 && e !== r && S.isFree(e)) { const s = 16 * S.wA[e] + S.wB[e]; if (s < low) { low = s; f = e; } }
    const res = judge(withRow(i, `${q} ${f}`), G, S, canon, none, good, budget);
    tally[res.v]++;
    console.log(`${res.v.padEnd(9)} row ${i}: reply ${r} changed to ${f} (${res.steps} search steps)${res.why ? ' -- ' + res.why : ''}`);
  }
  console.log(`changed replies on the real file: ${tally.REJECT} rejected, ${tally.PASS} accepted because the new reply also wins (proved by the checker's own search), ${tally.UNDECIDED} not settled within this test's budget`);
  return tally;
}

const file = process.argv[2] || path.join(__dirname, '..', 'certificate', 'strategy-10-combined-top.txt');
const budget = +(process.argv[3] || 1500000), count = +(process.argv[4] || 12);
if (process.argv[5] !== 'skip0') for (const [n, a, b] of [[5, 3, 4], [5, 3, 3], [5, 4, 3], [5, 4, 5], [4, 3, 3]]) everyStart(n, a, b);
if (process.argv[5] === 'only0') process.exit(failures === 0 ? 0 : 1);
let mustReject = 0;
for (const [n, a, b, f] of [[6, 3, 3, 6], [6, 3, 4, 6], [6, 4, 3, 6], [6, 4, 5, 6], [5, 3, 4, 4], [5, 3, 3, 4]]) mustReject += small(n, a, b, f, 12);
if (mustReject < 100) { console.log('too few losing changes to call this a test'); failures++; }
real(file, budget, count);
console.log(failures === 0 ? 'SABOTAGE TESTS PASS' : `SABOTAGE TESTS FAIL (${failures})`);
process.exit(failures === 0 ? 0 : 1);
