"""Jungle Temple City (#120), batch 7: Overgrown Lost Temple (#139), Colossal Stone Head (#140).

Units mm, Z up, front = -Y."""
import math

import numpy as np

from detailkit import config
from detailkit.config import fdm_pick
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Func, Local, Noise3, rot_matrix
from manifold3d import Manifold

from village.jungle_ceremonial import skull_relief
from village.jungle_kit import (Surface, _blade, bloom, corbel, corbel_frame, course_joints, flags, frustum, hull, inset, jaguar_mask, jungle_plate,
                                leaf, litter, on_side, root, serpent_band, side_len, stair, step_fret, stone_head, sun_disk, tier, vine)
from village.ud_kit import PH, ball, lathe, rock
from village.vkit import CLEAR, D, U, box, cyl, cyl_x, cyl_y
from village.vkit_fit import make_room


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


# ------------------------------------------------------------------ Overgrown Lost Temple
SIDES = ("front", "right", "back", "left")


def ashlar(x, y, z, L=8.0, W=4.4, H=4.4, ang=0.0, tilt=(0.0, 0.0), rng=None, face=None):
    """Fallen block, bottom centre at (x, y, z): chamfered edges, a chipped corner; face: carved relief (face-local,
    on its -Y face) or None. tilt: (about X, about Y) in degrees; the block is sunk so its lowest corner meets z."""
    c = fdm_pick(0.6, 0.8)
    m = hull([(a, b, z) for a, b, zz in ((L / 2 - c, W / 2, (0, H)), (L / 2, W / 2 - c, (c, H - c)), (L / 2 - c, W / 2 - c, (-0.01, H + 0.01)))
              for a in (-a, a) for b in (-b, b) for z in zz])
    if face is not None:
        m = U([m, face.translate((0, -W / 2, 0))])
    if rng is not None:                                               # a corner knocked off
        q = (rng.choice((-1, 1)) * L / 2, rng.choice((-1, 1)) * W / 2, H)
        m = m - ball(*q, rng.uniform(1.4, 2.0), (1.2, 1.0, 0.9), 12)
    m = m.rotate((tilt[0], tilt[1], 0))
    z0 = m.bounding_box()[2]
    return m.rotate((0, 0, ang)).translate((x, y, z - z0 - 0.4))


def _litter(sf, areas, n, rng, zmax):
    """n fallen leaves on any surface below zmax inside the rectangles (x0, x1, y0, y1)."""
    A = np.array([(a[1] - a[0]) * (a[3] - a[2]) for a in areas])
    xy = [(rng.uniform(a[0], a[1]), rng.uniform(a[2], a[3])) for a in (areas[rng.choice(len(areas), p=A / A.sum())] for _ in range(n))]
    out = []
    for h in sf.down(xy):
        if h and h[1][2] > 0.8 and h[0][2] < zmax:
            g = rng.uniform(2.6, 3.6)
            out.append(leaf(h[0], h[1], (rng.normal(), rng.normal(), 0), g, g * rng.uniform(0.5, 0.7)))
    return U(out)


def idol(x, y, z, rng):
    """Cracked seated idol (original design) on its plinth top z, facing -Y: crossed legs, hands on the knees holding
    a bowl, broad chest with a collar, stone head with a sun halo behind. A crack splits it from the crown down the
    chest; the left forearm has broken off (it lies on the floor beside the plinth)."""
    m = [hull([(q * a, b, c) for q in (-1, 1) for a, b, c in ((4.6, -2.6, 0), (4.6, 1.8, 0), (4.0, -2.8, 2.4), (4.0, 1.8, 2.6))])]   # crossed legs
    m += [ball(q * 2.6, -2.2, 1.8, 1.6, (1.4, 1.0, 0.8), 16) for q in (-1, 1)]                                                         # knees
    m.append(hull([(q * a, b, c) for q in (-1, 1) for a, b, c in ((2.8, -1.4, 2.0), (2.8, 1.6, 2.0), (3.4, -1.2, 7.6), (3.4, 1.6, 7.6), (2.2, -0.6, 8.6), (2.2, 1.2, 8.6))]))  # torso
    m.append(hull([(q * a, b, c) for q in (-1, 1) for a, b, c in ((3.0, -1.6, 6.8), (3.0, -1.0, 8.2), (1.2, -2.0, 6.0))]))                # collar
    m += [Manifold.batch_hull([ball(3.6, 0.2, 7.4, 1.1, seg=14), ball(3.9, -1.0, 4.4, 0.95, seg=12), ball(3.0, -2.4, 2.9, 0.85, seg=12)])]   # right arm
    m += [Manifold.batch_hull([ball(-3.6, 0.2, 7.4, 1.1, seg=14), ball(-3.8, -0.6, 5.4, 0.95, seg=12)])]                                    # left arm, broken at the elbow
    m.append(lathe([(0, 0), (1.6, 0), (2.0, 1.2), (1.6, 1.2), (0, 0.6)], 0, -2.6, 2.4, 20))                                                  # bowl in the lap
    m.append(stone_head(0, 0.2, 8.2, fdm_pick(3.0, 3.2), 0))
    halo = sun_disk(0, 11.6, 5.4, -0.6, 1.2).translate((0, 2.7, 0))
    body = U(m + [halo])
    g = fdm_pick(0.6, 1.0)
    crack = U([hull([(a + e, yy, c) for a, c in seg for e in (-g / 2, g / 2) for yy in (-6, 1.0)]) for seg in
               (((0.6, 17.6), (-0.4, 14.0)), ((-0.4, 14.0), (0.9, 11.2)), ((0.9, 11.2), (0.2, 8.0)), ((0.2, 8.0), (1.0, 5.4)))])
    body = D(body, [crack])
    return body.translate((x, y, z))


def treasure(x, y, z, rng, w=5.6):
    """Hoard on a niche floor at z: a heap of coins with a lidded chest behind and a goblet."""
    t = fdm_pick(0.7, 1.0)
    m = [lathe([(0, 0), (w * 0.5, 0), (w * 0.3, 1.2), (0, 2.0)], x, y, z - 0.1, 24)]
    for k in range(9):
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(0.6, w * 0.42)
        zz = z + 2.0 * (1 - r / (w * 0.5)) - 0.25
        m.append(cyl(x + r * math.cos(a), y + r * math.sin(a), zz, fdm_pick(0.85, 1.0), t, 14).rotate((0, 0, 0)))
    cx, cy = x, y + w * 0.25
    m += [box(cx - 2.2, cx + 2.2, cy - 0.6, cy + 1.4, z - 0.1, z + 2.2), hull([(cx + q * 2.3, cy + b, z + c) for q in (-1, 1) for b, c in ((-0.7, 2.1), (1.5, 2.1), (-0.3, 3.0), (1.1, 3.0))])]
    m += [box(cx + q - 0.3, cx + q + 0.3, cy - 0.8, cy + 1.5, z - 0.1, z + 3.0) for q in (-1.3, 1.3)]                     # iron bands
    m.append(lathe([(0, 0), (0.9, 0), (0.5, 0.4), (0.45, 1.4), (1.0, 2.2), (1.1, 3.0), (0.6, 3.0), (0, 2.6)], x + w * 0.42, y - 0.6, z - 0.1, 16))   # goblet
    return U(m)


def fig_tree(x0, y0, x1, y1, z1, ground, seed):
    """SDF ops of a strangler fig: a bole of eight root strands twisting round each other and fused, flaring at the foot
    (each strand ends on the ground below it, ground(x, y) = z), leaning from (x0, y0) to (x1, y1, z1); three limbs,
    each ending in a crown of leafy puffs. Returns (ops, crown centres)."""
    rng = np.random.default_rng(seed)
    nb = Noise3(1.4, seed)
    z0 = ground(x0, y0)
    ops = []
    ax = lambda t: np.array((x0 + (x1 - x0) * t, y0 + (y1 - y0) * t, z0 + (z1 - z0) * t))
    for k in range(8):
        a0 = 2 * math.pi * k / 8 + rng.uniform(-0.25, 0.25)
        P = []
        tw = rng.uniform(1.6, 2.4)
        for t in np.concatenate([[0.0, 0.06], np.linspace(0.14, 1, 14)]):
            r = 2.0 + 5.4 * (1 - t) ** 2.6 + 0.35 * math.sin(9 * t + k)
            a = a0 + tw * t
            q = ax(t) + (r * math.cos(a), r * math.sin(a), 0.0)
            if t == 0:
                q[2] = ground(q[0], q[1]) - 0.5
            P.append(q)
        rs = np.concatenate([[1.5, 1.8], np.linspace(1.9, 1.3, 14) * rng.uniform(0.85, 1.1)])
        ops += [("add", Cone(p, q, ra, rb), 0.8) for p, q, ra, rb in zip(P[:-1], P[1:], rs[:-1], rs[1:])]
    ops.append(("add", Cone(ax(0.1), ax(1.0), 2.4, 2.0), 1.0))
    top = ax(1.0)
    crowns = []
    for d, el, L in (((1.0, 0.25), 30, 6.4), ((0.15, 1.0), 62, 9.0), ((-0.6, -0.2), 34, 8.4)):
        d = np.array((*d, 0.0)) / np.linalg.norm(d)
        e = math.radians(el)
        end = top + L * (math.cos(e) * d + (0, 0, math.sin(e)))
        mid = top + 0.5 * L * (math.cos(e) * d + (0, 0, math.sin(e))) + (0, 0, 0.8)
        ops += [("add", Cone(top - (0, 0, 2.0), mid, 2.2, 1.7), 0.9), ("add", Cone(mid, end, 1.7, 1.3), 0.7)]
        crowns.append(end)
    for c, f in zip(crowns, (0.85, 1.1, 0.95)):
        for j in range(6):
            q = c + rng.normal(0, 2.0, 3) * (1, 1, 0.45) + (0, 0, 2.6)
            ops.append(("add", Displace(Ellipsoid(q, np.array((4.4, 4.0, 3.0)) * f * rng.uniform(0.8, 1.1)), lambda X, Y, Z: 0.6 * nb(X, Y, Z), 0.7), 1.4))
    return ops, crowns


@make_room(("base", "roof"))
def lost_temple(seed=139):
    """Overgrown Lost Temple (#139), 3x3. Pieces: base (plate, stepped platform with a stair, vaulted sanctuary with a
    corbelled door; the right half of the roof has fallen in, its blocks lie on the floor and the terrace; cracked idol
    at the back, trapped treasure niche with a pressure slab, a strangler fig grown through the broken back-right corner,
    its roots over the walls and the doorway), roof (the surviving left half of the vault, broken off in steps)."""
    rng = np.random.default_rng(seed)
    HX = 37.9
    R0 = (-34.0, 34.0, -27.0, 31.0)                                   # platform
    ZF = PH + 8.0                                                     # terrace and floor (tall enough for carved tier panels)
    B = (-27.0, 27.0, -8.0, 24.0)                                     # sanctuary walls, outside
    I = inset(B, 3.0)                                                 # 3 mm walls: room for the kerb and the roof's rim
    ZW = ZF + 36.0                                                    # wall top
    ZR = ZW + 17.5                                                    # roof top
    XK = 2.0                                                          # the roof (and its kerb) reaches at least this far right
    dw, dh = 13.0, 32.0                                               # door
    sk = 7.0 + 2.4 + 1.2
    plate = jungle_plate(3, 3, seed, flat=[inset(R0, -0.3), (-11.5, 11.5, -37.4, -26.0)])
    plat = tier(R0, PH, ZF, "fret", rng, {"front": (-sk, sk)})
    st = stair(0, 14.0, -35.4, PH, -23.6, ZF, 5, up=1.3)
    walls = box(*B, ZF - 0.3, ZW)
    KB = inset(I, -1.6)
    kerb = (U([box(*KB, ZW - 0.01, ZW + 1.0), frustum(KB, ZW + 0.99, inset(I, -1.2), ZW + 1.4)]) - box(*I, ZW - 1, ZW + 2)) ^ box(-40, XK, -40, 40, 0, 100)
    jo = [on_side(course_joints(side_len(q, B), ZF, ZW, rng, 4.5, 8.0), q, B) for q in SIDES]
    jo += [on_side(course_joints(side_len(q, I) - 2.0, ZF, ZW - 0.4, rng, 4.5, 7.5).mirror((0, 1, 0)), q, I) for q in SIDES]
    jo += [flags(*q, ZF, rng, 6.0) for q in ((-33.4, -27.6, -26.4, 30.4), (27.6, 33.4, -26.4, 30.4), (-27.6, 27.6, 24.6, 30.4), (-27.6, 27.6, -26.4, -8.6))]
    # the ruin: wall tops broken down in steps towards the fallen right half and the back-right corner
    brk = []
    for x0, x1, z in ((9.0, 14.0, ZW - 2.2), (14.0, 20.0, ZW - 4.5), (20.0, 28.0, ZW - 7.0)):      # front wall
        brk.append(box(x0, x1, B[2] - 1, B[2] + 3.1, z, ZW + 2))
    for y0, y1, z in ((-9.0, -2.0, ZW - 7.0), (-2.0, 6.0, ZW - 9.5), (6.0, 13.0, ZW - 7.0), (13.0, 25.0, ZW - 11.0), (17.0, 20.0, ZW - 14.0)):   # right wall
        brk.append(box(B[1] - 3.1, B[1] + 1, y0, y1, z, ZW + 2))
    for x0, x1, z in ((11.0, 16.0, ZW - 2.2), (16.0, 22.0, ZW - 6.6), (22.0, 28.0, ZW - 11.0)):                       # back wall
        brk.append(box(x0, x1, B[3] - 3.1, B[3] + 1, z, ZW + 2))
    for x, y, z in ((12.0, B[2], ZW - 2.2), (18.0, B[2], ZW - 4.5), (B[1], 8.0, ZW - 7.0), (20.0, B[3], ZW - 6.6), (B[1], -4.0, ZW - 7.0)):
        brk.append(box(x - 2.0, x + 2.0, y - 2, y + 2, z - 2.25, z + 0.1))                       # single blocks missing from the top course (ending on a step: no fins)
    fr = [on_side(corbel_frame(0, ZF, dw, dh, 0, 1.0, 1.0, 2.0), "front", B)]
    cu = [on_side(corbel(0, ZF, dw, dh, -1.6, 3.4), "front", B)]
    for q, u in (("left", 11.0), ("back", 14.0)):                     # small corbelled windows under the surviving roof
        fr.append(on_side(corbel_frame(u, ZF + 16.0, 4.0, 10.0, 0, 1.0, 0.8, 1.8, sill=True), q, B))
        cu.append(on_side(corbel(u, ZF + 16.0, 4.0, 10.0, -2, 4), q, B))
    # treasure niche: a shrine block against the left wall, its corbelled niche facing the room; dart holes either side
    bx = (I[0] - 0.1, I[0] + 6.0, 1.0, 14.0)
    zb = ZF + 21.0
    shrine = U([box(*bx, ZF - 0.2, zb - 3.0), frustum(bx, zb - 3.01, (bx[0], bx[1] - 3.0, bx[2] + 3.0, bx[3] - 3.0), zb)])
    shrine = U([shrine, on_side(_cornice(side_len("right", bx), ZF + 15.6, 0.6, 1.2), "right", bx)])
    nc = [on_side(corbel(0, ZF + 4.0, 7.0, 10.0, -1, 4.2), "right", bx)]
    rd = fdm_pick(0.5, 0.65)
    nc += [cyl_x(y, z, rd, bx[1] - 1.8, bx[1] + 1, 10) for y in (bx[2] + 1.6, bx[3] - 1.6) for z in (ZF + 6.0, ZF + 9.0, ZF + 12.0)]
    # pressure slab on the floor before the niche: a raised flag in a gap, a warning skull carved on it
    px, py = -14.4, 7.5
    ps = 3.2
    slab_gap = box(px - ps - 0.6, px + ps + 0.6, py - ps - 0.6, py + ps + 0.6, ZF - 0.7, ZF + 1)
    floor_cut = flags(*inset(I, 0.3), ZF, rng, 6.5) - box(px - ps - 1.6, px + ps + 1.6, py - ps - 1.6, py + ps + 1.6, 0, 100) - box(*bx, 0, 100)
    slab = box(px - ps, px + ps, py - ps, py + ps, ZF - 0.7, ZF + 0.4)
    slab = U([slab, skull_relief(0, 0, 2.4, -0.5, 0.4).rotate((-90, 0, 0)).translate((px, py, ZF + 0.4))])
    room = box(*I, ZF, ZW + 2)
    base = D(U([plate, plat, st] + [D(U([walls]), jo)] + fr + [kerb]), cu + brk + [room, floor_cut, slab_gap])
    base = D(U([base, shrine, slab]), nc)
    # carving: masks and frets on the walls, a serpent band along the back
    cv = [on_side(jaguar_mask(u, ZF + 31.6, 2.6, -1.4, 0.4), "front", B) for u in (-19.0, -12.0)]
    cv += [on_side(step_fret(u, ZF + 31.8, fdm_pick(1.6, 1.7), -0.8, 0.4, 1 if k % 2 else -1), "front", B) for k, u in enumerate((-24.0, -15.5, 12.5))]
    cv += [on_side(serpent_band(4.0, 24.0, ZF + 31.0, 4.2, -0.9, 0.4, 1), "back", B), on_side(sun_disk(0, ZF + 31.0, 3.6, -1.0, 0.4), "left", B)]
    base = U([base] + cv)
    # idol at the back under the surviving roof, its broken forearm on the floor
    xi, yi = -4.0, I[3] - 3.4
    pl = (xi - 5.6, xi + 5.6, yi - 3.6, I[3] + 0.1)
    plinth = U([box(*pl, ZF - 0.2, ZF + 3.6), on_side(_cornice(side_len("front", pl), ZF + 2.4, 0.5, 1.2), "front", pl)] +
               [on_side(step_fret(u, ZF + 1.4, fdm_pick(1.1, 1.3), -0.6, 0.4, 1 if u > 0 else -1), "front", pl) for u in (-3.4, 3.4)])
    fall = [plinth, idol(xi, yi - 0.4, ZF + 3.6, rng), Manifold.batch_hull([ball(xi - 7.6, yi - 5.0, ZF + 0.8, 0.95, seg=12), ball(xi - 9.8, yi - 6.4, ZF + 0.8, 0.85, seg=12)])]
    # treasure in the niche
    fall.append(treasure(0, 0, 0, rng).rotate((0, 0, 90)).translate((bx[1] - 2.1, (bx[2] + bx[3]) / 2, ZF + 4.0)))
    # fallen roof: blocks heaped in the right half of the room, a vault stone leaning on the right wall, blocks on the terrace
    blocks = [(12.0, 4.0, 20, (0, 0)), (17.6, 8.6, -14, (0, 8)), (15.0, -1.4, 35, (12, 0)), (20.0, 15.6, 70, (0, 0)), (9.6, 13.0, -40, (-10, 6)),
              (19.6, -0.4, 5, (0, -18))]
    for x, y, a, t in blocks:
        fall.append(ashlar(x, y, ZF, 8.0, 4.4, 4.4, a, t, rng))
    fall.append(ashlar(16.0, 4.4, ZF + 4.2, 7.0, 4.4, 4.0, 60, (6, 0), rng))                                        # one on the heap
    fall.append(ashlar(14.0, 10.6, ZF + 0.0, 9.0, 4.4, 3.6, 10, (0, 0), rng, step_fret(0, 1.8, 1.3, -0.6, 0.4)))   # a fallen frieze block
    fall += [ashlar(-22.0, -17.0, ZF, 8.0, 4.4, 4.4, 25, (0, 0), rng), ashlar(20.0, -16.6, ZF, 8.0, 4.4, 4.4, -30, (8, 0), rng),
             ashlar(26.6, -21.4, ZF, 7.0, 4.4, 4.0, 80, (0, 10), rng), ashlar(-28.6, 4.0, ZF, 7.0, 4.4, 4.0, 85, (0, 0), rng)]
    lean = ashlar(0, 0, 0, 10.0, 5.0, 3.6, 0, (0, 0), rng).rotate((0, -62, 0))                                    # leaning on the right wall
    lb = lean.bounding_box()
    fall.append(lean.translate((I[1] + 0.3 - lb[3], -2.6, ZF - 0.3 - lb[2])))
    base = U([base] + fall)
    # strangler fig: foot on the terrace behind the back-right corner, leaning in over the broken corner
    gz = lambda x, y: ZF if (R0[0] + 0.6 < x < R0[1] - 0.6 and R0[2] + 0.6 < y < R0[3] - 0.6) else PH
    tops, crowns = fig_tree(29.2, 27.2, 26.0, 25.0, ZW + 3.0, gz, seed + 5)
    fig = rock(tops, 0.32) ^ box(-HX, HX, -HX, HX, PH - 1.0, 200)
    sb = Surface(base)                                                # roots follow the walls, not the fig's crown
    # roots: over the broken corner into the room and across the floor; down the right and back walls; along the right
    # wall top and across the front wall, over the lintel and down beside the door
    gr = [root(sb, [(25.4, 22.4), (21.0, 20.0), (17.0, 15.0), (12.6, 9.0), (11.0, 1.0), (13.0, -4.0)], None, 1.6, 0.8),
          root(sb, [(25.4, 18.6), (22.4, 17.6), (22.6, 12.0), (23.0, 4.0), (22.4, -3.6)], None, 1.4, 0.8),
          root(sb, [(22.6, ZW - 12.0), (21.0, ZF + 18.0), (23.4, ZF + 10.0), (20.0, ZF + 0.6), (16.0, ZF + 0.4)], 90, 1.7, 0.9),
          root(sb, [(14.6, ZW - 12.0), (12.0, ZF + 18.0), (14.0, ZF + 10.0), (10.4, ZF + 0.6)], 90, 1.4, 0.8),
          root(sb, [(-25.0, ZW - 12.0), (-21.0, ZF + 22.0), (-23.6, ZF + 12.0), (-19.0, ZF + 0.6)], 180, 1.7, 0.9),
          root(sb, [(-17.0, ZW - 8.0), (-14.6, ZF + 18.0), (-16.6, ZF + 8.0), (-13.0, ZF + 0.5)], 180, 1.3, 0.8),
          root(sb, [(25.6, 20.0), (25.6, 10.0), (25.4, 2.0), (25.6, -6.6)], None, 1.5, 0.85),
          root(sb, [(26.6, ZF + 26.0), (20.0, ZF + 27.6), (14.0, ZF + 29.6), (9.0, ZF + 31.0), (3.0, ZF + 34.6), (-3.0, ZF + 34.6), (-8.6, ZF + 29.0),
                    (-9.4, ZF + 19.0), (-10.4, ZF + 9.0), (-11.6, ZF + 0.5)], 0, 1.9, 1.0),
          root(sb, [(6.0, ZF + 34.6), (8.6, ZF + 27.0), (9.2, ZF + 16.0), (9.8, ZF + 6.0), (11.4, ZF + 0.5)], 0, 1.4, 0.8),
          root(sb, [(26.4, ZF + 26.0), (25.6, ZF + 16.0), (26.4, ZF + 6.0), (25.0, ZF + 0.5)], 0, 1.3, 0.8)]
    sf = Surface(U([base, fig]))
    # leaves on the crown puffs; vines on the surviving walls; plants and litter
    for c in crowns:
        for j in range(10):
            h = sf.cast([c + rng.normal(0, 2.4, 3) * (1, 1, 0.4) + (0, 0, 12.0)], (0, 0, -1))[0]
            if h and h[0][2] > ZW:
                gr.append(leaf(h[0], h[1], (rng.normal(), rng.normal(), 0.2), rng.uniform(2.8, 3.6), 2.0))
    gr += [vine(sb, [(-26.0, ZF + 1), (-24.0, ZF + 10), (-25.6, ZF + 20), (-23.4, ZF + 32)], rng, 0),
           vine(sb, [(-13.0, ZF + 1), (-14.2, ZF + 8), (-12.4, ZF + 15)], rng, 0),
           vine(sb, [(-4.0, ZF + 1), (-1.0, ZF + 12), (-4.6, ZF + 22), (-2.0, ZF + 33)], rng, -90),
           vine(sb, [(-18.0, ZF + 1), (-14.6, ZF + 12), (-19.0, ZF + 22), (-15.0, ZF + 33)], rng, -90),
           vine(sb, [(6.0, ZF + 1), (2.0, ZF + 12), (6.4, ZF + 24), (3.0, ZF + 34)], rng, 180),
           vine(sb, [(-30.0, -24.0), (-30.6, -10.0), (-29.6, 4.0), (-30.6, 18.0)], rng, None),
           vine(sb, [(-6.0, 27.6), (6.0, 28.4), (16.0, 27.4)], rng, None)]
    gr.append(moss(sb, [(-20.0, -20.0), (14.0, 6.0), (17.6, 9.0), (-31.0, 26.0), (31.0, -12.0), (12.0, -6.4)], rng, r=(0.7, 1.05)))
    gr.append(litter(sb, [(-37, 37, -37.4, -36.0), (-37, -12.6, -36, -28), (12.6, 37, -36, -28), (-37, -35, -28, 37), (35, 37, -28, 37), (-33, 33, 31.6, 37)], 34, rng))
    gr.append(_litter(sb, [(-26, -12, -25, -10), (12, 26, -25, -10), (-21, -8, -3.4, 18), (6, 20, -3.4, 18)], 16, rng, ZF + 2.2))
    gr += [tuft(-35.0, -34.6, PH + 0.2, 3.4, rng), tuft(35.0, -34.0, PH + 0.2, 3.2, rng), tuft(-35.2, 34.8, PH + 0.2, 3.4, rng),
           tuft(-30.6, -22.6, ZF + 0.1, 3.0, rng), tuft(30.4, 9.0, ZF + 0.1, 3.0, rng)]
    base = U([base, fig] + gr) ^ box(-HX, HX, -HX, HX, 0, 200)
    # ------------------------------------------------ roof: the surviving left half of the vault, broken in steps
    g = CLEAR + 0.1
    RB = inset(B, -1.2)
    roof = [frustum(B, ZW, RB, ZW + 1.2), box(*RB, ZW + 1.19, ZR - 2.0), frustum(RB, ZR - 2.01, inset(RB, -0.8), ZR - 1.2), box(*inset(RB, -0.8), ZR - 1.21, ZR)]
    h0 = inset(I, -1.6 - g)
    Dv = (h0[3] - h0[2]) / 2 - 0.6
    vault = [box(*h0, ZW - 1.0, ZW + 1.0), frustum(h0, ZW + 0.99, inset(h0, Dv), ZW + 1.0 + Dv)]
    yc = (B[2] + B[3]) / 2
    rj = [flags(RB[0] + 1.2, 12.0, RB[2] + 1.2, yc - 3.0, ZR, rng, 6.0), flags(RB[0] + 1.2, 12.0, yc + 3.0, RB[3] - 1.2, ZR, rng, 6.0)]
    roof = D(U(roof), vault + rj)
    fz = []
    zc = ZW + 8.6
    for q in ("front", "back", "left"):
        Ls = side_len(q, RB)
        fz += [on_side(_cornice(Ls, ZW + 3.0, 0.6, 1.0, True), q, RB), on_side(_cornice(Ls - 0.1, ZR - 3.9, 0.4, 0.6, True), q, RB)]
        us = (-21.0, -12.0, -3.0) if q != "left" else (-8.0, 0.0, 8.0)
        for k, u in enumerate(us):
            u = -u if q == "back" else u
            if k == 1:
                fz.append(on_side(jaguar_mask(u, zc, 3.2, -0.9, 0.4), q, RB))
            else:
                fz.append(on_side(step_fret(u, zc, fdm_pick(2.4, 2.7), -0.8, 0.4, 1 if k == 0 else -1), q, RB))
        pegs = [u for u in np.arange(-Ls / 2 + 2.0, Ls / 2 - 1.5, 3.0) if q == "left" or (u if q == "front" else -u) < XK]
        fz += [on_side(cyl_y(u, ZR - 5.0, fdm_pick(0.55, 0.65), -0.6, 0.4, 12), q, RB) for u in pegs]
    roof = U([roof] + fz)
    # broken edge: over the hollow the vault has sheared off in one face (a stepped face would leave knife edges
    # against the 45-degree soffit); over the front and back walls the solid
    # courses survive further, each ending left of the one below (no overhangs)
    cut = [box(4.6, 60, h0[2], h0[3], ZW - 0.5, ZR + 2)]
    for yb0, yb1, x0 in ((-20, h0[2], 8.8), (h0[3], 40, 10.6)):
        xb = rng.uniform(x0 - 1.2, x0)
        for za in np.arange(ZW, ZR + 1, 3.5):
            cut.append(box(xb, 60, yb0, yb1, za - (0.5 if za == ZW else 0.0), za + 3.51))
            xb = max(xb - rng.uniform(0.6, 1.8), XK + 1.6)
    roof = D(roof, cut)
    sr = Surface(roof)
    gro = [vine(sr, [(-26.0, ZW + 2), (-24.6, ZW + 7), (-26.4, ZW + 12), (-25.0, ZR)], rng, 0), vine(sr, [(-8.0, ZW + 2), (-10.0, ZW + 8), (-7.0, ZW + 14)], rng, 0),
           vine(sr, [(2.0, ZW + 2), (4.0, ZW + 8), (1.6, ZW + 14)], rng, -90),
           vine(sr, [(-24.0, 0.0), (-18.0, 6.0), (-10.0, 3.0), (-2.0, 8.0)], rng, None),
           moss(sr, [(-20.0, 4.0), (-6.0, 18.0), (2.0, 0.0), (-14.0, 12.0)], rng, r=(0.7, 1.0))]
    roof = U([roof] + gro) ^ box(-HX, HX, -HX, HX, ZW, 200)
    return {"base": base, "roof": roof}


lost_temple.open_view = (("roof",),)
lost_temple.open_el = 62.0


def _cornice(L, z, p, h, bevel=False):
    """Face-local moulding u in (-L/2, L/2): projects p beyond the face, h tall above z, 45-degree soffit; bevel: its
    top slopes back to the face at 45 degrees too, so it has no thin ledge."""
    top = ((-p, z + h), (0.3, z + h + p + 0.3)) if bevel else ((-p, z + h), (0.3, z + h))
    return hull([(u, y, q) for u in (-L / 2, L / 2) for y, q in ((0.3, z - p), (-p, z)) + top])


JUNGLE_RUINS = {"jungle_lost_temple": ("Overgrown Lost Temple", (3, 3), lost_temple),
                "jungle_stone_head": ("Colossal Stone Head", (1, 1), stone_colossus)}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/jungle_ruins.py",
#  "items": [
#   {"id": "village:jungle_lost_temple", "name": "Overgrown Lost Temple", "kind": "building", "grid_w": 3, "grid_h": 3, "preview": "dnd-minis/previews/village/jungle_lost_temple.jpg", "function": "lost_temple",
#    "tags": {
#     "environment": ["jungle", "temple", "urban"],
#     "set": ["jungle"]}},
#   {"id": "village:jungle_stone_head", "name": "Colossal Stone Head", "kind": "building", "grid_w": 1, "grid_h": 1, "preview": "dnd-minis/previews/village/jungle_stone_head.jpg", "function": "stone_colossus",
#    "tags": {
#     "environment": ["jungle", "urban"],
#     "set": ["jungle"]}}
#  ]}
# ///
