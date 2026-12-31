# Erdős Problem #778: known results

This page collects, in one place, what is known about the problem: published theorems, computer-assisted results and recent claims, with credit to their authors. **Last updated 31 December 2026.**

## 1. The problem

Alice and Bob alternately colour the edges of $K_n$, Alice red and Bob blue, Alice first, until every edge is coloured. $G_R$ and $G_B$ are the final graphs, $\omega$ is the clique number and $\Delta$ the maximum degree. The problem was recorded by R. K. Guy [Gu83] among questions of Erdős and is number 778 in T. F. Bloom's collection [Bl]. It has three parts.

| part | rule | question |
|---|---|---|
| (i) | one edge each; Alice wins iff $\omega(G_R)>\omega(G_B)$ | Does Bob win for all $n\ge 3$? Erdős believed so. |
| (ii) | Bob colours two edges per turn; Bob wins iff $\omega(G_B)>\omega(G_R)$ | Does Bob win for all $n>3$? |
| (iii) | one edge each; Alice wins iff $\Delta(G_R)>\Delta(G_B)$ | Who wins? |

This repository contributes to part (i) only.

## 2. Status

![Status of the three games](figures/fig4-status.svg)

**Figure 1.** Known outcomes for small $n$. Hatched: the computation or formal proof was re-run or rebuilt by someone other than its author. Neither hatched nor open squares imply human refereeing.

| part | state of knowledge | open |
|---|---|---|
| (i) | Bob wins for $3\le n\le 8$ (paper), $n=9$ (several independent certificates), $n=10$ (this repository). Bob wins on a set of density at least $3/4$ (paper); density 1 is claimed. | every specific $n\ge 11$; the conjecture |
| (ii) | A Lean proof for all $n>3$ exists and was rebuilt by a third party. No human referee known. | human review |
| (iii) | Bob wins for $4\le n\le 8$ (paper); $n\le 20$ claimed, part of it re-verified. Density at least $3/4$ (Lean). | every specific $n\ge 21$; the general question |

The levels of evidence used below:

- **P**: in a paper (journal or arXiv) by human authors.
- **V**: computer-assisted or AI-written, and re-run, rebuilt or recomputed by a third party. No human referee known.
- **C**: claimed by the author; independent verification absent or partial.

## 3. Part (i): the clique game

| result | level | source |
|---|:-:|---|
| Alice always obtains $\omega(G_R)\ge\omega(G_B)$ (strategy stealing), and her margin is at most 1 | P | Nash's argument; see [MS], [CP, Prop. 1] |
| Alice wins on $K_n$, $n\ge 2$ ⇒ Bob wins on $K_{n+1}$ and $K_{n+2}$ | P | [MS, Props. 5, 6] |
| Alice wins on $K_n$, $n\ge 25$ ⇒ Bob wins on $K_{n+3}$; sketch for all $n\ge 2$ | P | [MS, Prop. 7, Remark 8] |
| the same for all $n\ge 8$ | P | [CP, Prop. 9] |
| Bob wins on a set of $n$ of asymptotic density at least $3/4$ | P | [MS, Thm. 1]; Lean versions listed in [FC], [SS] |
| Bob wins for $3\le n\le 8$ | P | [CP, Prop. 9], by computer |
| $n=8$ again, with a strategy certificate of 1,395,969 positions | V | [JV], review [E1] |
| Bob wins for $n=9$ | V | [this repository](n9.md) (20 Dec 2026); [OO], review [E2] (28 Dec 2026); [AX] (29 Dec 2026) |
| Alice can force a red $K_4$ on $K_{10}$ but not on $K_9$ | V | [OO], [E2]; the value $a(K_4)=10$ is quoted in [WHZKM, Thm. 1.2] |
| **Bob wins for $n=10$** | C | [this repository](n10.md) (21 Dec 2026) |
| Bob can force a blue $K_4$ on $K_{10}$ moving second | C | [this repository](n10.md), section 4 |
| $n=11$: Bob can force a blue $K_4$, and can prevent a red $K_5$; whether he can do both at once is open | C | [n11.md](n11.md) |
| Bob wins on a set of $n$ of density 1, with $O(N\log\log N/\log N)$ exceptions up to $N$ | C | [AX]; AI-written, dated 29 Dec 2026, no review found |
| A strategy fixed in advance by pairing edges cannot win for Bob when $n$ is large | V | [OO], review [E3]; also [Af] |
| On boards other than $K_n$: for every $r\ge 5$ some graph with clique number $r$ is an Alice win | V | [To], Lean, rebuilt in [E4]; answers half of [MS, Question 1] |

The nine-vertex results were obtained independently. The dates are those of the commits and submissions; no priority is asserted here.

### The transfer argument

![Strategy stealing](figures/fig5-transfer.svg)

**Figure 2.** The arguments of Malekshahian and Spiro, redrawn after [MS, Figs. 1, 2, 4]. Solid: red. Dashed: blue. In each case Bob plays Alice's winning strategy for $K_n$ inside the oval. (a) He concedes every edge at $v$. (b) He concedes every edge from $v_1,v_2$ to $K_n$ and keeps $v_1v_2$. (c) He keeps $uv_1,uv_2$, concedes the edges from $u$, and answers $v_ix$ with $v_{3-i}x$.

For (a), let $G_R',G_B'$ be the graphs inside $K_n$, where Bob moves first and wins. Then

$$\omega(G_B)\ \ge\ \omega(G_B')\ \ge\ \omega(G_R')+1\ \ge\ \omega(G_R).$$

It follows that among any four consecutive $n\ge 3$ Alice wins at most once. Combined with $3\le n\le 10$, the smallest $n\ge 3$ at which Alice could win is 11.

## 4. Part (ii): Bob colours two edges

| result | level | source |
|---|:-:|---|
| With $q$ edges per turn: Bob wins for large $n$ if $q\ge 4$ | P | [MS, Thm. 3] |
| $q=3$: Bob wins for every $n\ge 4$ | P | [CP, Thm. 8] |
| $q=2$: Bob wins for $4\le n\le 9$ | V | P. White with Claude, [E5] |
| $q=2$: Bob wins for all sufficiently large $n$; a Lean version gives $n\ge 3^{158}$ | V | M. Didin and M. Pimenov [DP]; reviewed in [E5], where a proofreading comment by forum user StijnC is quoted |
| $q=2$: Bob wins for all $n>3$ | V | wamlart [Wa], Lean; rebuilt in [E6]. Ten finite checks trust the Lean compiler and were recomputed separately |
| $q=2$: Bob wins for all $n>3$, by ranges of $n$ | C | F. AfwAllah [Af]; finite checks reproduced in [E7] |

## 5. Part (iii): the degree game

| result | level | source |
|---|:-:|---|
| Alice wins for $n=2,3$; Bob wins for $4\le n\le 8$ | P | [CP, Table 1] |
| Alice wins on $K_n$, $n\ge 3$ ⇒ Bob wins on $K_{n+1}$ and $K_{n+2}$; density at least $2/3$ | P | [MS, Props. 9, 10, Thm. 2] |
| Conjecture: Bob wins on every regular graph except $K_2$ and $K_3$ | P | [CP, Conj. 7] |
| Among any four consecutive $n\ge 4$ Bob wins at least three; density at least $3/4$ | V | A. Perez-Valseca [PV], Lean, rebuilt in [E8]. Also AfwAllah [Af], Osorio Oviedo [OO], ERoske [Ro] |
| Bob wins for $n=9,10$ | V | [Af], [OO], [Ro]; confirmed by a separate solver in [E9] |
| Bob wins for $11\le n\le 14$ | C | [Af]; [Ro] for $n\le 13$. Certificates re-run in part by the reviewer |
| Bob wins for $n=15,16$ | V | [Af]; reviews [E10], [E11] |
| Bob wins for $17\le n\le 20$ | C | [Af]; reviews partial |
| Bob wins on every 4-regular and every cubic graph, and on 5-regular graphs with at most 14 vertices | C | [Ro] |

## 6. Tools and background

- **Erdős–Selfridge criterion** [ES]: the potential used in Lemma 3 of [n9.md](n9.md) and Lemma C4 of [n10.md](n10.md).
- **Ramsey numbers** $R(3,3)=6$, $R(3,4)=9$ [GG].
- **Clique games.** Beck [Be1], [Be2] determined asymptotically the largest clique a player can build against a pure blocker, about $2\log_2 n$. Playing both roles at once is the difficulty of part (i).
- **Formal statements** of all three parts in Lean: Formal Conjectures [FC].

## 7. Recent updates

| date | event |
|---|---|
| 14 May 2026 | [MS] published in the Journal of Graph Theory |
| 5 Aug 2026 | Didin and Pimenov: part (ii) for large $n$; Lean version on 14 Aug |
| 13 Oct 2026 | Erdős Problem a Day: part (ii) for $n=8,9$, review of [DP] |
| 16 Dec 2026 | Certificates for part (i), $n=8$, and part (iii), $n=7,8$ [JV] |
| 20 Dec 2026 | **This repository: part (i), $n=9$** |
| 21 Dec 2026 | **This repository: part (i), $n=10$** |
| 22 Dec 2026 | wamlart: Lean proof of part (ii) for all $n>3$ |
| 22-23 Dec 2026 | AfwAllah: part (iii) up to $n=20$; Perez-Valseca: Lean proof of density $3/4$ in part (iii) |
| 26 Dec 2026 | ToskElCalcetin: Alice wins on suitable boards of every clique number $\ge 5$ |
| 28 Dec 2026 | Osorio Oviedo: part (i), $n=9$, and a red $K_4$ on $K_{10}$ |
| 29 Dec 2026 | axololearn: claim of density 1 in part (i) |

To add an entry: put the result in the table of its part with a level and a source, add a line here, and update `fig_status` in [`make_figs.py`](make_figs.py) if the value for a specific $n$ changes. New submissions are listed at [erdosproblemaday.com/problem/778](https://erdosproblemaday.com/problem/778).

## 8. How this page was compiled

[MS] and [CP] were read directly. The entries marked V and most of those marked C are based on the authors' own notes and on the reviews of Erdős Problem a Day, a site run by Patrick White with the AI model Claude; its reviews are not human refereeing. Apart from the results of this repository, none of the computations was re-run here. [Be1], [Be2], [ES], [GG] and [Gu83] are cited for standard facts and were not consulted again. If something is missing or credited wrongly, please open an issue.

## References

**Papers**

- [Be1] J. Beck, *Van der Waerden and Ramsey type games*, Combinatorica 1 (1981), 103-116. [doi](https://doi.org/10.1007/bf02579267)
- [Be2] J. Beck, *Combinatorial Games: Tic-Tac-Toe Theory*, Cambridge University Press, 2008. [doi](https://doi.org/10.1017/cbo9780511735202)
- [CP] S. Cambie and M. Provoost, *On edge-colouring-games by Erdős, and Bensmail and Mc Inerney*, 2025. [arXiv:2505.03497](https://arxiv.org/abs/2505.03497)
- [DP] M. Didin and M. Pimenov, *An Asymptotic Solution to the (1:2)-Biased Erdős Clique-Building Game*, 2026. [Zenodo 21813052](https://zenodo.org/records/21813052); Lean: [Zenodo 21940324](https://zenodo.org/records/21940324)
- [ES] P. Erdős and J. L. Selfridge, *On a combinatorial game*, J. Combin. Theory Ser. A 14 (1973), 298-301. [doi](https://doi.org/10.1016/0097-3165(73)90005-8)
- [GG] R. E. Greenwood and A. M. Gleason, *Combinatorial relations and chromatic graphs*, Canad. J. Math. 7 (1955), 1-7. [doi](https://doi.org/10.4153/cjm-1955-001-4)
- [Gu83] R. K. Guy, *A miscellany of Erdős problems*, Amer. Math. Monthly 90 (1983), 118-120. [doi](https://doi.org/10.1080/00029890.1983.11971168)
- [MS] A. Malekshahian and S. Spiro, *On a clique-building game of Erdős*, J. Graph Theory 113 (2026), 208-221. [doi](https://doi.org/10.1002/jgt.70061), [arXiv:2410.18304](https://arxiv.org/abs/2410.18304)
- [WHZKM] X. Wang, Z. Huang, X. Zhou, R. Klasing and Y. Mao, *Ramsey achievement games on graphs: algorithms and bounds*, 2023. [arXiv:2303.04152](https://arxiv.org/abs/2303.04152)

**Repositories and formal proofs** (none refereed)

- [Af] F. AfwAllah, [srfahd/erdos-778](https://github.com/srfahd/erdos-778)
- [AX] axololearn, [erdos-research-notes](https://github.com/axololearn/erdos-research-notes), notes on 778 (in Spanish)
- [Bl] T. F. Bloom, *Erdős Problem #778*, [erdosproblems.com/778](https://www.erdosproblems.com/778), accessed 2026-12-31
- [FC] Formal Conjectures, Google DeepMind, [778.lean](https://github.com/google-deepmind/formal-conjectures/blob/main/FormalConjectures/ErdosProblems/778.lean)
- [JV] JVMAI, [opentron-it-com/erdos-778-certificates](https://github.com/opentron-it-com/erdos-778-certificates)
- [OO] J. C. Osorio Oviedo, [osvo/erdos-778-prescribed-replies](https://github.com/osvo/erdos-778-prescribed-replies)
- [PV] A. Perez-Valseca, [alejandroperezvalseca/erdos-778](https://github.com/alejandroperezvalseca/erdos-778)
- [Ro] ERoske, [ERoske/erdos-778-star-game](https://github.com/ERoske/erdos-778-star-game)
- [SS] shaivsaga, [erdos-778-lean](https://github.com/shaivsaga/erdos-778-lean)
- [To] ToskElCalcetin, [erdos-lean](https://github.com/ToskElCalcetin/erdos-lean)
- [Wa] wamlart, [Lean file](https://gist.github.com/wamlat/6c8eb7d02f7a5177f1ed04c5eed1372a)

**Reviews by Erdős Problem a Day**

[E1](https://erdosproblemaday.com/submission/fcky4z) (part (i), $n=8$) ·
[E2](https://erdosproblemaday.com/submission/2guyhh) (part (i), $n=9$) ·
[E3](https://erdosproblemaday.com/submission/4tuak6) (pairing) ·
[E4](https://erdosproblemaday.com/day/778-clique-game-alice-wins-at-every-clique-number-from-five-lean-rebuilt) (other boards) ·
[E5](https://erdosproblemaday.com/day/778-bob-wins-k8-and-the-large-n-claim-refereed) (part (ii), $n\le 9$ and large $n$) ·
[E6](https://erdosproblemaday.com/submission/phfv2e) (part (ii), Lean) ·
[E7](https://erdosproblemaday.com/submission/wnfcdu) (part (ii), ranges) ·
[E8](https://erdosproblemaday.com/submission/qy6jze) (part (iii), Lean) ·
[E9](https://erdosproblemaday.com/submission/yy977s) (part (iii), $n\le 10$) ·
[E10](https://erdosproblemaday.com/submission/u5z89m) ($n=15$) ·
[E11](https://erdosproblemaday.com/submission/bqfyx6) ($n=16$)
