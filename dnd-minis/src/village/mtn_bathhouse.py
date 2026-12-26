"""Mountain Stone Town (#167): Hot Spring Bathhouse (#184), key `mtn_bathhouse`.

A dry-stone bathhouse built against living rock, 2x3 squares, two prints:

    walls - rubble walls laid in stone inside and out, with a laid arch, a worn doorstep and two lanterns at the door.
            At the back the mountain comes through the wall: a crag of bedded rock, seen from outside too. The spring
            breaks from a cleft in it and falls from basin to basin down travertine terraces, with fluted dripstone
            under every rim, into the bath, a pool inside a kerb of fitted stones. A macaque and its young soak in the
            warm corner, the old one with a folded towel on its head. Benches, towels, robes on pegs, a wash
            stool, a staved bucket and a ladle; a dwarf has left helmet and axe behind. Steam rises from two floor
            grates. Outside on the right the overflow has built a cone of flowstone against the wall.
    roof  - removable 45-degree roof of heavy, uneven stone slabs held down by poles and boulders, a louvred steam
            vent on the ridge, and the bath's sign, steam over a bowl, on the front gable.

Second detail pass: rock, terraces, water and animals are signed-distance fields; the first build had box-shaped
pools, blank inner walls and steam in lumps.

Builders return {piece_name: Manifold} in assembled position (vkit conventions: mm, Z up, front -Y).
"""
import math

import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Noise2, Noise3, rot_matrix, smax, smin
from village.mountain import _stone, drystone_texture, drystone_window
from village.vkit import (FLOOR, T, D, U, _slope_xf, box, cyl, cyl_x, cyl_y, floor_flags, gable_roof, on_face, opening_cut,
                          prism, rod, shell)
from village.vkit_organic import chain

W, DP, HW = 44.0, 70.0, 36.0
XI, YI = W / 2 - T, DP / 2 - T                 # inner wall faces
DOOR = {"kind": "arch_door", "u": 0.0, "z0": FLOOR, "w": 14.0, "h": 31.0}
WIN = {"kind": "window", "u": 0.0, "z0": 18.0, "w": 6.0, "h": 8.0}
ZW = FLOOR + 3.6                               # water level of the bath
ZK = FLOOR + 5.0                               # top of its kerb
PX, PY0, PY1 = 14.0, -6.5, 19.0                # centre line of the kerb: x = +/-PX, y = PY0 .. PY1
XS, ZS = -2.0, 23.5                            # the spring's cleft
# travertine basins, lowest first: centre, radii, rim height
BASINS = ((1.0, 13.6, 5.6, 4.0, 8.6), (-10.2, 17.2, 6.0, 5.0, 10.6), (8.6, 18.2, 6.6, 5.2, 12.4), (-2.0, 21.4, 7.6, 5.6, 15.4))


# ------------------------------------------------------------------ walls
def _wedge(poly, y0, y1):
    """Polygon in face coordinates (x, z) extruded from y0 to y1."""
    a = sum(p[0] * q[1] - q[0] * p[1] for p, q in zip(poly, poly[1:] + poly[:1]))
    m = Manifold.extrude(CrossSection([poly if a > 0 else poly[::-1]]), y1 - y0)
    return m.rotate((90, 0, 0)).translate((0, y1, 0))


def door_arch(rng):
    """Jambs of alternating long and short stones, eight voussoirs and a proud keystone, each its own block; face-local."""
    r, zs = DOOR["w"] / 2, FLOOR + DOOR["h"] - DOOR["w"] / 2
    g = fdm_pick(0.22, 0.3)
    parts = [box(-r - 4.4, r + 4.4, -0.35, 0.3, 0, zs) - box(-r, r, -1, 1, FLOOR, 60)]     # bed behind the joints
    parts.append(cyl_y(0, zs, r + 3.0, -0.35, 0.3) - cyl_y(0, zs, r, -2, 2) - box(-20, 20, -2, 2, zs - 20, zs))
    n = 6
    ch = zs / n
    for i in range(n):
        for s in (-1, 1):
            w = (4.4 if (i + (s > 0)) % 2 else 2.9) + rng.uniform(-0.2, 0.2)
            xa, xb = sorted((s * r, s * (r + w)))
            parts.append(_stone(xa, xb, i * ch + g, (i + 1) * ch - g, rng.uniform(1.0, 1.35)))
    n = 9
    for i in range(n):
        a0, a1 = (math.pi * (i + k) / n for k in (0.0, 1.0))
        key = i == n // 2
        ro, p = r + (2.85 if key else rng.uniform(2.3, 2.7)), (2.1 if key else rng.uniform(1.0, 1.4))

        def ring(rad, inset):
            da = inset / rad
            return [(rad * math.cos(a), zs + rad * math.sin(a)) for a in np.linspace(a0 + da, a1 - da, 5)]
        lo = _wedge(ring(r, g) + ring(ro, g)[::-1], -p + 0.35, 0.3)
        hi = _wedge(ring(r + 0.3, g + 0.35) + ring(ro - 0.35, g + 0.35)[::-1], -p, -p + 0.02)
        parts.append(Manifold.batch_hull([lo, hi]) - cyl_y(0, zs, r, -5, 5, config.seg(96)))
    return U(parts)


def lantern(x, z):
    """Iron wall lantern on a bracket, face-local; its foot tapers into the wall and prints without support."""
    c = -1.5
    cage = Manifold.batch_hull([box(x - 1.3, x + 1.3, c - 1.1, c + 1.1, z, z + 3.4), box(x - 0.5, x + 0.5, -0.2, 0.2, z - 2.6, z - 2.5)])
    panes = [box(x - 0.8, x + 0.8, c - 2, c - 0.75, z + 0.7, z + 2.8), box(x - 2, x - 0.95, c - 0.6, c + 0.6, z + 0.7, z + 2.8),
             box(x + 0.95, x + 2, c - 0.6, c + 0.6, z + 0.7, z + 2.8)]
    flame = Ell((x, c - 0.75, z + 1.6), (0.45, 0.35, 0.85))
    hood = Manifold.batch_hull([box(x - 1.7, x + 1.7, c - 1.0, 0.2, z + 3.3, z + 3.8), box(x - 0.5, x + 0.5, c - 0.4, 0.2, z + 5.2, z + 5.3)])
    return U([D(cage, panes), flame, hood])


def Ell(c, r):
    return Manifold.sphere(1.0, config.seg(28)).scale(r).translate(c)


def wall_shell(rng, seed):
    s = shell(W, DP, HW)
    cuts, adds = [], []
    for i, (face, L) in enumerate((("front", W), ("right", DP), ("back", W), ("left", DP))):
        tex = drystone_texture(L, 0, HW, rng, parity=i % 2, qseed=seed + 11)
        inner = drystone_texture(L - 2 * T, FLOOR - 0.2, HW - 3.5, rng, quoins=False, proud=(0.25, 0.6), course=(2.4, 4.6))
        ow, od = (0, -2 * YI) if face in ("front", "back") else (-2 * XI, 0)
        inner = on_face(inner, {"front": "back", "back": "front", "left": "right", "right": "left"}[face],
                        ow and 2 * -XI, od and 2 * -YI)
        if face == "front":
            r = DOOR["w"] / 2
            zs = FLOOR + DOOR["h"] - r
            tex = D(tex, [box(-r - 4.6, r + 4.6, -4, 0.5, -1, zs), cyl_y(0, zs, r + 3.5, -4, 0.5), box(-2.3, 2.3, -4, 0.5, zs, HW - 0.6),
                          box(-13.6, -10.4, -4, 0.1, 19, 29), box(10.4, 13.6, -4, 0.1, 19, 29)])
            adds += [on_face(m, face, W, DP) for m in (door_arch(rng), lantern(-13.4, 21.0), lantern(13.4, 21.0))]
            cuts.append(on_face(opening_cut(DOOR), face, W, DP))
            inner = D(inner, [box(-r - 1.2, r + 1.2, -YI - 1, -YI + 3, 0, HW)])
        if face in ("left", "right"):
            tex = D(tex, [box(-6.7, 6.7, -3, 0.5, 16.0, 29.4)])
            adds.append(on_face(drystone_window(WIN), face, W, DP))
            cuts.append(on_face(opening_cut(WIN), face, W, DP))
            sx = 1 if face == "right" else -1
            xa, xb = sorted((sx * (XI - 2), sx * (XI + 0.1)))
            inner = D(inner, [box(xa - 0.5, xb + 0.5, -3.4, 3.4, WIN["z0"] - 0.4, WIN["z0"] + WIN["h"] + 0.4)])
            sill = [box(xa, xb, -4.4, 4.4, z, z + 1.6) for z in (WIN["z0"] - 1.6, WIN["z0"] + WIN["h"])]
            inner = D(inner, sill) + (U(sill) ^ box(-XI - 0.1, XI + 0.1, -9, 9, 0, 40) ^
                                      box(*sorted((sx * (XI - 0.9), sx * (XI + 0.1))), -9, 9, 0, 40))
        adds += [on_face(tex, face, W, DP), inner]
    body = U([D(s, cuts)] + adds)
    # stones near the wall head stay clear of the roof's eaves, which fall away from the wall top (#1649)
    for sx in (-1, 1):
        body = body - prism([(sx * 21.99, HW - 0.15), (sx * 21.99, HW + 2), (sx * 26, HW + 2), (sx * 26, HW - 4.2)], -40, 40,
                            A=np.array([[1, 0, 0], [0, 0, -1], [0, 1, 0]], float))
    # doorstep, worn hollow in the middle
    step = Manifold.batch_hull([box(-8.6, 8.6, -DP / 2 - 2.9, -DP / 2 + 0.2, 0, 1.0), box(-8.2, 8.2, -DP / 2 - 2.5, -DP / 2 + 0.2, 1.0, 1.5)])
    step = step - cyl_y(0, 1.5 + 17.5, 18.0, -DP / 2 - 5, -DP / 2 + 0.05, config.seg(160))
    return (body + step) - floor_flags(W, DP, FLOOR, rng, size=5.0)


# ------------------------------------------------------------------ rock, terraces and bath
def _bedding(X, Z, rng, seed, tilt, bed, block):
    """Relief of bedded rock on one face: blocks standing in or out by their own amount, and the depth (0-1) of the joints."""
    warp = 1.2 * Noise2(13.0, seed)(X, 0 * X) + tilt * X
    edges = np.cumsum(np.concatenate([[-8.0], rng.uniform(*bed, 18)]))
    zz = Z + warp
    lay = np.clip(np.searchsorted(edges, zz) - 1, 0, len(edges) - 2)
    dz = np.minimum(zz - edges[lay], edges[lay + 1] - zz)
    w = fdm_pick(0.45, 0.6)
    off, gap = np.zeros(zz.shape, np.float32), np.zeros(zz.shape, np.float32)
    for k in range(len(edges) - 1):
        j = np.cumsum(np.concatenate([[-24.0 - rng.uniform(0, 4)], rng.uniform(*block, 18)]))
        i = np.clip(np.searchsorted(j, X) - 1, 0, len(j) - 2)
        v = rng.uniform(-1, 1, len(j)) + rng.uniform(-0.3, 0.3)
        m = lay == k
        off[m] = v[i][m]
        gap[m] = np.minimum(X - j[i], j[i + 1] - X)[m]
    return off[:, None, :], np.maximum(np.clip(1 - dz / w, 0, 1), 0.85 * np.clip(1 - gap / w, 0, 1))[:, None, :]


def _basin(X, Y, b, k):
    """Signed distance (roughly, mm) to a basin's lobed outline, and the angle round it."""
    cx, cy, rx, ry, _ = b
    a = np.arctan2((Y - cy) / ry, (X - cx) / rx)
    q = np.hypot((X - cx) / rx, (Y - cy) / ry) / (1 + 0.06 * np.sin(3 * a + 1.9 * k) + 0.035 * np.sin(5 * a + k))
    return (q - 1.0) * min(rx, ry), a


def spring(seed=184):
    """The crag with the spring, the terraces and the bath as one field."""
    rng = np.random.default_rng(seed + 5)
    f = Field((-XI - 0.3, -12.8, FLOOR - 0.6), (XI + 0.3, 38.0, 31.0), config.vox(fdm_pick(0.23, 0.28)))
    X, Y, Z = (np.broadcast_to(a, tuple(f.n)).astype(np.float32) for a in f.grid())
    xs, ys = X[:, :, :1], Y[:, :, :1]
    fine = 0.22 * Noise3(1.6, seed + 1)(X, Y, Z) + 0.45 * Noise3(4.2, seed + 2)(X, Y, Z)
    x2, z2 = X[:, 0, :], Z[:, 0, :]
    o0, c0 = _bedding(x2, z2, rng, seed + 3, 0.15, (2.0, 6.4), (4.0, 13.0))
    o1, c1 = _bedding(x2, z2, rng, seed + 7, 0.32, (3.4, 6.4), (6.0, 15.0))
    # crag: battered front face, a crest highest over the spring, and a back that swells out through the wall
    top = 29.0 - 0.018 * (X - XS) ** 2 + 1.5 * Noise2(5.0, seed + 4)(xs, ys)
    face = 23.8 + 0.17 * Z - 0.010 * (X - XS) ** 2
    back = 37.2 - 4.0 * ((np.abs(X + 1.0 - 0.15 * Z) / 17.5) ** 4 + (np.clip(Z, 0, None) / (27.0 - 0.35 * X)) ** 5)
    rock = smax(face - Y - 0.95 * o0 - 1.5 * fine + 0.75 * c0, Y - np.minimum(back + 0.6 * o1 + 1.5 * fine - 0.9 * c1, 37.8), 0.6)
    rock = smax(rock, 0.8 * (Z - np.minimum(top + 0.6 * o0, 31.0)), 0.8)
    cleft = Ellipsoid((XS, face_y(ZS) - 0.4, ZS), (2.9, 3.2, 3.4), rot_matrix(0, 12, 0))(X, Y, Z)
    d = smax(rock, -(cleft + 0.5 * fine), 0.5)
    # boulders and rubble where the rock meets the walls
    for bx, by, br in ((-17.4, 21.0, 3.0), (17.6, 22.6, 2.9), (-18.0, 15.6, 2.2), (18.0, 16.6, 2.3), (17.8, 11.8, 1.5), (-18.0, 11.0, 1.4)):
        d = smin(d, Ellipsoid((bx, by, FLOOR + 0.4 * br), (br, br * 0.95, 1.25 * br))(X, Y, Z) - 0.8 * fine, 0.3)
    # the bath: water with rings running out from the foot of the terraces
    r = np.hypot(X - 1.0, Y - 9.5)
    lam, amp = fdm_pick(2.0, 2.8), fdm_pick(0.17, 0.22)
    wave = amp * np.sin(2 * math.pi * (r - 0.3 * np.sin(0.7 * X)) / lam) * np.exp(-r / 13.0) + 0.07 * Noise2(2.6, 5)(xs, ys)
    pool = np.maximum(0.9 * (Z - ZW - wave), np.maximum(np.abs(X) - PX, np.maximum(PY0 - Y, Y - 24.0)))
    d = np.minimum(d, pool)
    # terraces, lowest first: each a column of dripstone that spreads downwards, a rolled rim, still water inside
    for k, b in enumerate(BASINS):
        zt = b[4]
        q, a = _basin(X, Y, b, k)
        nf = round((b[2] + b[3]) * math.pi / fdm_pick(1.7, 2.6))
        low = np.clip((zt - Z) / 1.6, 0, 1)
        flute = fdm_pick(0.36, 0.42) * np.cos(nf * a + 0.9 * np.sin(4 * a + k)) * low
        sag = 0.55 * np.sin(1.15 * (zt - Z) + 1.4 * np.sin(3 * a + k)) * low          # curtains step out as they fall
        col = np.maximum(q - 0.17 * (zt - Z) - flute - 0.5 * sag - 0.3 * fine, Z - zt)
        rim = np.hypot(q, 0.9 * (Z - zt + 0.15)) - fdm_pick(0.72, 0.85) - 0.07 * np.cos(nf * a + 0.9 * np.sin(4 * a + k))
        d = smin(d, smin(col, rim, 0.5), 0.25)
        rr = np.hypot(X - b[0] - 0.3 * b[2], Y - b[1] - 0.4 * b[3])
        still = zt - 0.45 + 0.6 * amp * np.sin(2 * math.pi * rr / (0.85 * lam)) * np.exp(-rr / 5.0)
        d = smax(d, -np.maximum(q + 0.55, np.maximum(still - Z, Z - zt - 4.0)), 0.2)
    # the spring: a sheet from the cleft into the top basin, streaked, standing on the rock behind it
    zb = BASINS[-1][4]
    t = np.clip((ZS - 1.0 - Z) / (ZS - 1.0 - zb), 0, 1)
    front = face_y(ZS) - 1.2 - 3.0 * np.sqrt(t)
    pitch = fdm_pick(1.15, 1.7)
    xw = X + 0.4 * np.sin(0.5 * Z)
    streak = fdm_pick(0.22, 0.26) * np.sin(2 * math.pi * xw / pitch + 1.5 * np.sin(0.4 * Z)) + 0.3 * Noise3(1.1, seed + 6)(xw / 0.7, 0 * X, Z / 5.0)
    sheet = smax(front - Y - streak, np.abs(X - XS) - 1.8 - 0.9 * t, 0.6)
    sheet = smax(sheet, np.maximum(Z - ZS + 1.0 - 0.1 * np.sin(3 * Y), Y - face_y(ZS) - 4.0), 0.4)
    d = smin(d, np.maximum(sheet, zb - 1.5 - Z), 0.2)
    f.d = d.astype(np.float32)
    ops = []
    for _ in range(22):                                                # foam at the plunge
        s = float(rng.uniform(0.6, 1.05))
        ops.append(("add", Ellipsoid((XS + rng.uniform(-2.7, 2.7), face_y(ZS) - 4.4 + rng.uniform(-0.7, 0.6), zb - 0.3 + rng.uniform(-0.2, 0.4)),
                                     (s, s, 0.85 * s)), 0.15))
    # spill tongues over the rims, from each basin into the next one down
    for (x0, y0, z0), (x1, y1, z1) in (((-7.0, 18.9, 15.1), (-8.4, 17.6, 10.4)), ((4.0, 18.2, 15.1), (5.4, 17.2, 12.2)),
                                       ((4.6, 14.6, 12.2), (3.4, 13.6, 8.4)), ((-6.0, 13.8, 10.4), (-4.2, 12.0, 5.8)),
                                       ((0.4, 10.0, 8.4), (0.2, 8.0, 5.8)), ((11.4, 13.4, 12.2), (11.9, 11.2, 5.8))):
        e = np.array([y0 - y1, x1 - x0]) / math.hypot(x1 - x0, y1 - y0)
        for o in (-1.1, 0.0, 1.1):
            lo = np.array([x1 + e[0] * o * 1.2, y1 + e[1] * o * 1.2, z1])
            hi = np.array([x0 + e[0] * o, y0 + e[1] * o, z0 - 0.15 * abs(o)])
            mid = np.array([0.35 * hi[0] + 0.65 * lo[0], 0.35 * hi[1] + 0.65 * lo[1], hi[2] - 0.35 * (hi[2] - lo[2])])
            ops += [("add", Cone(hi, mid, 0.55, 0.65), 0.35), ("add", Cone(mid, lo, 0.65, 0.8), 0.35)]
    # kerb: two courses of fitted stones round the bath, broken joints, worn edges
    path = [((-PX, 14.0), (-PX, PY0)), ((-PX, PY0), (PX, PY0)), ((PX, PY0), (PX, 14.0))]
    for course, (za, zb_, wd) in enumerate(((FLOOR - 0.5, FLOOR + 2.7, 1.45), (FLOOR + 2.5, ZK, 1.7))):
        for (ax, ay), (bx, by) in path:
            L, ang = math.hypot(bx - ax, by - ay), math.degrees(math.atan2(by - ay, bx - ax))
            n = max(3, round(L / 4.4)) + course
            cuts = np.linspace(-1.2 if ay == by else 0, L + (1.2 if ay == by else 0), n + 1)
            cuts[1:-1] += rng.uniform(-0.7, 0.7, n - 1)
            for c0_, c1_ in zip(cuts[:-1], cuts[1:]):
                m, h = (c0_ + c1_) / 2 / L, (c1_ - c0_) / 2 - 0.12
                zt = zb_ + (rng.uniform(-0.25, 0.3) if course else 0)
                ops.append(("add", Box((ax + (bx - ax) * m, ay + (by - ay) * m, (za + zt) / 2), (h, wd + rng.uniform(-0.12, 0.12), (zt - za) / 2),
                                       0.55, rot_matrix(0, rng.uniform(-1.5, 1.5), ang + rng.uniform(-2, 2))), 0.0))
    for xa, xb in ((-5.4, -0.3), (0.0, 5.6)):                          # the step, two slabs
        ops.append(("add", Box(((xa + xb) / 2, PY0 - 3.3, FLOOR + 1.0), ((xb - xa) / 2, 1.9, 1.5 + 0.1 * (xa < -1)), 0.45), 0.0))
    ops.append(("sub", Ellipsoid((0, PY0 - 3.3, FLOOR + 4.85), (4.6, 2.4, 2.6)), 0.4))
    f.apply_ops(ops)
    f.d = np.maximum(f.d, np.maximum(np.abs(X) - XI - 0.15, FLOOR - 0.4 - Z)).astype(np.float32)
    f.fill_voids()
    return f.to_manifold().simplify(0.012)


def face_y(z):
    """y of the crag's face beside the spring at height z."""
    return 23.8 + 0.17 * z


def overflow(seed=184):
    """Outside, right: a stone spout through the wall and the flowstone its hot water has laid down below it."""
    yc, zc, x0 = -13.0, 10.5, W / 2
    f = Field((x0 - 0.6, yc - 8.5, -0.6), (x0 + 3.4, yc + 8.5, zc + 3.0), config.vox(fdm_pick(0.2, 0.26)))
    X, Y, Z = f.grid()
    u, v = Y - yc, np.clip((zc - Z) / zc, 0, 1)
    half = 1.2 + 5.4 * v ** 1.5
    a = np.clip(u / half, -1, 1)
    out = (0.95 + 1.45 * v ** 1.3) * np.sqrt(np.clip(1 - a ** 2, 0, 1)) + 0.42 * np.sin(1.7 * (zc - Z) + 0.9 * np.cos(3 * a)) * np.clip(4 * v, 0, 1)
    fl = fdm_pick(0.24, 0.28) * np.cos(2 * math.pi * a * 2.5 + 0.6 * np.sin(Z))
    d = np.maximum(X - x0 - 0.75 * out - 0.45 - fl * np.clip(4 * v, 0, 1), np.maximum(np.abs(u) - half, Z - zc))
    f.d = np.broadcast_to(np.maximum(0.8 * d, np.maximum(-Z, X - x0 - 2.9)), tuple(f.n)).astype(np.float32)
    f.apply_ops([("add", Box((x0 + 0.6, yc, zc + 0.4), (1.5, 1.7, 1.3), 0.4), 0.2),
                 ("sub", Cone((x0 + 0.2, yc, zc + 1.7), (x0 + 3, yc, zc + 1.2), 0.75), 0.15)])
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, np.broadcast_to(np.maximum(-Z, x0 - 0.4 - X), f.d.shape)).astype(np.float32)
    f.fill_voids()
    return f.to_manifold().simplify(0.01)


# ------------------------------------------------------------------ bathers
def macaque(at, s, yaw, towel, seed):
    """Snow macaque up to its chest in the water: heart-shaped bare face, eyes shut, thick ruff, arms folded in front."""
    f = Field((-4.4, -4.6, -1.0), (4.4, 4.2, 9.2), config.vox(0.16) / max(s, 0.8))
    E, C = Ellipsoid, Cone
    fur = [("add", E((0, 0.6, 0.6), (3.2, 2.7, 3.6)), 0), ("add", E((0, 0.3, 3.2), (2.5, 2.0, 1.6)), 0.8),
           ("add", E((0, -0.1, 5.4), (2.15, 1.95, 2.0)), 0.7),
           ("add", E((-1.6, -0.3, 4.7), (0.9, 1.0, 1.3)), 0.5), ("add", E((1.6, -0.3, 4.7), (0.9, 1.0, 1.3)), 0.5)]
    for q in (-1, 1):
        fur += [("add", C((q * 2.4, 0.2, 2.7), (q * 2.7, -1.9, 0.9), 1.05, 0.85), 0.5), ("add", C((q * 2.7, -1.9, 0.9), (q * 0.5, -3.0, 0.75), 0.85, 0.62), 0.3)]
    f.apply_ops(fur)
    X, Y, Z = f.grid()
    a = np.arctan2(X, -Y - 0.2)
    lock = np.sin(13 * a + 2.2 * np.sin(1.7 * Z) + 1.5 * Noise3(1.6, seed)(X, Y, Z)) * (0.6 + 0.4 * np.sin(2.3 * Z + 3 * np.sin(2 * a)))
    f.d = (f.d - fdm_pick(0.13, 0.16) * lock).astype(np.float32)
    face = [("sub", E((0, -2.3, 5.4), (1.6, 0.75, 1.6)), 0.15)]
    face += [("add", E((-0.5, -1.6, 5.65), (0.9, 0.8, 0.85)), 0.1), ("add", E((0.5, -1.6, 5.65), (0.9, 0.8, 0.85)), 0.1), ("add", E((0, -1.7, 5.0), (1.0, 0.85, 1.0)), 0.3), ("add", E((0, -2.3, 4.72), (0.82, 0.72, 0.62)), 0.3)]
    face += [("add", C((-0.8, -2.15, 6.15), (0.8, -2.15, 6.15), 0.2), 0.3)]
    for q in (-1, 1):
        face += [("add", E((q * 0.56, -2.3, 5.62), (0.4, 0.26, 0.3)), 0.06), ("add", E((q * 2.05, -0.2, 5.6), (0.35, 0.5, 0.6)), 0.1)]
        if not config.FDM:
            face += [("sub", C((q * 0.24, -2.6, 5.52), (q * 0.56, -2.62, 5.42), 0.13), 0.03), ("sub", C((q * 0.56, -2.62, 5.42), (q * 0.9, -2.45, 5.52), 0.13), 0.03), ("sub", E((q * 0.18, -3.0, 5.05), (0.12, 0.2, 0.12)), 0.03)]
    if not config.FDM:
        face += [("sub", C((-0.45, -2.88, 4.55), (0.45, -2.88, 4.55), 0.12), 0.03)]
    f.apply_ops(face)
    if towel:
        R = rot_matrix(4, 0, 8)
        f.apply_ops([("add", Box((0, -0.1, 7.25), (1.75, 1.25, 0.42), 0.3, R), 0.1), ("add", Box((0.05, -0.05, 7.85), (1.65, 1.15, 0.4), 0.3, R), 0.0)])
    f.d = np.maximum(f.d, np.broadcast_to(-0.8 - Z, f.d.shape)).astype(np.float32)
    f.fill_voids()
    m = f.to_manifold().simplify(0.008)
    ring = U([cyl(0, -0.4, -0.3, r, 0.3 + h, config.seg(48)) - cyl(0, -0.4, -1, r - w, 3, config.seg(48))
              for r, w, h in ((4.7, 0.75 / s, 0.32), (6.1, 0.75 / s, 0.22))]) if not config.FDM else None
    return U([m, ring]).scale((s, s, s)).rotate((0, 0, yaw)).translate((at[0], at[1], ZW))


# ------------------------------------------------------------------ furnishings
def steam(x, y, z, h, seed, r=1.5, drift=(0.6, 0.0)):
    """A plume of steam as a field: three strands wound into one swelling column that sways, leans with the draught
    and thins out to a hooked tip."""
    ph = seed * 1.7
    m = 2.4 * r + 0.4 * h
    f = Field((-m, -m, -0.6), (m, m, h + 1.0), config.vox(fdm_pick(0.17, 0.22)))
    X, Y, Z = f.grid()
    u = np.clip(Z / h, 0, 1)
    sway = 0.55 * r * np.sin(1.25 * math.pi * u) + 0.5 * r * np.sin(5.2 * u + ph) * u
    dx = X - drift[0] * (sway + 0.30 * h * u ** 2.2) - 0.35 * r * np.sin(4.4 * u + ph) * u
    dy = Y - drift[1] * (sway + 0.30 * h * u ** 2.2) - 0.35 * r * np.cos(4.4 * u + ph) * u
    R = r * (0.62 + 0.62 * np.sin(math.pi * np.clip(1.25 * u + 0.05, 0, 1)) ** 1.3) * np.clip(1.0 - u, 0, 1) ** 0.45 + fdm_pick(0.36, 0.5) * (u < 1)
    a = np.arctan2(dy, dx) - 5.4 * u - ph
    lobe = np.abs(np.cos(1.5 * a)) ** 0.8
    d = (np.hypot(dx, dy) - R * (0.70 + 0.36 * lobe)) * 0.72
    f.d = np.broadcast_to(np.maximum(d, np.maximum(-0.4 - Z, Z - h)), tuple(f.n)).astype(np.float32)
    f.fill_voids()
    return f.to_manifold().simplify(0.01).translate((x, y, z))


def grate(x, y, h, seed):
    """Round floor grate with a dressed kerb of eight stones and steam coming through it."""
    ring = cyl(x, y, FLOOR - 0.2, 3.1, 1.15, config.seg(48), r2=2.9) - cyl(x, y, FLOOR - 1, 1.9, 4, config.seg(40))
    g = fdm_pick(0.15, 0.25)
    ring = D(ring, [box(-g, g, 1.5, 4, FLOOR + 0.35, FLOOR + 2).rotate((0, 0, 45 * k + 20)).translate((x, y, 0)) for k in range(8)])
    b = fdm_pick(0.35, 0.5)
    bars = [box(x - 2.1, x + 2.1, y + o - b, y + o + b, FLOOR - 0.2, FLOOR + 0.7) for o in (-1.25, 0.0, 1.25)]
    return U([ring] + bars + [steam(x, y, FLOOR + 0.6, h, seed, 1.45, (-0.25 * np.sign(x), 0.5))])


def rock(c, r, rng, n=44):
    """Angular boulder: the hull of points scattered over an ellipsoid."""
    p = rng.normal(size=(n, 3))
    p = p / np.linalg.norm(p, axis=1, keepdims=True) * np.asarray(r) * rng.uniform(0.9, 1.0, (n, 1))
    return Manifold.hull_points(p + np.asarray(c))


def bench(s, y0, y1):
    """Thick, slightly uneven slab on two rough blocks against the side wall s."""
    xa, xb = sorted((s * (XI + 0.1), s * (XI - 4.0)))
    zt = FLOOR + 5.2
    slab = Manifold.batch_hull([box(xa, xb, y0 + 0.2, y1, zt - 1.3, zt - 0.3), box(xa + 0.25, xb - 0.25, y0 + 0.5, y1 - 0.4, zt - 1.6, zt)])
    legs = [Manifold.batch_hull([box(xa, xb, y - 1.3, y + 1.3, FLOOR - 0.2, FLOOR + 1.2), box(xa + 0.5, xb - 0.5, y - 1.0, y + 1.0, zt - 1.7, zt - 1.2)])
            for y in (y0 + 2.4, y1 - 2.4)]
    return U([slab] + legs), zt


def towels(x, y, z, n, rng):
    """Stack of folded towels, each a rounded fold open on one side."""
    out = []
    h = 0.95
    for i in range(n):
        w, l = 1.75 - 0.08 * i, 1.35 - 0.05 * i
        fold = Manifold.batch_hull([cyl_y(-w + h / 2, h / 2, h / 2, -l, l, config.seg(20)), box(w - 0.3, w, -l, l, 0, h)])
        if not config.FDM:
            fold = fold - (box(-w + h * 0.6, w + 1, -l - 1, l + 1, h / 2 - 0.12, h / 2 + 0.12) - box(-w, w - 0.35, -l + 0.35, l - 0.35, 0, h))
        out.append(fold.rotate((0, 0, rng.uniform(-9, 9))).translate((x, y, z - 0.08 + i * (h - 0.06))))
    return U(out)


def staved(x, y, z, r, h, rng, water=True):
    """Staved bucket with two hoops and a bail lying on its rim."""
    w = fdm_min(0.75, 1.1)
    b = cyl(x, y, z - 0.2, r * 0.86, h + 0.2, config.seg(48), r2=r)
    n = 12
    b = D(b, [box(-0.13, 0.13, r * 0.86 - fdm_pick(0.05, -0.1), r + 1, 0.2, h + 1).rotate((0, 0, 360 * k / n)).translate((x, y, z)) for k in range(n)])
    b = b - cyl(x, y, z + (0.72 * h if water else 0.8), r - w, h, config.seg(40))
    hoops = [cyl(x, y, z + q * h, r * (0.86 + 0.14 * q) + 0.2, fdm_pick(0.5, 0.7), config.seg(48)) - cyl(x, y, z + q * h - 1, r * 0.8, 4, 24) for q in (0.18, 0.66)]
    return U([b] + [q - cyl(x, y, z + 0.6, r - w, h, 32) for q in hoops])


def robe(x, y, zr, s, L, rng):
    """Bath robe hanging by its collar from a peg on side wall s: pleats that spread towards the hem, a belt."""
    parts = []
    n = 5
    for i in range(n):
        u = (i - (n - 1) / 2) / ((n - 1) / 2)
        top, low = np.array([x - s * 0.55, y + 0.75 * u, zr - 0.4]), np.array([x - s * (0.5 + 0.25 * (i % 2)), y + 2.0 * u + rng.uniform(-0.15, 0.15), zr - L + 0.35 * abs(u) + rng.uniform(0, 0.4)])
        parts.append(chain([top, 0.55 * top + 0.45 * low, low], [0.6, 0.66, 0.74], config.seg(18)))
    for q in (-1, 1):                                                  # sleeves
        parts.append(chain([(x - s * 0.7, y + q * 1.0, zr - 0.7), (x - s * 1.0, y + q * 1.75, zr - 3.2), (x - s * 1.1, y + q * 1.8, zr - 5.0)], [0.6, 0.66, 0.78], config.seg(18)))
    parts.append(chain([(x - s * 1.35, y - 1.3, zr - 5.3), (x - s * 1.45, y, zr - 5.6), (x - s * 1.35, y + 1.3, zr - 5.3)], fdm_pick(0.4, 0.55), 14))
    parts.append(rod((x, y, zr - 0.1), (x - s * 2.1, y, zr + 0.5), config.r_haft(0.5), 14))
    parts.append(Ell((x - s * 1.0, y, zr + 0.1), (0.75, 0.9, 0.5)))
    return U(parts)


def helmet(x, y, z):
    """Dwarf's iron cap on the bench: riveted brow band, crest and nose guard, cheek plates."""
    dome = Ell((x, y, z + 1.3), (1.9, 2.1, 2.3)) ^ box(-60, 60, -60, 60, z + 1.2, z + 9)
    band = cyl(x, y, z - 0.1, 2.15, 1.7, config.seg(48))
    crest = (cyl_x(0, 0, 1.0, -0.35, 0.35).scale((fdm_pick(1.0, 1.5), 2.35, 2.55)).translate((x, y, z + 1.3))) ^ box(-60, 60, -60, 60, z + 1, z + 9)
    nose = box(x - 0.45, x + 0.45, y - 2.5, y - 1.8, z - 0.1, z + 1.8)
    rivets = [Ell((x + 2.15 * math.cos(a), y + 2.15 * math.sin(a), z + 0.85), (0.32, 0.32, 0.32)) for a in np.arange(0, 6.28, math.pi / 5) + 0.3]
    horns = [chain([(x + q * 1.7, y, z + 1.7), (x + q * 2.7, y, z + 2.1), (x + q * 3.0, y, z + 3.4)], [0.75, 0.65, fdm_pick(0.35, 0.5)], 16) for q in (-1, 1)]
    return U([dome, band, crest, nose] + rivets + horns)


def axe(y, s):
    """Double-bitted axe leaning on side wall s, head up."""
    a, b = np.array([s * (XI - 2.2), y, FLOOR - 0.1]), np.array([s * (XI - 0.55), y + 0.8, FLOOR + 17.5])
    haft = rod(a, b, config.r_haft(0.55), 16)
    c = a + 0.87 * (b - a)
    t = fdm_pick(0.45, 0.6)
    parts = [haft, Ell(tuple(b), (0.75, 0.75, 0.75)), box(-0.85, 0.85, -0.9, 0.9, -1.3, 1.3).translate(tuple(c))]
    for q in (-1, 1):
        blade = Manifold.batch_hull([box(-0.8, 0.8, -0.1, 0.1, -1.0, 1.0)] + [
            box(-t / 2 - 0.05, t / 2 + 0.05, -0.1, 0.1, -0.1, 0.1).translate((0, q * (3.5 - 0.10 * h * h), h)) for h in np.linspace(-2.7, 2.7, 9)])
        blade = D(blade, [cyl_x(q * 1.75, z, 1.2, -3, 3) for z in (-2.75, 2.75)])
        parts.append(blade.translate(tuple(c)))
    for k in range(3):
        g = a + (0.18 + 0.05 * k) * (b - a)
        parts.append(Ell(tuple(g), (0.75, 0.75, 0.4)))
    return U(parts)


def curtain(rng):
    """Heavy door curtain on a rod inside the doorway, drawn aside and tied back."""
    y, zr = -YI + 1.1, FLOOR + 29.4
    parts = [cyl_x(y, zr, fdm_pick(0.55, 0.7), -10.4, 10.4, 20)]
    parts += [box(x - 0.7, x + 0.7, -YI - 0.1, y + 0.6, zr - 0.8, zr + 0.8) for x in (-10.2, 10.2)]
    n = 5
    for i in range(n):
        x0, xm, x1 = -9.2 + 1.1 * i, -9.6 + 0.62 * i, -9.6 + 1.0 * i
        dy = 0.35 * (i % 2)
        parts.append(chain([(x0, y + dy, zr), (0.6 * x0 + 0.4 * xm, y + dy, FLOOR + 22), (xm, y + dy, FLOOR + 14), (0.5 * (xm + x1), y + dy + 0.2, FLOOR + 7), (x1, y + dy, FLOOR + 0.6)],
                           [0.68, 0.72, 0.6, 0.78, 0.85], config.seg(18)))
        parts.append(cyl_x(y, zr, 0.95, x0 - 0.4, x0 + 0.4, 20))
    parts.append(chain([(-10.4, y + 0.3, FLOOR + 14.3), (-8.4, y + 1.1, FLOOR + 13.8), (-6.6, y + 0.4, FLOOR + 14.2)], fdm_pick(0.5, 0.6), 16))
    parts.append(box(-10.6, -6.4, -YI - 0.1, y + 0.2, FLOOR + 13.5, FLOOR + 14.9))
    return U(parts)


def interior(rng):
    parts = [curtain(rng), grate(-12.6, -28.2, 11.0, 3), grate(12.6, -28.2, 9.0, 8)]
    lb, zt = bench(-1, -24.0, -11.0)
    rb, _ = bench(1, -24.0, -11.0)
    parts += [lb, rb, towels(-17.5, -21.4, zt, 4, rng), towels(-17.4, -17.6, zt, 2, rng), helmet(17.0, -20.6, zt)]
    # a tunic folded beside the helmet, its belt rolled on top
    parts += [towels(17.6, -15.6, zt, 2, rng), cyl(17.6, -15.6, zt + 1.6, 1.0, 1.0, 28) - cyl(17.6, -15.6, zt + 2.1, 0.45, 2, 20)]
    parts.append(axe(-7.6, 1))
    # boots under the edge of the right bench
    for y in (-18.9, -16.6):
        parts.append(U([Manifold.batch_hull([Ell((14.0, y, FLOOR + 0.75), (1.2, 0.8, 0.85)), Ell((16.2, y, FLOOR + 0.75), (0.9, 0.75, 0.85))]),
                        cyl(16.2, y, FLOOR + 0.3, 0.85, 3.0, 24, r2=0.98) - cyl(16.2, y, FLOOR + 2.4, 0.5, 2, 20)])
                     ^ box(-60, 60, -60, 60, FLOOR - 0.3, 60))
    # peg rail with robes on the left wall, over the walkway
    zr = FLOOR + 17.5
    parts.append(box(-XI - 0.1, -XI + 0.9, -12.4, -4.6, zr - 0.8, zr + 0.8))
    parts += [robe(-XI + 0.7, y, zr, -1, L, rng) for y, L in ((-10.6, 11.0), (-6.2, 9.6))]
    # wash place on the right walkway: stool, bucket, ladle on the kerb
    st = [cyl(17.7, 1.6, FLOOR + 2.4, 1.6, 0.9, config.seg(36))]
    st += [rod((17.7 + 1.35 * math.cos(a), 1.6 + 1.35 * math.sin(a), FLOOR - 0.1), (17.7 + 0.8 * math.cos(a), 1.6 + 0.8 * math.sin(a), FLOOR + 2.6), fdm_pick(0.45, 0.55), 14)
           for a in (0.4, 2.5, 4.6)]
    parts += st + [staved(17.8, 6.2, FLOOR, 1.7, 3.6, rng), staved(-17.7, 4.4, FLOOR, 1.75, 3.0, rng)]
    lx, ly, lz = -13.6, -2.2, ZK + 0.35
    parts += [(Ell((lx, ly, lz + 0.35), (1.25, 1.25, 1.05)) - Ell((lx, ly, lz + 1.1), (0.8, 0.8, 0.75))) ^ box(-60, 60, -60, 60, lz - 1, lz + 1.0),
              rod((lx - 0.2, ly - 1.0, lz + 0.5), (lx - 0.6, ly - 5.4, lz + 0.35), config.r_haft(0.45), 14)]
    return U(parts)


# ------------------------------------------------------------------ roof
def slabs(length, slope, rng):
    """Uneven stone slabs in slope coordinates (a up the slope, b off it, e along the ridge): every slab has its own
    width, thickness, tilt and crooked butt, and laps the row below."""
    out, row, k = [], 5.3, 0
    n = int(round(slope / row))
    row = slope / n
    for k in range(n):
        a0, a1 = k * row, min((k + 1) * row + 1.3, slope)
        e = -length / 2
        first = True
        while e < length / 2 - 0.1:
            w = rng.uniform(4.6, 9.2) * (0.6 if first and k % 2 else 1.0)
            if length / 2 - e - w < 3.6:
                w = length / 2 - e
            g = fdm_pick(0.22, 0.32)
            ea, eb = e + g * (not first), e + w - g * (e + w < length / 2 - 0.1)
            t, tw = rng.uniform(1.35, 2.05), rng.uniform(-0.2, 0.2)
            s0, s1 = (0.0, 0.0) if k == 0 else rng.uniform(-0.55, 0.35, 2)
            c = min(0.9, 0.2 * (eb - ea)) * rng.uniform(0.3, 1.0, 2)
            pts = []
            for ee, s, tt in ((ea, s0, t - tw), (eb, s1, t + tw)):
                sg = 1 if ee == ea else -1
                cc = c[0 if sg > 0 else 1]
                pts += [(a0 + s + cc, -0.3, ee), (a0 + s + cc, tt - 0.4, ee), (a0 + s + cc + 0.4, tt, ee + 0.3 * sg), (a0 + s, -0.3, ee + sg * cc),
                        (a0 + s, tt - 0.4, ee + sg * cc), (a0 + s + 0.4, tt, ee + sg * (cc + 0.1)), (a1, -0.3, ee), (a1, 0.55, ee + 0.2 * sg), (a1, 0.3, ee)]
            out.append(Manifold.hull_points(np.array(pts, float)))
            e += w
            first = False
    return U(out)


def sign():
    """Bath sign for the front gable, face-local at z = 0: a round slab with three curls of steam over a bowl."""
    rd = 5.0
    disc = cyl_y(0, 0, rd, -1.1, 0.4, config.seg(72)) + (cyl_y(0, 0, rd, -1.7, 0.4, config.seg(72)) - cyl_y(0, 0, rd - 0.9, -3, 1, config.seg(72)))
    r = fdm_pick(0.4, 0.55)
    lines = [chain([(x + 0.42 * math.sin(1.75 * (z + 0.4)), -1.15, z) for z in np.linspace(-0.4, h, 18)], r, 14) for x, h in ((-1.9, 2.4), (0.0, 3.4), (1.9, 2.4))]
    bowl = (cyl_y(0, -0.9, 3.1, -1.6, 0, config.seg(48)) ^ box(-5, 5, -3, 1, -5, -1.1)) + box(-1.3, 1.3, -1.6, 0, -4.1, -3.4)
    return U([disc, bowl] + lines)


def steam_vent(z, rng):
    """Louvred stone vent astride the ridge: four piers, sloping louvres in the openings, a slab cap weighted with stones."""
    h, ht = 3.6, 6.6
    core = box(-h, h, -h, h, z - 5.5, z + ht)
    cuts, slats = [], []
    for a in (0, 90, 180, 270):
        cuts.append(box(-h + 1.4, h - 1.4, -h - 1, -h + 1.4, z + 2.0, z + ht - 0.8).rotate((0, 0, a)))
        for q in (2.0, 3.5, 5.0):
            slats.append(prism([(-h + 0.2, z + q), (-h + 0.2, z + q + 0.45), (-h + 1.6, z + q + 1.7), (-h + 1.6, z + q - 0.1)], -h + 1.2, h - 1.2)
                         .rotate((0, 0, a)))
    band = Manifold.batch_hull([box(-h - 0.05, h + 0.05, -h - 0.05, h + 0.05, z + ht - 1.0, z + ht - 0.99), box(-h - 0.9, h + 0.9, -h - 0.9, h + 0.9, z + ht - 0.1, z + ht)])
    cap = Manifold.batch_hull([box(-h - 1.1, h + 0.9, -h - 1.0, h + 1.1, z + ht - 0.05, z + ht + 0.9), box(-h - 0.7, h + 0.6, -h - 0.6, h + 0.7, z + ht, z + ht + 1.5)])
    zc = z + ht + 1.5
    stones = [rock((-2.4, -2.2, zc + 0.5), (1.4, 1.2, 1.1), rng), rock((2.5, 2.1, zc + 0.5), (1.3, 1.5, 1.2), rng), rock((2.4, -2.3, zc + 0.4), (1.0, 1.1, 0.9), rng)]
    mouth = cyl(-0.3, 0.3, zc - 0.3, 2.0, 0.9, 32, r2=1.7)
    return U([D(core, cuts), band, cap, mouth] + slats + stones + [steam(-0.3, 0.3, zc + 0.6, 9.0, 21, 1.8, (0.9, 0.35))])


def roof(seed):
    rng = np.random.default_rng(seed + 9)
    oe, og = 2.4, 2.0
    r, info = gable_roof(DP, W, HW, np.random.default_rng(seed + 1), kind="slate", gable="none", oe=oe, og=og)
    r_und, r_top = info["ridge_under"], info["ridge_top"]
    parts = [r]
    tri = [(-W / 2 + 0.2, HW + 0.2), (W / 2 - 0.2, HW + 0.2), (0, r_und + 0.2)]
    for s in (-1, 1):
        tex = drystone_texture(W, HW, r_und, np.random.default_rng(seed + 20 + s), quoins=False, proud=(0.3, 0.8))
        if s < 0:
            tex = tex - cyl_y(0, HW + 8.2, 5.3, -5, 0.1) + sign().translate((0, 0, HW + 8.2))
        parts.append(tex.rotate((0, 0, -90 if s < 0 else 90)).translate((s * DP / 2, 0, 0)) ^ prism(tri, s * DP / 2 - 2.3, s * DP / 2 + 2.3))
    xe, ye = DP / 2 + og, W / 2 + oe
    c45 = math.sqrt(0.5)
    tv = T / c45
    slope = ye / c45
    for s in (-1, 1):
        Dir, N = np.array([0, -s * c45, c45]), np.array([0, s * c45, c45])
        X = np.cross(Dir, N)
        O = np.array([0, s * ye, HW - oe + tv])
        parts.append(_slope_xf(slabs(2 * xe, slope, rng), O, X, Dir, N) ^ box(-xe, xe, -ye, ye, 0, 200))
        at = lambda a, b, e: O + a * Dir + b * N + e * X
        # a pole pegged across the slabs, with boulders laid against its upper side
        rp = fdm_pick(0.75, 0.85)
        for a in (7.0, 19.0):
            es = np.linspace(-xe + 0.8, xe - 0.8, 12)
            pole = [at(a + 0.25 * math.sin(0.21 * e + a), 1.95 + 0.12 * math.sin(0.5 * e), e) for e in es]
            parts.append(chain(pole, [rp * (1.12 - 0.02 * i) for i in range(len(es))], config.seg(20)))
            for e in np.arange(-xe + 5.0, xe - 3, 13.0):
                parts.append(rod(at(a - 0.9, 0.6, e), at(a - 0.75, 3.3, e), fdm_pick(0.5, 0.65), 14))
            e = -xe + 5.0 + rng.uniform(2, 4)
            while e < xe - 4.0:
                q = rng.uniform(1.6, 2.6)
                if a < 10 or abs(e) > 6.5:
                    parts.append(rock(at(a + rp + 0.75 * q, 1.2 + 0.7 * q, e), (q, q * 1.15, q * 0.95), rng))
                e += rng.uniform(5.5, 10.5)
    # ridge: saddle stones, each a little different, bedded on a continuous core
    zr = r_top + 1.0
    parts.append(prism([(-2.4, zr - 2.6), (2.4, zr - 2.6), (0.9, zr + 0.9), (-0.9, zr + 0.9)], -xe, xe))
    x = -xe
    while x < xe - 0.1:
        w = rng.uniform(4.8, 7.6)
        if xe - x - w < 3.5:
            w = xe - x
        g = fdm_pick(0.2, 0.3)
        h, y = rng.uniform(1.5, 2.1), rng.uniform(-0.2, 0.2)
        xa, xb = x + g * (x > -xe), x + w - g * (x + w < xe - 0.1)
        parts.append(Manifold.batch_hull([box(xa, xb, y - 3.4, y + 3.4, zr - 3.0, zr - 1.9), box(xa + 0.3, xb - 0.3, y - 1.1, y + 1.1, zr + h - 0.1, zr + h),
                                          box(xa, xb, y - 2.0, y + 2.0, zr + h - 1.2, zr + h - 1.1)]))
        x += w
    m = U(parts).rotate((0, 0, 90))
    return m + steam_vent(zr + 0.6, rng)


def bathhouse(seed=184):
    rng = np.random.default_rng(seed)
    walls = [wall_shell(rng, seed), spring(seed), overflow(seed), interior(np.random.default_rng(seed + 3)),
             macaque((8.6, 6.6), 1.0, 14, True, 4), macaque((3.0, 5.4), 0.7, -24, False, 9)]
    return {"walls": U(walls), "roof": roof(seed)}


bathhouse.open_view = (("roof",),)
bathhouse.open_az = (("from SE", -28.0), ("from SW", 28.0), ("from NE, towards the door", -152.0), ("from above", 0.01))

MTN_BATHHOUSE = {
    "mtn_bathhouse": ("Hot Spring Bathhouse", (2, 3), bathhouse),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/mtn_bathhouse.py",
#  "items": [
#   {"id": "village:mtn_bathhouse", "name": "Hot Spring Bathhouse", "kind": "building", "grid_w": 2, "grid_h": 3, "preview": "dnd-minis/previews/village/mtn_bathhouse.jpg", "function": "bathhouse",
#    "tags": {
#     "environment": ["mountain"],
#     "set": ["mountain"]}}
#  ]}
# ///
