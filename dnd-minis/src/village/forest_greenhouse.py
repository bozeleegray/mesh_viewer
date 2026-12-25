"""Forest Treetop Village (#314): Herb Greenhouse (#326, `forest_greenhouse`, 2x2).

A living-wood glasshouse for a forest gardener. A moss plate carries four bark-textured corner trunks
on buttress roots, tied together by crooked sill and top-rail branches and a flat top ring beam. The
left, right and back walls are lattices of crooked diagonal branches crossing at lashed binding knots,
with leaf sprigs at some knots and a vine climbing each side wall; the front wall is the same lattice
broken by a door framed with two jamb branches under an arched lintel branch. Inside, a stepping-stone
aisle runs between two raised plank planter beds (grooved planks, corner posts, soil with crumbs)
planted with herb clumps, seedlings and bushy herbs. Two small baskets of trailing foliage hang from
brackets on the front corner trunks; a watering can and three toadstools stand by the door. The
removable roof frame is a gable of crooked living branches (ridge pole, paired rafters, purlins, gable
braces) with a leaf cover and vines along the ridge, a seat ring with a locating lip that drops inside
the top ring beam, and three hanging baskets of trailing plants swinging from the ridge.

Two printed pieces: base (plate, walls, beds and plants) and roof (lift off to reach the beds). Branch
and bark forms follow forest_small.py, leaves and moss follow forest_moonwell.py. Units mm, Z up,
front = -Y."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village.vkit import CLEAR, G, U, D, box, cyl, rod, lip_frame
from village.forest_moonwell import PH, _chain, _leaf, _toadstool, _rock, _moss_plate
from village.forest_small import _bark_trunk, _roots, _leaf_spray

W, Dp = 44.0, 42.0
ZE = PH + 32.0                        # frame top / eave
BR = config.r_haft(0.95)              # lattice branch radius
ZS = ZE + CLEAR + 1.4                 # rafter foot height at the seat ring
RIDGE = ZS + 20.0                     # 45-degree rafters (spec RIDGE = ZE + 18 adjusted)
TX, TY = 21.0, 20.0                   # corner trunk centres
SQ = config.seg(12)


def _branch(a, b, r, rng, wobble=0.35):
    """Gently crooked branch from a to b: a chain through 5 points, the 3 interior ones jittered."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    pts = [a + (b - a) * t for t in np.linspace(0.0, 1.0, 5)]
    for k in (1, 2, 3):
        pts[k] = pts[k] + rng.uniform(-wobble, wobble, 3)
    return _chain([tuple(p) for p in pts], r, SQ)


def _ring(x, y, x_in, y_in, z0, z1):
    return box(-x, x, -y, y, z0, z1) - box(-x_in, x_in, -y_in, y_in, z0 - 1, z1 + 1)


# ------------------------------------------------------------------ lattice
def _wall_lattice(L, zb, zt, door, rng):
    """Diagonal members of one wall in wall coordinates (s along the wall, z). Returns (segments, knots):
    segments [((s0, z0), (s1, z1))], knots [(s, z)]. door = half-width of an open door, or None."""
    H = zt - zb
    fam = []
    for sgn in (1, -1):
        lst = []
        for c in (np.arange(-L - H, L + 1e-6, 7.0) if sgn == 1 else np.arange(-L, L + H + 1e-6, 7.0)):
            # +45: z = zb + (s - c); -45: z = zb + (c - s)
            if sgn == 1:
                s0, s1 = max(-L, c), min(L, c + H)
                if s1 - s0 < 1.0:
                    continue
                lst.append((c, (s0, zb + (s0 - c)), (s1, zb + (s1 - c))))
            else:
                cc = c
                s0, s1 = max(-L, cc - H), min(L, cc)
                if s1 - s0 < 1.0:
                    continue
                lst.append((cc, (s0, zb + (cc - s0)), (s1, zb + (cc - s1))))
        fam.append(lst)
    segs = []
    for sgn, lst in zip((1, -1), fam):
        for c, p, q in lst:
            if door is None:
                segs.append((p, q))
                continue
            # clip to |s| >= door
            (s0, z0), (s1, z1) = p, q
            for lo, hi in ((s0, min(s1, -door)), (max(s0, door), s1)):
                if hi - lo >= 1.0:
                    zl = z0 + (z1 - z0) * (lo - s0) / (s1 - s0)
                    zh = z0 + (z1 - z0) * (hi - s0) / (s1 - s0)
                    segs.append(((lo, zl), (hi, zh)))
    # knots at crossings of a +45 and a -45 line
    knots = []
    for c1, _, _ in fam[0]:
        for c2, _, _ in fam[1]:
            s = (c1 + c2) / 2
            z = zb + (c2 - c1) / 2
            if abs(s) > L - 0.5 or z < zb + 0.5 or z > zt - 0.5:
                continue
            if door is not None and abs(s) < door + 0.8:
                continue
            knots.append((s, z))
    return segs, knots


def _walls(rng):
    zb, zt = PH + 1.2, ZE - 1.2
    parts, knots3d = [], []
    # (name, fixed coordinate axis, fixed value, half length, outward yaw, door)
    walls = [("left", "x", -TX, TY, 180.0, None), ("right", "x", TX, TY, 0.0, None),
             ("back", "y", TY, TX, 90.0, None), ("front", "y", -TY, TX, 270.0, 6.5)]
    for name, ax, v, L, yaw, door in walls:
        segs, knots = _wall_lattice(L, zb, zt, door, rng)

        def P(s, z):
            return (v, s, z) if ax == "x" else (s, v, z)

        for p, q in segs:
            parts.append(_branch(P(*p), P(*q), BR, rng))
        for s, z in knots:
            parts.append(Manifold.sphere(BR * 1.4, config.seg(16)).translate(P(s, z)))
            knots3d.append((P(s, z), yaw))
    # door jambs and arched lintel
    for sx in (-1, 1):
        parts.append(_branch((sx * 6.5, -TY, PH), (sx * 6.5, -TY, zt), BR * 1.4, rng))
    arch = []
    for th in np.linspace(math.pi, 0.0, 9):
        arch.append((6.5 * math.cos(th), -TY, PH + 26.0 + 4.5 * math.sin(th)))
    parts.append(_chain(arch, BR * 1.3, SQ))
    return parts, knots3d


def _vines(rng):
    """One climbing vine per side wall, winding up across the lattice, leaves every second point."""
    out = []
    vr = config.r_haft(0.45)
    zb, zt = PH + 1.2, ZE - 1.2
    for sx, yaw in ((-1, 180.0), (1, 0.0)):
        pts = []
        for k in range(14):
            f = k / 13
            s = 15.0 * math.sin(k * 0.95 + (0.0 if sx < 0 else 2.0))
            pts.append((sx * (TX + 0.5), s, zb + 1.0 + f * (zt - zb - 2.0)))
        out.append(_chain(pts, vr, SQ))
        for k in range(0, 14, 2):
            out.append(_leaf(pts[k], yaw + float(rng.uniform(-60, 60)), 30.0, 1.5))
    return out


# ------------------------------------------------------------------ baskets
def _basket(x, y, zc, R, fall, rng, angles=(35.0, 155.0, 275.0)):
    """Hanging basket centred at (x, y, zc) (rim top zc + 0.5): hemisphere bowl radius R hollow from
    the top, a rim ring, foliage spheres and three trailing strands each ending in a leaf. The cord
    (separate) ends at zc - 0.4 on the axis, in the foliage."""
    wall = fdm_pick(0.8, 1.2)
    ri = R - wall
    sg = config.seg(32)
    bowl = Manifold.sphere(R, sg) ^ box(-R - 1, R + 1, -R - 1, R + 1, -R - 1, 0.0)
    bowl = bowl - Manifold.sphere(ri, sg)
    rim = cyl(0, 0, -0.1, R + 0.1, 0.6, sg) - cyl(0, 0, -1, ri, 3, sg)
    parts = [bowl, rim]
    for k in range(3):
        a = 2 * math.pi * k / 3 + 0.5
        parts.append(Manifold.sphere(1.0, config.seg(16)).translate((0.8 * math.cos(a), 0.8 * math.sin(a), -0.9)))
    parts.append(Manifold.sphere(1.0, config.seg(16)).translate((0.0, 0.0, -0.3)))
    sr = config.r_haft(0.4)
    for a in angles:
        c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
        rr = R - 0.3
        pts = [(rr * c, rr * s, 0.0), ((rr + 0.35) * c, (rr + 0.35) * s, -fall * 0.33),
               ((rr + 0.5) * c, (rr + 0.5) * s, -fall * 0.66), ((rr + 0.4) * c, (rr + 0.4) * s, -fall)]
        parts.append(_chain(pts, sr, SQ))
        parts.append(_leaf(pts[-1], a + float(rng.uniform(-40, 40)), 35.0, 1.4))
    return U(parts).translate((x, y, zc))


# ------------------------------------------------------------------ planter beds
def _bed(x0, x1, rng):
    y0, y1 = -17.0, 17.6
    wt = fdm_pick(1.6, 1.6)
    zr = PH + 7.0
    shell = box(x0, x1, y0, y1, PH - 0.1, zr) - box(x0 + wt, x1 - wt, y0 + wt, y1 - wt, PH + 1.0, zr + 1)
    grooves = []
    for z in np.arange(PH + 0.6, zr - 0.2, 2.3):
        grooves.append((box(x0 - 1, x1 + 1, y0 - 1, y1 + 1, z, z + 0.3)
                        - box(x0 + 0.3, x1 - 0.3, y0 + 0.3, y1 - 0.3, z - 1, z + 1.3)))
    shell = D(shell, grooves)
    posts = [box(min(px, px + 1.8 * sx), max(px, px + 1.8 * sx), min(py, py + 1.8 * sy), max(py, py + 1.8 * sy), PH - 0.1, zr + 0.8)
             for px, sx in ((x0, 1), (x1, -1)) for py, sy in ((y0, 1), (y1, -1))]
    zs = PH + 6.0
    soil = box(x0 + wt - 0.2, x1 - wt + 0.2, y0 + wt - 0.2, y1 - wt + 0.2, PH + 0.5, zs)
    crumbs = []
    for _ in range(40):
        cx = rng.uniform(x0 + wt + 0.8, x1 - wt - 0.8)
        cy = rng.uniform(y0 + wt + 0.8, y1 - wt - 0.8)
        crumbs.append(Manifold.sphere(0.7, config.seg(12)).scale((1.0, 1.0, 0.5)).translate((cx, cy, zs - 0.05)))
    parts = [shell, soil] + posts + crumbs
    cols = ((x0 + 3.3, x0 + 9.8) if x0 < 0 else (x0 + 3.3, x0 + 9.8))
    sr = config.r_haft(0.4)
    for i, y in enumerate((-13.0, -5.0, 3.0, 11.0)):
        for j, x in enumerate(cols):
            kind = (i + j) % 3
            if kind == 0:     # herb clump
                for _ in range(5):
                    r = float(rng.uniform(1.0, 1.4))
                    d = rng.uniform(0, 2.0)
                    a = rng.uniform(0, 2 * math.pi)
                    parts.append(Manifold.sphere(r, config.seg(16)).translate(
                        (x + d * math.cos(a), y + d * math.sin(a), zs + float(rng.uniform(0.3, 0.9)))))
                for _ in range(4):
                    a = float(rng.uniform(0, 360))
                    parts.append(_leaf((x + 0.8 * math.cos(math.radians(a)), y + 0.8 * math.sin(math.radians(a)), zs + 1.6),
                                       a, 35.0, 1.5))
            elif kind == 1:   # seedling
                top = (x, y, zs + 5.0)
                parts.append(rod((x, y, zs - 0.4), top, sr))
                for k in range(3):
                    parts.append(_leaf(top, 120.0 * k + float(rng.uniform(0, 60)), 35.0, 1.7))
            else:             # bushy plant
                for k in range(3):
                    a = math.radians(120.0 * k + float(rng.uniform(0, 40)))
                    h = float(rng.uniform(6.0, 8.0))
                    tip = (x + h * math.sin(math.radians(15)) * math.cos(a), y + h * math.sin(math.radians(15)) * math.sin(a),
                           zs + h * math.cos(math.radians(15)))
                    parts.append(rod((x, y, zs - 0.4), tip, sr))
                    parts.append(_leaf_spray(tip, math.degrees(a), rng, n=4, size=1.6))
    return U(parts)


# ------------------------------------------------------------------ base
def _watering_can(x, y):
    body = cyl(x, y, PH - 0.1, 2.0, 3.3, config.seg(32))
    r = config.r_haft(0.45)
    spout = rod((x - 1.5, y, PH + 1.2), (x - 1.5 - 3 / math.sqrt(2) * 1.0 - 1.4, y, PH + 1.2 + 3 / math.sqrt(2) * 1.0 + 1.4), r)
    pts = [(x, y + 1.9 * math.cos(th), PH + 2.8 + 2.6 * math.sin(th)) for th in np.linspace(math.pi, 0.0, 7)]
    return U([body, spout, _chain(pts, config.r_haft(0.4), SQ)])


def _base(rng):
    zb, zt = PH + 1.2, ZE - 1.2
    keep = [(sx * 11.0, sy * 10.5, 12.0) for sx in (-1, 1) for sy in (-1, 1)] + [(0.0, 0.0, 12.0)]
    keep += [(sx * TX, sy * TY, 6.5) for sx in (-1, 1) for sy in (-1, 1)]
    keep += [(0.0, -24.0, 3.6), (-3.0, -22.5, 3.2), (20.0, -23.0, 3.0), (18.3, -22.5, 2.5), (21.2, -24.4, 2.0)]
    parts = [_moss_plate(rng, keep)]
    # corner trunks and roots
    def r_of(z):
        return 2.6 - 0.5 * (z - PH) / (ZE - PH)
    for sx in (-1, 1):
        for sy in (-1, 1):
            parts.append(_bark_trunk(sx * TX, sy * TY, PH - 0.3, ZE, r_of, rng, n_ridge=8))
            base_a = math.degrees(math.atan2(sy, sx))
            parts.append(_roots(sx * TX, sy * TY, 2.6, [base_a - 40.0, base_a, base_a + 40.0], rng, z_top=5.0, reach=3.5))
    # sills, top rails, top ring beam
    rr = BR * 1.3
    for z in (PH + 1.2, ZE - 1.2):
        w = 0.35 if z < PH + 5 else 0.12      # top rails stay low so the roof seat clears them
        parts.append(_branch((-TX, TY, z), (TX, TY, z), rr, rng, w))
        parts.append(_branch((-TX, -TY, z), (-TX, TY, z), rr, rng, w))
        parts.append(_branch((TX, -TY, z), (TX, TY, z), rr, rng, w))
        if z < PH + 5:      # front sill stops at the door opening
            parts.append(_branch((-TX, -TY, z), (-6.5, -TY, z), rr, rng))
            parts.append(_branch((6.5, -TY, z), (TX, -TY, z), rr, rng))
        else:
            parts.append(_branch((-TX, -TY, z), (TX, -TY, z), rr, rng, w))
    parts.append(_ring(W / 2, Dp / 2, 19.6, 18.6, ZE - 2.4, ZE))
    walls, knots = _walls(rng)
    parts += walls
    parts += _vines(rng)
    # leaf sprigs at 24 random knots, on the outside of the wall plane
    knots = [k for k in knots if k[0][2] < ZE - 4.0]      # keep sprigs below the roof seat
    for i in rng.choice(len(knots), size=min(24, len(knots)), replace=False):
        (px, py, pz), yaw = knots[i]
        o = 0.6 * np.array([math.cos(math.radians(yaw)), math.sin(math.radians(yaw)), 0.0])
        parts.append(_leaf_spray((px + o[0], py + o[1], pz), yaw, rng, n=3, size=1.6))
    # aisle
    for k, y in enumerate(np.linspace(-24.0, 14.0, 5)):
        parts.append(_rock(0.0, float(y), PH - 0.3, 3.0, 2.2, 0.9 + 0.3, rng, yaw=float(rng.uniform(-20, 20))))
    parts += [_bed(-19.6, -6.5, rng), _bed(6.5, 19.6, rng)]
    # hanging planters on the front corner trunks
    L, R = 3.0, 2.0
    for sx in (-1, 1):
        za = PH + 24.0
        ye = -TY - L
        ra = config.r_haft(0.6)
        parts.append(rod((sx * TX, -TY, za), (sx * TX, ye, za), ra))
        parts.append(rod((sx * TX, ye, za), (sx * TX, ye, za - 1.0), ra))
        parts.append(Manifold.sphere(ra, config.seg(12)).translate((sx * TX, ye, za)))
        zc = PH + 18.4
        parts.append(rod((sx * TX, ye, za - 0.5), (sx * TX, ye, zc - 0.4), config.r_haft(0.35)))
        # FDM: the front strand (275 / 265 degrees) is sliced by the tile edge to a 0.6 mm sliver; hang it at the back (#508)
        front = fdm_pick(275.0, 95.0) if sx > 0 else fdm_pick(265.0, 85.0)
        parts.append(_basket(sx * TX, ye, zc, R, 5.0, rng, angles=(35.0, 155.0, front) if sx > 0 else (145.0, 25.0, front)))
    parts.append(_watering_can(-3.0, -22.5))
    for x, y, h, rc in ((20.0, -23.0, 2.2, 1.6), (18.2, -22.6, 1.5, 1.1), (21.4, -24.2, 1.8, 1.3)):
        parts.append(_toadstool(x, y, PH - 0.2, h, rc))
    hx = G - 0.05
    # keep the opening above the top ring beam free for the roof lip (0.15 mm margin each side)
    return D(U(parts) ^ box(-hx, hx, -hx, hx, -1, 200), [box(-19.45, 19.45, -18.45, 18.45, ZE - 2.4, ZE + 5)])


# ------------------------------------------------------------------ roof
def _roof(rng):
    z0 = ZE + CLEAR
    # seat ring inner edge pulled in to x +-18.0, y +-17.0 and lip raised into it so the two overlap
    parts = [_ring(W / 2, Dp / 2, 18.0, 17.0, z0, z0 + 2.0), lip_frame(W, Dp, z0 + 0.8, 3.29, t=2.4)]
    rr = BR * 1.3
    parts.append(_branch((-22.6, 0, RIDGE), (22.6, 0, RIDGE), BR * 1.6, rng))
    xs = (-21.0, -14.0, -7.0, 0.0, 7.0, 14.0, 21.0)
    members = []     # (point_a, point_b, radius) for leaf placement
    for x in xs:
        for sy in (-1, 1):
            a, b = (x, sy * 20.0, ZS), (x, 0.0, RIDGE)
            parts.append(_branch(a, b, rr, rng))
            members.append((a, b, rr))
    for sy in (-1, 1):
        for f in (1 / 3, 2 / 3):
            y, z = sy * 20.0 * (1 - f), ZS + 20.0 * f
            a, b = (-21.0, y, z), (21.0, y, z)
            parts.append(_branch(a, b, BR * 1.1, rng))
            members.append((a, b, BR * 1.1))
    for x in (-21.0, 21.0):
        for sy in (-1, 1):
            parts.append(_branch((x, sy * 7.0, ZS), (x, sy * 7.0, ZS + 13.0), BR, rng))
        parts.append(_branch((x, -7.0, ZS + 0.5), (x, 7.0, ZS + 12.5), BR, rng))
    # leaf cover
    for _ in range(60):
        a, b, r = members[int(rng.integers(len(members)))]
        a, b = np.asarray(a), np.asarray(b)
        p = a + (b - a) * float(rng.uniform(0.08, 0.92))
        p = p + np.array([0, 0, r - 0.6])
        parts.append(_leaf(tuple(p), float(rng.uniform(0, 360)), float(rng.uniform(25, 40)), float(rng.uniform(2.2, 2.8))))
    # vines wandering along the ridge
    vr = config.r_haft(0.45)
    for v, (xa, xb) in enumerate(((-21.0, -5.0), (-9.0, 8.0), (4.0, 21.0))):
        pts = []
        for k, x in enumerate(np.linspace(xa, xb, 11)):
            th = k * 0.9 + v * 2.1
            pts.append((float(x), 1.3 * math.cos(th), RIDGE + 1.3 * math.sin(th)))
        parts.append(_chain(pts, vr, SQ))
    # hanging baskets
    R = 2.6
    zc = ZE + 3.0 - 0.5
    for x in (-12.0, 0.0, 12.0):
        parts.append(rod((x, 0, RIDGE), (x, 0, zc - 0.4), config.r_haft(0.35)))
        parts.append(_basket(x, 0.0, zc, R, zc - (ZE - 4.0), rng))
    hx = G - 0.05
    return U(parts) ^ box(-hx, hx, -hx, hx, -1, 200)


def forest_greenhouse(seed=326):
    """Herb Greenhouse (2x2). Pieces: base, roof (removable roof frame)."""
    rng = np.random.default_rng(seed)
    base = _base(rng)
    roof = _roof(rng)
    return {"base": base, "roof": roof}


forest_greenhouse.open_view = (("roof",),)
FOREST_GREENHOUSE = {
    "forest_greenhouse": ("Herb Greenhouse", (2, 2), forest_greenhouse),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/forest_greenhouse.py",
#  "items": [
#   {"id": "village:forest_greenhouse", "name": "Herb Greenhouse", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/forest_greenhouse.jpg", "function": "forest_greenhouse",
#    "tags": {
#     "environment": ["forest"],
#     "set": ["forest"]}}
#  ]}
# ///
