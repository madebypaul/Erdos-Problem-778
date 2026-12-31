# Submission text: Bob wins the clique game on $K_{10}$

Ready to paste. Nothing here has been sent. Fields in square brackets are for the author to complete.

**Where it can go**

| venue | what it gives | time |
|---|---|---|
| [Zenodo](https://zenodo.org) | a dated, citable record with a DOI, for the repository or a PDF; used by Didin-Pimenov and by the $K_8$ certificates | same day; no review |
| [Erdős Problem a Day](https://erdosproblemaday.com/submit) | an AI-assisted check and a public page linked from the #778 page | the site says usually a few days |
| arXiv (math.CO) | the standard preprint server | needs an endorser for a first submission, and a human author who takes responsibility for the content |
| a journal | human refereeing | months |

## Form fields for Erdős Problem a Day

**Problem number.** 778

**What is this?** A verified partial result (a case, a bound, an exact value)

**Links**

```
https://github.com/madebypaul/Erdos-Problem-778
https://github.com/madebypaul/Erdos-Problem-778/blob/main/docs/n10.md
https://github.com/madebypaul/Erdos-Problem-778/blob/main/checker/check10c.js
https://github.com/madebypaul/Erdos-Problem-778/blob/main/certificate/strategy-10-combined-top.txt
```

**Write-up**

```
Erdős 778(i), one edge per turn, n = 10: Bob wins.

Claim. On K_10, Bob (moving second) can force, in the same play, a blue K_4 and no red K_5.
Then omega(red) <= 4 <= omega(blue), so Bob wins. This extends Cambie-Provoost (3 <= n <= 8)
and the case n = 9. Blocking alone does not suffice at n = 10, since Alice can force a red K_4
there (Osorio Oviedo, 2guyhh).

Evidence. A Rust proof-number search solved the combined game from the empty board (6,584 million
positions, 51 min on 7 cores). Its opening strategy is stored as 799 positions with one reply each.
A separate JavaScript checker, sharing no code with the solver, starts from the empty board, tries
every relevant Alice move, plays the stored replies, and proves each of the 2,684 remaining
positions by its own exhaustive search (8,085 million steps, 2 h 3 min on 7 cores). It returns PASS.
The file is used only as advice: a wrong reply can make the check fail but not pass.

The pruning rules in the checker are Lemmas C2-C6 in docs/n10.md: monotonicity, wasted edges, and
Erdős-Selfridge potential bounds. The checker's search was compared with plain minimax on all
colourings of K_5 and one in 13 colourings of K_6 for four target pairs, and on 3,000 late K_10
positions, with no discrepancy.

To check:
  node checker/check10c.js certificate/strategy-10-combined-top.txt --walk-only     (seconds)
  node checker/check10c.js certificate/strategy-10-combined-top.txt --dir runs/new --workers 7   (about 2 h)
  node checker/check10c.js --selftest     (about 1 min)

A second certificate (115,291 replies, checked in under a minute) shows separately that Bob can
always complete a blue K_4 on K_10:
  node checker/check10.js certificate/strategy-10-bob-builds.txt.gz

The repository also has a certificate for n = 9, committed 20 December 2026 (777,658 replies).

Known gaps. No human has refereed the lemmas or the programs. Both programs were written by the same
AI model. In 7 of 8 trials with an altered reply in the real file the checker reached its step limit
without a verdict. The reported PASS reused search results stored by the long run after a fix in the
walk (docs/n10.md, section 5). A clean run from an empty directory would remove that caveat.
Nothing is claimed for n >= 11.
```

**Which AI did what, and what you checked yourself**

```
Claude (Anthropic) [model and version] wrote the solver, the checkers, the proofs and the text. I ran
the programs on my own computer. [State here what you checked yourself.]
```

**Name.** [as you want to be credited]

## Before sending

- [ ] Merge this branch, so that the links to `docs/` on `main` work.
- [ ] Run the two-hour check once with a new `--dir`. If it prints `PASS`, replace the sentence about reused results with the date and time of that run.
- [ ] Complete the fields in brackets.
