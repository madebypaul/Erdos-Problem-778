#!/usr/bin/env node
// Independent checker for the "combined game" on 10 points.
// Written in JavaScript; it shares no code with the Rust solver and never asks it anything.
//
// The combined game: Alice colours a line red, Bob colours a line blue, in turn, Alice first, until
// every line is coloured. Bob wins the combined game if the full board has a blue 4-clique AND no red
// 5-clique. If Bob can always do that, the largest red clique is at most 4 and the largest blue clique
// is at least 4, so Bob wins the real clique game (ties go to Bob).
//
// What this program does:
//   1. reads Bob's stored replies (a small file) and follows them from the empty board against
//      every move of Alice;
//   2. every position the file does not cover is handed to this program's own search, which must
//      prove "Bob wins from here" with no help from the file or the solver.
// It prints PASS only if every such position was proved. The search may only say "Bob wins" for
// reasons proved in docs/n10.md (rules E1, E1', E2', S2, R4' and the wasted-line rules D1, D2);
// everything else in it (move order, which Bob moves to try) cannot make a wrong "Bob wins".
'use strict';
const fs = require('fs'), path = require('path'), os = require('os');
const { Worker, isMainThread, parentPort, workerData } = require('worker_threads');

class Reject extends Error {}
const reject = (msg) => { throw new Reject(msg); };

// ---------- the board ----------
// n points; blue target: a points all joined in blue; red target: b points all joined in red.
function geom(n, a, b) {
  const m = n * (n - 1) / 2;
  const line = (i, j) => (i < j ? j * (j - 1) / 2 + i : i * (i - 1) / 2 + j); // line number of points i,j
  const ends = [];
  for (let j = 1; j < n; j++) for (let i = 0; i < j; i++) ends[line(i, j)] = [i, j];
  const side = (k) => {
    const list = [], p = [];
    (function rec(s) {
      if (p.length === k) {
        const q = [];
        for (let y = 1; y < k; y++) for (let x = 0; x < y; x++) q.push(line(p[x], p[y]));
        list.push(q);
        return;
      }
      for (let v = s; v < n; v++) { p.push(v); rec(v + 1); p.pop(); }
    })(0);
    const at = Array.from({ length: m }, () => []);
    list.forEach((q, i) => q.forEach((e) => at[e].push(i)));
    return { list, num: list.length, size: k * (k - 1) / 2, flat: Int32Array.from(list.flat()), at: at.map((x) => Int32Array.from(x)) };
  };
  return { n, m, a, b, line, ends, A: side(a), B: side(b) };
}

// the rules of the game read straight off a full board: 1 if Bob has won
function plainVerdict(G, c) {
  let blue = false;
  for (const q of G.A.list) if (q.every((e) => c[e] === 2)) { blue = true; break; }
  if (!blue) return 0;
  for (const q of G.B.list) if (q.every((e) => c[e] === 1)) return 0;
  return 1;
}

// ---------- a position, with running totals, and the search ----------
// Colours: 0 free, 1 red (Alice), 2 blue (Bob).
// A blue target is "live" while it has no red line; a red target is "live" while it has no blue line.
function makeState(G, ttBits) {
  const m = G.m, SA = G.A.size, SB = G.B.size, nA = G.A.num, nB = G.B.num;
  const LA = G.A.flat, LB = G.B.flat, atA = G.A.at, atB = G.B.at;
  const TA = 1 << SA, HA = TA >> 1, TB = 1 << SB, HB = TB >> 1, BIG = 1 << 30;
  const col = new Uint8Array(m);
  const rA = new Int32Array(nA), bA = new Int32Array(nA), rB = new Int32Array(nB), bB = new Int32Array(nB);
  // per line: wA = sum of 2^(blue lines) over live blue targets through it, cA = how many of them;
  //           wB = sum of 2^(red lines) over live red targets through it, cB = how many of them
  const wA = new Int32Array(m), cA = new Int32Array(m), wB = new Int32Array(m), cB = new Int32Array(m);
  // phiA, phiB: the same sums over the whole board; nAt / nBt: live targets one line short;
  // nbA: finished blue targets; nrB: finished red targets
  let phiA = 0, phiB = 0, nAt = 0, nBt = 0, nbA = 0, nrB = 0;
  const mLo = new Int32Array(nB), mHi = new Int32Array(nB);
  for (let k = 0; k < nB; k++) for (let t = k * SB; t < k * SB + SB; t++) { const f = LB[t]; if (f < 32) mLo[k] |= 1 << f; else mHi[k] |= 1 << (f - 32); }

  function reset() {
    col.fill(0); rA.fill(0); bA.fill(0); rB.fill(0); bB.fill(0);
    for (let e = 0; e < m; e++) { wA[e] = cA[e] = atA[e].length; wB[e] = cB[e] = atB[e].length; }
    phiA = nA; phiB = nB; nAt = nBt = nbA = nrB = 0;
  }
  function red(e) {
    col[e] = 1;
    const qa = atA[e], qb = atB[e];
    for (let i = 0; i < qa.length; i++) {
      const k = qa[i];
      if (rA[k]++ === 0) {
        const w = 1 << bA[k]; phiA -= w; if (bA[k] === SA - 1) nAt--;
        for (let t = k * SA, z = t + SA; t < z; t++) { const f = LA[t]; wA[f] -= w; cA[f]--; }
      }
    }
    for (let i = 0; i < qb.length; i++) {
      const k = qb[i];
      if (bB[k] === 0) {
        const w = 1 << rB[k]; phiB += w;
        for (let t = k * SB, z = t + SB; t < z; t++) wB[LB[t]] += w;
        const r = ++rB[k]; if (r === SB - 1) nBt++; else if (r === SB) { nBt--; nrB++; }
      } else rB[k]++;
    }
  }
  function unred(e) {
    col[e] = 0;
    const qa = atA[e], qb = atB[e];
    for (let i = 0; i < qa.length; i++) {
      const k = qa[i];
      if (--rA[k] === 0) {
        const w = 1 << bA[k]; phiA += w; if (bA[k] === SA - 1) nAt++;
        for (let t = k * SA, z = t + SA; t < z; t++) { const f = LA[t]; wA[f] += w; cA[f]++; }
      }
    }
    for (let i = 0; i < qb.length; i++) {
      const k = qb[i];
      if (bB[k] === 0) {
        const r = rB[k]--; if (r === SB - 1) nBt--; else if (r === SB) { nBt++; nrB--; }
        const w = 1 << rB[k]; phiB -= w;
        for (let t = k * SB, z = t + SB; t < z; t++) wB[LB[t]] -= w;
      } else rB[k]--;
    }
  }
  function blue(e) {
    col[e] = 2;
    const qa = atA[e], qb = atB[e];
    for (let i = 0; i < qa.length; i++) {
      const k = qa[i];
      if (rA[k] === 0) {
        const w = 1 << bA[k]; phiA += w;
        for (let t = k * SA, z = t + SA; t < z; t++) wA[LA[t]] += w;
        const v = ++bA[k]; if (v === SA - 1) nAt++; else if (v === SA) { nAt--; nbA++; }
      } else bA[k]++;
    }
    for (let i = 0; i < qb.length; i++) {
      const k = qb[i];
      if (bB[k]++ === 0) {
        const w = 1 << rB[k]; phiB -= w; if (rB[k] === SB - 1) nBt--;
        for (let t = k * SB, z = t + SB; t < z; t++) { const f = LB[t]; wB[f] -= w; cB[f]--; }
      }
    }
  }
  function unblue(e) {
    col[e] = 0;
    const qa = atA[e], qb = atB[e];
    for (let i = 0; i < qa.length; i++) {
      const k = qa[i];
      if (rA[k] === 0) {
        const v = bA[k]--; if (v === SA - 1) nAt--; else if (v === SA) { nAt++; nbA--; }
        const w = 1 << bA[k]; phiA -= w;
        for (let t = k * SA, z = t + SA; t < z; t++) wA[LA[t]] -= w;
      } else bA[k]--;
    }
    for (let i = 0; i < qb.length; i++) {
      const k = qb[i];
      if (--bB[k] === 0) {
        const w = 1 << rB[k]; phiB += w; if (rB[k] === SB - 1) nBt++;
        for (let t = k * SB, z = t + SB; t < z; t++) { const f = LB[t]; wB[f] += w; cB[f]++; }
      }
    }
  }
  function load(c) { reset(); for (let e = 0; e < m; e++) if (c[e] === 1) red(e); else if (c[e] === 2) blue(e); }

  // Wasted lines (rules D1, D2). Before any blue target is finished: a free line in no live target
  // of either colour is counted as red. Once a blue target is finished: every line outside all live
  // red targets is counted as blue. Neither changes who wins.
  function norm(out) {
    const pb = nbA > 0;
    for (let e = 0; e < m; e++) {
      let c = col[e];
      if (pb) { if (cB[e] === 0) c = 2; } else if (c === 0 && cA[e] === 0 && cB[e] === 0) c = 1;
      out[e] = c;
    }
  }
  const isFree = (e) => col[e] === 0 && (nbA > 0 ? cB[e] > 0 : (cA[e] > 0 || cB[e] > 0));

  // ---- helpers used only to order moves, to pick which Bob moves to try, or to say "not proved" ----
  let tc = 0, tf = -1;
  function threatsB() { // free lines on which Alice would finish a red target
    tc = 0; tf = -1;
    for (let e = 0; e < m; e++) if (col[e] === 0 && wB[e] >= HB) {
      const q = atB[e];
      for (let i = 0; i < q.length; i++) { const k = q[i]; if (bB[k] === 0 && rB[k] === SB - 1) { if (tc++ === 0) tf = e; break; } }
    }
  }
  function completesA(e) { // would a blue line here finish a blue target?
    if (wA[e] < HA) return false;
    const q = atA[e];
    for (let i = 0; i < q.length; i++) { const k = q[i]; if (rA[k] === 0 && bA[k] === SA - 1) return true; }
    return false;
  }
  function threatsA() { tc = 0; tf = -1; for (let e = 0; e < m; e++) if (col[e] === 0 && completesA(e)) { if (tc++ === 0) tf = e; } }
  function doubleA(e) {
    let o = -1;
    const q = atA[e];
    for (let i = 0; i < q.length; i++) {
      const k = q[i];
      if (rA[k] !== 0 || bA[k] !== SA - 2) continue;
      let f = -1;
      for (let t = k * SA, z = t + SA; t < z; t++) { const g = LA[t]; if (g !== e && col[g] === 0) { f = g; break; } }
      if (o < 0) o = f; else if (f !== o) return true;
    }
    return false;
  }
  function doubleB(e) {
    let o = -1;
    const q = atB[e];
    for (let i = 0; i < q.length; i++) {
      const k = q[i];
      if (bB[k] !== 0 || rB[k] !== SB - 2) continue;
      let f = -1;
      for (let t = k * SB, z = t + SB; t < z; t++) { const g = LB[t]; if (g !== e && col[g] === 0) { f = g; break; } }
      if (o < 0) o = f; else if (f !== o) return true;
    }
    return false;
  }
  function domB(e, pb) { // is there another free line that blocks everything e blocks, and more?
    const ce = cB[e], q = atB[e];
    let lo = -1, hi = -1;
    for (let i = 0; i < q.length; i++) { const k = q[i]; if (bB[k] === 0) { lo &= mLo[k]; hi &= mHi[k]; } }
    for (let x = 0; x < m; x++) {
      if (x === e || col[x] !== 0) continue;
      if (((x < 32 ? lo >>> x : hi >>> (x - 32)) & 1) === 0) continue;
      const cx = cB[x];
      if (cx > ce || (cx === ce && ((!pb && cA[x] > 0) || x < e))) return true;
    }
    return false;
  }

  // ---- the search: returns 1 only when "Bob wins from here" is proved, 0 otherwise ----
  let nodes = 0, lim = Infinity, aborted = false;
  const mv = new Int32Array(64 * 64), sc = new Int32Array(64 * 64);
  const T = new Int32Array(16 << ttBits), bmask = (1 << ttBits) - 1;

  function search(alice, d) {
    if (nrB > 0) return 0; // a red target is finished
    const base = d << 6;
    let nm = 0;
    if (nbA > 0) {
      // Bob already has his blue target: he only has to stop every red target.
      if (phiB === 0) return 1; // no live red target left
      let mB = 0;
      for (let e = 0; e < m; e++) if (col[e] === 0 && wB[e] > mB) mB = wB[e];
      if (alice) {
        if (nBt > 0) return 0;
        if (phiB + mB < TB) return 1; // rule E2'
        for (let e = 0; e < m; e++) if (col[e] === 0 && cB[e] > 0) {
          const w = wB[e];
          mv[base + nm] = e; sc[base + nm++] = (w >= HB && doubleB(e)) ? w + BIG : w;
        }
      } else {
        if (phiB < TB || phiB - mB < HB) return 1; // rules E1, E1'
        if (nBt > 0) { threatsB(); if (tc >= 2) return 0; mv[base] = tf; sc[base] = 0; nm = 1; }
        else for (let e = 0; e < m; e++) if (col[e] === 0 && cB[e] > 0 && !domB(e, true)) { mv[base + nm] = e; sc[base + nm++] = wB[e]; }
      }
    } else {
      // No blue target yet.
      if (phiA === 0) return 0;
      let mA = 0;
      for (let e = 0; e < m; e++) if (col[e] === 0 && wA[e] > mA) mA = wA[e];
      if (alice) {
        if (nBt > 0) return 0;
        if (phiA < TA || phiA - mA < HA) return 0;
        if (nAt > 0) {
          threatsA();
          const one = tc === 1 ? tf : -1;
          let cut = 0;
          for (let e = 0; e < m; e++) {
            if (col[e] !== 0 || (cA[e] === 0 && cB[e] === 0)) continue;
            if (e !== one && phiB + wB[e] < HB) { cut++; continue; } // rule R4': this move loses at once
            mv[base + nm] = e; sc[base + nm++] = 16 * wA[e] + wB[e] + (e === one ? BIG : 0);
          }
          if (nm === 0) return cut > 0 ? 1 : 0;
        } else {
          for (let e = 0; e < m; e++) {
            if (col[e] !== 0 || (cA[e] === 0 && cB[e] === 0)) continue;
            const w = wB[e];
            mv[base + nm] = e; sc[base + nm++] = 16 * wA[e] + w + ((w >= HB && doubleB(e)) ? BIG : 0);
          }
        }
      } else {
        if (phiA + mA < TA) return 0;
        if (nBt > 0) { threatsB(); if (tc >= 2) return 0; mv[base] = tf; sc[base] = 0; nm = 1; }
        else for (let e = 0; e < m; e++) {
          if (col[e] !== 0 || (cA[e] === 0 && cB[e] === 0)) continue;
          const fin = nAt > 0 && completesA(e);
          if (fin && phiB - wB[e] < HB) return 1; // rule S2
          if (cA[e] === 0 && domB(e, false)) continue;
          let s = 16 * wA[e] + wB[e];
          if (fin) s += BIG; else if (wA[e] >= HA && doubleA(e)) s += BIG >> 1;
          mv[base + nm] = e; sc[base + nm++] = s;
        }
      }
    }
    if (nm === 0) return 0;
    if (nodes >= lim) { aborted = true; return 0; }
    nodes++;
    // exact key of the position after the wasted-line rules, plus whose move it is
    const pb = nbA > 0;
    let k0 = (alice ? 1 << 30 : 0) | (pb ? 1 << 31 : 0), k1 = 0, k2 = 0;
    for (let e = 0; e < m; e++) {
      let c = col[e];
      if (pb) { if (cB[e] === 0) c = 2; } else if (c === 0 && cA[e] === 0 && cB[e] === 0) c = 1;
      if (e < 15) k0 |= c << (2 * e); else if (e < 30) k1 |= c << (2 * (e - 15)); else k2 |= c << (2 * (e - 30));
    }
    let h = Math.imul(k0, 0x9e3779b1) ^ Math.imul(k1 ^ 0x7f4a7c15, 0x85ebca6b) ^ Math.imul(k2 ^ 0x165667b1, 0xc2b2ae35);
    h ^= h >>> 15; h = Math.imul(h, 0x2c1b3c6d); h ^= h >>> 12; h = Math.imul(h, 0x297a2d39); h ^= h >>> 15;
    const bk = (h & bmask) << 4;
    for (let i = bk; i < bk + 16; i += 4) if (T[i + 3] !== 0 && T[i] === k0 && T[i + 1] === k1 && T[i + 2] === k2) return (T[i + 3] & 3) === 1 ? 1 : 0;
    for (let i = 1; i < nm; i++) { // best-looking moves first
      const s = sc[base + i], e = mv[base + i];
      let j = i;
      while (j > 0 && sc[base + j - 1] < s) { sc[base + j] = sc[base + j - 1]; mv[base + j] = mv[base + j - 1]; j--; }
      sc[base + j] = s; mv[base + j] = e;
    }
    const n0 = nodes;
    let res;
    if (alice) { // Bob wins only if he wins after every move of Alice
      res = 1;
      for (let i = 0; i < nm; i++) {
        const e = mv[base + i];
        red(e); const r = search(false, d + 1); unred(e);
        if (aborted) return 0;
        if (r === 0) { res = 0; break; }
      }
    } else { // Bob wins if one of the moves tried wins
      res = 0;
      for (let i = 0; i < nm; i++) {
        const e = mv[base + i];
        blue(e); const r = search(true, d + 1); unblue(e);
        if (aborted) return 0;
        if (r === 1) { res = 1; break; }
      }
    }
    let slot = bk, small = 0x7fffffff;
    for (let i = bk; i < bk + 16; i += 4) {
      const v = T[i + 3];
      if (v === 0) { slot = i; break; }
      if ((v >>> 2) < small) { small = v >>> 2; slot = i; }
    }
    T[slot] = k0; T[slot + 1] = k1; T[slot + 2] = k2;
    T[slot + 3] = (Math.min(nodes - n0 + 1, 0x1fffffff) << 2) | (res === 1 ? 1 : 2);
    return res;
  }
  // limit 0 = only the rules that answer on sight; Infinity = search to the end
  function solve(alice, limit) { nodes = 0; lim = limit; aborted = false; return search(alice, 0); }

  reset();
  return {
    col, wA, wB, reset, load, red, unred, blue, unblue, norm, isFree, solve,
    nodes: () => nodes, aborted: () => aborted, redDone: () => nrB > 0, blueDone: () => nbA > 0,
    snap: () => [phiA, phiB, nAt, nBt, nbA, nrB].join() + '|' + [wA, cA, wB, cB, rA, bA, rB, bB].map((x) => x.join()).join('|'),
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

// ---------- Bob's stored replies ----------
// Each row is taken as: "in this position, Bob to move, Bob colours this line". Rows are stored under
// a standard relabelling of the points, worked out here, so the labelling in the file does not matter.
function loadStrategy(file, G, S, canon) {
  const m = G.m, map = new Map();
  const cols = new Uint8Array(m), nc = new Uint8Array(m), out = new Uint8Array(m), perm = new Int32Array(G.n), inv = new Int32Array(G.n);
  const re = new RegExp(`^[012]{${m}} \\d{1,2}$`);
  let ln = 0;
  for (const raw of fs.readFileSync(file, 'latin1').split('\n')) {
    ln++;
    const s = raw.replace(/\r$/, '');
    if (s === '' || s[0] === '#') continue;
    if (!re.test(s)) reject(`strategy line ${ln}: not "<${m} digits 0/1/2> <line number>"`);
    const r = +s.slice(m + 1);
    for (let e = 0; e < m; e++) cols[e] = s.charCodeAt(e) - 48;
    if (r >= m || cols[r] !== 0) reject(`strategy line ${ln}: the reply is not a free line`);
    S.load(cols); S.norm(nc);
    if (nc[r] !== 0) reject(`strategy line ${ln}: the reply is a wasted line`);
    canon(nc, out, perm);
    for (let p = 0; p < G.n; p++) inv[perm[p]] = p;
    const k = out.join('');
    if (map.has(k)) reject(`strategy line ${ln}: the same position appears twice`);
    map.set(k, G.line(inv[G.ends[r][0]], inv[G.ends[r][1]]));
  }
  return map;
}

// Follow the stored replies from the empty board against every move of Alice.
// Returns the positions that the file does not settle; each must be proved by search.
// A row is only looked at when the walk reaches its position and cannot settle it on sight.
// (start: tests only, a board to begin from instead of the empty one.)
// A task is 'A' or 'B' (who is to move) followed by the position.
function walk(G, S, canon, strat, start) {
  const m = G.m, cols = new Uint8Array(m), nc = new Uint8Array(m), out = new Uint8Array(m);
  const seenA = new Set(), seenB = new Set(), ids = new Set(), stack = [], groups = [];
  let expanded = 0, onSight = 0;
  const here = () => { S.norm(nc); canon(nc, out, null); return out.join(''); };
  const set = (k) => { for (let e = 0; e < m; e++) cols[e] = k.charCodeAt(e) - 48; S.load(cols); };
  const pushA = () => { // Alice to move
    if (S.solve(true, 0) === 1) { onSight++; return; }
    const k = here();
    if (!seenA.has(k)) { seenA.add(k); stack.push(k); }
  };
  if (start) S.load(start); else S.reset();
  pushA();
  while (stack.length) {
    const key = stack.pop();
    expanded++;
    set(key);
    const kids = [];
    let hits = 0, moves = 0;
    for (let e = 0; e < m; e++) {
      if (!S.isFree(e)) continue;
      moves++;
      S.red(e);
      if (S.redDone()) reject(`Alice finishes a red clique: position ${key}, Alice to move, takes line ${e}`);
      if (S.solve(false, 0) === 1) onSight++;
      else { const k = here(), hit = strat.has(k); if (hit) hits++; kids.push({ k, hit }); }
      S.unred(e);
    }
    // No useful line left for Alice and the position was not settled on sight:
    // Bob can no longer reach his goal from here, so the file has led him into a lost position.
    if (moves === 0) reject(`Bob is stuck: position ${key}, Alice to move, no line left that could still help Bob`);
    const group = [];
    const task = (id) => { if (!ids.has(id)) { ids.add(id); group.push(id); } };
    if (kids.length && hits === 0) task('A' + key); // nothing below is in the file: search the whole position
    else for (const { k, hit } of kids) {
      if (!hit) { task('B' + k); continue; }
      if (seenB.has(k)) continue;
      seenB.add(k);
      set(k);
      const r = strat.get(k);
      if (!S.isFree(r)) throw new Error('internal: stored reply not free');
      S.blue(r); pushA();
    }
    if (group.length) groups.push(group);
  }
  return { groups, tasks: ids.size, expanded, used: seenB.size, usedKeys: seenB, onSight };
}

function runTask(S, id, limit) {
  const cols = new Uint8Array(id.length - 1);
  for (let e = 0; e < cols.length; e++) cols[e] = id.charCodeAt(e + 1) - 48;
  S.load(cols);
  return S.solve(id[0] === 'A', limit);
}

// ---------- the full check ----------
function workerMain() {
  const S = makeState(geom(workerData.n, workerData.a, workerData.b), workerData.tt);
  parentPort.on('message', (group) => {
    for (const id of group) {
      const t = Date.now(), r = runTask(S, id, Infinity);
      parentPort.postMessage({ id, r, nodes: S.nodes(), ms: Date.now() - t });
    }
    parentPort.postMessage({ idle: true });
  });
}

function runCheck(file, opt) {
  const t0 = Date.now(), G = geom(10, 4, 5), S = makeState(G, 10), canon = makeCanon(G);
  const strat = loadStrategy(file, G, S, canon), W = walk(G, S, canon, strat);
  const A = W.groups.flat().filter((x) => x[0] === 'A').length;
  console.log(`stored replies: ${strat.size} (used: ${W.used}); positions with Alice to move followed: ${W.expanded}; settled on sight: ${W.onSight}`);
  console.log(`left to this program's own search: ${W.tasks} positions (${A} with Alice to move, ${W.tasks - A} with Bob to move)`);
  if (opt.walkOnly) return;
  fs.mkdirSync(opt.dir, { recursive: true });
  const logFile = path.join(opt.dir, 'verified.log'), stopFile = path.join(opt.dir, 'STOP'), statusFile = path.join(opt.dir, 'status.txt');
  if (fs.existsSync(stopFile)) fs.unlinkSync(stopFile);
  const done = new Set();
  if (fs.existsSync(logFile)) for (const s of fs.readFileSync(logFile, 'latin1').split('\n')) { const id = s.split(' ')[0]; if (/^[AB][012]{45}$/.test(id) && s.split(' ').length === 3 && /^\d+\r?$/.test(s.split(' ')[2])) done.add(id); }
  const all = W.groups.flat(), before = all.filter((id) => done.has(id)).length;
  let queue = W.groups.map((g) => g.filter((id) => !done.has(id))).filter((g) => g.length);
  if (opt.sample > 1) queue = queue.filter((_, i) => i % opt.sample === 0);
  const todo = queue.reduce((s, g) => s + g.length, 0);
  console.log(`already proved in ${logFile}: ${before}; to do now: ${todo}${opt.sample > 1 ? ` (sample: every ${opt.sample}th group)` : ''}; workers: ${opt.workers}`);
  const fd = fs.openSync(logFile, 'a'), workers = [];
  let fin = 0, nodes = 0, slow = 0, lastStatus = 0, over = false;
  const status = (state) => {
    const el = (Date.now() - t0) / 1000;
    fs.writeFileSync(statusFile, `${new Date().toISOString()} ${state}: proved ${before + fin} of ${all.length} positions (${fin} of ${todo} this session), ${nodes} search steps, ${el.toFixed(0)}s, slowest position ${(slow / 1000).toFixed(0)}s\n`);
  };
  const finish = (why) => {
    if (over) return;
    over = true;
    clearInterval(timer);
    for (const w of workers) w.terminate();
    fs.fsyncSync(fd); fs.closeSync(fd);
    const left = all.filter((id) => !done.has(id)).length;
    let code = 0;
    if (why.startsWith('REJECT')) { console.log(why); status('REJECT'); code = 1; }
    else if (left === 0) {
      const msg = `PASS: Bob's replies hold against every move of Alice; all ${all.length} uncovered positions proved by this program's own search`;
      console.log(msg); status('PASS'); fs.writeFileSync(path.join(opt.dir, 'result.txt'), `${new Date().toISOString()} ${msg}\n`);
    } else { console.log(`not finished (${why}): ${left} positions still to prove. Run the same command again to carry on.`); status(`stopped (${why})`); code = 3; }
    console.log(`this session: ${fin} positions, ${nodes} search steps, ${((Date.now() - t0) / 1000).toFixed(0)}s, slowest position ${(slow / 1000).toFixed(0)}s`);
    setTimeout(() => process.exit(code), 200);
  };
  const give = (w) => {
    const g = queue.shift();
    w.busy = !!g;
    if (g) w.postMessage(g); else if (workers.every((x) => !x.busy)) finish(opt.sample > 1 ? 'sample only' : 'queue empty');
  };
  const timer = setInterval(() => {
    fs.fsyncSync(fd);
    if (Date.now() - lastStatus > 60000) { lastStatus = Date.now(); status('running'); }
    if (fs.existsSync(stopFile)) finish('STOP file');
    else if (opt.hours && Date.now() - t0 > opt.hours * 3600000) finish('time limit');
  }, 3000);
  status('running');
  for (let i = 0; i < opt.workers; i++) {
    const w = new Worker(__filename, { workerData: { n: 10, a: 4, b: 5, tt: opt.tt } });
    w.on('message', (msg) => {
      if (over) return;
      if (msg.idle) return give(w);
      if (msg.r !== 1) return finish(`REJECT: could not prove that Bob wins from ${msg.id.slice(1)} with ${msg.id[0] === 'A' ? 'Alice' : 'Bob'} to move`);
      fs.writeSync(fd, `${msg.id} ${msg.nodes} ${msg.ms}\n`);
      done.add(msg.id); fin++; nodes += msg.nodes; if (msg.ms > slow) slow = msg.ms;
    });
    w.on('error', (err) => finish(`worker error: ${err.message}`));
    workers.push(w);
  }
  for (const w of workers) give(w);
}

// ---------- self-tests ----------
function rng(seed) { let x = seed >>> 0 || 1; return () => { x ^= x << 13; x >>>= 0; x ^= x >>> 17; x ^= x << 5; x >>>= 0; return x; }; }

// Small boards: work out the true winner of every position straight from the rules, then compare
// (a) the wasted-line rules, (b) every answer given on sight, (c) the full search.
function bruteTest(n, a, b, stride) {
  const G = geom(n, a, b), m = G.m, S = makeState(G, 16), N = 3 ** m;
  const pw = Array.from({ length: m }, (_, i) => 3 ** i);
  const VA = new Uint8Array(N), VB = new Uint8Array(N), col = new Uint8Array(m), nc = new Uint8Array(m);
  const decode = (idx) => { let v = idx, free = 0; for (let e = 0; e < m; e++) { col[e] = v % 3; v = (v - col[e]) / 3; if (!col[e]) free++; } return free; };
  for (let idx = N - 1; idx >= 0; idx--) { // VA: Bob wins with Alice to move; VB: Bob wins with Bob to move
    if (!decode(idx)) { VA[idx] = VB[idx] = plainVerdict(G, col); continue; }
    let x = 1, y = 0;
    for (let e = 0; e < m; e++) if (!col[e]) { if (!VB[idx + pw[e]]) x = 0; if (VA[idx + 2 * pw[e]]) y = 1; }
    VA[idx] = x; VB[idx] = y;
  }
  let bad = 0, missed = 0, cnt = 0, sight = 0, bob = 0;
  for (let idx = 0; idx < N; idx += stride) {
    decode(idx); S.load(col); cnt++;
    S.norm(nc);
    let j = 0;
    for (let e = 0; e < m; e++) j += nc[e] * pw[e];
    if (VA[idx] !== VA[j] || VB[idx] !== VB[j]) bad++;
    for (const alice of [true, false]) {
      const V = alice ? VA[idx] : VB[idx];
      bob += V;
      const s = S.solve(alice, 0);
      if (!S.aborted()) { sight++; if (s !== V) { if (s === 1) bad++; else missed++; } }
      const r = S.solve(alice, Infinity);
      if (r !== V) { if (r === 1) bad++; else missed++; }
    }
  }
  console.log(`${n} points, blue ${a}-clique and no red ${b}-clique: ${cnt} positions x 2 movers against the rules: ${bad} wrong "Bob wins", ${missed} missed Bob wins (Bob wins ${bob}, answered on sight ${sight})`);
  return bad + missed;
}

// 10 points, real sizes: late positions played on from the stored rows, compared with a plain search
// that knows nothing but the rules.
function endgameTest(file, count) {
  const G = geom(10, 4, 5), m = G.m, S = makeState(G, 18), next = rng(20261220);
  const rows = fs.readFileSync(file, 'latin1').split('\n').filter((s) => /^[012]{45} /.test(s));
  const pw = Array.from({ length: 14 }, (_, i) => 3 ** i), c = new Uint8Array(m);
  const plain = (alice) => {
    const free = [];
    for (let e = 0; e < m; e++) if (!c[e]) free.push(e);
    const memo = new Int8Array(2 * 3 ** free.length).fill(-1);
    const rec = (idx, al, left) => {
      if (!left) return plainVerdict(G, c);
      const mi = 2 * idx + (al ? 1 : 0);
      if (memo[mi] >= 0) return memo[mi];
      let r = al ? 1 : 0;
      for (let i = 0; i < free.length; i++) {
        const e = free[i];
        if (c[e]) continue;
        c[e] = al ? 1 : 2;
        const v = rec(idx + (al ? 1 : 2) * pw[i], !al, left - 1);
        c[e] = 0;
        if (al ? !v : v) { r = v; break; }
      }
      return (memo[mi] = r);
    };
    return rec(0, alice, free.length);
  };
  let bad = 0, missed = 0, searched = 0, bob = 0, cnt = 0;
  while (cnt < count) {
    const row = rows[next() % rows.length];
    for (let e = 0; e < m; e++) c[e] = row.charCodeAt(e) - 48;
    S.load(c);
    let alice = false, free = 0;
    for (let e = 0; e < m; e++) if (!c[e]) free++;
    const target = 8 + next() % 5;
    while (free > target && !S.redDone()) { // play on, mostly sensible moves
      let best = -1, bs = -1;
      const wild = next() % 4 === 0;
      for (let e = 0; e < m; e++) if (!S.col[e]) {
        const s = wild ? next() : (alice ? 4 * S.wB[e] + S.wA[e] : 8 * S.wA[e] + 2 * S.wB[e]) * 16 + next() % 16;
        if (s > bs) { bs = s; best = e; }
      }
      if (alice) S.red(best); else S.blue(best);
      alice = !alice; free--;
    }
    if (free > 12) continue;
    cnt++;
    for (const al of [true, false]) {
      c.set(S.col);
      const V = plain(al), r = S.solve(al, Infinity);
      bob += V; if (S.nodes() > 0) searched++;
      if (r !== V) { if (r === 1) bad++; else missed++; }
    }
  }
  console.log(`10 points, late positions: ${cnt} positions x 2 movers against a plain search: ${bad} wrong "Bob wins", ${missed} missed Bob wins (Bob wins ${bob}, needed real search ${searched})`);
  return bad + missed;
}

function moveTest() { // colouring and un-colouring lines keeps the running totals right
  const G = geom(10, 4, 5), S = makeState(G, 4), F = makeState(G, 4), next = rng(7), hist = [];
  let bad = 0;
  for (let step = 0; step < 4000; step++) {
    const e = next() % G.m;
    if (S.col[e] === 0 && next() % 3 !== 0) { if (next() % 2) S.red(e); else S.blue(e); hist.push(e); }
    else if (hist.length) { const u = hist.pop(); if (S.col[u] === 1) S.unred(u); else S.unblue(u); }
    F.load(S.col);
    if (F.snap() !== S.snap()) bad++;
  }
  console.log(`running totals after 4000 random colour / un-colour steps on 10 points: ${bad} mismatches`);
  return bad;
}

function canonTest() {
  const G = geom(10, 4, 5), canon = makeCanon(G), next = rng(99), m = G.m, n = G.n;
  const c1 = new Uint8Array(m), c2 = new Uint8Array(m), o1 = new Uint8Array(m), o2 = new Uint8Array(m), p = new Int32Array(n);
  let bad = 0;
  for (let t = 0; t < 50000; t++) {
    const dens = next() % 100;
    for (let e = 0; e < m; e++) c1[e] = next() % 100 < dens ? 1 + next() % 2 : 0;
    for (let i = 0; i < n; i++) p[i] = i;
    for (let i = n - 1; i > 0; i--) { const j = next() % (i + 1), x = p[i]; p[i] = p[j]; p[j] = x; }
    for (let j = 1; j < n; j++) for (let i = 0; i < j; i++) c2[G.line(p[i], p[j])] = c1[G.line(i, j)];
    canon(c1, o1, null); canon(c2, o2, null);
    if (o1.join('') !== o2.join('')) bad++;
  }
  console.log(`relabelling: 50000 random 10-point positions, each compared with a shuffled copy: ${bad} mismatches`);
  return bad;
}

function selftest(file) {
  let bad = moveTest() + canonTest();
  for (const [n, a, b] of [[5, 3, 3], [5, 3, 4], [5, 4, 3], [5, 4, 5], [4, 3, 3]]) bad += bruteTest(n, a, b, 1);
  for (const [n, a, b] of [[6, 3, 3], [6, 3, 4], [6, 4, 3], [6, 4, 5]]) bad += bruteTest(n, a, b, 13);
  bad += endgameTest(file, 3000);
  console.log(bad === 0 ? 'SELFTEST PASS' : 'SELFTEST FAIL');
  return bad;
}

module.exports = { Reject, geom, makeState, makeCanon, loadStrategy, walk, runTask, plainVerdict };

if (!isMainThread) workerMain();
else if (require.main === module) {
  const args = process.argv.slice(2), opt = { dir: 'runs/check10c', workers: Math.max(1, Math.min(7, os.cpus().length - 1)), tt: 21, hours: 0, sample: 1, walkOnly: false };
  const files = [];
  for (let i = 0; i < args.length; i++) {
    if (args[i] === '--dir') opt.dir = args[++i];
    else if (args[i] === '--workers') opt.workers = Math.max(1, Math.min(7, +args[++i]));
    else if (args[i] === '--tt') opt.tt = Math.max(10, Math.min(23, +args[++i]));
    else if (args[i] === '--hours') opt.hours = +args[++i];
    else if (args[i] === '--sample') opt.sample = +args[++i];
    else if (args[i] === '--walk-only') opt.walkOnly = true;
    else files.push(args[i]);
  }
  const def = path.join(__dirname, '..', 'certificate', 'strategy-10-combined-top.txt');
  if (files[0] === '--selftest') process.exit(selftest(files[1] || def) === 0 ? 0 : 1);
  else if (files[0]) {
    try { runCheck(files[0], opt); } catch (err) {
      if (!(err instanceof Reject)) throw err;
      console.log('REJECT: ' + err.message);
      process.exit(1);
    }
  } else {
    console.log('usage: node checker/check10c.js <strategy file> [--dir runs/check10c] [--workers 7] [--hours H]   |   node checker/check10c.js --selftest');
    process.exit(2);
  }
}
