"""Guardian Naga, Large, 50 mm base: a great golden serpent with a serene, wise human face, coiled round
the open treasure chest of a temple it guards, its forepart reared high with a cobra's hood flared round
its neck, hissing a warning at an intruder, its scaled body banded with gold.

Body: a tapering tube laid along an uneven coil (one and a half turns, the inner loop riding up over the
outer, the tail tip curled and tucked in) that rises into a reared S-curve neck. The body has a cellular
scale texture, wide ventral plates up the front of the reared part and raised gold bands. Hood: a curved
shell wrapped round the neck, flaring behind the head and tapering into the body, hollowed and opened at
the front, ribbed, with eye-spot markings on its back and bands across its front face. Head: a human face
set in the hood, with a high brow, calm eyes, a straight nose and a small mouth open, hissing. A jewelled
circlet with a third-eye gem, and a long, pointed beard of scales. Treasure: an iron-bound chest raised
on a stone dais inside the coil, its lid thrown back on a heap of coins, gems and a goblet, with coins
spilled on the floor.

Base (flagstone): a temple floor with a carved step bearing a frieze of serpent coils, two fluted pillar
stumps with broken tops, and a standing brazier on a tripod with its bowl full of flames.

Engraved HP 127 (SRD 5.1 Guardian Naga).

Conventions: millimetres, Z up, the naga faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.bone_devil import _cubic, _frame_z
from detailed.canine import _n
from detailed.folk import Torus

META = {"name": "Guardian Naga", "diam": 50.0, "size": "L", "height": 40.0, "color": (200, 170, 90)}
TAGS = {"category": "monster", "race": "guardian naga", "creature_type": "monstrosity", "role": "guardian",
        "weapons": ["bite", "spit poison"], "gear": ["treasure chest"], "armor": "none",
        "features": ["serpent body", "cobra hood", "human face", "venom spit"], "pose": "coiled round a chest, reared, hissing"}
HEAD_TOP = None


def build(seed=1127):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.15)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    cc = np.array([0.0, 4.0, Z(0.0)])  # chest centre on the floor
    # coil round the chest, from the tail inward to where the neck rises
    coil = []
    for t in np.linspace(0, 1, 70):  # one and a half uneven turns, the inner loop riding up over the outer one
        a = math.radians(-70) + 2 * math.pi * 1.5 * t
        rr = 15.2 - 7.4 * t + 1.1 * math.sin(3.0 * a + 0.6)
        zz = 0.9 + 1.2 * t + (3.4 * math.exp(-((t - 0.78) / 0.12) ** 2)) + 0.5 * math.sin(a * 2)
        coil.append(cc + np.array([rr * math.cos(a), rr * math.sin(a), zz]))
    neck = [_cubic([coil[-1], coil[-1] + np.array([0, 2.0, 8.0]), np.array([0.0, 2.0, Z(24.0)]), np.array([0.0, -6.0, Z(29.0)])], t)
            for t in np.linspace(0, 1, 26)[1:]]
    body = coil + neck
    n = len(body)

    nc = len(coil)

    def rad(i):
        if i < nc:
            u = i / nc
            return 0.9 + 2.2 * min(1.0, u / 0.35) ** 0.8
        u = (i - nc) / max(1, n - 1 - nc)
        return 3.1 - 1.1 * u
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(44.0)), h)
    for i in range(n - 1):
        f.add(Cone(body[i], body[i + 1], rad(i), rad(i + 1)), k=0.5)
    # a full coat of overlapping scales: a cellular texture over the whole body
    band = np.nonzero(np.abs(f.d) < 0.5)
    Pk = f.lo + f.h * np.stack(band, 1).astype(np.float64)
    sc1, sc2 = Noise3(0.55, seed + 3), Noise3(0.55, seed + 4)
    cell = np.abs(np.sin(Pk[:, 0] * 3.1 + 2.0 * sc1(Pk[:, 0], Pk[:, 1], Pk[:, 2])) * np.sin(Pk[:, 1] * 3.1 + Pk[:, 2] * 1.7 + 2.0 * sc2(Pk[:, 0], Pk[:, 1], Pk[:, 2])))
    f.d[band] = (f.d[band] + config.fdm_pick(0.09, 0.07) * (cell - 0.5)).astype(np.float32)
    # wide ventral plates up the reared front, and raised gold bands round the body
    for i in range(len(coil), n - 3, 1):
        tg = _n(body[i + 1] - body[i - 1])
        front = _n(np.array([0, -1.0, 0]) - tg * (np.array([0, -1.0, 0]) @ tg))
        r = rad(i)
        f.add(Ellipsoid(body[i] + front * r * 0.78, (r * 0.95, 0.42, r * 0.26), np.stack([np.cross(tg, front), front, tg], 1)), k=0.1)
    for i in range(6, n - 4, 7):
        tg = _n(body[i + 1] - body[i - 1])
        f.add(Torus(body[i], tg, rad(i) + 0.05, config.fdm_pick(0.32, 0.45)), k=0.1)  # gold band
    for i in range(4, n - 6, 3):
        tg = _n(body[i + 1] - body[i - 1])
        up = _n(np.array([0, 0, 1.0]) - tg * tg[2]) if i < len(coil) else _n(np.array([0, 1.0, 0]) - tg * tg[1])
        r = rad(i)
        f.add(Ellipsoid(body[i] + up * r * 0.92, (0.7, 0.9, 0.35), np.stack([np.cross(tg, up), tg, up], 1) @ rot_matrix(0, 0, 45)), k=0.12)
    # ---- the hood and head
    hc = body[-1]
    hd = _n(body[-1] - body[-4])
    fwd = _n(np.array([0, -1.0, -0.15]))
    up = _n(hd - fwd * (hd @ fwd))
    side = _n(np.cross(fwd, up))
    Fh = np.stack([side, -fwd, up], 1)  # local -Y forward
    P = lambda q: hc + Fh @ np.asarray(q, float)  # noqa: E731
    # the hood: a curved shell wrapped round the neck like a cobra's, flaring wide behind the head and
    # tapering down into the body, ribbed, with eye-spot markings on the back and bands across the front
    ht = config.fdm_pick(0.75, 1.05)
    hood_c = P((0, 1.0, -3.0))
    f.add(Ellipsoid(hood_c, (5.0, 2.6, 6.4), Fh), k=0.6)
    f.sub(Ellipsoid(hood_c + Fh @ np.array([0, -1.4, 0.3]), (5.0 - ht, 2.6, 6.4 - ht), Fh), k=0.15)  # hollowed in front: a shell
    f.sub(Box(P((0, -5.0, -3.0)), np.array([7.0, 3.0, 8.0]), 0.1, Fh), k=0.2)  # opened at the front
    for i in range(n - 9, n - 1):  # the neck back inside the shell
        f.add(Cone(body[i], body[i + 1], rad(i), rad(i + 1)), k=0.4)
    for sx in (-1, 1):
        for j in range(3):  # hood ribs, curving round
            a = math.radians(28 + 30 * j)
            q1 = P((sx * 4.4 * math.sin(a), 0.4 + 0.9 * math.sin(a), -3.4 + 5.6 * math.cos(a)))
            f.add(Cone(P((0, 1.9, -3.4)), q1, 0.5, 0.36), k=0.2)
        f.add(Ellipsoid(P((sx * 2.3, 2.75, -1.5)), (1.2, 0.4, 1.4), Fh), k=0.1)  # eye-spot on the hood's back
        f.sub(Ellipsoid(P((sx * 2.3, 3.05, -1.5)), (0.55, 0.3, 0.65), Fh), k=0.05)
        for j in range(3):  # bands across the hood's front face
            z_ = -1.5 - 1.6 * j
            f.add(Cone(P((sx * 1.6, -0.1, z_)), P((sx * 3.8, 0.6, z_ + 0.6)), config.fdm_pick(0.3, 0.54), config.fdm_pick(0.3, 0.54)), k=0.1)
    f.add(Ellipsoid(P((0, -0.6, 0.0)), (2.0, 2.2, 2.4), Fh), k=0.6)  # the head
    f.add(Ellipsoid(P((0, -2.0, -0.9)), (1.4, 1.2, 1.4), Fh), k=0.5)  # face
    f.add(Ellipsoid(P((0, -2.3, 0.8)), (1.4, 0.4, 0.35), Fh), k=0.2)  # high brow
    f.add(Cone(P((0, -2.6, 0.4)), P((0, -3.1, -0.6)), 0.3, 0.42), k=0.15)  # straight nose
    for sx in (-1, 1):
        f.sub(Sphere(P((sx * 0.7, -2.6, 0.3)), 0.38), k=0.1)
        f.add(Sphere(P((sx * 0.7, -2.4, 0.28)), 0.3), k=0.04)
        f.add(Ellipsoid(P((sx * 1.1, -2.0, -0.4)), (0.5, 0.45, 0.4), Fh), k=0.2)  # cheekbones
    f.sub(Ellipsoid(P((0, -3.0, -1.5)), (0.45, 0.4, 0.3), Fh), k=0.08)  # mouth open to spit
    # a jewelled circlet round the brow with a third-eye gem, and a long beard of scales
    ring = []
    for j in range(18):
        a = 2 * math.pi * j / 18
        dv = Fh @ np.array([math.sin(a), -math.cos(a), 0.15])
        tp = f.surface_point(P((0, -0.6, 0.9)), _n(dv), t_max=5.0)
        if tp is not None:
            ring.append(tp)
    for q0, q1 in zip(ring, ring[1:] + ring[:1]):
        if np.linalg.norm(q1 - q0) < 2.0:
            f.add(Cone(q0, q1, config.fdm_pick(0.36, 0.54), config.fdm_pick(0.36, 0.54)), k=0.1)
    f.add(Ellipsoid(P((0, -2.75, 1.05)), (0.5, 0.35, 0.6), Fh), k=0.06)  # the third-eye gem
    f.add(Torus(P((0, -2.7, 1.05)), _n(Fh @ np.array([0, -1.0, 0.2])), 0.55, rf(0.28)), k=0.05)  # its setting
    f.add(Cone(P((0, -2.45, -2.0)), P((0, -2.1, -4.1)), 0.95, rf(0.34)), k=0.3)  # a long, pointed beard of scales
    if not config.FDM:
        for j in range(4):  # its scale rows
            z_ = -2.5 - 0.45 * j
            f.sub(Cone(P((-0.9 + 0.15 * j, -3.0, z_)), P((0.9 - 0.15 * j, -3.0, z_)), 0.08, 0.08), k=0.03)
    # tail tip: tapering rattle-less point resting on the floor
    tt, td = body[0], _n(body[0] - body[2])
    tq = tt + td * 1.6 + np.array([0, 0, -0.5])
    f.add(Cone(tt, tq, 0.9, 0.6), k=0.15)
    f.add(Cone(tq, tq + _n(np.cross(td, (0, 0, 1.0))) * -2.2 + np.array([0, 0, -0.3]), 0.6, rf(0.34)), k=0.1)  # the tip curled and tucked in
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(P((0, -0.6, 0.0)), (0, 0, 1), t_max=8.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else float(hc[2] + 2.4 - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- the treasure chest inside the coil, coins spilling; temple step, toppled brazier
    Rc_ = rot_matrix(0, 0, 15)
    dz = 1.6  # the chest stands on a stone dais inside the coil, raised into view
    gops = [("add", Box(cc + np.array([0, 0, 0.8]), np.array([5.4, 4.0, 0.8]), 0.2, Rc_), 0.0),
            ("add", Box(cc + np.array([0, 0, 2.2 + dz]), np.array([4.2, 2.8, 2.2]), 0.3, Rc_), 0.0),
            ("sub", Box(cc + np.array([0, 0, 4.0 + dz]), np.array([config.fdm_pick(3.6, 3.3), config.fdm_pick(2.2, 1.9), 1.6]), 0.2, Rc_), 0.05),  # the chest's open interior
            ("add", Box(cc + Rc_ @ np.array([0, 3.4, 6.6 + dz]), np.array([4.3, 0.6, 2.9]), 0.3, Rc_ @ rot_matrix(-12, 0, 0)), 0.05)]  # lid thrown back open
    for x in (-3.0, 0.0, 3.0):  # iron bands
        gops.append(("add", Box(cc + Rc_ @ np.array([x, 0, 2.2 + dz]), np.array([0.35, 2.95, 2.3]), 0.1, Rc_), 0.02))
    trng = np.random.default_rng(seed + 6)
    gops.append(("add", Ellipsoid(cc + np.array([0, 0, 4.2 + dz]), (3.8, 2.5, 1.6), Rc_), 0.4))  # treasure heaped above the rim
    for _ in range(16):  # coins on the heap
        q = cc + Rc_ @ np.array([trng.uniform(-3.0, 3.0), trng.uniform(-1.8, 1.8), 0]) + np.array([0, 0, 5.2 + dz])
        gops.append(("add", Cone(q, q + np.array([0, 0, 0.3]), 0.55, 0.55), 0.05))
    for q, r_ in (((1.4, -0.6), 0.6), ((-1.6, 0.4), 0.55)):  # gems
        gops.append(("add", Ellipsoid(cc + Rc_ @ np.array([q[0], q[1], 0]) + np.array([0, 0, 5.8 + dz]), (r_, r_, r_ * 1.2)), 0.05))
    gq = cc + Rc_ @ np.array([-0.4, 0.8, 0]) + np.array([0, 0, 5.6 + dz])  # a goblet in the heap
    gops += [("add", Cone(gq, gq + np.array([0, 0, 1.2]), 0.35, 0.35), 0.05), ("add", Ellipsoid(gq + np.array([0, 0, 1.6]), (0.7, 0.7, 0.55)), 0.1)]
    for _ in range(14):  # spilled coins
        q = cc + Rc_ @ np.array([rng.uniform(-3.5, 3.5), -4.4 - rng.uniform(0, 1.6), 0.2])
        gops.append(("add", Cone(q, q + np.array([0, 0, 0.3]), 0.55, 0.55), 0.03))
    gops.append(("add", Box((0, 18.0, Z(0.4)), np.array([20.0, 4.0, 0.9]), 0.3), 0.0))  # carved step
    for x in np.linspace(-15.0, 15.0, 7):  # a carved frieze of serpent coils along the step's face
        c_ = np.array([x, 13.95, Z(0.5)])
        gops.append(("add", Torus(c_, (0, 1.0, 0), 0.7, 0.22), 0.04))
        gops.append(("add", Cone(c_ + np.array([0.7, 0, 0]), c_ + np.array([2.4, 0, 0.3]), 0.22, 0.22), 0.04))
    for x in (-13.5, 13.5):  # temple pillar stumps on the step: base moulding, fluted shaft, broken top
        pc = np.array([x, 17.0, Z(1.3)])
        gops += [("add", Box(pc + np.array([0, 0, 0.5]), np.array([2.4, 2.4, 0.5]), 0.2), 0.05),
                 ("add", Cone(pc + np.array([0, 0, 1.0]), pc + np.array([0, 0, 8.5 + 1.5 * (x > 0)]), 1.8, 1.7), 0.1)]
        for j in range(10):
            a = 2 * math.pi * j / 10
            q = pc + np.array([1.8 * math.cos(a), 1.8 * math.sin(a), 0])
            gops.append(("sub", Cone(q + np.array([0, 0, 1.6]), q + np.array([0, 0, 8.0]), 0.3, 0.3), 0.04))
        gops.append(("sub", Box(pc + np.array([0, 0, 10.0 + 1.5 * (x > 0)]), np.array([3.0, 3.0, 1.6]), 0.1, rot_matrix(18, -12, 0)), 0.1))
    bc = np.array([-16.0, -9.0, Z(0.0)])  # a standing brazier on a tripod, its bowl full of flames
    for j in range(3):
        a = 2 * math.pi * j / 3
        gops.append(("add", Cone(bc + np.array([1.4 * math.cos(a), 1.4 * math.sin(a), 0.0]), bc + np.array([0, 0, 4.0]), config.fdm_pick(0.45, 0.6), config.fdm_pick(0.4, 0.56)), 0.1))
    gops += [("add", Ellipsoid(bc + np.array([0, 0, 4.6]), (2.0, 2.0, 0.9)), 0.2), ("sub", Ellipsoid(bc + np.array([0, 0, 5.3]), (config.fdm_pick(1.5, 1.2), config.fdm_pick(1.5, 1.2), 0.6)), 0.1),
             ("add", Torus(bc + np.array([0, 0, 5.1]), (0, 0, 1.0), 1.85, config.fdm_pick(0.3, 0.5)), 0.05)]
    for j in range(5):
        a = 2 * math.pi * j / 5
        q = bc + np.array([0.7 * math.cos(a), 0.7 * math.sin(a), 4.9])
        gops += [("add", Cone(q, q + np.array([0.2 * math.cos(a), 0.2 * math.sin(a), 1.6 + 0.4 * (j % 2)]), 0.6, rf(0.34)), 0.15)]
    gops.append(("add", Cone(bc + np.array([0, 0, 4.9]), bc + np.array([0, 0, 7.4]), 0.8, rf(0.34)), 0.2))
    ground = field_from_ops(gops, config.vox(0.12), pad=0.8)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.4)).astype(np.float32)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the head above the base top (hood excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/guardian_naga.py",
#  "items": [
#   {"id": "detail:guardian_naga", "name": "Guardian Naga", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 40.0, "preview": "dnd-minis/previews/detail/guardian_naga.jpg", "hp": 127, "armor_class": 18, "challenge": 10.0, "stat_block": "Guardian Naga (SRD 5.1)", "engraved": "HP 127",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing"],
#     "environment": ["astral-plane", "caves", "desert", "forest", "jungle", "mountain", "ruins", "temple"],
#     "features": ["cobra hood", "human face", "serpent body", "venom spit"],
#     "gear": ["treasure chest"],
#     "immunity": ["poison"],
#     "pose": ["coiled round a chest, reared, hissing"],
#     "race": ["guardian naga"],
#     "role": ["guardian"],
#     "weapons": ["bite", "spit poison"]}}
#  ]}
# ///
