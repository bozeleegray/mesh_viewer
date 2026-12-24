"""Jungle Temple City (#120), batch 7: Overgrown Lost Temple (#139), Colossal Stone Head (#140).

Units mm, Z up, front = -Y."""
import math

import numpy as np

from detailkit import config
from detailkit.config import fdm_pick
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Func, Local, Noise3, rot_matrix
from village.jungle_kit import Surface, _blade, bloom, jungle_plate, litter, vine
from village.ud_kit import PH, ball, lathe, rock
from village.vkit import U, box


# ------------------------------------------------------------------ SDF helpers
def _disc(c, a, r, h, rr=0.3):
    """SDF disc: centre c, unit axis a, radius r, half-length h along a, edges rounded by rr."""
    c, a = np.asarray(c, float), np.asarray(a, float) / np.linalg.norm(a)

    def fn(X, Y, Z):
        dx, dy, dz = X - c[0], Y - c[1], Z - c[2]
        t = dx * a[0] + dy * a[1] + dz * a[2]
        rad = np.sqrt(np.maximum(dx * dx + dy * dy + dz * dz - t * t, 0.0))
        qx, qy = rad - (r - rr), np.abs(t) - (h - rr)
        return np.sqrt(np.maximum(qx, 0) ** 2 + np.maximum(qy, 0) ** 2) + np.minimum(np.maximum(qx, qy), 0) - rr
    e = r + h
    return Func(fn, c - e, c + e)


def _inter(a, *b):
    """SDF intersection of a with b (hard); the bounding box is a's."""
    return Func(lambda X, Y, Z: np.maximum.reduce([a(X, Y, Z)] + [p(X, Y, Z) for p in b]), *a.bbox())


def _half(L, q, n):
    """SDF half-space of the head frame L: inside where (p - q) . n < 0 (n local, unit)."""
    q, n = L.p(q), L.R @ (np.asarray(n, float) / np.linalg.norm(n))
    return Func(lambda X, Y, Z: (X - q[0]) * n[0] + (Y - q[1]) * n[1] + (Z - q[2]) * n[2], q - 50, q + 50)


def crack_ops(H, rng, k=0.08):
    """SDF ops: a crack along surface hits H [(point, normal), ...]: a groove whose width wanders, with a narrower
    deeper cut along its floor."""
    r = fdm_pick(0.34, 0.5)
    ops = []
    for (a, na), (b, nb) in zip(H[:-1], H[1:]):
        ra, rb = r * rng.uniform(0.8, 1.15), r * rng.uniform(0.8, 1.15)
        ops.append(("sub", Cone(a - na * 0.12, b - nb * 0.12, ra, rb), k))
        ops.append(("sub", Cone(a - na * 0.55, b - nb * 0.55, 0.22, 0.22), 0.0))
    return ops


def moss(sf, pts, rng, ang=None, r=(0.7, 1.1), n=5, spread=1.3):
    """Moss cushions: clusters of n soft lumps round each surface hit of pts ((x, y) from above, or (u, z) seen from
    direction ang), sunk to about half their size."""
    out = []
    for c in pts:
        q = [(c[0] + rng.normal(0, spread * 0.5), c[1] + rng.normal(0, spread * 0.5)) for _ in range(n)]
        for h in (sf.down(q) if ang is None else sf.side(q, ang)):
            if h:
                rr = rng.uniform(*r)
                out.append(ball(*(h[0] - h[1] * rr * 0.45), rr, (1.0, 1.0, 1.0), 12))
    return U(out)


def tuft(x, y, z, L, rng, n=5, el=54.0):
    """Ground plant: broad arching leaves round a short stem, the blades at least 1.1 mm thick (1.6 in FDM)."""
    t = fdm_pick(1.1, 1.6)
    out = [lathe([(0, -0.8), (1.5, -0.8), (1.3, 0.4), (0.9, 1.2), (0, 1.2)], x, y, z, 12)]
    a0 = rng.uniform(0, 360)
    for k in range(n):
        g = L * rng.uniform(0.85, 1.1)
        out.append(_blade(g, L * 0.55, t, el + rng.uniform(-4, 6), 0.7).rotate((0, 0, a0 + 360 * k / n + rng.uniform(-8, 8))).translate((x, y, z + 0.4)))
    out.append(_blade(L * 0.75, L * 0.45, t, 78, 0.45).rotate((0, 0, a0 + 36)).translate((x, y, z + 0.4)))
    return U(out)


def offering_bowl(x, y, z, r=1.5, h=1.2, rng=None):
    """Open offering bowl on a foot ring: a thick rim round a shallow hollow holding two fruits."""
    w = fdm_pick(0.75, 1.35)
    m = lathe([(0, -0.3), (r * 0.7, -0.3), (r * 0.72, 0.15), (r, h * 0.45), (r, h), (r - w, h), (r - w - 0.15, h * 0.72), (0, h * 0.62)], x, y, z, 24)
    q = max(r * 0.3, fdm_pick(0.5, 0.65))
    a = (rng.uniform(0, 360) if rng is not None else 30.0)
    m = U([m] + [ball(x + 0.32 * r * math.cos(math.radians(a + 180 * i)), y + 0.32 * r * math.sin(math.radians(a + 180 * i)), z + h * 0.62 + q * 0.45, q, seg=12) for i in range(2)])
    return m


# ------------------------------------------------------------------ Colossal Stone Head
def colossal_face(L, seed):
    """SDF ops of a colossal carved head (original design) in the head frame L: neck base at the origin, face to
    local -Y, about 19 mm wide over the ear spools and 24 mm from the neck to the plume tips. Broad face with full
    cheeks, heavy-lidded almond eyes with drilled pupils, a broad nose, full lips with downturned corners; a close
    cap over a studded brow band, a sun-flower medallion on the forehead, side flaps with ear spools and a fan of
    five plumes, the left one broken off. Weathered all over; a chip broken out of the left flap's front edge."""
    n1, n2 = Noise3(2.2, seed), Noise3(0.9, seed + 1)
    wf = lambda X, Y, Z: 0.1 * n1(X, Y, Z) + 0.05 * n2(X, Y, Z)     # weathering of the stone surface
    W = lambda prim: Displace(prim, wf, 0.25)
    R = L.R
    ops = []
    # head mass: block of the lower face and jaw, rounder cranium, full cheeks, chin
    ops += [("add", W(L.box((0, 0.4, 7.0), (7.2, 6.4, 9.0), 3.4)), 0.6),
            ("add", W(L.ell((0, 0.8, 11.0), (7.4, 7.0, 7.6))), 1.5)]
    ops += [("add", W(L.ell((s * 3.9, -5.2, 6.6), (2.6, 2.0, 2.5))), 1.4) for s in (-1, 1)]
    ops.append(("add", W(L.ell((0, -6.2, 2.2), (2.7, 1.6, 1.7))), 1.0))
    # brow band (a shell 0.9 proud, z 11.8 to 14.2) and close cap above it
    ops.append(("add", _inter(L.ell((0, 0.8, 11.0), (8.3, 7.9, 8.0)), _half(L, (0, 0, 14.2), (0, 0, 1)), _half(L, (0, 0, 11.8), (0, 0, -1))), 0.0))
    ops.append(("add", W(_inter(L.ell((0, 0.8, 11.4), (7.9, 7.5, 8.2)), _half(L, (0, 0, 14.0), (0, 0, -1)))), 0.0))
    for s in (-1, 1):                                                 # studs along the band, either side of the medallion
        for ph in (24, 41, 58, 75, 92, 109):
            a = math.radians(ph)
            q = (s * 8.05 * math.sin(a), 0.8 - 7.66 * math.cos(a), 13.0)
            ops.append(("add", L.box(q, (0.8, 0.5, 0.78), 0.3, rot_matrix(0, 0, s * ph)), 0.1))
    # medallion: raised rim, sunk field with four petals round a boss
    c, a = (0, -7.25, 13.5), (0, -1, 0)
    ops += [("add", _disc(L.p(c), R @ a, 2.4, 0.7), 0.15),
            ("sub", _disc(L.p((0, -7.95, 13.5)), R @ a, 2.4 - fdm_pick(0.75, 1.0), 0.38, 0.15), 0.0),
            ("add", L.sphere((0, -7.55, 13.5), 0.75), 0.1)]
    ops += [("add", L.sphere((1.12 * math.cos(t), -7.5, 13.5 + 1.12 * math.sin(t)), fdm_pick(0.42, 0.5)), 0.05) for t in np.radians((45, 135, 225, 315))]
    # side flaps with ear spools; the right flap's lower front corner broken off
    for s in (-1, 1):
        ops.append(("add", W(L.box((s * 7.5, -1.2, 7.9), (1.0, 3.4, 4.5), 0.7)), 0.4))
        ops.append(("add", _disc(L.p((s * 8.9, -1.0, 7.4)), R @ (s, 0, 0), 1.9, 0.6), 0.2))
        ops.append(("sub", _disc(L.p((s * 9.5, -1.0, 7.4)), R @ (s, 0, 0), 0.8, 0.5, 0.15), 0.0))
    ops.append(("sub", Displace(L.box((-9.0, -4.9, 8.8), (1.5, 1.4, 1.3), 0.2, rot_matrix(20, 25, -30)), wf, 0.25), 0.0))
    # fan of five feather plumes on the crown, leaning back, each with a midrib; the outer left one snapped off
    for k, (ps, h) in enumerate(((-40, 4.0), (-20, 5.0), (0, 5.6), (20, 5.0), (40, 4.0))):
        Rk = rot_matrix(-14, ps, 0)
        base = np.array((0.04 * ps, -0.2, 17.6))
        pl = L.ell(tuple(base + Rk @ (0, 0, h * 0.5 + 0.6)), (1.5, fdm_pick(0.75, 0.95), h * 0.5 + 0.9), Rk)
        if k == 0:
            pl = _inter(pl, _half(L, tuple(base + Rk @ (0, 0, 2.2)), Rk @ (0.35, 0.2, 1.0)))
        ops.append(("add", W(pl), 0.3))
        if k:
            ops.append(("sub", L.cone(tuple(base + Rk @ (0, -0.95, 2.4)), tuple(base + Rk @ (0, -0.9, h + 0.6)), 0.3), 0.0))
    # ribs over the cap, from the band to the crown
    for ps in (-157.5, -112.5, -67.5, -30.0, 30.0, 67.5, 112.5, 157.5):
        nrm = rot_matrix(0, 0, ps) @ (1.0, 0, 0)
        rib = _inter(L.ell((0, 0.8, 11.4), (8.25, 7.85, 8.5)), _half(L, (0, 0, 14.0), (0, 0, -1)),
                     _half(L, tuple(np.array((0, 0.8, 0)) + 0.45 * nrm), nrm), _half(L, tuple(np.array((0, 0.8, 0)) - 0.45 * nrm), -nrm))
        ops.append(("add", rib, 0.15))
    # face: brows, almond eyes under heavy lids with drilled pupils, broad nose, full lips, mouth slit
    for s in (-1, 1):
        ops.append(("add", L.cone((s * 1.0, -6.9, 11.0), (s * 5.4, -6.3, 10.6), 0.85), 0.7))
        ops.append(("sub", L.ell((s * 2.9, -7.0, 9.4), (2.0, 1.3, 1.1)), 0.4))
        ops.append(("add", L.ell((s * 2.9, -6.0, 9.3), (1.75, 1.0, 0.9)), 0.15))
        ops.append(("add", L.ell((s * 2.9, -6.4, 9.85), (1.95, 1.05, 0.7)), 0.25))
        ops.append(("sub", L.sphere((s * 2.9, -7.25, 9.12), 0.42), 0.08))
    ops += [("add", L.cone((0, -6.8, 10.6), (0, -8.6, 7.4), 0.85, 1.25), 0.8), ("add", L.sphere((0, -8.7, 7.0), 1.2), 0.5)]
    ops += [("add", L.ell((s * 1.45, -7.6, 6.6), (1.05, 1.0, 0.85)), 0.5) for s in (-1, 1)]
    ops += [] if config.FDM else [("sub", L.sphere((s * 0.8, -8.7, 6.2), 0.48), 0.1) for s in (-1, 1)]       # nostrils (not in FDM)
    ops += [("add", L.ell((0, -7.0, 4.85), (3.3, 1.2, 0.8)), 0.5), ("add", L.ell((0, -6.8, 3.6), (2.9, 1.25, 0.8)), 0.5)]
    ops += [("sub", L.box((s * 1.75, -8.2, 4.12), (1.9, 1.2, 0.28), 0.2, rot_matrix(0, s * 7.0, 0)), 0.1) for s in (-1, 1)]
    return ops


def stone_colossus(seed=140):
    """Colossal Stone Head (#140), 1x1, one piece of solid scenery: a carved head tilted back and to one side, sunk
    to the chin in heaped soil with a clear soil line, cracked, mossy and overgrown, with offering bowls on a low
    stone ledge before the chin."""
    rng = np.random.default_rng(seed)
    H = 12.65
    yaw = 10.0
    L = Local((-1.6, -0.7, PH - 2.0), rot_matrix(-15.0, 12.0, yaw), 1.0)   # tilted back, leaning right, turned a little
    n1, n2 = Noise3(1.6, seed + 7), Noise3(0.7, seed + 8)
    clod = lambda X, Y, Z: 0.42 * n1(X, Y, Z) + 0.22 * n2(X, Y, Z)    # lumpy soil, rougher than the stone
    soil = [Displace(Ellipsoid((-0.6, 3.0, PH - 3.6), (10.6, 9.0, 8.4)), clod, 0.7),       # heaped round the back and sides
            Displace(Ellipsoid((5.6, 0.4, PH - 1.6), (5.2, 6.4, 4.6)), clod, 0.7),         # higher on the sunken right side
            Displace(Ellipsoid((-0.4, -4.4, PH - 1.8), (9.4, 3.4, 3.3)), clod, 0.7)]       # low lip under the chin
    chin = L.p((0, -7.8, 1.8))
    Ry = rot_matrix(0, 0, yaw)
    lc = np.array((chin[0] + 0.4, chin[1] - 3.1, PH + 0.25))
    ledge = Box(lc, (4.8, 1.8, 0.8), 0.35, Ry)                        # offering ledge, a flat-topped slab before the chin
    face = colossal_face(L, seed)
    # cracks, laid on a coarse probe of the head: one down the right of the forehead, over the band and the outer
    # brow to the cheek; one across the crown behind the plumes
    ps = Surface(rock(face, 0.4))
    cr = crack_ops(ps.path([(4.4, 18.0), (4.0, 16.4), (5.0, 14.8), (4.6, 13.0), (5.6, 11.6), (6.8, 10.0), (6.6, 8.0)], 0, 0.7), rng)
    cr += crack_ops(ps.path([(-4.2, 9.0), (-2.6, 7.4), (-3.2, 5.6), (-1.8, 4.0)], None, 0.7), rng)
    ops = [("add", p, 1.4) for p in soil] + face + cr + [("add", ledge, 0.3)]
    fl = [(lc[0] - 6.0, lc[0] + 6.0, lc[1] - 3.0, lc[1] + 2.0)]                # level ground under the ledge
    m = jungle_plate(1, 1, seed, flat=fl, ops=ops, h=0.22)
    sf = Surface(m)
    ov = []
    # offering bowls and flowers on the ledge
    zt = lc[2] + 0.8
    for u, r, hb in ((-2.9, 1.45, fdm_pick(1.2, 1.4)), (0.0, 1.7, fdm_pick(1.4, 1.6)), (2.9, 1.4, fdm_pick(1.1, 1.35))):
        x, y, _ = lc + Ry @ (u, -0.2, 0)
        ov.append(offering_bowl(x, y, zt - 0.1, r, hb, rng))
    for u in (-1.45, 1.45):
        x, y, _ = lc + Ry @ (u, 0.9, 0)
        ov.append(bloom((x, y, zt + 0.2), (0, -0.3, 1), 1.3))
    # moss on the crown and the band top, creeping up from the soil on the buried side; creepers up the left flap,
    # over the cap and up the right cheek
    ov.append(moss(sf, [(-2.4, 7.0), (3.6, 5.0), (-4.8, 2.6), (0.8, 9.6), (-6.6, 6.8)], rng, r=(0.7, 1.05), n=6))
    ov.append(moss(sf, [(7.0, PH + 2.4), (5.0, PH + 4.6), (8.4, PH + 6.0)], rng, 90, r=(0.7, 1.0), n=5))
    ov += [vine(sf, [(1.4, PH + 1.2), (-0.6, PH + 5.0), (0.8, PH + 9.0), (-0.4, PH + 13.0), (1.6, PH + 16.0), (4.6, PH + 18.0)], rng, -90),
           vine(sf, [(-7.6, 2.0), (-5.0, 4.6), (-3.6, 8.0), (-1.0, 9.8)], rng, None),
           vine(sf, [(2.0, PH + 1.6), (4.2, PH + 6.0), (3.4, PH + 10.0)], rng, 90),
           vine(sf, [(-2.0, PH + 1.4), (1.0, PH + 6.0), (-1.4, PH + 10.0), (0.6, PH + 14.0)], rng, 180)]
    # leaf litter; pebbles at the soil line and two ground plants (FDM: too fine at this size)
    ov.append(litter(sf, [(-11.5, 11.5, -11.5, -9), (-11.5, -8, -9, 11.5), (8, 11.5, -9, 11.5)], fdm_pick(12, 8), rng))
    if not config.FDM:
        for x, y in ((-6.8, -7.6), (7.0, -6.4), (-8.6, 2.4), (9.4, -2.0)):
            h = sf.down([(x, y)])[0]
            if h:
                ov.append(ball(*(h[0] - h[1] * 0.3), rng.uniform(0.75, 1.0), (1.2, 1.0, 0.8), 12))
        ov += [tuft(-8.6, -8.4, PH + 0.2, 3.2, rng), tuft(8.8, 8.6, PH + 0.2, 3.0, rng)]
    return {"head": U([m] + ov) ^ box(-H, H, -H, H, 0, 200)}


JUNGLE_RUINS = {"jungle_stone_head": ("Colossal Stone Head", (1, 1), stone_colossus)}
