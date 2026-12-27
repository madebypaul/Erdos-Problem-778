# Erdős Problem #778: the clique game on 9 and 10 points

**Bob, who moves second, wins the clique game on 9 points and on 10 points, two boards for which I found no published answer. A Rust solver found both wins and separate JavaScript checkers confirmed them, but no human has reviewed the work yet, and Erdős Problem #778 itself is still open.**

| Board | How Bob wins | What is saved | Independent check |
|---|---|---|---|
| **9 points** | He blocks every red 4-clique | [All 777,658 replies](certificate/strategy-9.txt.gz) | Passed: 10,081,061 Alice moves tried, 47 seconds |
| **10 points** | He builds a blue 4-clique and stops every red 5-clique in the same game | [799 opening replies](certificate/strategy-10-combined-top.txt); the checker works out the rest | Passed: about 2 hours on 7 cores |

**The game.** Alice and Bob take turns colouring the lines between *n* points, Alice red and Bob blue. Alice moves first, and wins only if her biggest one-colour group (clique) is strictly bigger than Bob's. Erdős guessed that Bob always wins from 3 points up.

**What was known.** Bob wins on 3 to 8 points ([Cambie and Provoost, 2025](https://arxiv.org/abs/2505.03497)) and on at least 3/4 of all board sizes ([Malekshahian and Spiro, 2024](https://arxiv.org/abs/2410.18304)).

**Who did the work.** Claude, an AI model, wrote the solver, the checkers and the proofs, run on my laptop (i5-13420H, 16 GB, no graphics card). The solver and checkers share no code, and the checkers rejected strategies that were broken on purpose. That guards against a coding slip, not against one wrong idea in both. If you find a mistake, please open an issue. Commands to rerun everything are under [Rerun it](#rerun-it).

*Also written: Erdos Problem 778, Erdos #778.*

## Short version

- **The game.** 9 points, 36 lines. Alice colours a line red, Bob colours one blue, and so on until
  all lines are coloured. Alice wins only if her biggest red clique is strictly bigger than Bob's
  biggest blue clique. Ties go to Bob.
- **Is it still open?** I searched on 20 December 2026 and found no published answer for 9 points.
  A search can miss things, so that is "not found", not "does not exist".
- **Pen-and-paper step.** On 9 points Alice cannot win without a red 4-clique (Fig. 2).
  So it is enough to ask a simpler question: *can Bob stop every red 4-clique?*
- **Computer step.** The solver says yes: Bob can stop every red 4-clique on 9 points. It took about
  5 seconds and looked at about 3.8 million positions. So Bob wins on 9 points, which agrees with
  what Erdős guessed.
- **The part you can rerun.** A fast answer from one program is not a proof, so Bob's reply in every
  position he can be put in is saved: 777,658 replies in
  [`certificate/strategy-9.txt.gz`](certificate/strategy-9.txt.gz). A second program, in JavaScript,
  starts from the empty board, tries every move Alice could make (10,081,061 of them), plays Bob's
  saved reply each time, and confirms Alice never finishes a red 4-clique. It passed in 47 seconds.
- **Does the checker catch mistakes?** Eight deliberately broken copies of the strategy were all
  rejected, including one where Bob simply fails to block.
- **Why the solver is worth trusting too.** It gets the known answers on 3 to 8 points, and
  agrees with plain brute force on every one of 28.7 million 6-point positions (details below).
- **What is still missing.** A human review. See "Limits" near the bottom.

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
| **9** | **Bob stops it** (confirmed by the checker, below) | 3,831,852 | 4.69 s |

The 9-point run was repeated with an 8 MB table (3,840,958 positions, 2.49 s), a 64 MB table, and with
Fact 6 switched off (5,294,384 positions, 2.56 s). Same answer every time.

## Saving, stopping and resuming

The `run` command writes every position it has solved to a save file (every 10 minutes by default), writes
a one-line `status.txt` at least every 2 minutes, and carries on from the save file when the same command is
started again. A save is written to a temporary file first and then renamed, so losing power in the middle of
a save cannot damage the previous good one.

**Kill test on 8 points, full game** ([`tests/kill_resume.ps1`](tests/kill_resume.ps1), saving every 0.2 s):

| run | what happened | answer |
|---|---|---|
| reference, never interrupted | looked at 1,047,041 positions | Bob wins |
| second run, force-killed after 0.6 s | no answer yet; 157,836 solved positions were on disk | none |
| same command started again | loaded the 157,836, looked at 660,110 more | **Bob wins** |

The status line just before the kill:
`2026-12-20 20:37:08 UTC | game=full n=8 | state=running | this_session=0s positions_looked_at=395264 | saved_positions=157836 last_save=2026-12-20 20:37:08 UTC`

The official 9-point run finished in 4.69 seconds, so it never needed a mid-run save. Its final save holds
1,015,961 solved positions.

## Bob's saved strategy

[`certificate/strategy-9.txt.gz`](certificate/strategy-9.txt.gz): 6.5 MB, 29.4 MB unpacked, plain text.

Each line is one position with Bob to move, then the line Bob colours:

```
<36 digits> <Bob's reply>
```

Digit number e is the colour of line e: 0 free, 1 red, 2 blue. Points are numbered 0 to 8 and the line
joining points i < j is number j(j−1)/2 + i. Positions are stored in one standard labelling of the points,
with every line that lies in no live 4-clique painted blue (Fact 2).

Bob's complete strategy is three rules:

1. **Danger below 1:** take the free line with the largest w (Fact 3). These positions are not in the file.
2. **Otherwise:** repaint the lines that no longer matter, relabel, and play the reply stored in the file.
3. **If Alice spends a move on a line that no longer matters:** Bob has in effect been handed a spare move.
   He colours another line that no longer matters if there is one; otherwise any free line, and from then on
   he treats that line as still free, exactly as in the proof of Fact 1. Fact 2 is what guarantees this
   costs him nothing.

| | |
|---|---|
| stored replies | 777,658 |
| of which a forced block (Alice was one line from a red 4-clique) | 44,508 |
| positions with Alice to move that can arise | 562,793 |
| lines of play ended by rule 1 | 8,985,834 |

## The independent checker

[`checker/check.js`](checker/check.js) is about 370 lines of JavaScript (Node.js, no libraries). It shares no
code with the Rust solver, never runs it, and has its own board, its own danger score and its own relabelling
code. It does four things:

1. **Fact A by exhaustive search.** It colours the 36 lines one at a time, both ways, backing off as soon
   as a blue triangle or a red 4-clique appears. After 2,540,750 steps no colouring is left. To test the
   search itself, the same code is run on 8 points, where it must find a colouring, and it does.
2. **Loads the strategy.** A malformed line, a reply on a line that is already coloured, or the same
   position listed twice is a rejection.
3. **Follows every Alice move from the empty board.** For each position with Alice to move, and each free
   line that still matters: colour it red; reject if that completes a red 4-clique; work out the danger from
   scratch; if it is below 1, Bob is safe by Fact 3; otherwise find Bob's stored reply (reject if there is
   none), colour it blue, repaint the lines that no longer matter, relabel, and add the new position to the
   to-do list unless it has been seen.
4. **Passes only if the to-do list runs empty** with no rejection.

| | |
|---|---|
| Fact A search | 2,540,750 steps, no way out |
| stored replies loaded | 777,658 |
| positions with Alice to move | 562,793 |
| Alice moves followed | 10,081,061 |
| … answered by a stored reply | 1,095,227 |
| … ended by danger below 1 | 8,985,834 |
| stored replies actually needed | 777,658 of 777,658 |
| time, peak memory | 47 s, 329 MB |
| verdict | **PASS** |

The three counts 777,658, 562,793 and 8,985,834 are exactly what the solver printed when it wrote the file,
worked out here by different code.

**What the checker rechecks and what it takes from the pen-and-paper part.**

- *Not trusted at all:* the solver's search, its table, its relabelling, and Facts 4, 5 and 6. Those only
  made the solver faster. The checker follows every Alice move regardless.
- *Rechecked by computer:* Fact A (the search above), and the danger score at each of the 8,985,834 endings.
- *Taken from the proofs on this page:* Facts 1, 2, 3, 7 and B. `node checker/check.js --selftest` tests
  Facts 1, 2 and 3 by brute force on every colouring of the 5-point and 6-point boards
  (14,348,907 colourings on 6 points, either side to move): 0 counterexamples. That includes 13,451,069
  positions with danger below 1, every one a Bob win.
- *An honest gap:* the checker does not play the 8,985,834 danger endings out move by move. It relies on
  Fact 3 there. As a spot check, `--leafsample=1000` replayed every 1,000th one (8,985 endings) to the very
  end against every Alice move, with Bob following rule 1: Bob held in all 8,985, none was too big to
  replay (217 s, 265 MB). The other 8,976,849 endings rest on the proof of Fact 3 alone.
- *Why a bug in the checker's relabelling cannot cause a false pass:* the relabelled position is always made
  by really moving the points around, so it is always a true copy of the position. A bug there could only
  make a lookup miss, which is a rejection.

## Breaking it on purpose

[`checker/corrupt_test.js`](checker/corrupt_test.js) makes broken copies of the strategy file and runs the
checker on each.

| copy | what was broken | checker says |
|---|---|---|
| untouched | nothing | **PASS** |
| 1 | a reply changed to a line that is already coloured | REJECTED: reply is not a free line |
| 2 | one stored reply deleted | REJECTED: no reply stored for a position Bob can be put in |
| 3 | one red line turned blue inside a stored position | REJECTED: no reply stored |
| 4 | the last 5,000 replies cut off | REJECTED: no reply stored |
| 5 | file cut off in the middle of a line | REJECTED: line 500005 is malformed |
| 6 | Bob fails to block when Alice is one line from a red 4-clique | REJECTED: Alice completes a red 4-clique by colouring line 20 |
| 7 | Bob's very first reply changed to a different kind of line | REJECTED: no reply stored |
| 8 | one position listed twice with two different replies | REJECTED: listed twice |

All eight rejected. Every stored reply is needed (777,658 used of 777,658), so deleting any single one is
caught.

## Time, memory and disk for 9 points

- **Search:** 2.5 to 5 seconds on one core. This is measured, not extrapolated: the timing probe simply finished.
- **Memory:** 8 MB to 1 GB depending on table size; the limit set for this job is 11 GB.
- **Official run:** 4.69 s. Writing the strategy file: 10 s. Checker: 47 s on one core, 329 MB.
- **Disk:** 447 GB was free before anything big was written. The largest file is the 29.4 MB strategy.
- The week that was allowed was not needed. The full game on 9 points was never run, because the shortcut
  game already settles who wins.

## Sorting the claims

**Proved on this page (by hand, by an AI, not yet reviewed by a person):** Facts A and B, Facts 1 to 7.

**Checked by computer, two unrelated programs:** Bob can stop every red 4-clique on 9 points. The Rust
solver found the strategy; the JavaScript checker confirmed it against every Alice move. Also Fact A (checker's
exhaustive search) and Facts 1 to 3 on 5 and 6 points (checker's brute force).

**Checked by computer, my solver only:** Bob wins on 3 to 8 points; solver equals brute force in every test
above; kill and resume gives the same answer on 8 points.

**The result, which needs both kinds:** Bob wins the clique game on 9 points. It rests on the computer check
plus the hand proofs of Facts 1, 2, 3, 7 and B.

**Taken from someone else:**
- The problem and Erdős's guess that Bob wins: [erdosproblems.com/778](https://www.erdosproblems.com/778).
- Bob wins on 3 to 8 points: Cambie and Provoost, [arXiv:2505.03497](https://arxiv.org/abs/2505.03497) (I reproduced this, see above).
- If Alice wins on n points (n ≥ 8) then Bob wins on n+1, n+2 and n+3: Malekshahian and Spiro,
  [arXiv:2410.18304](https://arxiv.org/abs/2410.18304), and the paper above. Not used here.
- Saved strategies for 7 and 8 points: [opentron-it-com/erdos-778-certificates](https://github.com/opentron-it-com/erdos-778-certificates). Not used here.

- The danger-score argument (Fact 3) is due to Erdős and Selfridge (1973), and "9 points always hold a blue
  triangle or a red 4-clique" (Fact A) is the classical Ramsey number R(3,4) = 9. Both are re-proved above
  rather than taken on trust.

**Guess:** that nobody has published the 9-point answer. I only know I did not find one.

## Limits

- **No human has checked this.** The hand proofs and both programs were written by the same AI. Sharing no
  code protects against a coding slip, not against one wrong idea repeated in both places. The proofs are
  short and are written out above so that they can be read and attacked.
- **The hand proofs are not machine-checked.** Facts 1, 2 and 3 were brute-forced on 5 and 6 points only.
- **The danger endings lean on Fact 3** and are not all played out (see "The independent checker").
- **Two board sizes.** This says nothing about 11 points or more, and it does not solve Erdős Problem #778.
- **"Not published" means "not found by me".**

## Beyond 9 points: 10 points checked, 11 and up open

**Short version.** The 9-point trick does not carry over: my solver says that on 10 points Bob cannot simply
block every red 4-clique (that part is unverified, and not needed). So 10 points needed a harder plan, done
in two stages, both now checked. Stage 1: **Bob can always build a blue 4-clique of his own**, even though he
moves second. Stage 2: **Bob can do that and stop every red 5-clique in the same game.** So the best Alice
gets on 10 points is 4 against 4, a tie, and ties go to Bob: **Bob wins on 10 points.**
Bigger boards are open. Erdős Problem #778 is not solved.

- **Was 10 points already known?** I searched again on 20 December 2026 and found no published answer.
  Same caveat as before: "not found", not "does not exist".
- **The shortcut breaks.** On 9 points Bob wins by simply blocking every red 4-clique. On 10 points my solver
  says he cannot: Alice, moving first, can force a red 4-clique (13,416,896 positions, about 25 seconds,
  same answer twice). **Unverified:** solver only, no saved strategy, no independent check yet.
- **That does not mean Alice wins on 10 points.** Bob can build too. If Bob also gets a blue 4-clique it is
  4 against 4, a tie, and ties go to Bob.
- **A side question that stays undecided:** the same blocking game on 10 points when the blocker moves first.
  No answer after 500 seconds and 281,872,384 positions.

### The race game

To get at the real question I use a middle game, the **race game**: same board, same moves, and at the end
*Alice wins the race if there is a red 4-clique and no blue 4-clique*. Otherwise Bob wins the race.

**Fact R1 (proved here). If Alice can win the race, she wins the real game. Any board size.**
At the end there is a red 4-clique, so the biggest red clique has at least 4 points. There is no blue
4-clique, so the biggest blue clique has at most 3. Red is strictly bigger. ∎

**Fact R2 (proved here). In the race game an extra line of your own colour never hurts.**
Say Alice can win from some position, and we hand her one more red line x for free. She plays her old
winning plan and pretends x is still empty. If the plan ever tells her to colour x, she colours any other
empty line y instead and from then on pretends y is the empty one. Bob can never colour the pretend-empty
line, so he only has fewer choices. When the real board is full, the pretend board has one empty line left.
If the pretend turn is Alice's, the plan colours it red and both boards are identical: a win. If the
pretend turn is Bob's, he would colour it blue, and the plan still wins there: a red 4-clique, no blue one.
The real board has that line red instead, so it has every red line of the pretend board and fewer blue
lines: still a red 4-clique, still no blue one. The same argument works for Bob, because his goal
(no red 4-clique, or some blue 4-clique) also only gets easier with more blue and fewer red. ∎

What R2 buys: a line that can no longer be part of any 4-clique that matters is a wasted move, so the search
only tries lines that still matter. The search has further cuts of its own. Those are **not** written up
as proofs yet; so far they are only tested against brute force (below).

**Not a fact:** "Bob wins the race, so Bob wins the real game". Alice could still aim for a red 5-clique
against a blue 4-clique. So the two possible answers on 10 points lead to different work:

- *Alice wins the race* → Alice wins the clique game on 10 points. Bob would then not win on every board
  size, the opposite of what Erdős guessed in the first question of #778. That would be a big claim and
  would need a saved strategy, an independent checker and corruption tests, checked twice as hard as the
  9-point result. It would still leave every other board size open.
- *Bob wins the race* → a second stage is needed (5-cliques) before anything can be said about the real game.

**Update, 20 December 2026: Bob wins the race on 10 points.** This is no longer a guess. It follows from
the checked "Bob builds" result below together with Fact R3. So the second branch is the live one: the
5-clique stage is what is left for 10 points. (Before the run I had written here, as a guess, that Bob wins
the race, with Alice's chances at roughly one in five.)

### What has been run

| what | result |
|---|---|
| new blocking-game search (`mb2`) on 8 and 9 points | Bob, 421 and 3,831,852 positions: same as the checked 9-point run |
| relabelling self-test for 9, 10, 11 points | 0 failures |
| `mb2` on 10 points, Alice first | Alice gets a red 4-clique (solver only, **unverified**) |
| `mb2` on 10 points, blocker first | undecided after 500 s |
| race search against plain brute force, 8,100 random positions on 5 to 8 points | 0 mismatches |
| race search on 7, 8, 9 points from the empty board | Bob wins the race (as it must on 9 points) |
| plain race search on 10 points, three settings, 7 minutes each | **undecided** every time |
| job-tree search against brute force, 12,500 random positions on 5 to 8 points, 4,169 of them saved, reloaded and continued | 0 mismatches |
| job-tree search on 7, 8, 9 points from the empty board | Bob wins the race |
| kill-and-resume test of the job-tree search on 9 points | PASS: killed mid-run, resumed from the save, same answer; stop-file also works |
| job-tree search on 10 points, race game, 8 minutes on 7 cores (timing run) | **undecided.** 2,133 million positions, 12,905 jobs, 2,393 of them answered: every answered one is a win for Bob, none for Alice. No trustworthy time estimate yet |
| "Bob builds" game (see below): job-tree search against brute force, 1,900 random positions on 5 to 8 points, 634 of them saved, reloaded and continued | 0 mismatches |
| "Bob builds" game on 7, 8, 9 points from the empty board | Alice can stop every blue 4-clique (on 9 points this agrees with `mb2 9 24 250 0`) |
| "Bob builds" game on 10 points, 8 minutes on 7 cores (timing run) | **undecided.** 1,467 million positions, 9,461 jobs, 2,384 answered (2,040 for Bob, 344 for Alice). The search's own "how far from a Bob proof" number fell from 36 to 19; the Alice one rose to 1,174 |
| "Bob builds" game on 10 points, same run resumed from its save (`runs\build10a`) | **Bob builds a blue 4-clique.** Answer came about a minute after the resume. Last status line: 504 s of search in all, 10,628 jobs, 2,615 answered, 199,014,737 positions in the last session (about 1,666 million with the timing run) |
| cross-check with the plain search, `mb2 10 27 540 0` (blocker first) | undecided after 540 s and 647,777,280 positions: neither confirms nor contradicts |
| write Bob's strategy file from the saved tree (`build-cert`) | done in 141 s, no failures: 107,558 positions with Alice to move, 115,291 stored replies. 278 replies came from the tree, 115,013 from fresh small searches (biggest one 67 million positions) |
| independent checker self-test (`check10.js --selftest`) | PASS: relabelling on 200,000 random 10-point positions, 0 mismatches; the two borrowed facts and both threat rules by brute force on every 5-point and 6-point colouring (14,407,956 colourings, either player to move), 0 counterexamples |
| **independent checker on the 10-point strategy file** | **PASS** in 39 s, 136 MB. 107,558 positions with Alice to move, 2,897,464 Alice moves followed: Bob finishes at once 397,135 times, wins by threats only 2,096,394 times, uses a stored reply 403,935 times. All 115,291 stored replies used. Every count equals the solver's |
| corruption test (`corrupt_test10.js`) | PASS: untouched file accepted, 14 of 14 broken copies rejected (details below) |

**The "Bob builds" game (a simpler question tried first).** Forget red 4-cliques: Bob wins this game if a
blue 4-clique ever appears, Alice wins if it never does. Alice still moves first.

- **Fact R3.** If Bob wins the "Bob builds" game on n points, then Bob wins the race game on n points.
  *Proof.* Bob plays his building strategy; the final picture has a blue 4-clique, so Alice has not won the
  race. ∎ In the real game Alice would then need a red 5-clique to win.
- If instead Alice wins it, nothing follows directly: she can stop the blue 4-clique when she does nothing
  else, but in the race she must also build her own.

It is a plain blocking game, so each small search is much cheaper than in the race game. `pn-stat` prints
how many positions of a saved run are answered, per number of coloured lines.

**Why a job tree.** The plain race search dives deep into one line of play and can sit there for hours.
The job-tree search (a proof-number search) keeps a tree of positions in memory, hands out small searches
with a fixed budget to 7 cores, and always works where an answer looks closest. Its tree is saved every
10 minutes, so a run of days can be stopped and resumed. Only exact answers are stored, so settings can be
changed between resumes.

### Checked: on 10 points Bob can always build a blue 4-clique

**The claim.** 10 points, 45 lines. Alice colours first, then they take turns. Whatever Alice does, even
if she does nothing but block, Bob can make sure a blue 4-clique appears.

**What it gives.**

- Bob wins the race on 10 points (Fact R3).
- In the real 10-point game Bob can always end with a blue 4-clique. So a red 4-clique is never enough for
  Alice. She needs a red 5-clique.

**What it does not give.** It does not say Bob wins the 10-point game. This strategy only builds; it does
not watch for red 5-cliques. The next stage is the question "can Bob get a blue 4-clique *and* keep Alice
from a red 5-clique?" (there are 252 possible 5-cliques). That is answered in "10 points: Bob wins" below.
And none of this is #778.

**The strategy file.** `certificate/strategy-10-bob-builds.txt.gz`, 115,291 lines of the form
`<45 digits> <reply>`. The digits are a position with Bob to move: one digit per line, 0 free, 1 red,
2 blue. The line joining points i < j (points numbered 0 to 9) is line number j(j−1)/2 + i. The reply is
the line Bob colours. Here Bob is the builder, so a 4-clique is *live* if it has no red line. Positions are
stored tidied: every line that is in no live 4-clique is shown red. Only positions that need thought are
stored. Two kinds are left out because the checker works them out itself:

- *Bob finishes at once:* some 4-clique has five blue lines and the sixth is free. Call that a **threat**.
- *Bob wins by threats only:* Bob colours a line that makes a threat, Alice has to take the sixth line,
  Bob makes the next threat, and so on, until one of his moves makes two threats with different sixth
  lines. Alice can only take one of them.

**How the checker works** (`checker/check10.js`, JavaScript, no code shared with the solver). It starts
from the empty board with Alice to move and keeps a list of positions still to do. For each one it tries
**every** free line for Alice. After each Alice move it needs one of three things:

1. Bob has a threat on the board. He completes it.
2. Bob wins by threats only. The checker finds the chain of moves itself and plays it out.
3. The position (tidied, points renumbered into a standard order) is in the file. The checker plays the
   stored reply. If that completes a blue 4-clique, done. If not, the new position goes on the list, unless
   it was already there.

If none of the three holds, or a stored reply is not a free line, or the file is malformed or lists a
position twice, it prints `REJECTED`. It prints `PASS` only when the list is empty. Every Bob move adds a
blue line and the board has 45 lines, so every line of play ends, and it can only end in a blue 4-clique.

**What the checker leans on.**

- *Renumbering the points does not change who wins.* Clear from the rules. The renumbering code is tested
  on 200,000 random 10-point positions against shuffled copies of themselves: 0 mismatches.
- *Tidying does not change who wins.* This is Fact 2(ii) with the roles swapped: Bob is the builder and
  moves second, Alice is the blocker. The proofs of Facts 1 and 2 are written for "a player P" and "the same
  player to move" and never use which colour builds or who starts, so they carry over. To be safe the
  checker's self-test also tries it by brute force on every 5-point and 6-point colouring with either
  player to move: 12,313,618 positions with at least one line to tidy, 0 where the winner changes.
- *The two threat rules* are actual play, not borrowed facts. The self-test still compares them with brute
  force: 1,224,817 positions with a threat on the board and 529,355 won by threats only, Bob wins all.

**Breaking it on purpose** (`checker/corrupt_test10.js`). The untouched file is accepted. 14 broken copies
are all rejected: a reply changed to an already coloured line; one reply deleted; a red line turned blue
inside a stored position; a blue line removed from one; the last 5,000 replies missing; the file cut in the
middle of a line; only the heading left; Bob's very first reply changed; a reply changed in the position
with the fewest free lines; a position listed twice; and four copies where a reply is swapped for a move
that loses.

*One thing went wrong on the way, told here as it happened.* The first version of this test swapped a
reply in the middle of the file for another free line, and the checker **accepted** that copy. I did not
know whether the checker was too soft or the copy was not really broken. So I asked the solver as a
referee (`build-eval`). In that position Bob wins after any of his 26 possible replies. The copy was not
broken and the checker was right to accept it. It stays in the test as a case that is "not counted". To
get copies that really are broken, the solver was asked about four other stored positions; in each it
names replies after which Alice can stop Bob (15, 16, 18 and 9 such replies; the stored reply is always
among the winning ones). One losing reply was written into each copy, and the checker rejected all four.
The solver is used here only to pick test cases. The checker never asks it anything.

**Weak points.**

- No human has reviewed the swapped-role argument or either program.
- Solver and checker were written by the same AI. They share no code, but they could share a wrong idea
  of the rules. The rules of this small game are simple (what a line is, what a 4-clique is, who moves),
  which keeps that risk low, not zero.
- It is one piece of the 10-point game, not the 10-point game. The other piece is the next section.

### 10 points: Bob wins (checked on 21 December 2026)

**Plain English.** Building a blue 4-clique is not enough: Alice still wins the real 10-point game if she
gets a red 5-clique. So Bob has two jobs at once: build a blue 4-clique *and* stop every red 5-clique. Call
that the **combined game**: Bob wins it if the finished board has a blue 4-clique and no red 5-clique.
The answer is that **Bob can do both**. Then red's best is at most 4, blue's best is at least 4, ties go to
Bob, and so **Bob wins the real clique game on 10 points** (Fact C1 below).

It took three steps.

1. **Solver** (Rust, [`solver/src/combo.rs`](solver/src/combo.rs) with the job tree in `pn.rs`). It searched the
   combined game from the empty board: 51 minutes on 7 cores, 6,584 million positions. Its answer: Bob wins.
   On its own that is a claim, not a result.
2. **Strategy file** ([`certificate/strategy-10-combined-top.txt`](certificate/strategy-10-combined-top.txt)).
   Bob's replies in the opening of the game: 799 positions, one reply each. It is small on purpose. The full
   tree is far too big to save, so the file only holds the top of it.
3. **Independent checker** ([`checker/check10c.js`](checker/check10c.js), JavaScript, shares no code with the
   solver and never asks it anything). It starts from the empty board and tries every Alice move that could
   matter. Where the file has a reply it plays it. Where the file has nothing, it **works out the rest by
   itself** with its own search. It passes only if Bob wins down every branch.
   **Result: PASS.** 2,684 positions were left to its own search and all were proved:
   8,085 million search steps, 2 hours 3 minutes on 7 cores, slowest single position 29 minutes.

**What PASS means.** The file is a list of hints. The checker never believes a row: it plays the reply and
then checks everything that can follow. A bad reply can make the checker fail. It cannot make it pass
wrongly. A row is only read if the game reaches its position and the checker cannot already see the win, so
swapping a reply for another winning reply still passes, and that is correct. PASS certifies "Bob wins the
combined game on 10 points". It does not certify "every row is the best move".

**The price.** On 9 points the checker only replayed a complete list. This checker is a small solver of its
own, with its own shortcuts. So its shortcuts are written out and proved below, and it was tested against
plain brute force.

#### The pen-and-paper facts this checker leans on

Words used below. A **blue target** is a set of 4 points (6 lines) with no red line yet, so Bob could still
fill it. A **red target** is a set of 5 points (10 lines) with no blue line yet. Each red target gets a
**score**: 2 to the power of the number of its lines that are already red. A finished red 5-clique scores
2^10 = 1024. The **danger** is the sum of all red-target scores. The **weight of a free line** is the sum of
the scores of the red targets it lies in.

**Fact C1 (combined game is enough).** A finished board with a blue 4-clique and no red 5-clique is a win
for Bob in the real game. *Proof.* Red's biggest clique has at most 4 points, blue's has at least 4. Alice
needs strictly bigger. ∎

**Fact C2 (an extra line of your own colour never hurts).** If Bob wins from a position, he also wins from
the same position with one more free line already blue (same player to move). The same holds for Alice with
one more line red. *Proof.* First, on a finished board, repainting one red line blue cannot spoil a Bob win:
blue cliques only gain, red cliques only lose. Now let Bob play the strategy he already had, pretending the
extra line is still free. If that strategy ever tells him to take the extra line, he takes any other free
line instead and from then on treats *that* line as the extra one. Alice's moves are all legal in the
pretend game. When the real game ends, the real board is the pretend board, except that perhaps one line
Alice would still have had to colour red is blue. By the first sentence Bob still wins. Swap the colours for
Alice. ∎

**Fact C3 (wasted lines).** Before Bob has his blue 4-clique, call a free line **wasted** if it lies in no
blue target and no red target. Every 4 points through it already have a red line, and every 5 points through
it already have a blue line, so its colour can never change who wins the finished board. Hence the game has
the same winner whether a wasted line is red, blue, or still free (same player to move). *Proof.* Red or
blue makes no difference, by the sentence before. If Bob wins with it free, he wins with it blue (Fact C2),
so also with it red. If Alice wins with it free, she wins with it red (Fact C2). ∎

After Bob has his blue 4-clique only one thing still matters: does Alice finish a red 5-clique. Then any
line that lies in no red target, free or already coloured, cannot matter any more, with the same proof.

The checker uses Fact C3 three ways. It counts wasted lines as already coloured when it compares positions.
Bob's stored replies are never allowed to be wasted lines. And it does not try wasted lines for Alice, which
needs one more step: *if Alice has at least one move that is not wasted, and Bob wins after each of those,
then Bob also wins after a wasted move.* Proof: a wasted move leaves the same winner as the position with
Bob to move and nothing played (Fact C3). If Alice won that, she would also win it with one more red line
on a line that is not wasted (Fact C2), and we just said Bob wins there. ∎ If Alice has *no* move that is
not wasted and Bob has no blue 4-clique, then no blue target is left, Bob can never get his clique, and the
checker rejects.

**Fact C4 (keeping the danger down, after Bob has his clique).** This is the Erdős–Selfridge counting idea,
re-proved here.

- (a) Bob to move, danger below 1024: Bob wins. He always takes the free line of largest weight. That kills
  every red target through it, so the danger drops by that weight. Alice's next move doubles the score of
  every red target through her line, so the danger rises by the weight of her line, which is at most the
  weight Bob just removed (his line was the heaviest, and his move only made other lines lighter). So after
  each pair of moves the danger is no higher than before, and it stays below 1024. A finished red 5-clique
  alone would score 1024. So Alice never finishes one.
- (b) Alice to move, danger plus the largest line weight below 1024: after any Alice move the danger is
  below 1024 with Bob to move, so (a) applies.
- (c) Bob to move, danger minus the largest line weight below 512: Bob takes that line. The danger is now
  below 512. Alice's move adds at most the whole danger again, so it stays below 1024, and (a) applies.
- (d) No red target left at all (danger 0): nothing can go wrong for Bob any more. ∎

**Fact C5 (finish the clique and be safe).** Bob has no blue 4-clique yet, it is his move, some free line
finishes one, and the danger minus that line's weight is below 512. Then Bob wins. *Proof.* He takes that
line. He now has his clique and the danger is below 512. Alice's move at most doubles it, so it is below
1024 with Bob to move, and Fact C4(a) applies. ∎

**Fact C6 (Alice has to block).** Bob has no blue 4-clique yet, it is Alice's move, and Bob has a blue
target that needs just one more line. Suppose Alice plays a line that leaves a finishing line free, and the
danger plus the weight of her line is below 512. Then Bob wins. *Proof.* After her move the danger is below
512, Bob finishes his clique, which cannot raise the danger, and Fact C5 applies. ∎ So if every Alice move
that is not wasted fails in this way, the position is a Bob win.

**What needs no proof.** The checker only ever claims "Bob wins". So anything that narrows *Bob's* choices
(always block a red target that is one line short, skip a Bob move that looks worse than another) cannot
produce a wrong PASS: showing that Bob wins with fewer options still shows that he wins. Giving up and saying
"not proved" is always safe too. A search that runs out of its budget says "not proved" and nothing from it
is remembered. Positions already proved are remembered under their exact colouring, compared in full.
Relabelling the points does not change the game, and the checker's relabelling is built so that its output
is always an honest relabelling of its input (it applies an explicit, checked permutation).

#### How the checker goes through the game

1. Start: empty board, Alice to move.
2. **Alice to move.** If a fact above already settles it, done. Otherwise try every Alice line that is not
   wasted. If there is none, Bob is stuck without his clique: **reject**. If a move finishes a red 5-clique:
   **reject**.
3. **Bob to move**, after each of those. If a fact settles it, done. If the position is in the file, play the
   stored reply (it must be a free line that is not wasted) and go back to step 2. If it is not in the file,
   the position goes on a list for the checker's own search.
4. **PASS** only if every position on that list is proved to be a Bob win by the checker's own search, with
   no budget limit.

On the saved file: 799 stored replies, all 799 used; 711 positions with Alice to move followed (mirror images
merged); 3,198 positions settled on sight; 2,684 left to the checker's own search (424 with Alice to move,
2,260 with Bob to move).

#### Testing the checker against brute force

`node checker/check10c.js --selftest`, 47 seconds. The checker's search is compared with a plain table worked
out straight from the rules, with no shortcuts at all:

| board and game | positions (each with either player to move) | wrong "Bob wins" | missed Bob wins |
|---|---|---|---|
| 4 points (3, 3) | 729 | 0 | 0 |
| 5 points, four games: (3,3) (3,4) (4,3) (4,5) | 59,049 each, that is every colouring | 0 | 0 |
| 6 points, the same four games | 1,103,763 each, that is every 13th colouring | 0 | 0 |
| 10 points (4, 5), late positions, against a plain search | 3,000 | 0 | 0 |

(Here "(4, 5)" means: Bob needs a blue 4-clique and must stop every red 5-clique.)

#### Breaking it on purpose

`node checker/corrupt_test10c.js`, about 2 minutes.

- **Every board as a start (5 points, four games, and 4 points).** Each of the 59,049 colourings is handed to
  the checker as a starting position with an empty file. It must accept exactly the boards Bob truly wins.
  Result: 0 boards accepted that it should refuse, 0 refused that it should accept.
- **Every reply swapped (5 and 6 points).** Correct strategy files are built from the truth table, then every
  reply is swapped for every other possible line. 153 swaps lose in a row the checker uses: all 153 were
  rejected. 10,507 swaps are harmless (the new reply also wins, or the row is never needed): all 10,507
  still pass.
- **Damaged copies of the real 10-point file** (a row one digit short, a digit 3, reply number 45, a reply on
  a line already coloured, a row with no reply, a line of text, the same row twice, a renamed copy of a row
  with a different reply): 8 of 8 rejected. One harmless change (an extra row for a position that never
  comes up) still passes, as it should.
- **Changed replies in the real 10-point file**, 8 tried with 1,000,000 search steps each: 1 rejected, 0
  accepted, **7 not settled within that budget**. Said plainly: at full size this test shows the checker does
  not wave a changed file through, but it cannot cheaply show that each changed reply really loses. The
  evidence that losing replies are caught comes from the small boards above.

#### Two things went wrong on the way, told as they happened

1. **An unfair sabotage test.** My first version expected a rejection for every losing swap, even in rows the
   checker never reads because it can already see the win without them. The checker passed those files, and
   it was right to: such a row is not part of what it certifies. I fixed the test, not the checker, and wrote
   down above what PASS does and does not mean.
2. **A real hole in the checker, found while writing out these proofs.** In step 2, if Alice had no useful
   line left and Bob had no blue clique, the checker tried zero moves and quietly accepted the position. Bob
   has lost there. I confirmed it with a made-up one-row file on 5 points: the old checker accepted it. The
   fix is one rule ("Bob is stuck: reject"). The "every board as a start" test was added for it: the old code
   wrongly accepts 3,198 of the 59,049 boards in the first 5-point game, the fixed code none. The real file
   never reaches such a position (the walk gives the same counts before and after the fix). The long run had
   already started with the old code, so when it ended the **fixed** checker was run again on the same file.
   It redoes the whole walk from the empty board and reuses the search answers saved by the long run (the
   search code did not change). The PASS reported above is from the fixed checker.

#### Weak points

- No human has reviewed Facts C1 to C6 or either program.
- The same AI wrote the solver and the checker. They share no code, but this checker is a search with its
  own shortcuts, which is more to trust than replaying a list. The shortcuts are proved above and tested
  against brute force on small boards; on 10 points itself only late positions could be compared.
- 7 of the 8 changed-reply tests on the real file were not settled.
- The final PASS reuses search answers saved during the long run (that is the resume feature doing its job).
  A run from nothing takes about 2 hours; the command is in "Rerun it".
- It is one more board size. It does not solve Erdős Problem #778.

### Sorting these claims

- **Proved on this page (by an AI, not reviewed):** Facts R1, R2 and R3. The use of Facts 1 and 2 with the
  roles swapped (see "What the checker leans on"). Facts C1 to C6. The counting idea in Fact C4 goes back to
  Erdős and Selfridge ("On a combinatorial game", 1973); it is proved again here, not borrowed.
- **Checked by computer (an independent program passes, anyone can rerun it, no human review):**
  - on 10 points Bob, moving second, can always complete a blue 4-clique;
  - on 10 points Bob can complete a blue 4-clique and stop every red 5-clique in the same game. With
    Fact C1: **Bob wins the clique game on 10 points.**
- **My solver only, unverified:** "Alice, moving first, can force a red 4-clique on 10 points" and "Alice
  wins the combined game on 5 to 9 points". No saved strategy, no independent check. Neither is used for the
  10-point result.
- **Taken from someone else:** if Alice wins on some n ≥ 8 then Bob wins on n+1, n+2, n+3
  (Malekshahian and Spiro, [arXiv:2410.18304](https://arxiv.org/abs/2410.18304)). Not re-proved, not used.
- **Guess:** none for 11 points. I have no evidence either way yet.

## Rerun it

Needs Rust (stable) for the solver and Node.js for the checker. Nothing else. Commands are for a Windows
terminal opened in this folder.

```
# 1. build the solver
cd solver
cargo build --release
cd ..

# 2. the 9-point run:  shortcut game, 9 points, 1 GB table, save every 600 s, into runs\official9
#    START:
solver\target\release\clique9.exe run mb 9 27 600 runs\official9
#    STOP:    press Ctrl+C (closing the window or losing power is also fine)
#    RESUME:  run the START line again; it prints "resumed: loaded N solved positions"
#    PROGRESS: type runs\official9\status.txt

# 3. write Bob's strategy file from that run
solver\target\release\clique9.exe cert 9 27 runs\official9 runs\official9\strategy-9.txt

# 4. check it
node checker\check.js runs\official9\strategy-9.txt       # the file you just made
node checker\check.js certificate\strategy-9.txt.gz       # the copy saved in this repo
node checker\check.js certificate\strategy-9.txt.gz --leafsample=1000   # also replay a sample of danger endings
node checker\check.js --selftest                          # Facts 1 to 3 by brute force on 5 and 6 points
node checker\corrupt_test.js                              # break the file 8 ways, expect 8 rejections

# 5. kill-and-resume test on 8 points
powershell -ExecutionPolicy Bypass -File tests\kill_resume.ps1

# 6. beyond 9 points: the searches and timing runs (see that section)
solver\target\release\clique9.exe mb2 10 27 300 1            # blocking game, 10 points, Alice first, 2 GB table
solver\target\release\clique9.exe race-test 6 3000 22 13     # race search against brute force
solver\target\release\clique9.exe pn-test 6 2000 32 13 3 3   # job-tree search against brute force, with save and reload
powershell -ExecutionPolicy Bypass -File tests\kill_resume_pn.ps1
#    the 10-point race run: 2 GB of tables, 7 cores, stops by itself after <hours>
#    START and RESUME (same line):
solver\target\release\clique9.exe race-pn 10 runs\pn10 26 7 200000 <hours> 20000 20000 2 1 1 2
#    STOP:     make an empty file runs\pn10\STOP   (Ctrl+C or power loss is also fine: at most 10 minutes are lost)
#    PROGRESS: type runs\pn10\status.txt
#    the "Bob builds" game: test against brute force (last number 1 = this game), then the 10-point run
solver\target\release\clique9.exe pn-test 7 400 3 14 5 4 1
solver\target\release\clique9.exe build-pn 10 runs\build10 27 7 200000 <hours>    # START and RESUME; STOP and PROGRESS as above, in runs\build10
solver\target\release\clique9.exe pn-stat 10 runs\build10                       # what a saved run has answered so far
#    the combined game (blue 4-clique and no red 5-clique): tests, then the 10-point run (51 minutes here)
solver\target\release\clique9.exe combo-test 8 1000 5 14 20
solver\target\release\clique9.exe pn-test 7 400 3 14 5 4 2
solver\target\release\clique9.exe combo-pn 10 runs\combo10 28 7 200000 <hours> 25   # START and RESUME; STOP and PROGRESS as above, in runs\combo10

# 7. the checked 10-point result: Bob always builds a blue 4-clique
#    (needs the finished build-pn run from step 6; on this laptop it took about 8.5 minutes of search)
solver\target\release\clique9.exe build-cert 10 runs\build10 runs\build10\strategy-10-bob-builds.txt   # write Bob's strategy file, about 2.5 minutes
node checker\check10.js runs\build10\strategy-10-bob-builds.txt        # the file you just made
node checker\check10.js certificate\strategy-10-bob-builds.txt.gz      # the copy saved in this repo, about 40 s
node checker\check10.js --selftest                                     # borrowed facts by brute force on 5 and 6 points, about 25 s
node checker\corrupt_test10.js                                         # 14 broken copies, expect 14 rejections, about 2.5 minutes
solver\target\release\clique9.exe build-eval 10 <45 digits>            # referee: which Bob replies win in one stored position

# 8. the checked 10-point result: Bob wins (blue 4-clique and no red 5-clique)
#    (needs the finished combo-pn run from step 6; on this laptop it took 51 minutes)
solver\target\release\clique9.exe combo-cert 10 runs\combo10 runs\combo10\strategy-10-combined-top.txt   # write the top of Bob's strategy
#    the check: 7 cores, about 1 GB, about 2 hours from nothing. START and RESUME are the same line:
node checker\check10c.js certificate\strategy-10-combined-top.txt --dir runs\check10c --workers 7
#    STOP:     make an empty file runs\check10c\STOP   (Ctrl+C or power loss is also fine: finished positions stay in verified.log)
#    PROGRESS: type runs\check10c\status.txt
#    To start from nothing again, give it a new folder with --dir.
node checker\check10c.js certificate\strategy-10-combined-top.txt --walk-only    # only the walk through the file, a few seconds
node checker\check10c.js --selftest                                             # the checker's search against brute force, about 50 s
node checker\corrupt_test10c.js certificate\strategy-10-combined-top.txt 1000000 8   # sabotage tests, about 2 minutes
```

The checker prints `PASS` and exits with code 0 only if everything holds; otherwise it prints `REJECTED`
with the reason and exits with code 1. `check10c.js` words it `REJECT`, and if it is stopped before the end
it says `not finished`, exits with code 3 and carries on from where it stopped when you run the same line
again.

Solver tests, from the `solver` folder:

```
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
| `solver/src/run.rs` | long runs: save, resume, status line; writes Bob's strategy file |
| `solver/src/big.rs` | blocking-game search for up to 11 points (work in progress) |
| `solver/src/race.rs` | race-game search (work in progress) |
| `solver/src/pn.rs` | job tree for the race game, the "Bob builds" game and the combined game: many small searches, save and resume; writes the 10-point strategy files |
| `solver/src/combo.rs` | search for the combined game: blue 4-clique and no red 5-clique |
| `certificate/strategy-9.txt.gz` | Bob's strategy on 9 points, 777,658 replies |
| `certificate/strategy-10-bob-builds.txt.gz` | Bob's strategy for building a blue 4-clique on 10 points, 115,291 replies |
| `certificate/strategy-10-combined-top.txt` | the top of Bob's winning strategy on 10 points (combined game), 799 replies; the checker works out the rest itself |
| `checker/check.js` | the independent checker for 9 points (JavaScript) |
| `checker/corrupt_test.js` | breaks the 9-point strategy on purpose and expects rejections |
| `checker/check10.js` | the independent checker for the 10-point "Bob builds" result (JavaScript) |
| `checker/corrupt_test10.js` | breaks the 10-point strategy on purpose and expects rejections |
| `checker/check10c.js` | the independent checker for the 10-point win: file walk plus its own search (JavaScript) |
| `checker/corrupt_test10c.js` | tests `check10c.js` against brute force on small boards and breaks strategies on purpose |
| `tests/kill_resume.ps1` | kill-and-resume test on 8 points |
| `tests/kill_resume_pn.ps1` | kill-and-resume test of the job-tree search on 9 points |
| `docs/` | the figures and the script that draws them |
