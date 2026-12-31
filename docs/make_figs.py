"""Draws every figure in docs/figures as SVG, in black on white.

    pip install matplotlib
    python docs/make_figs.py

Line convention in all graph drawings: Alice (red) = heavy solid, Bob (blue) = dashed,
uncoloured = hairline. Text is Computer Modern, converted to outlines.
"""
import math
import os
from itertools import combinations

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt
from matplotlib.patches import Ellipse, Rectangle

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "figures")
plt.rcParams.update({
    "font.family": "serif", "font.serif": ["cmr10"], "mathtext.fontset": "cm",
    "axes.formatter.use_mathtext": True, "axes.unicode_minus": False, "font.size": 11,
    "svg.fonttype": "path", "svg.hashsalt": "erdos778", "lines.color": "black",
    "axes.linewidth": 0.7, "xtick.major.width": 0.7, "ytick.major.width": 0.7,
    "xtick.direction": "in", "ytick.direction": "in", "hatch.linewidth": 0.7,
})
K = "black"
RED = dict(color=K, lw=2.0, ls="-", solid_capstyle="round")
BLUE = dict(color=K, lw=1.3, ls=(0, (4, 2.4)))
FREE = dict(color=K, lw=0.35, ls="-")


def save(fig, name):
    os.makedirs(OUT, exist_ok=True)
    fig.savefig(os.path.join(OUT, name + ".svg"), facecolor="white", bbox_inches="tight",
                pad_inches=0.12, metadata={"Date": None})
    plt.close(fig)


def canvas(ax, x, y):
    ax.set_xlim(*x)
    ax.set_ylim(*y)
    ax.set_aspect("equal")
    ax.axis("off")


def ring(n, r=1.0, cx=0.0, cy=0.0, start=90.0):
    return [(cx + r * math.cos(math.radians(start - 360 * i / n)),
             cy + r * math.sin(math.radians(start - 360 * i / n))) for i in range(n)]


def edge(ax, p, q, style, z=1):
    ax.plot([p[0], q[0]], [p[1], q[1]], zorder=z, **style)


def dots(ax, pts, s=20, hollow=False):
    ax.scatter([p[0] for p in pts], [p[1] for p in pts], s=s, zorder=5,
               facecolor="white" if hollow else K, edgecolor=K, linewidth=0.9)


def label(ax, x, y, s, size=11, **kw):
    kw.setdefault("ha", "center")
    kw.setdefault("va", "center")
    ax.text(x, y, s, fontsize=size, zorder=6, **kw)


def fig_board():
    fig, (a, b) = plt.subplots(1, 2, figsize=(8.4, 3.9))
    canvas(a, (-1.35, 1.35), (-1.65, 1.3))
    P, quad = ring(9), {0, 2, 4, 7}
    for i, j in combinations(range(9), 2):
        hot = i in quad and j in quad
        edge(a, P[i], P[j], RED if hot else FREE, 3 if hot else 1)
    dots(a, P)
    for i, (x, y) in enumerate(ring(9, 1.17)):
        label(a, x, y, f"${i}$")
    label(a, 0, -1.5, r"(a) $K_9$ with a red $K_4$ on $\{0,2,4,7\}$")
    canvas(b, (-1.3, 9.2), (-10.9, 0.6))
    for j in range(9):
        label(b, -0.7, -j - 0.5, f"${j}$", 9)
        if j < 8:
            label(b, j + 0.5, -9.45, f"${j}$", 9)
        for i in range(j):
            b.add_patch(Rectangle((i, -j - 1), 1, 1, fill=False, ec=K, lw=0.5))
            on = i in quad and j in quad
            if on:
                b.add_patch(Rectangle((i + .07, -j - .93), .86, .86, fill=False, ec=K, lw=1.8))
            label(b, i + 0.5, -j - 0.52, f"${j * (j - 1) // 2 + i}$", 9)
    label(b, -1.15, -4.5, "$j$")
    label(b, 8.6, -9.45, "$i$")
    label(b, 4, -10.6, r"(b) edge index $e(i,j)=\binom{j}{2}+i,\ \ i<j$")
    save(fig, "fig1-board")


def fig_ramsey():
    fig, ax = plt.subplots(1, 3, figsize=(11.4, 3.7))
    a, b, c = ax
    canvas(a, (-1.5, 1.5), (-1.85, 1.35))
    v, N = (-1.1, 0), [(0.25, 0.95), (0.95, 0.4), (0.95, -0.4), (0.25, -0.95)]
    for q in N:
        edge(a, v, q, BLUE)
    for p, q in combinations(N, 2):
        edge(a, p, q, RED)
    dots(a, [v] + N)
    label(a, -1.3, 0, "$v$")
    label(a, 1.25, 0, "$N_B(v)$", 10)
    label(a, 0, -1.4, r"(a) $d_B(v)\geq 4$ and no blue $K_3$")
    label(a, 0, -1.7, r"$\Rightarrow$ red $K_4$ in $N_B(v)$")
    canvas(b, (-1.5, 1.5), (-1.85, 1.35))
    v, N = (-1.2, 0), ring(6, 0.72, 0.55, 0, 90)
    for q in N:
        edge(b, v, q, dict(RED, lw=1.5))
    tri = [N[0], N[2], N[4]]
    for p, q in combinations(tri, 2):
        edge(b, p, q, dict(color=K, lw=1.3, ls=":"))
    dots(b, [v] + N)
    label(b, -1.38, 0, "$v$")
    label(b, 0.55, 0.98, "$N_R(v)$", 10)
    label(b, 0, -1.4, r"(b) $d_R(v)\geq 6=R(3,3)$: monochromatic")
    label(b, 0, -1.7, r"$K_3$ in $N_R(v)$ $\Rightarrow$ blue $K_3$ or red $K_4$")
    canvas(c, (-1.5, 1.5), (-1.85, 1.35))
    P = ring(8)
    for i, j in combinations(range(8), 2):
        edge(c, P[i], P[j], BLUE if (j - i) % 8 in (1, 4, 7) else dict(RED, lw=0.9))
    dots(c, P)
    for i, (x, y) in enumerate(ring(8, 1.17)):
        label(c, x, y, f"${i}$", 10)
    label(c, 0, -1.4, r"(c) $K_8$: blue iff $i-j\in\{\pm1,4\}\ (\mathrm{mod}\ 8)$;")
    label(c, 0, -1.7, r"no blue $K_3$ and no red $K_4$")
    fig.subplots_adjust(wspace=0.3)
    save(fig, "fig2-ramsey")


def fig_potential():
    fig = plt.figure(figsize=(9.6, 3.7))
    a = fig.add_axes([0.0, 0.05, 0.47, 0.9])
    canvas(a, (-0.3, 9.6), (-4.7, 2.0))
    order = [(0, 1), (1, 2), (2, 3), (3, 0), (0, 2), (1, 3)]
    for k in range(7):
        x, y = (k % 4) * 2.5, -(k // 4) * 2.9
        q = [(x, y), (x + 1.3, y), (x + 1.3, y + 1.3), (x, y + 1.3)]
        for t, (i, j) in enumerate(order):
            edge(a, q[i], q[j], RED if t < k else FREE)
        dots(a, q, 14)
        w = "1" if k == 6 else r"2^{-%d}" % (6 - k)
        label(a, x + .65, y - .5, f"$r={k},\\ {w}$", 10)
    label(a, 4.6, -4.35, r"(a) weight $2^{\,r-6}$ of a live $K_4$ with $r$ red edges")
    b = fig.add_axes([0.57, 0.17, 0.42, 0.74])
    ns = list(range(5, 15))
    f4 = [(math.comb(n, 4) + math.comb(n - 2, 2)) / 64 for n in ns]
    f5 = [(math.comb(n, 5) + math.comb(n - 2, 3)) / 1024 for n in ns]
    b.axhline(1, color=K, lw=0.7, ls=(0, (6, 3)))
    b.plot(ns, f4, color=K, lw=1, marker="o", ms=5, label="$s=4$")
    b.plot(ns, f5, color=K, lw=1, marker="s", ms=5, mfc="white", label="$s=5$")
    b.set_yscale("log")
    b.set_xticks(ns)
    b.set_xlabel("$n$")
    b.set_ylabel(r"$\Phi_s(n)$", rotation=0, labelpad=16)
    b.legend(frameon=False, loc="lower right")
    b.text(5, 1.15, "threshold $1$", fontsize=10, va="bottom")
    b.set_title(r"(b) $\Phi_s(n)=2^{-\binom{s}{2}}\left[\binom{n}{s}+\binom{n-2}{s-2}\right]$", fontsize=11)
    save(fig, "fig3-potential")


def fig_status():
    fig, ax = plt.subplots(figsize=(10.4, 3.5))
    canvas(ax, (-5.4, 25.2), (-5.2, 4.3))
    def mark(x, y, kind):
        if kind == "A":
            ax.scatter([x], [y], s=62, color=K, zorder=3)
        elif kind == "?":
            ax.scatter([x], [y], s=5, color=K, zorder=3)
        else:
            ax.add_patch(Rectangle((x - .33, y - .33), .66, .66, ec=K, lw=0.9, zorder=3,
                                   fc=K if kind == "P" else "white",
                                   hatch="/////" if kind == "V" else None))
    rows = [
        ("(i) clique, $1:1$", lambda n: "A" if n == 2 else "P" if n <= 8 else "V" if n == 9 else "C" if n == 10 else "?"),
        ("(ii) clique, $1:2$", lambda n: "A" if n <= 3 else "V"),
        ("(iii) degree, $1:1$", lambda n: "A" if n <= 3 else "P" if n <= 8 else "V" if n in (9, 10, 15, 16) else "C" if n <= 20 else "?"),
    ]
    for n in range(2, 24):
        label(ax, n, 3.5, f"${n}$", 10)
    label(ax, 1.0, 3.5, "$n$", 11)
    label(ax, 24.3, 3.5, r"$\cdots$", 11)
    ax.plot([-5.2, 24.8], [2.9, 2.9], color=K, lw=0.7)
    for r, (name, kind) in enumerate(rows):
        y = 2.0 - 1.35 * r
        label(ax, -5.2, y, name, 11, ha="left")
        for n in range(2, 24):
            mark(n, y, kind(n))
        label(ax, 24.3, y, r"$\cdots$", 11)
    ax.plot([-5.2, 24.8], [-1.45, -1.45], color=K, lw=0.7)
    for x, y, kd, s in [(-4.8, -2.3, "A", "Alice wins"), (-4.8, -3.3, "P", "Bob wins; in a paper (Cambie-Provoost)"),
                        (-4.8, -4.3, "V", "Bob wins; computer-assisted, re-run or rebuilt by others"),
                        (11.2, -2.3, "C", "Bob wins; computer-assisted, not yet fully re-verified"),
                        (11.2, -3.3, "?", "open")]:
        mark(x, y, kd)
        label(ax, x + 0.75, y, s, 10, ha="left")
    save(fig, "fig4-status")


def fig_transfer():
    fig, ax = plt.subplots(1, 3, figsize=(10.4, 3.4))
    for a in ax:
        canvas(a, (-1.5, 2.1), (-1.75, 1.3))
        a.add_patch(Ellipse((1.15, 0), 1.5, 2.3, fill=False, ec=K, lw=0.9))
        label(a, 1.5, 0, "$K_n$", 12)
    T = [(0.85, y) for y in (0.75, 0.38, 0, -0.38, -0.75)]
    a = ax[0]
    v = (-0.9, 0)
    for t in T:
        edge(a, v, t, dict(RED, lw=1.4))
    dots(a, [v])
    label(a, -1.12, 0, "$v$")
    label(a, 0.35, -1.55, r"(a) $K_{n+1}$: $\omega(G_R)\leq\omega(G_R')+1\leq\omega(G_B)$", 10)
    a = ax[1]
    v1, v2 = (-0.8, -0.65), (-0.8, 0.65)
    for t in T:
        edge(a, v1, t, dict(RED, lw=1.1))
        edge(a, v2, t, dict(RED, lw=1.1))
    edge(a, v1, v2, BLUE)
    dots(a, [v1, v2])
    label(a, -1.08, -0.65, "$v_1$")
    label(a, -1.08, 0.65, "$v_2$")
    label(a, 0.35, -1.55, r"(b) $K_{n+2}$: position $S_1$, $v_1v_2$ blue", 10)
    a = ax[2]
    v1, v2, u, x = (-0.45, 0.95), (-0.45, -0.95), (-1.1, 0), (0.95, 0.42)
    y = (0.95, -0.42)
    edge(a, v1, x, RED)
    edge(a, v2, x, BLUE)
    edge(a, v1, y, BLUE)
    edge(a, v2, y, RED)
    edge(a, u, v1, BLUE)
    edge(a, u, v2, BLUE)
    for t in (0.14, 0, -0.14):
        edge(a, u, (0.42, t), dict(RED, lw=1.0))
    dots(a, [v1, v2, u, x, y])
    label(a, -0.72, 1.05, "$v_1$")
    label(a, -0.72, -1.05, "$v_2$")
    label(a, -1.32, 0, "$u$")
    label(a, 1.15, 0.47, "$x$")
    label(a, 1.15, -0.47, "$y$")
    label(a, 0.35, -1.55, r"(c) $K_{n+3}$: Bob answers $v_ix$ with $v_{3-i}x$", 10)
    fig.subplots_adjust(wspace=0.05)
    save(fig, "fig5-transfer")


def fig_logic():
    fig, ax = plt.subplots(figsize=(10.2, 4.9))
    canvas(ax, (0, 20.4), (-0.2, 9.6))
    def box(x, y, w, s, h=1.15, heavy=False):
        ax.add_patch(Rectangle((x - w / 2, y - h / 2), w, h, fill=False, ec=K, lw=1.6 if heavy else 0.7))
        label(ax, x, y, s, 10)
    def arrow(p, q):
        ax.annotate("", xy=q, xytext=p, arrowprops=dict(arrowstyle="-|>", color=K, lw=0.8, shrinkA=0, shrinkB=0))
    label(ax, 4.8, 9.3, "$n=9$", 13)
    label(ax, 15.2, 9.3, "$n=10$", 13)
    ax.plot([10, 10], [0, 9.4], color=K, lw=0.5)
    box(2.4, 7.7, 4.3, "strategy file\n$777\\,658$ replies", 1.5)
    box(7.3, 7.7, 4.3, "Lemmas 1, 2, 3, 7", 1.5)
    box(2.4, 5.0, 4.3, "checker: every\nAlice move", 1.5)
    box(7.3, 5.0, 4.3, r"Lemma A: $R(3,4)\leq 9$", 1.5)
    box(4.8, 2.9, 5.4, r"$\omega(G_R)\leq 3\leq\omega(G_B)$")
    box(4.8, 0.8, 5.4, r"Bob wins on $K_9$", heavy=True)
    arrow((2.4, 6.95), (2.4, 5.75))
    arrow((6.4, 6.95), (3.7, 5.75))
    arrow((2.4, 4.25), (3.9, 3.48))
    arrow((7.3, 4.25), (5.7, 3.48))
    arrow((4.8, 2.32), (4.8, 1.38))
    box(12.6, 7.7, 4.3, "opening file\n$799$ replies", 1.5)
    box(17.7, 7.7, 4.3, "Lemmas C2-C6", 1.5)
    box(12.6, 5.0, 4.3, "walk: $2\\,684$\npositions remain", 1.5)
    box(17.7, 5.0, 4.3, "exhaustive search\nof each remainder", 1.5)
    box(15.2, 2.9, 5.4, r"$\omega(G_R)\leq 4\leq\omega(G_B)$")
    box(15.2, 0.8, 5.4, r"Bob wins on $K_{10}$", heavy=True)
    arrow((12.6, 6.95), (12.6, 5.75))
    arrow((17.7, 6.95), (17.7, 5.75))
    arrow((16.7, 6.95), (13.9, 5.75))
    arrow((14.75, 5.0), (15.55, 5.0))
    arrow((17.7, 4.25), (16.2, 3.48))
    arrow((15.2, 2.32), (15.2, 1.38))
    save(fig, "fig6-logic")


def fig_search():
    fig, ax = plt.subplots(figsize=(6.2, 3.7))
    full = {5: 116, 6: 1216, 7: 22075, 8: 1047041}
    block = {8: 421, 9: 3831852, 10: 13416896}
    ax.plot(list(full), list(full.values()), color=K, lw=1, marker="o", ms=5, label="clique game")
    ax.plot(list(block), list(block.values()), color=K, lw=1, ls=(0, (4, 2.4)), marker="s", ms=5, mfc="white",
            label=r"red $K_4$ blocking game")
    ax.plot([10], [6.584e9], color=K, ls="none", marker="D", ms=6, mfc="white",
            label=r"blue $K_4$ and no red $K_5$")
    ax.set_yscale("log")
    ax.set_xticks(range(5, 12))
    ax.set_xlim(4.6, 11.0)
    ax.set_ylim(30, 6e10)
    ax.set_xlabel("$n$")
    ax.set_ylabel("positions searched")
    ax.legend(frameon=False, loc="upper left", fontsize=10)
    save(fig, "fig7-search")


for f in (fig_board, fig_ramsey, fig_potential, fig_status, fig_transfer, fig_logic, fig_search):
    f()
print("wrote 7 figures to", OUT)
