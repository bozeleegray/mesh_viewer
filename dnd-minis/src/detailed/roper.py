"""Roper, Large, 50 mm base: a cave predator that passes for a stalagmite, rearing among the real ones
on a cave floor, its single great eye open and its fanged mouth agape, six sticky tendrils lashing
out from its flanks: two coiled round a snatched adventurer's lantern and shield, one reaching
forward, the rest whipping out and down to the floor.

Body: a tall, tapering cone of grey stony hide (a twisted, lumpy taper under a layered noise with
horizontal ledges like dripstone), widening into a skirt of little feet that grips the floor. One big
eye high on the front in a heavy-lidded socket under a brow ridge; below it a wide mouth ringed with
long, uneven fangs. Six tendril roots in a ring of knobs round the upper body; each tendril is a
long, thin, tapering cord along a curve, beaded with sticky nodules.

Base (rocky): a cave floor with stalagmites of varying heights (one broken off), a rimstone pool,
a lantern and a round shield caught in tendrils, and scattered coins.

Engraved HP 93 (SRD 5.1 Roper).

Conventions: millimetres, Z up, the roper faces -Y, x > 0 is its left side.

Detail pass: a bigger eye in a deeper socket under a brow grown out of the stone (it read as a cap
brim); tendrils thick at the root and tapering hard, with sticky drips; two tight turns round the
lantern bail and two loops gripping the shield rim; dripstone rings and a ceiling-drip dimple on the
stalagmites; a dropped sword and a toppled boot.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, field_from_ops, frame, rot_matrix
from detailed.canine import _n, _tip
from detailed.folk import Torus
from detailed.gibbering_mouther import eye
from detailed.mummy import Band
from detailed.otyugh import bezier
from detailed.parts import sword_ops

META = {"name": "Roper", "diam": 50.0, "size": "L", "height": 36.0, "color": (138, 132, 124)}
TAGS = {"category": "monster", "race": "roper", "creature_type": "monstrosity", "role": "ambusher",
        "weapons": ["bite", "tendrils"], "gear": ["lantern", "shield", "coins"], "armor": "none",
        "features": ["stalagmite body", "single eye", "fanged mouth", "tendrils", "cave base"],
        "pose": "rearing, tendrils lashing"}
HEAD_TOP = None


def tendril(f, ctrl, r0, r1, rng, n=48):
    """Long tapering cord along a Bezier curve, beaded with sticky nodules."""
    rf = config.r_feature
    ts = np.linspace(0, 1, n)
    C = [bezier(ctrl, t) for t in ts]
    rs = [max(rf(r1), r0 + (r1 - r0) * t) for t in ts]
    for i in range(n - 1):
        f.add(Cone(C[i], C[i + 1], rs[i], rs[i + 1]), k=0.25 if i == 0 else 0.06)
    for i in range(4, n - 2, 4):
        u, v, _w = frame(_n(C[i + 1] - C[i - 1]))
        a = rng.uniform(0, 2 * math.pi)
        f.add(Sphere(C[i] + (math.cos(a) * u + math.sin(a) * v) * rs[i] * 0.7, rs[i] * 0.55 + 0.05), k=0.08)
    for i in (int(n * 0.45), int(n * 0.7)):  # a sticky drip hanging from the underside
        if C[i][2] < C[min(i + 3, n - 1)][2] + 3.0 and C[i][2] - rs[i] - 1.4 > 3.0:
            q = C[i] - np.array([0, 0, rs[i] * 0.8])
            f.add(Cone(q, q - np.array([0, 0, 1.0]), rf(0.32), rf(0.26)), k=0.1)
            f.add(Sphere(q - np.array([0, 0, 1.15]), rf(0.4)), k=0.08)
    return C


def build(seed=9393):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(0.12)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    nA, nB = Noise3(3.0, seed), Noise3(0.9, seed + 1)
    stone = lambda X, Y, Z_: 0.5 * nA(X, Y, Z_) + 0.14 * nB(X, Y, Z_) + 0.08 * np.sin(Z_ * 2.1 + 3.0 * nA(X, Y, Z_))  # noqa: E731
    # ---- the body: a twisted, lumpy taper with dripstone ledges, a skirt of little feet
    ops = []
    axis = [np.array([0.0, 1.0, Z(0.0)]), np.array([0.4, 0.6, Z(10.0)]), np.array([-0.2, -0.6, Z(20.0)]),
            np.array([-0.6, -1.4, Z(28.0)]), np.array([-0.8, -1.6, Z(34.0)])]
    radii = [7.6, 6.4, 5.2, 3.6, 1.4]
    for (a, ra), (b, rb) in zip(zip(axis[:-1], radii[:-1]), zip(axis[1:], radii[1:])):
        ops.append(("add", Displace(Cone(a, b, ra, rb), stone, 0.8), 1.5))
    for j in range(14):  # skirt of little feet
        a = 2 * math.pi * j / 14 + rng.uniform(-0.1, 0.1)
        d = np.array([math.cos(a), math.sin(a), 0.0])
        ops.append(("add", Ellipsoid(axis[0] + d * 7.6 + np.array([0, 0, 0.7]), (1.5, 1.2, 0.9),
                                     rot_matrix(0, 0, math.degrees(a))), 0.8))
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(40.0)), h)
    f.apply_ops(ops)
    # ---- the eye: big, heavy-lidded, under a brow ridge, high on the front
    ec = np.array([-0.3, -6.0, Z(23.0)])
    ep = f.surface_point(np.array([-0.3, -0.6, Z(23.0)]), (0, -1, 0.15), t_max=12.0)
    if ep is not None:
        en = _n(np.array([0, -1.0, 0.15]))
        f.sub(Sphere(ep + en * 0.5, 3.0), k=0.5)  # socket
        eye(f, ep - en * 1.7, en, 1.95, rng)  # a big eye (eye() enlarges its radius by 1.3)
        f.add(Displace(Ellipsoid(ep + np.array([0, 0.6, 3.0]), (3.8, 2.0, 1.3)), stone, 0.5), k=1.3)  # brow, grown out of the stone
    # ---- the mouth: wide, ringed with long uneven fangs
    mp = f.surface_point(np.array([-0.2, 0.6, Z(15.0)]), (0, -1, 0.0), t_max=12.0)
    if mp is not None:
        mn = np.array([0, -1.0, 0.0])
        f.sub(Ellipsoid(mp + np.array([0, 0.6, 0]), (3.6, 2.6, 2.2)), k=0.5)
        for j in range(18):
            t = 2 * math.pi * (j + rng.uniform(-0.2, 0.2)) / 18
            up = math.sin(t) > 0
            d = np.array([-0.1 * math.cos(t), -0.15, -1.0 if up else 1.0])
            q = None
            for sc in np.linspace(0.9, 1.5, 14):
                qq = mp + np.array([3.6 * sc * math.cos(t), 0.4, 2.2 * sc * math.sin(t)])
                if float(np.ravel(f.sample(qq[None, :]))[0]) < -0.25:
                    q = qq
                    break
            if q is None:
                continue
            f.add(Cone(q, q + _n(d) * rng.uniform(1.4, 2.4), rf(0.42), _tip(0.12)), k=0.08)
    # ---- tendril roots: a ring of knobs round the upper body
    roots = []
    for j in range(6):
        a = 2 * math.pi * j / 6 + 0.5
        d = np.array([math.cos(a), math.sin(a), 0.0])
        p = f.surface_point(np.array([-0.3, -0.4, Z(19.0)]), d, t_max=12.0)
        if p is not None:
            f.add(Sphere(p, 1.2), k=0.5)
            roots.append((p, d))
    lantern_c = np.array([-15.0, -9.0, Z(17.0)])
    shield_c = np.array([15.5, -4.0, Z(12.0)])
    ends = [lantern_c + np.array([0, 0, 2.6]), shield_c + np.array([0, 0.8, 0]), np.array([1.0, -21.0, Z(9.0)]),
            np.array([18.0, 10.0, Z(0.6)]), np.array([-4.0, 20.0, Z(0.6)]), np.array([-19.0, 6.0, Z(0.6)])]
    used = set()
    for e in ends:  # nearest unused root
        i = min((k for k in range(len(roots)) if k not in used),
                key=lambda k: np.linalg.norm(roots[k][0][:2] - e[:2]) - 3.0 * (roots[k][1][:2] @ _n(e[:2] - roots[k][0][:2])))
        used.add(i)
        p, d = roots[i]
        mid1 = p + d * 6.0 + np.array([0, 0, 5.0 + rng.uniform(-1, 2)])
        mid2 = (mid1 + e) / 2 + np.array([rng.uniform(-2, 2), rng.uniform(-2, 2), 3.0])
        tendril(f, [p, mid1, mid2, e], 1.3, 0.36, rng)  # thick at the root, tapering hard
    # coils round the lantern bail and the shield rim
    bc = lantern_c + np.array([0, 0, 2.4])  # two tight turns round the lantern bail
    hel = [bc + np.array([0.75 * math.cos(t), 0.75 * math.sin(t), 0.35 - 0.12 * t]) for t in np.linspace(0, 4 * math.pi, 26)]
    for q0, q1 in zip(hel[:-1], hel[1:]):
        f.add(Cone(q0, q1, rf(0.4)), k=0.08)
    sn = _n(np.array([0, -1.0, 0.2]))
    for a in (1.2, 1.9):  # loops gripping the shield rim
        rd = _n(np.array([math.cos(a), 0.0, math.sin(a)]) - sn * (sn @ np.array([math.cos(a), 0.0, math.sin(a)])))
        rp = shield_c + rd * 2.9
        f.add(Torus(rp, _n(np.cross(sn, rd)), 0.7, rf(0.42)), k=0.12)
    f.add(Cone(shield_c + np.array([0, 0.8, 0]), shield_c + _n(np.array([math.cos(1.5), 0, math.sin(1.5)])) * 2.9, rf(0.5), rf(0.42)), k=0.15)
    # ---- the snatched lantern and shield
    lc = lantern_c
    f.add(Box(lc, (0.9, 0.9, 1.3), 0.2), k=0.0)  # lantern body
    f.add(Cone(lc + np.array([0, 0, 1.3]), lc + np.array([0, 0, 2.0]), 0.95, 0.4), k=0.1)  # cap
    f.add(Torus(lc + np.array([0, 0, 2.4]), (1, 0, 0), 0.55, rf(0.24)), k=0.05)  # bail
    for sx in (-1, 1):
        for sy in (-1, 1):
            f.sub(Box(lc + np.array([sx * 0.95, sy * 0.0, 0]), (0.12, 0.55, 0.85), 0.05,
                      rot_matrix(0, 0, 0 if sy > 0 else 90)), k=0.03)  # windows
    f.add(Band(shield_c, (0, -1.0, 0.2), 3.0, 3.0, 0.45, rr=0.15), k=0.0)  # round shield
    f.add(Sphere(shield_c + np.array([0, -0.6, 0.1]), 0.9), k=0.2)  # boss
    f.add(Torus(shield_c + np.array([0, -0.4, 0.1]), (0, -1.0, 0.2), 2.85, rf(0.25)), k=0.05)  # rim
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.3)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(axis[2], (0, 0, 1), t_max=20.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else None
    m_fig = max(f.to_manifold().decompose(), key=lambda m: m.volume())  # safeguard against stray slivers
    # ---- cave floor: stalagmites, a rimstone pool, coins
    gops = []
    for (x, y, hgt, r, broken) in ((14.0, 12.0, 12.0, 2.4, False), (17.5, 6.0, 6.0, 1.6, False), (-13.0, 14.0, 9.0, 2.0, True),
                                  (-17.0, 9.5, 4.0, 1.3, False), (6.0, 18.0, 5.0, 1.5, False)):
        p0 = np.array([x, y, Z(-0.3)])
        top = p0 + np.array([rng.uniform(-0.5, 0.5), rng.uniform(-0.5, 0.5), hgt])
        gops.append(("add", Displace(Cone(p0, top, r, 0.25 if not broken else r * 0.55), stone, 0.8), 0.6))
        if broken:
            gops.append(("sub", Box(top + np.array([0, 0, 0.4]), (3, 3, 0.8), 0.0, rot_matrix(14, 6, 0)), 0.1))
        for t in np.linspace(0.18, 0.75, 4):  # dripstone rings: bulging bands of flowstone
            q = p0 + (top - p0) * t
            rr_ = r + ((0.25 if not broken else r * 0.55) - r) * t
            gops.append(("add", Torus(q, _n(top - p0), rr_ * 0.95, max(0.3, rr_ * 0.18)), 0.25))
        if not broken:  # the dimple a ceiling drip has worn in the tip
            gops.append(("sub", Sphere(top + np.array([0, 0, 0.15]), 0.3), 0.08))
    pc = np.array([8.0, -14.0, Z(0.2)])  # rimstone pool: a scalloped rim round a smooth floor
    for j in range(16):
        a = 2 * math.pi * j / 16
        gops.append(("add", Sphere(pc + np.array([3.6 * math.cos(a), 2.6 * math.sin(a), 0.1]), 0.6), 0.3))
    gops.append(("add", Ellipsoid(pc, (3.4, 2.4, 0.25)), 0.1))
    for _ in range(7):  # spilled coins
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(10.0, 15.0)
        c = np.array([r * math.cos(a) - 6.0, r * math.sin(a) * 0.6 - 8.0, Z(0.12)])
        if np.hypot(c[0], c[1]) < R_top - 2:
            gops.append(("add", Band(c, _n(np.array([rng.uniform(-0.3, 0.3), rng.uniform(-0.3, 0.3), 1.0])), 0.65, 0.65, 0.32, rr=0.08), 0.0))
    # the ambush's last victim: a dropped sword and a boot left lying on the floor
    sdir = _n(np.array([-0.9, 0.35, 0.0]))
    for op, p_, k_ in sword_ops(np.array([-3.0, -16.0, Z(0.55)]), sdir, blade_len=7.5, spin=90.0):
        gops.append((op, p_, k_))
    bt = np.array([-11.0, -12.5, Z(1.0)])
    gops.append(("add", Cone(bt, bt + np.array([1.4, 1.0, 0.2]), 1.0, 0.95), 0.2))  # boot shaft, toppled
    gops.append(("add", Ellipsoid(bt + np.array([-0.4, -0.9, -0.3]), (0.9, 1.6, 0.6), rot_matrix(0, 0, -35)), 0.25))  # foot
    gops.append(("add", Cone(bt + np.array([1.2, 0.85, 0.2]), bt + np.array([1.45, 1.05, 0.25]), 1.12), 0.05))  # cuff
    ground = field_from_ops(gops, config.vox(0.1), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.4)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the body above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/roper.py",
#  "items": [
#   {"id": "detail:roper", "name": "Roper", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 36.0, "preview": "dnd-minis/previews/detail/roper.jpg", "hp": 93, "armor_class": 20, "challenge": 5.0, "stat_block": "Roper (SRD 5.1)", "engraved": "HP 93",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing"],
#     "environment": ["caves", "underdark"],
#     "features": ["cave base", "fanged mouth", "single eye", "stalagmite body", "tendrils"],
#     "gear": ["coins", "lantern", "shield"],
#     "pose": ["rearing, tendrils lashing"],
#     "race": ["roper"],
#     "role": ["ambusher"],
#     "weapons": ["bite", "tendrils"]}}
#  ]}
# ///
