"""Forest Treetop Village (#314): Living Tree Gatehouse (#330, `forest_living_gate`, 3x1) and Hedge Wall
Segment (#330, `forest_hedge_wall`, 1x1).

Gatehouse: a moss plate carries two living trees, buttress-rooted and tapering from a flared foot, that
arch together over the gate: a limb leaves each trunk and the two limbs meet in the middle, braided by
two thinner strands twisting round them, with leaf sprays on their upper sides and three hanging vine
tendrils. A closed woven branch gate (two leaves of stiles, stakes, weaving withies, a diagonal brace and
an arched top rail, lashed to the trunks and latched in the middle) stands between the trees. A hedge
stub with pleached stems at its foot runs from each tree to the plate end. The left tree forks into four
limbs ending in locating pins; a separate lookout perch (plank deck, four corner posts, woven wattle
rim on the back and outer sides, a lantern on the outer back post) seats on them. The right tree ends in
a rounded crown knot with leaf sprays. Hedge Wall Segment: one moss plate carrying a hedge of
overlapping lumps with leafy faces and pleached stems; its profile and end faces match the gatehouse
stubs so any number of segments butt end to end on the grid and onto the gate ends.

Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village.vkit import D, U, bevel_plate, box, cyl, prism, rod
from village.forest_moonwell import _leaf
from village.forest_small import _bark_trunk, _chain, _leaf_spray, _roots, toadstool
from village.stilts import _pin, lashing
from village.swamp_walks import _deck

PH = 2.0
TX = 21.0
Z_P = 52.0
Z_A = 54.0
HEDGE_HY = 6.0
HEDGE_H = 24.0
FX, FY = 38.05, 12.65


def _tr(z):
    return 4.6 + 2.6 * math.exp(-(z - PH) / 3.5)


def _plate(hx, hy, rng, keep_out, n_tufts, n_leaves):
    """Moss plate with 45-degree top bevel, tufts and (resin) fallen leaves (copy of
    forest_moonwell._moss_plate with separate half-widths)."""
    plate = bevel_plate(-hx, hx, -hy, hy, PH, 0.6)

    def keep(x, y, r):
        return all(math.hypot(x - a, y - b) > c + r for a, b, c in keep_out) and abs(x) < hx - r - 0.8 and abs(y) < hy - r - 0.8
    tufts, leaves = [], []
    for _ in range(900):
        if len(tufts) >= n_tufts:
            break
        x, y = rng.uniform(-hx, hx), rng.uniform(-hy, hy)
        r = float(rng.uniform(1.0, 2.2))
        if keep(x, y, r):
            tufts.append(Manifold.sphere(r, config.seg(16)).scale((1.0, 1.0, 0.45)).translate((x, y, PH - 0.1)))
    if not config.FDM:
        for _ in range(900):
            if len(leaves) >= n_leaves:
                break
            x, y = rng.uniform(-hx, hx), rng.uniform(-hy, hy)
            if keep(x, y, 1.8):
                a = float(rng.uniform(0, 180))
                leaves.append(Manifold.sphere(1.0, config.seg(16)).scale((1.7, 0.85, 0.35)).rotate((0, 0, a))
                              .translate((x, y, PH - 0.05)))
    return U([plate] + tufts + leaves)


# ------------------------------------------------------------------ hedge
def _env_w(h):
    """Envelope half-width at height h above the plate."""
    return 6.0 + h / 8.0 if h < 8.0 else 7.0 - 5.0 * (h - 8.0) / 16.0


def _hedge(x0, x1, rng, flush=(True, True)):
    """Hedge body between x0 and x1 centred on y = 0: lumps on a grid cut to a never-overhanging envelope,
    leafy front and back faces and pleached stems at the foot. Ends are cut flat by the box."""
    sg = config.seg(20)
    lumps = []
    for x in np.arange(x0, x1 + 0.01, 4.0):
        for z, ys, (ra, rb) in ((PH + 6.0, (-3.0, 0.0, 3.0), (3.6, 4.4)), (PH + 13.0, (-3.0, 0.0, 3.0), (3.0, 3.6)),
                                (PH + 19.5, (0.0,), (4.0, 4.8))):
            for y in ys:
                lumps.append(Manifold.sphere(float(rng.uniform(ra, rb)), sg).translate((float(x), y, z)))
    core = prism([(-5.4, PH - 0.3), (5.4, PH - 0.3), (5.4, PH), (6.4, PH + 8.0), (1.4, PH + HEDGE_H), (-1.4, PH + HEDGE_H),
                  (-6.4, PH + 8.0), (-5.4, PH)], x0 - 1, x1 + 1)
    env = prism([(-HEDGE_HY, PH - 0.3), (HEDGE_HY, PH - 0.3), (HEDGE_HY, PH), (HEDGE_HY + 1.0, PH + 8.0), (2.0, PH + HEDGE_H),
                 (-2.0, PH + HEDGE_H), (-HEDGE_HY - 1.0, PH + 8.0), (-HEDGE_HY, PH)], x0 - 1, x1 + 1)
    body = U(lumps + [core]) ^ env ^ box(x0, x1, -HEDGE_HY - 1, HEDGE_HY + 1, PH - 0.3, PH + HEDGE_H)
    parts = [body]
    # surface leaves, about 1 per 9 mm^2 on the front and back faces
    xa = x0 + (4.2 if flush[0] else 0.5)
    xb = x1 - (4.2 if flush[1] else 0.5)
    n = int((x1 - x0) * 20.0 / 9.0)
    for sgn in (-1, 1):
        for _ in range(n):
            x = float(rng.uniform(xa, xb))
            h = float(rng.uniform(1.5, 21.0))
            y = sgn * (_env_w(h) - 0.4)
            yaw = (90.0 * sgn) + float(rng.uniform(-70, 70))
            parts.append(_leaf((x, y, PH + h), yaw, float(rng.uniform(25, 40)), float(rng.uniform(1.8, 2.4))))
    parts = [U(parts) ^ box(x0, x1, -12, 12, PH - 0.3, PH + HEDGE_H + 3)]
    # pleached stems every 12 mm at the foot, front and back
    for x in np.arange(x0 + 6.0, x1 - 4.0, 12.0):
        for sgn in (-1, 1):
            parts.append(_chain([(x, sgn * 6.4, PH - 0.3), (x + 0.4, sgn * 6.1, PH + 4.0), (x + 0.9, sgn * 5.0, PH + 8.5)],
                                [1.4, 1.2, 1.0], config.seg(16)))
    return U(parts)


# ------------------------------------------------------------------ gate
def _arch_pts(s):
    return [(s * TX, 0.0, 38.0), (s * TX * 0.85, 0.0, 40.0), (s * TX * 0.55, 0.0, 48.5), (s * TX * 0.25, 0.0, 52.5), (0.0, 0.0, Z_A)]


_AX = [-TX * 0.55, -TX * 0.25, 0.0, TX * 0.25, TX * 0.55]
_AZ = [48.5, 52.5, 54.0, 52.5, 48.5]


def _arch_z(x):
    return float(np.interp(x, [-TX] + _AX + [TX], [38.0] + _AZ + [38.0])) if abs(x) > TX * 0.55 else float(np.interp(x, _AX, _AZ))


def _arch(rng):
    parts = []
    for s in (-1, 1):
        parts.append(_chain(_arch_pts(s), [2.4, 2.3, 2.1, 1.85, 1.6], config.seg(24)))
    # braid: two strands twisting round the limbs over x in [-6, 6]
    sr = config.r_haft(0.9)
    for ph in (0.0, math.pi):
        pts = []
        for x in np.linspace(-6.0, 6.0, 26):
            th = 2 * math.pi * 1.5 * (x + 6.0) / 12.0 + ph
            pts.append((float(x), 1.9 * math.cos(th), _arch_z(x) + 1.9 * math.sin(th)))
        parts.append(_chain(pts, sr, config.seg(12)))
    # leaf sprays on the upper side
    for x in (-17.5, -14.5, -4.0, 17.2, 11.0, 5.0):
        z = _arch_z(x)
        parts.append(_leaf_spray((x, 0.0, z + 1.0), float(rng.uniform(0, 360)), rng, n=6))
    # hanging vine tendrils under the arch
    vr = config.r_haft(0.5)
    for x, L in ((-3.5, 8.0), (3.5, 9.0), (8.5, 6.5)):
        z0 = _arch_z(x) - 1.0
        pts = [(x, 0.0, z0), (x + 0.5, 0.3, z0 - L * 0.4), (x + 1.0, 0.1, z0 - L * 0.75), (x + 0.6, -0.3, z0 - L)]
        parts.append(_chain(pts, vr, config.seg(12)))
        for k, (px, py, pz) in enumerate(pts[2:]):
            parts.append(_leaf((px, py, pz), 90.0 + 180.0 * k + float(rng.uniform(-30, 30)), float(rng.uniform(25, 40)), 1.8))
    return U(parts)


def _wave(xs, z, x_edge, sgn, row):
    amp = 0.9 * (1 if row % 2 == 0 else -1)
    return [(sgn * float(x), amp * math.sin(math.pi * (x - x_edge) / 3.2), z) for x in xs]


def _gate_leaf(s):
    xo = lambda z: TX - _tr(z) + 0.4
    xi = 1.6
    top_o = xo(PH + 30.0)
    parts = []
    zs = np.linspace(PH - 0.3, PH + 30.0, 8)
    parts.append(_chain([(s * xo(z), 0.0, float(z)) for z in zs], 1.2, config.seg(16)))
    parts.append(rod((s * xi, 0, PH - 0.3), (s * xi, 0, PH + 33.0), 1.2, config.seg(16)))

    def ztop(x):
        t = (top_o - x) / (top_o - xi)
        return PH + 30.0 + 3.0 * math.sin(max(0.0, min(1.0, t)) * math.pi / 2)
    arc = [(s * (top_o + (xi - top_o) * t), 0.0, PH + 30.0 + 3.0 * math.sin(t * math.pi / 2)) for t in np.linspace(0, 1, 8)]
    parts.append(_chain(arc, 1.0, config.seg(16)))
    sr = config.r_haft(0.8)
    k = 1
    while xi + 3.2 * k < xo(PH + 15.0) - 2.4:
        x = xi + 3.2 * k
        parts.append(cyl(s * x, 0.0, PH - 0.3, sr, ztop(x) - 0.3 - (PH - 0.3), config.seg(16)))
        k += 1
    for row, zw in enumerate((PH + 6.0, PH + 13.0, PH + 20.0, PH + 27.0)):
        xe = xo(zw)
        xs = list(np.arange(xi, xe, 0.8)) + [xe]
        parts.append(_chain(_wave(xs, zw, 0.0, s, row), config.r_haft(0.7), config.seg(12)))
    parts.append(rod((s * xo(PH + 2.0), 0, PH + 2.0), (s * xi, 0, PH + 32.0), 0.9, config.seg(16)))
    for z in (PH + 6.0, PH + 24.0):
        parts.append(lashing(s * TX, 0.0, z, _tr(z), turns=1))
    return U(parts)


def _perch(rng, tips):
    A = 12.5
    deck, zt = _deck([(-TX - A, -TX + A, -A, A, "x", {"x0", "x1", "y0", "y1"})], rng, z=Z_P, sockets=tips)
    c = 10.6
    cp = fdm_pick(0.95, 1.0)
    hp = 11.0
    posts = []
    for sx in (-1, 1):
        for sy in (-1, 1):
            px, py = -TX + sx * c, sy * c
            posts += [cyl(px, py, zt - 0.3, cp, hp + 0.3, config.seg(20)),
                      Manifold.sphere(cp * 1.25, config.seg(16)).translate((px, py, zt + hp))]
    sr = config.r_haft(0.75)
    wr = config.r_haft(0.7)
    wat = []
    for a, b in (((-TX - c, c), (-TX + c, c)), ((-TX - c, -c), (-TX - c, c))):
        a, b = np.array(a), np.array(b)
        L = float(np.linalg.norm(b - a))
        n = int(math.ceil(L / 2.8))
        u = (b - a) / L
        nv = np.array([-u[1], u[0]])
        for k in range(1, n):
            p = a + u * L * k / n
            wat.append(cyl(p[0], p[1], zt - 0.3, sr, 9.8 + 0.3, config.seg(16)))
            wat.append(Manifold.sphere(sr * 1.15, config.seg(16)).translate((p[0], p[1], zt + 9.6)))
        for row, zz in enumerate((zt + 4.6, zt + 8.4)):
            pts = []
            for t in np.linspace(0.0, L, int(L / 0.8) + 1):
                q = a + u * t + nv * 0.8 * math.cos(math.pi * t * n / L + row * math.pi)
                pts.append((float(q[0]), float(q[1]), zz))
            wat.append(_chain(pts, wr, config.seg(12)))
    lz = zt + hp - 1.0
    lx, ly = -TX - c - 1.4, c + 0.8
    lr = 1.0
    lantern = U([rod((-TX - c, c, lz), (lx, ly, lz), config.r_haft(0.5)),
                 rod((lx, ly, lz), (lx, ly, lz - 2.0), config.r_haft(0.4)),
                 cyl(lx, ly, lz - 5.6, lr, 3.6, config.seg(16)),
                 cyl(lx, ly, lz - 2.1, lr, 0.9, config.seg(16), r2=0.45),
                 cyl(lx, ly, lz - 6.2, 0.45, 0.65, config.seg(16), r2=lr)])
    return U([deck] + posts + wat + [lantern]) ^ box(-FX, FX, -FY, FY, -1, 300)


def forest_living_gate(seed=330):
    """Living Tree Gatehouse (3x1). Pieces: gate, perch."""
    rng = np.random.default_rng(seed)
    parts = []
    for s in (-1, 1):
        parts.append(_bark_trunk(s * TX, 0.0, PH - 0.3, Z_A - 4.0, _tr, rng, n_ridge=10))
        angs = [100.0, 140.0, 180.0, 220.0, 260.0] if s < 0 else [80.0, 40.0, 0.0, -40.0, -80.0]
        parts.append(_roots(s * TX, 0.0, 5.6, angs, rng, z_top=6.0, reach=4.5))
    # keep the arch clear of the perch deck (0.3 mm gap) so the perch seats on its pins
    parts.append(_arch(rng) - box(-TX - 12.8, -TX + 12.8, -12.8, 12.8, Z_P - 0.3, 300))
    parts += [_gate_leaf(-1), _gate_leaf(1)]
    parts.append(box(-1.3, 0.7, -1.2, 1.2, PH + 14.0, PH + 18.0))        # latch block bridging the leaves
    # left tree: fork into four limbs ending in pins
    tips = [(-TX + sx * 6.0, sy * 6.0) for sy in (-1, 1) for sx in (-1, 1)]
    for (x, y) in tips:
        sx, sy = (x + TX) / 6.0, y / 6.0
        p0 = (-TX + 0.25 * sx, 0.25 * sy, 39.0)
        p1 = (-TX + 0.55 * 6.0 * sx, 0.55 * 6.0 * sy, 45.5)
        p2 = (x, y, Z_P - 3.5)
        parts.append(_chain([p0, p1, p2], [3.4, 1.75, 1.6], config.seg(24)))
        parts.append(cyl(x, y, Z_P - 3.6, 1.6, 3.6, config.seg(24)))
        parts.append(_pin(x, y, Z_P))
    # right tree: crown knot and leaf sprays
    parts.append(Manifold.sphere(3.0, config.seg(24)).scale((1.0, 1.0, 0.8)).translate((TX, 0.0, Z_A - 2.8)))
    parts.append(_leaf_spray((TX - 1.5, 1.0, Z_A - 1.5), 150.0, rng, n=6))
    parts.append(_leaf_spray((TX + 1.5, -1.0, Z_A - 1.5), -30.0, rng, n=6))
    parts += [_hedge(-FX, -27.0, rng, flush=(True, False)), _hedge(27.0, FX, rng, flush=(False, True))]
    keep_out = [(-TX, 0, 8.6), (TX, 0, 8.6)] + [(x, 0.0, 2.6) for x in np.arange(-16.0, 16.5, 3.0)] + \
        [(x, 0.0, 7.5) for x in (-33.0, 33.0)]
    plate = _plate(38.0, 12.5, rng, keep_out, 24, 14)
    gate = U([plate] + parts) ^ box(-FX, FX, -FY, FY, -1, 300)
    return {"gate": gate, "perch": _perch(rng, tips)}


forest_living_gate.open_view = (("perch",),)


# ------------------------------------------------------------------ hedge wall segment
def forest_hedge_wall(seed=3301):
    """Hedge Wall Segment (1x1). Pieces: segment."""
    rng = np.random.default_rng(seed)
    hedge = _hedge(-12.7, 12.7, rng)
    shroom = toadstool(7.0, -9.5, PH - 0.2, 2.4, 1.5)
    plate = _plate(12.65, 12.5, rng, [(0, 0, 8.0), (7.0, -9.5, 2.5)], 6, 0)
    f = 12.65 - 0.05
    return {"segment": U([plate, hedge, shroom]) ^ box(-f, f, -f, f, -1, 300)}


FOREST_GATE = {
    "forest_living_gate": ("Living Tree Gatehouse", (3, 1), forest_living_gate),
    "forest_hedge_wall": ("Hedge Wall Segment", (1, 1), forest_hedge_wall),
}
