"""Sheet geometry, grid coordinates and cell-set tools.

Grid coordinates: columns A..AT (index 0..45, west to east), rows 1..34
(index 0..33, north to south). Internally a cell is (c, r) with 0-based
indices; continuous grid positions are (gx, gy) in squares, gy growing south,
with (0, 0) the north-west corner of square A1.
"""
import hashlib
import math
import random
import re

PT_PER_IN = 72.0
PT_PER_MM = 72.0 / 25.4
PITCH = 72.0            # 1 in grid pitch in points

PAPERS = {
    # name: (sheet width in, sheet height in)
    "archE": (48.0, 36.0),
    "roll42": (60.0, 42.0),
}
COLS, ROWS = 46, 34      # playable grid of every map (A..AT x 1..34)
MARGIN_IN = 0.5          # plotter unprinted margin


class Sheet:
    """Maps grid positions to PDF points for a paper size. The 46 x 34 grid is
    centred on the sheet (1 in border on ARCH E)."""

    def __init__(self, paper="archE"):
        if paper not in PAPERS:
            raise ValueError("unknown paper %r" % paper)
        self.paper = paper
        w_in, h_in = PAPERS[paper]
        self.W = w_in * PT_PER_IN
        self.H = h_in * PT_PER_IN
        self.cols, self.rows = COLS, ROWS
        self.ox = (self.W - COLS * PITCH) / 2.0           # left edge of grid
        self.oy_top = (self.H - ROWS * PITCH) / 2.0       # top border height
        self.border_x = self.ox
        self.border_y = self.oy_top

    def P(self, gx, gy):
        """Grid position (squares, y south) -> PDF point (x, y up)."""
        return (self.ox + gx * PITCH, self.H - self.oy_top - gy * PITCH)

    def L(self, squares):
        return squares * PITCH

    @property
    def play_rect(self):
        """(x0, y0, x1, y1) of the playable area in PDF points."""
        x0, y1 = self.P(0, 0)
        x1, y0 = self.P(self.cols, self.rows)
        return (x0, y0, x1, y1)


# ----------------------------------------------------------- coordinates
def col_letter(c):
    s = ""
    c += 1
    while c:
        c, rem = divmod(c - 1, 26)
        s = chr(65 + rem) + s
    return s


def col_index(letters):
    n = 0
    for ch in letters.upper():
        n = n * 26 + (ord(ch) - 64)
    return n - 1


_CELL = re.compile(r"^\s*([A-Za-z]+)\s*(\d+)\s*$")


def cell(s):
    """'C4' -> (2, 3)."""
    if isinstance(s, (list, tuple)):
        return (int(s[0]), int(s[1]))
    m = _CELL.match(str(s))
    if not m:
        raise ValueError("bad cell %r" % (s,))
    c, r = col_index(m.group(1)), int(m.group(2)) - 1
    if not (0 <= c < COLS and 0 <= r < ROWS):
        raise ValueError("cell %r outside the 46 x 34 grid" % (s,))
    return (c, r)


def cell_name(c, r):
    return "%s%d" % (col_letter(c), r + 1)


def region(s):
    """'C4-H9' (inclusive corners) -> (c0, r0, c1, r1)."""
    a, _, b = str(s).partition("-")
    c0, r0 = cell(a)
    c1, r1 = cell(b) if b else (c0, r0)
    return (min(c0, c1), min(r0, r1), max(c0, c1), max(r0, r1))


def region_cells(s):
    c0, r0, c1, r1 = region(s)
    return {(c, r) for c in range(c0, c1 + 1) for r in range(r0, r1 + 1)}


def ring_cells(s):
    c0, r0, c1, r1 = region(s)
    return {(c, r) for (c, r) in region_cells(s) if c in (c0, c1) or r in (r0, r1)}


def path_cells(anchors, width):
    """Band of `width` squares along an orthogonal polyline of anchor cells.
    Each anchor is the north-west cell of a width x width block; the band is
    the union of those blocks swept from anchor to anchor."""
    pts = [cell(a) for a in anchors]
    out = set()
    for (c0, r0), (c1, r1) in zip(pts, pts[1:]):
        if c0 != c1 and r0 != r1:
            raise ValueError("path segment %s-%s is not orthogonal" % (cell_name(c0, r0), cell_name(c1, r1)))
        for c in range(min(c0, c1), max(c0, c1) + 1):
            for r in range(min(r0, r1), max(r0, r1) + 1):
                for dc in range(width):
                    for dr in range(width):
                        if c + dc < COLS and r + dr < ROWS:
                            out.add((c + dc, r + dr))
    return out


# ------------------------------------------------------- outlines of sets
def cell_loops(cells):
    """Boundary loops of a cell set, as lists of grid vertices (gx, gy),
    traversed with the set on the left in y-south coordinates."""
    cells = set(cells)
    segs = []
    for (c, r) in cells:
        if (c, r - 1) not in cells:
            segs.append(((c, r), (c + 1, r)))
        if (c + 1, r) not in cells:
            segs.append(((c + 1, r), (c + 1, r + 1)))
        if (c, r + 1) not in cells:
            segs.append(((c + 1, r + 1), (c, r + 1)))
        if (c - 1, r) not in cells:
            segs.append(((c, r + 1), (c, r)))
    nxt = {}
    for a, b in segs:
        nxt.setdefault(a, []).append(b)
    loops = []
    used = set()
    for a, b in sorted(segs):
        if (a, b) in used:
            continue
        loop = [a]
        start = (a, b)
        seg = (a, b)
        while True:
            used.add(seg)
            p, q = seg
            loop.append(q)
            cands = [n for n in nxt.get(q, []) if (q, n) not in used]
            if not cands:
                break
            if len(cands) > 1:   # pinch vertex: turn toward the set (keeps loops simple)
                d = (q[0] - p[0], q[1] - p[1])
                inward = (-d[1], d[0])
                cands.sort(key=lambda n: 0 if (n[0] - q[0], n[1] - q[1]) == inward else 1)
            seg = (q, cands[0])
            if seg == start:
                break
        # drop collinear points
        pts = loop[:-1] if loop[0] == loop[-1] else loop
        simp = []
        n = len(pts)
        for i in range(n):
            p0, p1, p2 = pts[i - 1], pts[i], pts[(i + 1) % n]
            if (p1[0] - p0[0]) * (p2[1] - p1[1]) - (p1[1] - p0[1]) * (p2[0] - p1[0]) != 0:
                simp.append(p1)
        loops.append(simp)
    return loops


def chaikin(pts, iters=2, cut=0.25, closed=True):
    """Corner-cutting smoothing of a polyline/loop in grid units."""
    for _ in range(iters):
        out = []
        n = len(pts)
        rng = range(n) if closed else range(n - 1)
        if not closed:
            out.append(pts[0])
        for i in rng:
            p, q = pts[i], pts[(i + 1) % n]
            out.append((p[0] + (q[0] - p[0]) * cut, p[1] + (q[1] - p[1]) * cut))
            out.append((p[0] + (q[0] - p[0]) * (1 - cut), p[1] + (q[1] - p[1]) * (1 - cut)))
        if not closed:
            out.append(pts[-1])
        pts = out
    return pts


def round_corners(loop, radius=0.18):
    """Small rounding of a grid-aligned loop: edges stay on grid lines except
    within `radius` squares of each corner."""
    out = []
    n = len(loop)
    for i in range(n):
        p0, p1, p2 = loop[i - 1], loop[i], loop[(i + 1) % n]
        a = _toward(p1, p0, radius)
        b = _toward(p1, p2, radius)
        out.append(a)
        for t in (0.25, 0.5, 0.75):     # quadratic bezier through the corner
            out.append(((1 - t) ** 2 * a[0] + 2 * (1 - t) * t * p1[0] + t * t * b[0],
                        (1 - t) ** 2 * a[1] + 2 * (1 - t) * t * p1[1] + t * t * b[1]))
        out.append(b)
    return out


def _toward(p, q, d):
    dx, dy = q[0] - p[0], q[1] - p[1]
    L = math.hypot(dx, dy) or 1.0
    d = min(d, L / 2.0)
    return (p[0] + dx / L * d, p[1] + dy / L * d)


# ------------------------------------------------------------ randomness
def rng_for(key, salt=""):
    """Deterministic RNG seeded from the map key (rebuilds are byte-stable)."""
    h = hashlib.sha256(("%s|%s" % (key, salt)).encode()).hexdigest()
    return random.Random(int(h[:16], 16))


def neighbours8(c, r):
    for dc in (-1, 0, 1):
        for dr in (-1, 0, 1):
            if dc or dr:
                yield (c + dc, r + dr)
