# The clique game on 9 points (one case of Erdős Problem #778)

> **Status on 20 December 2026: UNVERIFIED.**
> The solver says **Bob wins on 9 points**. That is a strong lead, not yet a result: Bob's full
> strategy has not been saved and the independent checker has not been written or run.
> This page will only say "done" once that checker passes.
>
> This is about **one board size**. Whatever the outcome, it does not solve Erdős Problem #778.

Work by Claude (an AI model), run on the repo owner's laptop (i5-13420H, 16 GB, no graphics card).
Everything below can be rerun; the commands are at the bottom.

## Short version

- **The game.** 9 points, 36 lines. Alice colours a line red, Bob colours one blue, and so on until
  all lines are coloured. Alice wins only if her biggest red clique is strictly bigger than Bob's
  biggest blue clique. Ties go to Bob.
- **Is it still open?** I searched on 20 December 2026 and found no published answer for 9 points.
  A search can miss things, so that is "not found", not "does not exist".
- **Pen-and-paper step.** On 9 points Alice cannot win without a red 4-clique (Fig. 2).
  So it is enough to ask a simpler question: *can Bob stop every red 4-clique?*
- **Computer step.** The solver says yes: Bob can stop every red 4-clique on 9 points. It took about
  5 seconds and looked at about 3.8 million positions. If that is right, Bob wins on 9 points, which
  agrees with what Erdős guessed.
- **Why you should not believe it yet.** A fast answer from one program is not a proof. Still to do:
  save Bob's reply for every position he can face, and have a second program, written in a different
  language and sharing no code, replay every possible Alice move against it.
- **Why it is worth taking seriously.** The same solver gets the known answers on 3 to 8 points, and
  agrees with plain brute force on every one of 28.7 million 6-point positions (details below).

## The game

![The board](docs/fig1-board.svg)

A *clique* is a set of points with every line between them the same colour. A red 4-clique is
4 points whose 6 lines are all red. On 9 points there are 126 sets of 4 points, and each line lies in 21 of them.

## Step 1 (on paper): Alice needs a red 4-clique

![Why Alice needs a red 4-clique](docs/fig2-ramsey.svg)

**Fact A.** However the 36 lines of the 9-point board are coloured red and blue, there is a blue
triangle or a red 4-clique. (This is the easy half of the classical Ramsey number R(3,4) = 9.)

*Proof.* Suppose a colouring has neither. Take any point v; it has 8 lines.

1. *v has at most 3 blue lines.* If it had 4, look at the 4 points at their far ends. A blue line
   between two of them would make a blue triangle with v. So all 6 lines between them are red: a red 4-clique.
2. *v has at most 5 red lines.* If it had 6, look at the 6 points at their far ends. Among any
   6 points there is a one-colour triangle: pick one of them, w; of its 5 lines to the others, 3 have the same
   colour, going to a, b, c; if a line among a, b, c has that colour it makes a triangle with w, otherwise
   a, b, c is a triangle of the other colour. A blue triangle is not allowed, and a red one together with v is a red 4-clique.
3. 8 = blue + red, with blue ≤ 3 and red ≤ 5, forces exactly 3 blue lines at every point.
4. Add up the blue lines point by point: 9 × 3 = 27. Every blue line was counted twice (once from each
   end), so the number of blue lines is 27 / 2 = 13½. That is not a whole number. Contradiction. ∎

**Fact B (the shortcut).** If Bob can stop every red 4-clique on 9 points, Bob wins the real game on 9 points.

*Proof.* The two games have the same board and the same moves, so Bob can use his stopping strategy in the
real game. At the end there is no red 4-clique, so Alice's biggest red clique has at most 3 points. By Fact A
there is a blue triangle, so Bob's biggest blue clique has at least 3 points. Alice's is not strictly bigger. Bob wins. ∎

The shortcut only works in this direction. Had Alice been able to force a red 4-clique, nothing would be
settled and the full game would have to be searched.

## Step 2 (on paper): every short cut the solver takes

The *shortcut game*: same board, same moves; Alice wins if she completes a red 4-clique, Bob wins if the
board fills up without one. A 4-clique is **live** if none of its lines is blue. A line is **dead** if every
4-clique through it already has a blue line.

**Fact 1 — an extra line of your own colour never hurts.** If a player P has a winning plan from a
position, P still wins from the same position with one more line e already coloured in P's colour.

*Proof.* P follows the old plan while pretending e is still uncoloured. If the plan says "take e", P takes
any other free line x and from then on pretends x is the uncoloured one. Every move the opponent really makes is
also legal in the pretend game. At every moment P really owns everything P owns in the pretend game, plus one
line, and the opponent owns the same lines in both. When the real board is full, finish the pretend game by
giving its last line to whoever is to move; P wins it. For Alice: the pretend red lines contain a red 4-clique,
and the real red lines include all of them. For Bob: the pretend blue lines block every 4-clique, and the real
blue lines include all of them. ∎

**Corollary — passing never helps.** If P would win by skipping a turn, P also wins by making any move:
that is the "skip" position plus an extra line for P.

**Fact 2 — dead lines do not matter.** (i) Neither player ever needs to take a dead line.
(ii) Two positions that differ only in the colours of dead lines have the same winner.

*Proof.* Every 4-clique through a dead line e is blocked for good, so the colour of e can never decide the
game. Taking e is therefore exactly a pass, which gives (i) by the corollary. For (ii) compare the game G
with e free against the game G′ with e painted blue, same player to move, and say P wins G′. In G, P follows
the G′ plan and never takes e. If the opponent takes e, P is in a G′ position where passing would win, and by
the corollary a real move is at least as good. So P wins G too. One of the two players wins G′, so the winners
agree. The same argument works for painting e red, and for recolouring a red line all of whose 4-cliques are blocked. ∎

*Used for:* the solver only tries free lines that lie in a live 4-clique, and before storing a position it
repaints every line that is in no live 4-clique blue, so many positions collapse into one.

**Fact 3 — the danger score (Erdős–Selfridge).**

![The danger score](docs/fig3-danger.svg)

Give every live 4-clique with k red lines the score 2^k / 64. The **danger** is the total. For a free line x
let w(x) be the total score of the live 4-cliques through x.

- *Bob to move and danger < 1 ⇒ Bob wins.* Bob takes the free line b with the largest w. Danger falls by
  w(b). Alice then takes some line a; the live 4-cliques through a double, so danger rises by their total,
  which is at most the old w(a) ≤ w(b). So after each Bob-then-Alice pair the danger is no higher than before, and
  it stays below 1 every time Bob is to move and at the end. A completed red 4-clique scores 64/64 = 1 on
  its own, so there never is one. ∎
- *Alice to move and danger + (largest w) < 1 ⇒ Bob wins.* Whatever line Alice takes, the danger rises by
  at most the largest w, and then Bob is to move with danger < 1. ∎

On the empty 9-point board the danger is 126/64 ≈ 1.97, so this alone does not settle 9 points.
(On 7 points it does: 35/64, plus at most 10/64 after Alice's first move.)

**Fact 4 — forced reply.** Bob to move, and some live 4-clique has 5 red lines. Bob must take its sixth
line, or Alice takes it and wins. If two such 4-cliques are missing different lines, Alice wins.

**Fact 5 — double threat.** Alice to move, and a free line f lies in two live 4-cliques that each already have
4 red lines, with different second free lines g₁ ≠ g₂. Alice takes f; now g₁ and g₂ each complete a red
4-clique and Bob can only take one. Alice wins.

**Fact 6 — a covered line can be skipped.** Let f and g be free lines such that every live 4-clique
through f also goes through g. Then for the player to move, g is at least as good as f.

*Bob's side.* If Bob takes g, every live 4-clique through f dies, so f becomes dead. By Fact 2 the position
is the same as if Bob owned both f and g, and by Fact 1 that is at least as good for Bob as owning f alone.

*Alice's side.* Say Alice has a winning plan S after taking f. After taking g instead she runs a pretend
game in which she took f, with the names f and g swapped: when Bob really takes x she records swap(x), and when
S answers y she really plays swap(y). S wins the pretend game, so some 4-clique K ends up all red there. K was
never blocked, so K is live now. In the pretend game f is red.

- If g also ends up red in the pretend game, then Alice really owns both f and g, every other line agrees,
  and K is really red.
- If g ends up blue in the pretend game, the real red lines are the pretend ones with f replaced by g.
  If K does not use f, K is really red. If K uses f, it is a live 4-clique through f, so it goes through g,
  which is blue in the pretend game: K would not be all red there. So this case cannot happen. ∎

*No good move gets lost.* The solver drops f only if some g covers it and g comes first in a fixed order
(more live 4-cliques first, then lower line number). If f was a winning move, so is g, and g is earlier in
the order; repeating this ends at a winning move that is not dropped.

**Fact 7 — renaming points.** Relabelling the 9 points changes nothing about who wins. The solver stores
each position in one standard labelling, and stores the whole position, not a hash, so two different
positions can never be confused.

## What the computer did so far

Solver: Rust, standard library only, in [`solver/`](solver). Two searches (shortcut game, full game) plus a
separate brute-force reference with no cuts and no symmetry tricks ([`brute.rs`](solver/src/brute.rs)).

**Known answers reproduced (full game, Alice needs a strictly bigger clique):**

| points | winner | positions searched | time |
|---|---|---|---|
| 3 | Bob | 1 | instant |
| 4 | Bob | 1 | instant |
| 5 | Bob | 116 | instant |
| 6 | Bob | 1,216 | instant |
| 7 | Bob | 22,075 | 0.04 s |
| 8 | Bob | 1,047,041 | 1.45 s |

This matches the published result that Bob wins on 3 to 8 points.

**Solver against brute force:**

| test | positions compared | disagreements |
|---|---|---|
| shortcut game, every colouring of the 5-point board, either side to move | 118,098 | 0 |
| full game, every position that can arise in play on 5 points | 17,303 | 0 |
| shortcut game, every colouring of the 6-point board, either side to move | 28,697,814 | 0 |
| full game, every position that can arise in play on 6 points | 3,492,117 | 0 |
| shortcut game, random late 9-point positions | 200,000 | 0 |
| full game, random late 9-point positions | 5,000 | 0 |
| full game, random late 8-point positions | 2,000 | 0 |
| full game, random late 7-point positions | 20,000 | 0 |
| relabelling test (same standard form after shuffling points), 9 and 6 points | 200,000 each | 0 |

In each test a healthy share of positions were Alice wins (for example 107,890 of the 200,000), so the tests
exercise both answers.

**Shortcut game, can Bob stop every red 4-clique?**

| points | answer | positions searched | time |
|---|---|---|---|
| 4, 5, 6, 7 | Bob stops it | 1 (danger score alone) | instant |
| 8 | Bob stops it | 421 | instant |
| **9** | **Bob stops it (unverified)** | 3,831,852 | 4.96 s |

The 9-point run was repeated with an 8 MB table (3,840,958 positions, 2.49 s), a 64 MB table, and with
Fact 6 switched off (5,294,384 positions, 2.56 s). Same answer every time.

## Time, memory and disk for 9 points

- **Search:** 2.5 to 5 seconds on one core. This is measured, not extrapolated: the timing probe simply finished.
- **Memory:** 8 MB to 1 GB depending on table size; the limit set for this job is 11 GB.
- **Still to run:** the official run with progress saving, the saved strategy, and the independent checker.
  My guess is a strategy file of at most about a million positions (tens of MB) and minutes to a few hours of
  checking. That fits in a week many times over.

## Sorting the claims

**Proved on this page (by hand):** Facts A and B, Facts 1 to 7.

**Checked by computer (my solver, rerunnable):** Bob wins on 3 to 8 points; solver equals brute force in every
test above.

**Solver output only — UNVERIFIED:** Bob can stop every red 4-clique on 9 points, and so (by Fact B) Bob wins
on 9 points.

**Taken from someone else:**
- The problem and Erdős's guess that Bob wins: [erdosproblems.com/778](https://www.erdosproblems.com/778).
- Bob wins on 3 to 8 points: Cambie and Provoost, [arXiv:2505.03497](https://arxiv.org/abs/2505.03497) (I reproduced this, see above).
- If Alice wins on n points (n ≥ 8) then Bob wins on n+1, n+2 and n+3: Malekshahian and Spiro,
  [arXiv:2410.18304](https://arxiv.org/abs/2410.18304), and the paper above. Not used here.
- Saved strategies for 7 and 8 points: [opentron-it-com/erdos-778-certificates](https://github.com/opentron-it-com/erdos-778-certificates). Not used here.

**Guess:** that nobody has published the 9-point answer (I only know I did not find one); the time and size
of the remaining steps.

## Still to do before this can be called done

1. Official 9-point run that saves progress, writes a status line, and resumes after a kill (tested for real on 8 points).
2. Save Bob's strategy: his reply in every position he can face.
3. Independent checker in a different language, sharing no code with the solver: start from the empty board,
   follow every Alice move, confirm no red 4-clique at the end of every line, and recheck every use of Facts 2 to 6 and Fact A.
4. Corrupt the strategy file on purpose and show the checker rejects it.

## Rerun it

Needs Rust (stable). From the `solver` folder:

```
cargo build --release
target\release\clique9.exe mb 9 27 120 1        # shortcut game on 9 points, 1 GB table, 120 s limit
target\release\clique9.exe mb 9 20 300 0        # same, 8 MB table, Fact 6 off
target\release\clique9.exe full 8 25 600        # full game on 8 points (use 3..8)
target\release\clique9.exe test-mb-brute 6      # solver vs brute force, every 6-point position
target\release\clique9.exe test-full-brute 6
target\release\clique9.exe test-mb-random 9 100000 11
target\release\clique9.exe test-full-random 9 5000 11
target\release\clique9.exe selftest-canon 9 200000 1
```

The figures are drawn by `python docs/make_figs.py`.

## Files

| file | what it is |
|---|---|
| `solver/src/geom.rs` | the board: lines, 4-cliques, position codes |
| `solver/src/canon.rs` | standard labelling of a position (Fact 7) |
| `solver/src/tt.rs` | table of positions already solved |
| `solver/src/mb.rs` | shortcut-game search (Facts 2 to 6) |
| `solver/src/full.rs` | full-game search, used for 3 to 8 points |
| `solver/src/brute.rs` | brute-force reference, no cuts |
| `solver/src/main.rs` | command line and tests |
