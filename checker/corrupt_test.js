#!/usr/bin/env node
// Breaks Bob's strategy file on purpose in several different ways and confirms that
// checker/check.js rejects every broken copy (and still accepts the untouched file).
//   node checker/corrupt_test.js [strategy file]        default: certificate/strategy-9.txt.gz
// Broken copies are written to runs/corrupt/ and deleted again afterwards.
'use strict';
const fs = require('fs'), path = require('path'), zlib = require('zlib');
const { spawn } = require('child_process');

const src = process.argv[2] || 'certificate/strategy-9.txt.gz';
const checker = path.join(__dirname, 'check.js');
const dir = path.join('runs', 'corrupt');
fs.mkdirSync(dir, { recursive: true });

let buf = fs.readFileSync(src);
if (src.endsWith('.gz')) buf = zlib.gunzipSync(buf);
const lines = buf.toString('latin1').split('\n');
if (lines[lines.length - 1] === '') lines.pop();
const idx = [];
lines.forEach((s, i) => { if (s && s[0] !== '#') idx.push(i); });

const freeLines = (s) => { const f = []; for (let e = 0; e < 36; e++) if (s[e] === '0') f.push(e); return f; };
const count = (s, ch) => { let c = 0; for (let e = 0; e < 36; e++) if (s[e] === ch) c++; return c; };
const setMove = (s, mv) => s.slice(0, 37) + mv;
const moveOf = (s) => Number(s.slice(37));
const ln = (i, j) => (i < j ? j * (j - 1) / 2 + i : i * (i - 1) / 2 + j);
const ends = [];
for (let j = 1; j < 9; j++) for (let i = 0; i < j; i++) ends[ln(i, j)] = [i, j];
const touch = (x, y) => ends[x].some((p) => ends[y].includes(p));
const K4 = [];
for (let a = 0; a < 9; a++) for (let b = a + 1; b < 9; b++) for (let c = b + 1; c < 9; c++) for (let d = c + 1; d < 9; d++)
  K4.push([ln(a, b), ln(a, c), ln(a, d), ln(b, c), ln(b, d), ln(c, d)]);
// the free line of a 4-clique that has 5 red lines and no blue one (Alice threatens to finish it), or -1
function threat(s) {
  for (const q of K4) {
    let red = 0, fr = -1, dead = false;
    for (const e of q) { if (s[e] === '2') dead = true; else if (s[e] === '1') red++; else fr = e; }
    if (!dead && red === 5) return fr;
  }
  return -1;
}

const cases = [];
const add = (name, make) => cases.push({ name, make });

add('reply changed to a line that is already coloured', () => {
  const L = lines.slice(), i = idx[100000], s = L[i];
  let e = 0; while (s[e] === '0') e++;
  L[i] = setMove(s, e); return L;
});
add('one stored reply deleted', () => { const L = lines.slice(); L.splice(idx[400000], 1); return L; });
add('one red line turned blue inside a stored position', () => {
  const L = lines.slice(), i = idx[250000], s = L[i], e = s.indexOf('1');
  L[i] = s.slice(0, e) + '2' + s.slice(e + 1); return L;
});
add('file cut short: the last 5000 replies missing', () => lines.slice(0, lines.length - 5000));
add('file cut off in the middle of a line', () => { const L = lines.slice(0, idx[500000] + 1); L[L.length - 1] = L[L.length - 1].slice(0, 20); return L; });
add('Bob fails to block: Alice threatens a red 4-clique, reply changed to a different free line', () => {
  const L = lines.slice();
  for (const i of idx) {
    const s = L[i], t = threat(s), f = freeLines(s);
    if (t >= 0 && moveOf(s) === t && f.length >= 2) { L[i] = setMove(s, f.find((e) => e !== t)); return L; }
  }
  throw new Error('no threat position found');
});
add("Bob's very first reply changed to a different kind of line", () => {
  const L = lines.slice();
  const i = idx.find((k) => count(L[k], '1') === 1 && count(L[k], '2') === 0);
  const s = L[i], red = s.indexOf('1'), old = moveOf(s);
  L[i] = setMove(s, freeLines(s).find((e) => touch(e, red) !== touch(old, red))); return L;
});
add('same position listed twice with two different replies', () => {
  const L = lines.slice(), s = L[idx[300000]];
  L.push(setMove(s, freeLines(s).find((e) => e !== moveOf(s)))); return L;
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
      const file = path.join(dir, `broken-${c + j + 1}.txt`);
      fs.writeFileSync(file, k.make().join('\n') + '\n', 'latin1');
      return run(file).then((r) => { fs.unlinkSync(file); return { k, r, no: c + j + 1 }; });
    });
    for (const { k, r, no } of await Promise.all(batch)) {
      const ok = r.code === 1 && /^REJECTED/m.test(r.out) && !/^PASS/m.test(r.out);
      if (!ok) bad++;
      console.log(`broken copy ${no}: ${k.name}\n    -> ${ok ? 'caught' : 'NOT CAUGHT (test failed)'}: ${lastLine(r.out).slice(0, 150)}`);
    }
  }
  console.log(bad === 0 ? `CORRUPTION TEST: PASS (untouched file accepted, all ${cases.length} broken copies rejected)` : `CORRUPTION TEST: FAIL (${bad} problems)`);
  process.exit(bad === 0 ? 0 : 1);
})();
