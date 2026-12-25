"""Troll Limb (#1169), Small, 25 mm base: a troll's severed right arm that has come back to life, dragging
itself across the rock on its claws.

SRD 5.2 (Troll Limb): Small giant, HP 14, Regeneration, Rend (slashing), and the trait Troll Spawn (within a
day it may grow into a whole troll). The figure shows those: the clawed hand digs into the ground in front, the
forearm rises to a knobbly elbow, and the upper arm falls back to the cut, where the regrowth has begun.

Arm: the build of the Troll (`troll.py`), at its scale: long and gaunt, with flexor and extensor bellies, tendons
to the wrist, biceps and triceps wasted to cords, a bony elbow, warts in clusters and a leathery skin texture.
Hand: `ghoul._hand`, long knuckled fingers with hooked talons, planted.

Cut end: a ragged lip of skin round a raw hollow, the snapped humerus standing out of it with a broken, cupped
end, and new flesh: sinews feeling their way down to the ground, where they prop the stump, budding lumps, and a
small new hand already opening on the upper side. Rocky base: a spatter pool under the cut, stones, claw
furrows behind the fingers.

Engraved HP 14 (SRD 5.2 Troll Limb).

Conventions: millimeters, Z up, the limb crawls toward -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Noise3, OpList, Sphere, rot_matrix
from detailed.canine import _n
from detailed.ghoul import _hand
from detailed.parts import bezier_tube_ops
from detailed.troll import _frame

META = {"name": "Troll Limb", "diam": 25.0, "size": "S", "height": 17.4, "color": (104, 128, 92)}
TAGS = {"category": "monster", "race": "troll", "creature_type": "giant", "role": "brute",
        "weapons": ["claws"], "gear": [], "armor": "none",
        "features": ["severed arm", "regeneration", "warty hide", "regrowing hand"],
        "pose": "crawling on its claws"}


def build(seed=1169):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    W = np.array([0.6, -1.0, Z(5.9)])  # wrist
    E = np.array([-1.3, 2.4, Z(15.0)])  # elbow
    S = np.array([1.3, 6.9, Z(9.0)])  # the cut
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(20.0)), config.vox(0.105))
    fa, ua = _n(W - E), _n(S - E)
    side = _n(np.cross(ua, fa))  # square to the plane of the bent arm
    ext_f, ext_u = _n(np.cross(fa, side)), _n(np.cross(ua, side))
    if ext_f[2] < 0:
        ext_f = -ext_f
    if ext_u[2] < 0:
        ext_u = -ext_u
    lerp = lambda a, b, t: a + (b - a) * t  # noqa: E731
    ops = [("add", Cone(E, W, 1.45, 0.95), 0.0),
           ("add", Cone(E, S, 1.4, 1.75), 0.6),
           ("add", Sphere(E, 1.55), 0.5),
           ("add", Ellipsoid(E - _n(fa + ua) * 0.85, (1.0, 1.0, 1.1), _frame(-(fa + ua), side)), 0.4)]  # olecranon
    for sx in (-1, 1):  # epicondyles
        ops.append(("add", Sphere(E + side * sx * 1.15 + fa * 0.3, 0.75), 0.4))
    for v, t, r in ((side * 0.9 + ext_f * 0.3, 0.3, (0.85, 0.8, 2.6)), (-side * 0.9 + ext_f * 0.2, 0.34, (0.85, 0.8, 2.4)),
                    (-ext_f, 0.33, (0.95, 0.75, 2.7)), (ext_f, 0.42, (0.6, 0.55, 2.4))):  # forearm bellies
        v = _n(v)
        ops.append(("add", Ellipsoid(lerp(E, W, t) + v * 0.85, r, _frame(fa, v)), 0.35))
    for v, t, r in ((ext_u, 0.5, (1.15, 0.85, 3.2)), (-ext_u, 0.55, (1.1, 0.95, 2.8)), (side, 0.72, (0.8, 0.8, 2.6)),
                    (-side, 0.68, (0.8, 0.8, 2.6))):  # triceps, biceps, the lower deltoid
        ops.append(("add", Ellipsoid(lerp(E, S, t) + v * 0.95, r, _frame(ua, v)), 0.35))
    f.apply_ops(ops)
    # ---- tendons down to the wrist, and two veins over the forearm
    for v in (ext_f, _n(ext_f + side), _n(ext_f - side), -ext_f):
        pts = [f.surface_point(lerp(E, W, t), v, t_max=4.0) for t in (0.55, 0.75, 0.97)]
        if all(p is not None for p in pts):
            for a, b in zip(pts[:-1], pts[1:]):
                f.add(Cone(a - v * 0.12, b - v * 0.12, rf(0.3)), k=0.2)
    # ---- the planted hand
    hops = OpList()
    fwd = _n((0.05, -0.86, -0.42))
    _hand(hops, W, fwd, (0.0, 0.42, -0.86), s=2.35, spread=17.0, curl=19.0, talon=1.25)
    f.add(Sphere(W, 1.0), k=0.5)
    f.apply_ops(hops.ops)
    # ---- warts in clusters, as on the troll
    for i in range(62):
        a, b = ((E, W), (E, S))[int(rng.integers(2))]
        ax = _n(b - a)
        o = lerp(a, b, rng.uniform(0.02, 0.86))
        d = rng.normal(size=3)
        d = _n(d - ax * (d @ ax))
        p = f.surface_point(o, d, t_max=4.0)
        if p is None or p[2] < Z(3.0):
            continue
        r = float(np.clip(rng.lognormal(math.log(0.36), 0.35), 0.28, 0.75))
        flat = rng.uniform(0.5, 0.85)
        f.add(Ellipsoid(p - d * r * flat * 0.3, (r, r * rng.uniform(0.8, 1.0), max(r * flat, rf(0.25))),
                        _frame(d, rng.normal(size=3))), k=0.2 + 0.2 * r)
        if rng.random() < 0.4:
            for _ in range(2):
                q = f.surface_point(o + ax * rng.uniform(-0.8, 0.8), _n(d + rng.normal(size=3) * 0.3), t_max=4.0)
                if q is not None and q[2] > Z(3.0):
                    f.add(Sphere(q - d * 0.1, rf(0.3)), k=0.12)
    # ---- leathery skin
    n1, n2 = Noise3(1.3, seed + 3), Noise3(0.5, seed + 4)
    band = np.abs(f.d) < 0.6
    Xb, Yb, Zb = [np.broadcast_to(g, f.d.shape)[band] for g in f.grid()]
    f.d[band] = (f.d[band] + 0.08 * n1(Xb, Yb, Zb) + 0.05 * np.abs(n2(Xb, Yb, Zb))).astype(np.float32)
    # ---- the cut: ragged lip, raw hollow, snapped bone
    e1 = side
    e2 = _n(np.cross(ua, e1))
    rim = S + ua * 1.25
    for j in range(11):
        a = 2 * math.pi * j / 11
        rr = e1 * math.cos(a) + e2 * math.sin(a)
        ln = rng.uniform(0.2, 1.0)
        f.add(Cone(rim - ua * 0.6 + rr * 1.6, rim + ua * ln + rr * 1.85, 0.62, rf(0.36)), k=0.25)  # torn skin
    f.sub(Ellipsoid(rim + ua * 0.9, (1.35, 1.35, 1.5), _frame(ua, e1)), k=0.25)
    b1 = rim + ua * 1.9 + e2 * 0.1
    f.add(Cone(rim - ua * 1.6, b1, 0.72, 0.68), k=0.2)  # humerus
    f.add(Sphere(b1, 0.82), k=0.15)
    f.add(Cone(b1 + e1 * 0.35, b1 + ua * 0.95 + e1 * 0.45, 0.42, rf(0.3)), k=0.08)  # splinter
    f.sub(Sphere(b1 + ua * 0.85 - e1 * 0.25, 0.48), k=0.08)  # marrow
    # ---- regrowth: sinews that reach the ground and prop the stump, buds, a small new hand
    for x, y in ((-3.4, 7.2), (5.4, 6.2), (3.4, 9.6), (-1.2, 9.9)):
        g = np.array([x, y, Z(0.1)])
        flat = np.array([g[0] - rim[0], g[1] - rim[1], 0.0])
        p0 = rim - ua * 0.2 + _n(np.array([flat[0], 0.0, -1.4])) * 1.5
        mid = (p0 + g) / 2 + _n(flat) * 1.0 + np.array([0, 0, 1.6])
        f.apply_ops(bezier_tube_ops(p0, mid, g, rf(0.6), rf(0.38), n=14, k=0.03))
        f.add(Ellipsoid(g, (0.95, 0.8, 0.5)), k=0.35)  # it spreads where it touches down
        for s_ in (-1, 1):  # rootlets
            d = _n(flat + s_ * 1.1 * np.cross(flat, (0, 0, 1.0)))
            q = g + d * 1.5
            if math.hypot(q[0], q[1]) < R_top - 0.8:
                f.add(Cone(g + (0, 0, 0.15), q + np.array([0, 0, 0.1]), rf(0.4), rf(0.32)), k=0.2)
    for a, t, r in ((0.4, -0.5, 0.75), (1.7, -1.3, 0.6), (2.6, -0.4, 0.7), (-0.9, -1.0, 0.65), (-2.0, -0.6, 0.6)):
        p = rim + ua * t + (e1 * math.cos(a) + e2 * math.sin(a)) * 1.9
        f.add(Sphere(p, r), k=0.3)  # budding lumps
    p = f.surface_point(lerp(E, S, 0.72), ext_u, t_max=4.0)
    if p is not None:
        up = _n((0.42, 0.0, 0.9))
        w2 = p + up * 1.9
        f.add(Cone(p - up * 0.6, w2, 0.95, rf(0.6)), k=0.5)
        nh = OpList()
        _hand(nh, w2, up, (-0.2, -1.0, 0.3), s=config.fdm_pick(1.05, 1.3), spread=24.0, curl=16.0, talon=0.5)
        f.apply_ops(nh.ops)
    # ---- ground: spatter pool, stones, claw furrows
    f.add(Ellipsoid((1.2, 9.0, Z(0.05)), (3.3, 1.9, 0.5)), k=0.3)
    for x, y, r in ((-3.9, 9.0, 0.6), (5.6, 8.2, 0.5), (-1.2, 6.2, 0.5)):
        f.add(Ellipsoid((x, y, Z(0.1)), (r, r * 0.8, 0.45)), k=0.15)
    for x, y, r in ((-7.2, 3.2, 2.1), (-8.6, 0.4, 1.2), (7.6, 1.4, 1.7), (6.9, -5.4, 1.1), (-6.4, -6.2, 0.9)):
        for q in (0.0, 0.35):  # two overlapping tilted blocks: an angular, broken stone
            M = rot_matrix(rng.uniform(-25, 25), rng.uniform(-25, 25), rng.uniform(0, 180))
            f.add(Box((x + q * r, y - q * r, Z(0.1 * r)), np.array([0.8, 0.62, 0.6]) * r * (1 - q * 0.5), 0.14 * r, M), k=0.1)
    X, Y, Zg = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    furrows = Field((-6.0, -8.5, H - 0.5), (6.0, 0.0, H + 1.2), config.vox(0.12))
    for x in (-2.6, -0.8, 1.0, 2.8):
        furrows.add(Cone((x, -6.6, Z(0.4)), (x * 0.8, -1.8, Z(0.75)), 0.45, 0.35), k=0.0)
    return (base - furrows.to_manifold()) + f.to_manifold()


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/troll_limb.py",
#  "items": [
#   {"id": "detail:troll_limb", "name": "Troll Limb", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 17.4, "preview": "dnd-minis/previews/detail/troll_limb.jpg", "hp": 14, "armor_class": 13, "challenge": 0.5, "stat_block": "Troll Limb (SRD 5.2)", "engraved": "HP 14",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["giant"],
#     "damage": ["slashing"],
#     "environment": ["arctic", "caves", "feywild", "forest", "grassland", "hills", "jungle", "mountain", "ruins", "swamp", "underdark"],
#     "features": ["regeneration", "regrowing hand", "severed arm", "warty hide"],
#     "pose": ["crawling on its claws"],
#     "race": ["troll"],
#     "role": ["brute"],
#     "weapons": ["claws"]}}
#  ]}
# ///
