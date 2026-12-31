# Reproducing the computations

Requirements: Rust (stable) for the solver, Node.js for the checkers. Neither uses external libraries. To redraw the figures: Python with matplotlib.

The solver is not needed to check the results. Commands are run from the repository root and work on Linux, macOS and Windows unless noted. On Windows the solver binary is `solver\target\release\clique9.exe`.

## Checking the saved certificates

| result | command | time |
|---|---|---|
| Theorem 9 | `node checker/check.js certificate/strategy-9.txt.gz` | 1 min |
| Theorem 10 | `node checker/check10c.js certificate/strategy-10-combined-top.txt --dir runs/check10c --workers 7` | 2 h on 7 cores, 1 GB |
| Theorem 10, walk through the file only | `node checker/check10c.js certificate/strategy-10-combined-top.txt --walk-only` | seconds |
| blue $K_4$ on $K_{10}$ | `node checker/check10.js certificate/strategy-10-bob-builds.txt.gz` | 1 min |

A checker prints `PASS` and exits with code 0 only if everything holds. Otherwise it prints `REJECTED` (`REJECT` in `check10c.js`) with the reason and exits with code 1. `check10c.js` exits with code 3 if it is stopped early; the same command resumes it. To stop it, create an empty file `STOP` in its run directory. Progress is in `status.txt` there. For a run from nothing, give a new directory with `--dir`.

## Tests of the checkers

```bash
node checker/check.js --selftest
node checker/check.js certificate/strategy-9.txt.gz --leafsample=1000
node checker/corrupt_test.js
node checker/check10.js --selftest
node checker/corrupt_test10.js
node checker/check10c.js --selftest
node checker/corrupt_test10c.js certificate/strategy-10-combined-top.txt 1000000 8
```

## Regenerating the certificates

```bash
cd solver && cargo build --release && cd ..
S=solver/target/release/clique9

# K9: blocking game, 1 GB table, save every 600 s
$S run mb 9 27 600 runs/official9
$S cert 9 27 runs/official9 runs/official9/strategy-9.txt

# K10: blue K4 (about 8.5 min on 7 cores, then 2.5 min)
$S build-pn 10 runs/build10 27 7 200000 <hours>
$S build-cert 10 runs/build10 runs/build10/strategy-10-bob-builds.txt

# K10: combined game (about 51 min on 7 cores)
$S combo-pn 10 runs/combo10 28 7 200000 <hours> 25
$S combo-cert 10 runs/combo10 runs/combo10/strategy-10-combined-top.txt
```

Every long run is resumed by the same command. The `*-pn` runs stop when an empty file `STOP` appears in the run directory and save every 10 minutes. Saves are written to a temporary file and renamed, so an interrupted save does not damage the previous one.

## Tests of the solver

```bash
$S full 8 25 600                 # clique game on K8 (use 3..8)
$S mb 9 27 120 1                 # blocking game on K9
$S mb 9 20 300 0                 # the same, 8 MB table, Lemma 6 off
$S mb2 10 27 300 1               # blocking game on K10, Alice first
$S test-mb-brute 6
$S test-full-brute 6
$S test-mb-random 9 100000 11
$S test-full-random 9 5000 11
$S selftest-canon 9 200000 1
$S race-test 6 3000 22 13
$S pn-test 6 2000 32 13 3 3      # race game, with save and reload
$S pn-test 7 400 3 14 5 4 1      # blue K4 game
$S pn-test 7 400 3 14 5 4 2      # combined game
$S combo-test 8 1000 5 14 20
$S pn-stat 10 runs/build10       # what a saved run has settled
$S build-eval 10 <45 digits>     # which Bob replies win in one position
$S race-pn 10 runs/pn10 26 7 200000 <hours> 20000 20000 2 1 1 2   # race game
```

Kill-and-resume tests (Windows PowerShell): `tests/kill_resume.ps1` ($K_8$) and `tests/kill_resume_pn.ps1` ($K_9$). In the recorded $K_8$ test the run was killed after 0.6 s with 157,836 positions saved, and the resumed run gave the same answer as an uninterrupted one.

Timings in these notes are from a laptop (i5-13420H, 16 GB, no GPU) unless stated otherwise.

## Figures

```bash
pip install matplotlib
python docs/make_figs.py
```

## Source files

| file | content |
|---|---|
| `solver/src/geom.rs`, `canon.rs`, `tt.rs` | board, canonical labelling, table |
| `solver/src/mb.rs`, `full.rs`, `brute.rs` | blocking game, clique game, brute-force reference |
| `solver/src/big.rs` | blocking game up to 11 vertices |
| `solver/src/race.rs`, `combo.rs`, `pn.rs` | race game, combined game, proof-number search and certificates |
| `solver/src/run.rs`, `main.rs` | saving and resuming, command line |
| `checker/check.js`, `check10.js`, `check10c.js` | the three independent checkers |
| `checker/corrupt_test*.js` | mutation tests |
