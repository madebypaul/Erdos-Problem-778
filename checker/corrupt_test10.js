#!/usr/bin/env node
// Breaks Bob's 10-point "Bob builds" strategy file on purpose in several different ways and
// confirms that checker/check10.js rejects every broken copy (and still accepts the untouched file).
//   node checker/corrupt_test10.js [strategy file]     default: certificate/strategy-10-bob-builds.txt.gz
// Broken copies are written to runs/corrupt/ and deleted again afterwards.
'use strict';
const fs = require('fs'), path = require('path'), zlib = require('zlib');
const { spawn } = require('child_process');

const src = process.argv[2] || 'certificate/strategy-10-bob-builds.txt.gz';
const checker = path.join(__dirname, 'check10.js');
const dir = path.join('runs', 'corrupt');
fs.mkdirSync(dir, { recursive: true });

let buf = fs.readFileSync(src);
if (src.endsWith('.gz')) buf = zlib.gunzipSync(buf);
const lines = buf.toString('latin1').split('\n');
if (lines[lines.length - 1] === '') lines.pop();
const idx = [];
lines.forEach((s, i) => { if (s && s[0] !== '#') idx.push(i); });
const M = 45, N = 10;
const at = (frac) => idx[Math.floor(idx.length * frac)];

const freeLines = (s) => { const f = []; for (let e = 0; e < M; e++) if (s[e] === '0') f.push(e); return f; };
const count = (s, ch) => { let c = 0; for (let e = 0; e < M; e++) if (s[e] === ch) c++; return c; };
const setMove = (s, mv) => s.slice(0, M + 1) + mv;
const moveOf = (s) => Number(s.slice(M + 1));
const ln = (i, j) => (i < j ? j * (j - 1) / 2 + i : i * (i - 1) / 2 + j);
const ends = [];
for (let j = 1; j < N; j++) for (let i = 0; i < j; i++) ends[ln(i, j)] = [i, j];
const touch = (x, y) => ends[x].some((p) => ends[y].includes(p));
const otherFree = (s) => freeLines(s).find((e) => e !== moveOf(s));

const cases = [];
const add = (name, make, info) => cases.push({ name, make, info: !!info });

add('reply changed to a line that is already coloured', () => {
  const L = lines.slice(), i = at(0.2), s = L[i];
  let e = 0; while (s[e] === '0') e++;
  L[i] = setMove(s, e); return L;
});
add('one stored reply deleted', () => { const L = lines.slice(); L.splice(at(0.7), 1); return L; });
add('one red line turned blue inside a stored position', () => {
  const L = lines.slice(), i = at(0.45), s = L[i], e = s.indexOf('1');
  L[i] = s.slice(0, e) + '2' + s.slice(e + 1); return L;
});
add('one blue line removed from a stored position', () => {
  const L = lines.slice(), i = idx.find((k) => k >= at(0.55) && L[k].slice(0, M).includes('2')), s = L[i], e = s.indexOf('2');
  L[i] = s.slice(0, e) + '0' + s.slice(e + 1); return L;
});
add('file cut short: the last 5000 replies missing', () => lines.slice(0, lines.length - 5000));
add('file cut off in the middle of a line', () => { const L = lines.slice(0, at(0.8) + 1); L[L.length - 1] = L[L.length - 1].slice(0, 20); return L; });
add('every reply removed, only the heading left', () => lines.filter((s) => s[0] === '#'));
add("Bob's very first reply changed to a different kind of line", () => {
  const L = lines.slice();
  const i = idx.find((k) => count(L[k], '1') === 1 && count(L[k], '2') === 0);
  const s = L[i], red = s.indexOf('1'), old = moveOf(s);
  L[i] = setMove(s, freeLines(s).find((e) => touch(e, red) !== touch(old, red))); return L;
});
add('reply changed to a different free line, in the stored position with the fewest free lines', () => {
  const L = lines.slice();
  let best = -1, bf = 99;
  for (const k of idx) { const f = count(L[k], '0'); if (f >= 2 && f < bf) { bf = f; best = k; } }
  L[best] = setMove(L[best], otherFree(L[best])); return L;
});
// "A different free line" is not automatically a mistake: Bob often has several winning replies.
// So for these cases the solver was asked (solver/target/release/clique9.exe build-eval 10 <position>)
// which replies let Alice stop him. That only picks the test cases; the checker never sees the solver.
const LOSING = [
  ['000020020200101022110011021102112122020010000', 1],
  ['122000102122200212011011100101001210001002100', 3],
  ['211111020000000212220210000211001100110011210', 6],
  ['200101001022010010202210002000021211101002210', 4],
];
for (const [pos, bad] of LOSING) add(`reply changed to free line ${bad}, which loses, in position ${pos}`, () => {
  const L = lines.slice(), i = L.findIndex((s) => s.startsWith(pos + ' '));
  if (i < 0) throw new Error('position not in this strategy file');
  L[i] = setMove(L[i], bad); return L;
});
// Not counted either way: here the solver says EVERY reply still wins for Bob, so this copy is not really broken.
add('(not counted) reply changed to another line that also wins, in a position from the middle of the file', () => {
  const L = lines.slice(), i = at(0.5);
  L[i] = setMove(L[i], otherFree(L[i])); return L;
}, true);
add('same position listed twice with two different replies', () => {
  const L = lines.slice(), s = L[at(0.3)];
  L.push(setMove(s, otherFree(s))); return L;
});

function run(file) {
  return new Promise((res) => {
    const p = spawn(process.execPath, [checker, file]);
    let out = '';
    p.stdout.on('data', (d) => { out += d; });
    p.on('close', (code) => res({ code, out }));
  });
}
const lastLine = (out) => out.trim().split('\n').pop().trim();

(async () => {
  let bad = 0;
  console.log(`strategy file: ${src} (${idx.length} stored replies)`);
  const ctl = await run(src);
  const ctlOk = ctl.code === 0 && /^PASS/m.test(ctl.out);
  if (!ctlOk) bad++;
  console.log(`untouched file         -> ${ctlOk ? 'accepted, as it should be' : 'NOT ACCEPTED (test failed)'}: ${lastLine(ctl.out).slice(0, 60)}`);
  for (let c = 0; c < cases.length; c += 3) { // three at a time
    const batch = cases.slice(c, c + 3).map((k, j) => {
      const file = path.join(dir, `broken10-${c + j + 1}.txt`);
      fs.writeFileSync(file, k.make().join('\n') + '\n', 'latin1');
      return run(file).then((r) => { fs.unlinkSync(file); return { k, r, no: c + j + 1 }; });
    });
    for (const { k, r, no } of await Promise.all(batch)) {
      const ok = r.code === 1 && /^REJECTED/m.test(r.out) && !/^PASS/m.test(r.out);
      if (k.info) { console.log(`changed copy ${no}: ${k.name}\n    -> ${r.code === 0 ? 'accepted' : 'rejected'}: ${lastLine(r.out).slice(0, 150)}`); continue; }
      if (!ok) bad++;
      console.log(`broken copy ${no}: ${k.name}\n    -> ${ok ? 'caught' : 'NOT CAUGHT (test failed)'}: ${lastLine(r.out).slice(0, 150)}`);
    }
  }
  console.log(bad === 0 ? `CORRUPTION TEST: PASS (untouched file accepted, all ${cases.filter((k) => !k.info).length} broken copies rejected)` : `CORRUPTION TEST: FAIL (${bad} problems)`);
  process.exit(bad === 0 ? 0 : 1);
})();
