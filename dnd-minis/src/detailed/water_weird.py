"""Water Weird, Large, 50 mm base: a serpent of living water rearing out of a sacred stone fountain, its
body a twisting column of rippling water that rises from the brimming basin, its head a blunt, eyeless
serpent's head of water with a gaping maw, spray fins streaming off its back, a second coil arching out
of the water, droplets and splashes flying from it.

Body: a single S-curved spine (cubic) laid as a tube of varied thickness (a swell low down, a pinch,
then the neck) from the water surface up to the head, wound with two spiralling current lines and
rolled with curling wave crests, and a ridge of spray fins down its back, each a wave crest breaking
forward over itself and flinging a droplet. A second, arching coil with its own current line dives back
into the pool. Head: a blunt serpent's head with a wide, gaping maw, hollow eye-dimples, water sluicing
back along it, a curling spray crest, and water streaming off the jaw in strands with drops gathering at
their ends. Splashes: crown splashes round where the body breaks the surface (a flaring wall of water,
its points flinging droplets) inside a ripple ring.

Base (flagstone): a temple floor with an octagonal stone fountain basin (a rim with carved panels, each
with a wave scroll and breaking-wave lines; chips knocked out of its top), its water surface level with
the rim. An overflow sheet with rolled edges spills over one side, down the wall, into a puddle. The
fountain's spout is a snapped-off stub of column jutting from the water, with a fallen chunk beside it.

Engraved HP 58 (SRD 5.1 Water Weird).

Conventions: millimetres, Z up, the weird faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Noise3, Sphere, field_from_ops
from detailed.bone_devil import _cubic, _frame_z
from detailed.canine import _n
from detailed.folk import Torus
from detailed.parts import bezier_tube_ops as _btube

META = {"name": "Water Weird", "diam": 50.0, "size": "L", "height": 50.0, "color": (120, 170, 196)}
TAGS = {"category": "monster", "race": "water weird", "creature_type": "elemental", "role": "guardian",
        "weapons": ["constrict"], "gear": ["fountain"], "armor": "none",
        "features": ["water body", "serpent form", "spray fins", "fountain"], "pose": "rearing from a fountain"}
HEAD_TOP = None


def bezier_tube_ops(p0, p1, p2, r0, r1, n=12, k=0.05):
    """`parts.bezier_tube_ops`, blended into what it grows from with k but with nearly hard joints along
    its length: a smooth union bulges where consecutive segments overlap, which beads a thin tube."""
    ops = _btube(p0, p1, p2, r0, r1, n=n, k=k)
    return ops[:1] + [(o, p_, min(k_, 0.03)) for o, p_, k_ in ops[1:]]


def _path(c, n):
    return [_cubic(c, t) for t in np.linspace(0, 1, n)]


def build(seed=1058):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.15)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    W = Z(4.2)  # water surface in the basin
    BR = 15.0  # basin inner radius
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(46.0)), h)
    # ---- the basin: an octagonal stone rim, water level with it, a spill over one side
    f.add(Cone(np.array([0, 0, Z(-2.0)]), np.array([0, 0, Z(-1.0)]), BR * 1.04, BR * 1.04), k=0.0)  # the water body
    Zw = f.grid()[2]
    f.d = np.maximum(f.d, np.broadcast_to(Zw, f.d.shape) - (W - 0.3)).astype(np.float32)  # flat water surface
    for j in range(8):
        a0, a1 = 2 * math.pi * j / 8, 2 * math.pi * (j + 1) / 8
        p0 = np.array([BR * 1.06 * math.cos(a0), BR * 1.06 * math.sin(a0)])
        p1 = np.array([BR * 1.06 * math.cos(a1), BR * 1.06 * math.sin(a1)])
        c = np.r_[(p0 + p1) / 2, Z(2.3)]
        tg = _n(np.r_[p1 - p0, 0])
        out = _n(np.r_[(p0 + p1) / 2, 0])
        Rr = np.stack([tg, out, np.array([0, 0, 1.0])], 1)
        L = np.linalg.norm(p1 - p0) / 2 + 0.9
        f.add(Box(c, np.array([L, 1.5, 2.6]), 0.3, Rr), k=0.2)
        f.sub(Box(c + out * 1.5 + np.array([0, 0, -0.2]), np.array([L - 2.0, 0.3, 1.4]), 0.2, Rr), k=0.05)  # carved panel
        pc_ = c + out * 1.25 + np.array([0, 0, -0.2])
        pts_s = [pc_ + tg * (0.3 * t * math.cos(t)) + np.array([0, 0, 0.3 * t * math.sin(t)]) for t in np.linspace(0.6, 3.6 * math.pi / 1.4, 14)]
        for q0, q1 in zip(pts_s[:-1], pts_s[1:]):  # a carved wave scroll in the panel
            f.add(Cone(q0, q1, 0.32, 0.32), k=0.06)
        for sg in (-1, 1):  # breaking-wave lines running out from it
            f.add(Cone(pc_ + tg * sg * 1.6 + np.array([0, 0, -0.5]), pc_ + tg * sg * (L - 2.4) + np.array([0, 0, 0.2]), 0.28, 0.28), k=0.06)
        for _ in range(2):  # wear: chips knocked out of the top edge
            q = c + tg * rng.uniform(-L + 0.5, L - 0.5) + out * rng.uniform(-1.2, 1.2) + np.array([0, 0, 2.6])
            f.sub(Sphere(q, rng.uniform(0.5, 0.8)), k=0.15)
    # water surface ripples (rings) round where the coils break the surface
    rises = [np.array([0.0, 2.0]), np.array([7.0, 8.0]), np.array([-6.0, 9.0])]
    X, Y, Zg = f.grid()
    # ---- the rearing body
    spine = _path([np.array([0.0, 2.0, W - 1.5]), np.array([1.5, 3.0, Z(20.0)]), np.array([-6.0, 0.0, Z(26.0)]),
                   np.array([-1.0, -9.0, Z(34.0)])], 44)
    n = len(spine)

    def rr(u):  # varied thickness: a swell low down, a pinch, then the neck
        return 3.3 - 1.6 * u + 0.45 * math.sin(u * 9.0 + 0.6) + 0.2 * math.sin(u * 23.0)
    for i in range(n - 1):
        f.add(Cone(spine[i], spine[i + 1], rr(i / (n - 1)), rr((i + 1) / (n - 1))), k=0.5)
    # spiralling current lines: two helical ridges winding up the column, each with a groove beside it
    cr = config.fdm_pick(0.38, 0.5)
    sc = [np.array([0.0, 2.0, W - 1.5]), np.array([1.5, 3.0, Z(20.0)]), np.array([-6.0, 0.0, Z(26.0)]), np.array([-1.0, -9.0, Z(34.0)])]
    for ph in (0.0, math.pi):
        prev = None
        for u in np.linspace(0.03, 0.9, 150):
            c0, c1 = _cubic(sc, u), _cubic(sc, min(u + 0.01, 1.0))
            tg = _n(c1 - c0)
            e1 = _n(np.cross(tg, (0.3, 0.2, 1.0)))
            e2 = np.cross(tg, e1)
            a = ph + u * 4.2 * 2 * math.pi
            dv = math.cos(a) * e1 + math.sin(a) * e2
            q = c0 + dv * rr(u) * 0.9
            if prev is not None:
                f.add(Cone(prev, q, cr * 1.35, cr * 1.35), k=0.35 if u < 0.04 else 0.04)  # a broad, smooth current swirling up the column
            prev = q
    for i in range(8, n - 6, 5):  # wave crests: curling lips rolling up the body
        u = i / (n - 1)
        tg = _n(spine[i + 1] - spine[i - 1])
        e1 = _n(np.cross(tg, (0.3, 0.2, 1.0)))
        a = rng.uniform(0, 2 * math.pi)
        dv = math.cos(a) * e1 + math.sin(a) * np.cross(tg, e1)
        q0 = spine[i] + dv * rr(u) * 0.9
        f.apply_ops(bezier_tube_ops(q0, q0 + dv * 1.3 + tg * 0.6, q0 + dv * 1.2 + tg * 1.6, 0.6, 0.4, n=6, k=0.25))
    # spray fins: curling wave crests down the back, each breaking forward over itself
    for i in range(6, n - 5, 3):
        tg = _n(spine[i + 1] - spine[i - 1])
        side = _n(np.cross(tg, np.array([0, -1.0, 0.3])))
        up = _n(np.cross(side, tg))
        if up[1] < 0:
            up = -up
        u = i / (n - 1)
        r = rr(u)
        base_ = spine[i] + up * r * 0.8
        hgt = 2.4 + 1.4 * math.sin(math.pi * u)
        c1 = base_ + up * hgt * 0.6 - tg * 0.8
        c2 = base_ + up * hgt - tg * 0.3
        c3 = c2 + tg * 1.0 - up * 0.5  # the lip curling over
        Fm = np.stack([side, tg, up], 1)
        f.add(Ellipsoid(base_ + up * hgt * 0.4 - tg * 0.4, (config.fdm_pick(0.5, 0.9), 1.9, hgt * 0.55), Fm), k=0.5)  # the wave's face
        f.apply_ops(bezier_tube_ops(base_ - tg * 1.2, c1, c2, 0.6, 0.55, n=6, k=0.3))
        f.add(Ellipsoid((c2 + c3) / 2, (config.fdm_pick(0.5, 0.7), 0.9, config.fdm_pick(0.45, 0.65)), np.stack([side, _n(c3 - c2), np.cross(side, _n(c3 - c2))], 1)), k=0.2)  # the curling lip
    # ---- the head: blunt serpent head, gaping maw, eye dimples, spray crest
    hc = spine[-1]
    hd = _n(spine[-1] - spine[-4])
    fwd = _n(hd + np.array([0, -0.6, -0.4]))
    up = _n(np.cross(np.cross(fwd, (0, 0, 1)), fwd))
    if up[2] < 0:
        up = -up
    side = _n(np.cross(fwd, up))
    Fh = np.stack([side, fwd, up], 1)
    P = lambda q: hc + Fh @ np.asarray(q, float)  # noqa: E731
    f.add(Ellipsoid(P((0, 1.0, 0.2)), (2.4, 3.4, 2.0), Fh), k=0.8)
    f.add(Ellipsoid(P((0, 2.8, -1.6)), (1.9, 2.4, 0.8), Fh), k=0.6)  # lower jaw
    f.sub(Ellipsoid(P((0, 3.6, -0.75)), (1.7, 2.4, 0.55), Fh), k=0.3)  # gaping maw
    for sx in (-1, 1):
        f.sub(Sphere(P((sx * 1.6, 1.8, 1.1)), 0.55), k=0.2)
        for j in range(3):
            q = P((sx * (0.9 + 0.4 * j), 3.2 - 0.7 * j, -0.3))
            f.add(Cone(q, q + Fh @ np.array([0, 0.2, -0.7]), 0.36, rf(0.3)), k=0.05)  # water fangs
    for j in range(4):  # spray crest, curling back
        q = P((0, 0.4 - 1.0 * j, 1.8 - 0.1 * j))
        tip_ = q + Fh @ np.array([0, -1.6, 1.6]) * (1.0 - 0.15 * j)
        f.apply_ops(bezier_tube_ops(q, q + Fh @ np.array([0, -0.3, 1.2]) * (1.0 - 0.15 * j), tip_, 0.6, config.fdm_pick(rf(0.34), 0.55), n=5, k=0.2))
    f.add(Ellipsoid(P((0, 1.6, -2.3)) + np.array([0, 0, -1.2]), (1.6, 0.55, 1.6), Fh), k=0.6)  # a curtain of water pouring off the jaw
    for sx in (-1, 1):  # two strands falling from its edges
        q0 = P((sx * 1.2, 1.8, -2.4))
        L = 4.5 + rng.uniform(0, 1.0)
        f.apply_ops(bezier_tube_ops(q0, q0 + np.array([0, 0.3, -L * 0.5]), q0 + np.array([sx * 0.3, 0.5, -L]), config.fdm_pick(0.55, 0.72), config.fdm_pick(0.4, 0.58), n=7, k=0.3))
    for sx in (-1, 1):  # water sluicing back along the head
        f.add(Ellipsoid(P((sx * 1.6, 0.2, 0.9)), (0.45, 2.2, 0.5), Fh), k=0.4)
    # ---- a second coil arching out of the pool and diving back in
    coil = _path([np.r_[rises[1], W - 1.5], np.array([10.0, 6.0, Z(13.0)]), np.array([-1.0, 13.0, Z(14.0)]),
                  np.r_[rises[2], W - 1.5]], 30)
    for i in range(len(coil) - 1):
        u = i / (len(coil) - 1)
        r = 1.6 + 0.7 * math.sin(math.pi * u)
        f.add(Cone(coil[i], coil[i + 1], r, r), k=0.4)
    prev = None
    for i in range(1, len(coil) - 1):  # a current line spiralling along the coil
        u = i / (len(coil) - 1)
        tg = _n(coil[i + 1] - coil[i - 1])
        e1 = _n(np.cross(tg, (0.3, 0.2, 1.0)))
        a = u * 3.0 * 2 * math.pi
        q = coil[i] + (math.cos(a) * e1 + math.sin(a) * np.cross(tg, e1)) * (1.6 + 0.7 * math.sin(math.pi * u)) * 0.98
        if prev is not None:
            f.add(Cone(prev, q, cr, cr), k=0.04)
        prev = q
    # ---- water texture
    X, Y, Zg = f.grid()
    band = (np.abs(f.d) < 0.7) & (np.broadcast_to(Zg, f.d.shape) > W - 0.8)
    n1 = Noise3(1.8, seed)
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    inside = np.hypot(Xb, Yb) < BR - 0.4
    f.d[band] = (f.d[band] + np.where(inside, 0.12 * n1(Xb, Yb, Zb * 0.5), 0.0)).astype(np.float32)
    # ---- splashes round where the body breaks the surface, ripple rings, flying droplets
    for ci, c in enumerate(rises):
        R0 = 3.4 if ci == 0 else 2.6
        f.add(Torus(np.r_[c, W - 0.2], (0, 0, 1), R0 + 2.3, config.fdm_pick(0.4, 0.55)), k=0.2)  # outer ripple
        for k_ in range(4):  # the crown's wall: a flaring sheet of water climbing round the body
            f.add(Torus(np.r_[c, W - 0.1 + 0.42 * k_], (0, 0, 1), R0 + 0.28 * k_, config.fdm_pick(0.45, 0.58)), k=0.15)
        nsp = 12 if ci == 0 else 9
        for j in range(nsp):  # its points, each flinging off a droplet
            a = 2 * math.pi * j / nsp + rng.uniform(-0.1, 0.1)
            dv = np.array([math.cos(a), math.sin(a), 0.0])
            p0 = np.r_[c, W + 1.3] + dv * (R0 + 0.85)
            tip_ = p0 + dv * 0.7 + np.array([0, 0, rng.uniform(1.0, 1.7)])
            f.add(Cone(p0, tip_, config.fdm_pick(0.5, 0.65), config.fdm_pick(rf(0.34), 0.55)), k=0.15)
            f.add(Sphere(tip_ + dv * 0.25 + np.array([0, 0, 0.35]), config.fdm_pick(0.42, 0.6)), k=0.12)
    # an overflow sheet spilling over the rim, down the basin's outer wall, into a puddle on the floor
    sa = math.radians(250)
    so = np.array([math.cos(sa), math.sin(sa), 0.0])
    st_ = np.cross((0, 0, 1), so)
    Fs = np.stack([st_, so, np.array([0, 0, 1.0])], 1)
    t_s = config.fdm_pick(0.4, 0.55)
    path = [np.array([BR - 1.0, 0, W - 0.2]), np.array([BR + 0.6, 0, W + 0.35]), np.array([BR + 1.9, 0, W + 0.05]),
            np.array([BR + 2.25, 0, W - 1.6]), np.array([BR + 2.2, 0, Z(1.6)]), np.array([BR + 3.0, 0, Z(0.25)])]
    path = [so * q[0] + np.array([0, 0, q[2]]) for q in path]
    for i in range(len(path) - 1):
        q0, q1 = path[i], path[i + 1]
        dz = _n(q1 - q0)
        nrm = _n(np.cross(dz, st_))
        w = 2.6 - 0.25 * i
        f.add(Box((q0 + q1) / 2, (w, t_s, np.linalg.norm(q1 - q0) * 0.5 + 0.25), t_s * 0.95, np.stack([st_, nrm, dz], 1)), k=0.2)
        for sg in (-1, 1):  # rolled edges of the sheet
            f.add(Cone(q0 + st_ * sg * w, q1 + st_ * sg * (w - 0.25), 0.45, 0.45), k=0.15)
    for x in (-1.2, 0.0, 1.2):  # streaks running down the falling sheet
        f.add(Cone(path[2] + st_ * x + so * 0.35, path[4] + st_ * x * 0.9 + so * 0.35, 0.28, 0.28), k=0.1)
    pud = so * (BR + 5.4) + np.array([0, 0, Z(0.0)])
    if np.linalg.norm(pud[:2]) > R_top - 4.2:
        pud[:2] = _n(pud[:2]) * (R_top - 4.2)
    f.add(Ellipsoid(pud, (4.0, 2.6, 0.45), Fs), k=0.5)  # the puddle
    f.add(Torus(pud + np.array([0, 0, 0.2]), (0, 0, 1), 1.6, 0.25), k=0.1)  # a ripple where the sheet lands
    # the fountain's broken spout: a stub of its column jutting from the water, snapped off
    spc = np.array([-6.5, -5.0])
    f.add(Cone(np.r_[spc, W - 1.0], np.r_[spc, W + 3.2], 1.6, 1.45), k=0.3)
    f.add(Torus(np.r_[spc, W + 1.2], (0, 0, 1), 1.55, 0.35), k=0.08)  # a moulded ring
    for j in range(config.fdm_pick(4, 0)):  # the jagged break (FDM: a clean snap)
        a = 2 * math.pi * j / 4 + 0.4
        f.sub(Box(np.r_[spc + 1.2 * np.array([math.cos(a), math.sin(a)]), W + 3.4 + 0.3 * j], (1.2, 1.0, 0.8), 0.05,
                  _rz(math.degrees(a)) @ np.array([[1, 0, 0], [0, math.cos(0.5), -math.sin(0.5)], [0, math.sin(0.5), math.cos(0.5)]])), k=0.05)
    if not config.FDM:
        f.sub(Cone(np.r_[spc, W + 1.5], np.r_[spc, W + 4.0], 0.5, 0.5), k=0.1)  # its bore
    f.add(Ellipsoid(np.r_[spc + np.array([-2.0, 1.8]), W + 0.1], (1.3, 0.8, 0.6), _rz(30)), k=0.2)  # a fallen chunk in the water
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(hc, (0, 0, 1), t_max=8.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else float(hc[2] + 2.5 - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        m_fig = max(parts, key=lambda q: q.volume())
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + m_fig


def _rz(deg):
    a = math.radians(deg)
    return np.array([[math.cos(a), -math.sin(a), 0], [math.sin(a), math.cos(a), 0], [0, 0, 1.0]])


def measure_height(m):
    """Top of the reared head above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/water_weird.py",
#  "items": [
#   {"id": "detail:water_weird", "name": "Water Weird", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "preview": "dnd-minis/previews/detail/water_weird.jpg", "hp": 58, "armor_class": 13, "challenge": 3.0, "stat_block": "Water Weird (Monster Manual 2014)", "engraved": "HP 58",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "damage": ["bludgeoning"],
#     "environment": ["temple", "water"],
#     "features": ["fountain", "serpent form", "spray fins", "water body"],
#     "gear": ["fountain"],
#     "immunity": ["poison"],
#     "pose": ["rearing from a fountain"],
#     "race": ["water weird"],
#     "resistance": ["bludgeoning", "fire", "piercing", "slashing"],
#     "role": ["guardian"],
#     "weapons": ["constrict"]}}
#  ]}
# ///
