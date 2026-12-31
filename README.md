# Erdős Problem #778: the clique game on $K_9$ and $K_{10}$

Alice and Bob alternately colour the edges of the complete graph $K_n$, Alice red and Bob blue, with Alice moving first, until every edge is coloured. Let $G_R$ and $G_B$ be the final red and blue graphs. **Alice wins if $\omega(G_R)>\omega(G_B)$; otherwise Bob wins.** Erdős believed that Bob wins for every $n\ge 3$ (Guy, 1983). This is the first of the three questions in Problem #778, and it is open.

**Theorem.** Bob has a winning strategy for $n=9$ and for $n=10$.

| $n$ | what Bob forces | certificate | independent checker |
|---:|---|---|---|
| 9 | $\omega(G_R)\le 3\le\omega(G_B)$ | [777,658 replies](certificate/strategy-9.txt.gz) | `PASS`: 10,081,061 Alice moves, under 1 min |
| 10 | $\omega(G_R)\le 4\le\omega(G_B)$ | [799 opening replies](certificate/strategy-10-combined-top.txt), remainder by search | `PASS`: 8,085 million steps, 2 h on 7 cores |

Both proofs are computer-assisted. **No human has refereed them.** The solver and the checkers share no code but were written by the same AI model. The case $n=9$ was later proved independently by others. For $n=10$ I know of no other proof and no outside verification.

![Status of the three games](docs/figures/fig4-status.svg)

*Known outcomes for the three games of Problem #778. Details, sources and credits are in [known results](docs/known-results.md).*

## Contents

| document | content |
|---|---|
| [docs/known-results.md](docs/known-results.md) | everything known about the problem in one place: all three questions, levels of evidence, recent updates, references |
| [docs/n9.md](docs/n9.md) | proof for $n=9$ |
| [docs/n10.md](docs/n10.md) | proof for $n=10$ |
| [docs/n11.md](docs/n11.md) | the case $n=11$: what is known and what remains (open) |
| [docs/reproduce.md](docs/reproduce.md) | how to check, regenerate and test everything |
| [docs/submission-n10.md](docs/submission-n10.md) | text for submitting the $n=10$ result |

## Outline of the proofs

![Structure of the proofs](docs/figures/fig6-logic.svg)

**Case $n=9$.** Every colouring of $E(K_9)$ contains a blue $K_3$ or a red $K_4$, because $R(3,4)=9$. It is therefore enough that Bob prevents a red $K_4$. The stored strategy does this, and the checker plays it against every move of Alice.

**Case $n=10$.** Here Alice can force a red $K_4$, so Bob needs a blue $K_4$ and must prevent a red $K_5$ in the same play. The solver found such a strategy. The checker follows its opening and proves every remaining position by its own search.

## Quick check

Requires Node.js only.

```bash
node checker/check.js certificate/strategy-9.txt.gz
```

```bash
node checker/check10c.js certificate/strategy-10-combined-top.txt --dir runs/check10c --workers 7
```

The first command takes about a minute, the second about two hours.

## Prior work and credit

- **P. Erdős** posed the problem; **R. K. Guy** recorded it (1983); **T. F. Bloom** maintains it as [#778](https://www.erdosproblems.com/778).
- **A. Malekshahian and S. Spiro** proved that Bob wins for a set of $n$ of density at least $3/4$ ([arXiv:2410.18304](https://arxiv.org/abs/2410.18304), J. Graph Theory 2026).
- **S. Cambie and M. Provoost** settled $3\le n\le 8$ ([arXiv:2505.03497](https://arxiv.org/abs/2505.03497)).
- **P. Erdős and J. L. Selfridge** (1973) introduced the potential argument used here; $R(3,4)=9$ is due to **R. E. Greenwood and A. M. Gleason** (1955).
- **J. C. Osorio Oviedo** proved $n=9$ independently and certified that Alice can force a red $K_4$ on $K_{10}$ ([repository](https://github.com/osvo/erdos-778-prescribed-replies)).

The full list, including parts (ii) and (iii), is in [known results](docs/known-results.md).

The solver, checkers, proofs and text of this repository were written by Claude (Anthropic) and run by the repository owner. Corrections are welcome as issues.
