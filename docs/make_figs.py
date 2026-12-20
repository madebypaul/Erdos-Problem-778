"""Draws the 'on paper' figures for the README as SVG files. Run:  python make_figs.py"""
import math, os

OUT = os.path.dirname(os.path.abspath(__file__))
FONT = "font-family=\"'Segoe Print','Bradley Hand','Comic Sans MS',cursive\""
INK, RED, BLUE, PENCIL = "#2b2b2b", "#c62828", "#1565c0", "#9e9e9e"


def paper(w, h, body):
    rules = "".join(f'<line x1="0" y1="{y}" x2="{w}" y2="{y}" stroke="#cfe0f2" stroke-width="1"/>' for y in range(40, h, 28))
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" width="{w}" height="{h}">'
            f'<rect width="{w}" height="{h}" fill="#fffdf5"/>{rules}'
            f'<line x1="46" y1="0" x2="46" y2="{h}" stroke="#f2b8b8" stroke-width="1.5"/>{body}</svg>')


def text(x, y, s, size=17, fill=INK, anchor="start"):
    return f'<text x="{x}" y="{y}" {FONT} font-size="{size}" fill="{fill}" text-anchor="{anchor}">{s}</text>'


def line(p, q, col=PENCIL, w=1.4, dash=""):
    d = f' stroke-dasharray="{dash}"' if dash else ""
    return f'<line x1="{p[0]:.1f}" y1="{p[1]:.1f}" x2="{q[0]:.1f}" y2="{q[1]:.1f}" stroke="{col}" stroke-width="{w}" stroke-linecap="round"{d}/>'


def dot(p, label="", r=6, fill=INK, dx=0, dy=-12):
    s = f'<circle cx="{p[0]:.1f}" cy="{p[1]:.1f}" r="{r}" fill="{fill}"/>'
    return s + (text(p[0] + dx, p[1] + dy, label, 15, INK, "middle") if label else "")


def ring(cx, cy, rad, n, start=-90):
    return [(cx + rad * math.cos(math.radians(start + 360 * i / n)), cy + rad * math.sin(math.radians(start + 360 * i / n))) for i in range(n)]


def save(name, svg):
    with open(os.path.join(OUT, name), "w", encoding="utf-8") as f:
        f.write(svg)


# ---- figure 1: the board -------------------------------------------------
P = ring(250, 235, 150, 9)
b = [text(60, 30, "The board: 9 points, 36 lines", 20)]
quad = [0, 2, 4, 7]
for i in range(9):
    for j in range(i):
        hot = i in quad and j in quad
        b.append(line(P[i], P[j], RED if hot else PENCIL, 3 if hot else 1.1))
for i, p in enumerate(P):
    out = ring(250, 235, 172, 9)[i]
    b.append(dot(p) + text(out[0], out[1] + 6, str(i + 1), 16, INK, "middle"))
b += [text(470, 110, "Alice colours a line red,", 17, RED), text(470, 138, "Bob colours a line blue,", 17, BLUE),
      text(470, 166, "turn about, 18 lines each."), text(470, 222, "Red lines here: a red 4-clique", 17, RED),
      text(470, 250, "(4 points, all 6 lines red)."), text(470, 306, "On 9 points Alice MUST get"),
      text(470, 334, "one of these to win (fig. 2)."), text(470, 390, "There are 126 of them.")]
save("fig1-board.svg", paper(780, 440, "".join(b)))

# ---- figure 2: why Alice needs a red 4-clique (R(3,4) = 9) ---------------
b = [text(60, 30, "Why Alice needs a red 4-clique on 9 points", 20),
     text(60, 62, "Suppose the finished board has NO blue triangle and NO red 4-clique. Look at any point v:")]
v = (170, 190)
nb = [(265, 108), (335, 160), (335, 220), (265, 272)]
for q in nb:
    b.append(line(v, q, BLUE, 2.6))
for i in range(4):
    for j in range(i):
        b.append(line(nb[i], nb[j], RED, 2.2, "6 4"))
b.append(dot(v, "v", dx=-16, dy=5) + "".join(dot(q, r=5) for q in nb))
b += [text(60, 300, "(a) 4 blue lines at v?", 17, BLUE), text(60, 328, "A blue line between two of those"),
      text(60, 356, "4 points makes a blue triangle,"), text(60, 384, "so all 6 are red: a red 4-clique."),
      text(60, 412, "So v has at most 3 blue lines.", 17, BLUE)]
v2 = (560, 190)
nb2 = ring(690, 190, 62, 6)
for q in nb2:
    b.append(line(v2, q, RED, 2.2))
tri = [nb2[0], nb2[2], nb2[4]]
for i in range(3):
    b.append(line(tri[i], tri[(i + 1) % 3], INK, 2.2, "2 5"))
b.append(dot(v2, "v", dx=-16, dy=5) + "".join(dot(q, r=5) for q in nb2))
b += [text(450, 300, "(b) 6 red lines at v?", 17, RED), text(450, 328, "Any 6 points contain a one-colour"),
      text(450, 356, "triangle. Blue: not allowed. Red:"), text(450, 384, "with v it is a red 4-clique."),
      text(450, 412, "So v has at most 5 red lines.", 17, RED),
      text(60, 460, "v has 8 lines, at most 3 blue + at most 5 red, so EXACTLY 3 blue at every point."),
      text(60, 490, "Count blue lines: 9 points x 3 / 2 = 13 and a half.  Not a whole number.  Impossible!", 18, RED),
      text(60, 524, "So every finished board has a blue triangle or a red 4-clique.  No red 4-clique means"),
      text(60, 552, "red's best is a triangle and blue has a triangle too: a tie, and ties go to Bob.")]
save("fig2-ramsey.svg", paper(880, 580, "".join(b)))

# ---- figure 3: the danger score ------------------------------------------
b = [text(60, 30, "The danger score (Erdos-Selfridge counting)", 20),
     text(60, 62, "Each 4-clique with no blue line scores 1/64, doubled for every red line it has:")]
xs = [80, 200, 320, 440, 560, 680, 800]
for k, x in enumerate(xs):
    q = [(x, 100), (x + 60, 100), (x + 60, 160), (x, 160)]
    pairs = [(0, 1), (1, 2), (2, 3), (3, 0), (0, 2), (1, 3)]
    for t, (i, j) in enumerate(pairs):
        b.append(line(q[i], q[j], RED if t < k else PENCIL, 2.6 if t < k else 1.2))
    b.append("".join(dot(p, r=4) for p in q))
    b.append(text(x + 30, 190, ["1/64", "1/32", "1/16", "1/8", "1/4", "1/2", "1 = done"][k], 16, RED if k == 6 else INK, "middle"))
b += [text(60, 232, "Danger = the total over all such 4-cliques.  A blue line kills every 4-clique through it."),
      text(60, 268, "Bob's rule: take the line whose 4-cliques score the most (say they total D).", 17, BLUE),
      text(60, 296, "Danger drops by D.  Alice's next line doubles the cliques through it: danger rises by"),
      text(60, 324, "their total, which is at most D (Bob just took the biggest).  So after each pair of"),
      text(60, 352, "moves the danger is no higher than before."),
      text(60, 388, "If danger is below 1 when Bob is to move, it stays below 1 for ever.  A finished red", 17, RED),
      text(60, 416, "4-clique alone scores 1, so Alice never finishes one.  Bob wins from there.", 17, RED),
      text(60, 452, "Empty 9-point board: 126/64 = 1.97, not below 1, so the computer search is needed.")]
save("fig3-danger.svg", paper(920, 480, "".join(b)))
print("wrote 3 figures")
