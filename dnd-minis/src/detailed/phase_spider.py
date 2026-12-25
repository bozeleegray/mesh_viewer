"""Phase Spider, Large, 50 mm base: a giant, long-legged spider stepping out of the Ethereal Plane through
a shimmering rift in the air above a cavern floor, its front half solid and lunging with dripping fangs
bared, its abdomen and hind legs passing into the rift and gone, its shell cracking and breaking up into
shards and wisps where it crosses.

Body: a cephalothorax and a long, tapering abdomen, hairy and patterned with the Giant Spider's heart mark
and chevrons (`giant_spider._abdomen_relief`, `_abdomen_hair`). Eight legs are posed by forward kinematics
(`giant_spider._limb_points`) and built as the Giant Spider's podomeres (`_limb_ops`, pinched at the hinges,
with a pile of hair) with rows of spines (`_spines`), the front legs raised to strike. Head: glassy rimmed
eye lenses, hairy chelicerae, long curved fangs dripping venom, two pedipalps. Rift: a filled, shimmering
membrane of energy (a `Func` disc) with rippling rings, a ragged, flickering rim and crackling arcs. The
body past its plane is gone. Cracks break up the abdomen as it nears the rift, and shards and wisps of the
body stream into it.

Base (rocky): a cavern floor with rocks and stalagmites, web sheets (`membrane_ops`) slung between the rocks
and strung with radial and spiral threads, and a cocooned victim.

Engraved HP 32 (SRD 5.1 Phase Spider).

Conventions: millimetres, Z up, the spider faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.bone_devil import _frame_z
from detailed.canine import _n
from detailed.folk import Torus
from detailed.giant_spider import _abdomen_hair, _abdomen_relief, _limb_ops, _limb_points, _spines
from detailed.membrane import membrane_ops, polyline
from detailed.parts import bezier_tube_ops

META = {"name": "Phase Spider", "diam": 50.0, "size": "L", "height": 30.0, "color": (90, 80, 110)}
TAGS = {"category": "monster", "race": "phase spider", "creature_type": "monstrosity", "role": "ambusher",
        "weapons": ["bite"], "gear": [], "armor": "none",
        "features": ["eight legs", "fangs", "ethereal rift", "many eyes"], "pose": "lunging out of a rift"}
TOP = None


def build(seed=1032):
    global TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.13)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    rh = config.r_haft
    ceph = np.array([0.0, -2.0, Z(10.0)])
    abd = np.array([0.0, 8.5, Z(12.0)])
    rift_c = np.array([0.0, 7.0, Z(13.0)])
    amp = config.fdm_pick(0.07, 0.06)
    hair = Noise3(0.7, seed + 3)
    rel = _abdomen_relief(abd + np.array([0, -1.0, 0]))
    ahair = _abdomen_hair(abd, Noise3(0.9, seed + 7), amp * 1.2)
    ops = [("add", Ellipsoid(ceph, (4.0, 4.8, 2.6)), 0.0),
           ("add", Ellipsoid(ceph + np.array([0, -2.4, 0.8]), (2.6, 2.6, 2.0)), 1.0),  # head region
           ("add", Cone(ceph + np.array([0, 3.6, 0.3]), abd - np.array([0, 4.6, 0.4]), 1.4, 1.6), 0.6),
           ("add", Displace(Ellipsoid(abd, (4.6, 7.2, 4.2), rot_matrix(-10, 0, 0)), lambda X, Y, Z: rel(X, Y, Z) * 0.8 + ahair(X, Y, Z), 0.45), 0.8)]  # hairy, patterned
    # ---- legs
    hips = ((-3.0, -58.0, -6.0, 0.95), (-1.0, -25.0, -3.0, 0.9), (1.0, 18.0, 3.0, 0.88), (3.0, 52.0, 4.0, 1.0))
    lens0 = [1.2, 0.8, 8.0, 2.6, 6.6, 7.0, 2.8]
    elevs = [-10.0, 24.0, 54.0, 6.0, -30.0]
    ground = H + 0.45
    for s in (-1, 1):
        for i, (hy, yaw, ystep, sc) in enumerate(hips):
            hip = ceph + np.array([s * 3.2, hy, -0.9])
            if i == 0:  # front legs raised to strike
                pts = _limb_points(hip, s, -70.0, -8.0, [1.2, 0.8, 7.0, 2.4, 6.0, 4.0], [-10.0, 40.0, 70.0, 30.0, -10.0, -40.0], None)
            else:
                k = sc
                while True:
                    lens = [L * k for L in lens0]
                    lens[0], lens[1] = lens0[0], lens0[1]
                    pts = _limb_points(hip, s, yaw, ystep, lens, elevs, ground)
                    if max(np.hypot(*p[:2]) for p in pts) <= R_top - 1.6:
                        break
                    k *= 0.97
            # podomeres as in the Giant Spider: seamless tubes pinched at the hinges, swelling at the bellies,
            # with a pile of hair and rows of spines
            rj = [1.25, 1.1, 0.98, 1.0, 0.92, 0.74, 0.56, rh(0.45)][:len(pts)]
            if len(rj) < len(pts):
                rj += [rh(0.45)] * (len(pts) - len(rj))
            rj[-1] = rh(0.45)
            mids = [(1.32, 0.5), (1.06, 0.5), (1.26, 0.38), (1.08, 0.5), (0.98, 0.35), (0.7, 0.3), (0.56, 0.25)][:len(pts) - 1]
            _limb_ops(ops, pts, rj, mids, hair, amp)
            ops.append(("add", Ellipsoid(hip, (1.2, 1.2, 1.0)), 0.45))

            def r_of(j, rj=rj, mids=mids):
                return lambda t: rj[j] + (rj[j + 1] - rj[j]) * t + (mids[j][0] - rj[j]) * math.sin(math.pi * t) * 0.6
            if len(pts) > 6:
                if not config.FDM:
                    _spines(ops, pts[2], pts[3], r_of(2), rng, (0.0,), 1, 0.8, 0.45, 0.6, rake=0.25)
                    _spines(ops, pts[4], pts[5], r_of(4), rng, (-2.2, 2.2), 3, 0.9, 0.25, 0.85)
                    _spines(ops, pts[5], pts[6], r_of(5), rng, (-2.2, 2.2), 2, 0.75, 0.15, 0.6)
                else:
                    _spines(ops, pts[4], pts[5], r_of(4), rng, (-1.8, 1.8), 2, 1.1)
    # ---- head: eye cluster, chelicerae, fangs, pedipalps
    fr = ceph + np.array([0, -4.4, 0.2])
    for sx in (-1, 1):
        cc = fr + np.array([sx * 1.0, -0.6, -1.4])
        ops += [("add", Displace(Ellipsoid(cc, (1.2, 1.3, 1.8), rot_matrix(-20, 0, 0)), lambda X, Y, Z: 0.07 * hair(X * 2, Y * 2, Z), 0.08), 0.3)]  # hairy chelicerae
        f0 = cc + np.array([sx * 0.2, -0.6, -1.4])
        ops.append(("add", Sphere(f0, 0.72), 0.2))  # fang base
        fang = bezier_tube_ops(f0, f0 + np.array([0, -1.4, -1.3]), f0 + np.array([-sx * 1.0, -0.6, -2.5]), 0.72, rh(0.32), n=10, k=0.05)
        ops += fang[:1] + [(o_, p_, 0.03) for o_, p_, _k in fang[1:]]  # long curved fangs
        tip = f0 + np.array([-sx * 1.0, -0.6, -2.5])
        ops += [("add", Cone(tip, tip + np.array([0, 0, -0.9]), rh(0.36), rh(0.34)), 0.05),
                ("add", Sphere(tip + np.array([0, 0, -1.05]), config.fdm_pick(0.45, 0.6)), 0.05)]  # a drop of venom
        p0 = fr + np.array([sx * 1.8, -0.4, -0.8])
        ops += bezier_tube_ops(p0, p0 + np.array([sx * 0.6, -2.0, 0.6]), p0 + np.array([sx * 0.4, -3.4, -0.6]), 0.6, 0.45, n=8, k=0.1)  # pedipalps
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(34.0)), h)
    f.apply_ops(ops)
    for j, (x, z, r) in enumerate(((-0.8, 1.6, 0.55), (0.8, 1.6, 0.55), (-0.4, 2.2, 0.4), (0.4, 2.2, 0.4), (-1.5, 1.2, 0.35), (1.5, 1.2, 0.35),
                                   (-1.1, 2.5, 0.3), (1.1, 2.5, 0.3))):
        q = f.surface_point(ceph + np.array([x, -2.5, z - 0.6]), np.array([0, -1.0, 0.3]), t_max=6.0)
        if q is not None:  # glassy eye lenses, each set in a rim
            f.add(Sphere(q, r * 1.3), k=0.03)
            f.add(Torus(q - np.array([0, -1.0, 0.3]) * r * 0.25, _n(np.array([0, -1.0, 0.3])), r * 1.3, rf(0.27) if r > 0.4 else rf(0.25)), k=0.05)
    for j in range(5):  # ridges across the abdomen
        y = 4.0 + 2.2 * j
        f.add(Ellipsoid(abd + np.array([0, y - 8.5, 3.4 - 0.12 * (j - 2) ** 2]), (2.4 - 0.2 * abs(j - 2), 0.45, 0.6)), k=0.2)
    # ---- the rift: a filled, shimmering membrane of energy with rippling rings and a crackling edge; the
    # abdomen and hind legs pass into it and are gone, the shell breaking up into shards as it crosses
    rn = _n(np.array([0, 1.0, 0.1]))
    Fz = _frame_z(rn)
    X, Y, Zg = f.grid()
    beyond = (np.broadcast_to(Y, f.d.shape) > rift_c[1] + 0.4) & (np.broadcast_to(Zg, f.d.shape) > H + 0.5)
    rd = np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + ((np.broadcast_to(Zg, f.d.shape) - rift_c[2]) / 0.85) ** 2)
    inside = beyond & (rd < 8.6)
    f.d[inside] = np.maximum(f.d[inside], (np.broadcast_to(Y, f.d.shape)[inside] - (rift_c[1] + 0.4)))  # gone past the rift plane
    th0 = config.fdm_pick(0.42, 0.6)

    def rift_fn(Xa, Ya, Za):
        Xa, Ya, Za = np.broadcast_arrays(Xa, Ya, Za)
        d = np.stack([Xa - rift_c[0], Ya - rift_c[1], Za - rift_c[2]], -1)
        u, v, w = d @ Fz[:, 0], d @ Fz[:, 1], d @ Fz[:, 2]
        r = np.sqrt(u * u + (v / 0.85) ** 2)
        a = np.arctan2(v, u)
        rim = 8.8 + 0.5 * np.sin(7 * a) + 0.35 * np.sin(17 * a + 1.0)  # a ragged, flickering edge
        thick = th0 + 0.3 * np.clip(np.sin(2.4 * r - 1.0), 0, 1) ** 2 * (r < rim - 0.6)  # rippling rings
        return np.maximum(np.abs(w) - thick, (r - rim) * 0.8)
    f.add(Func(rift_fn, rift_c - 11.0, rift_c + 11.0), k=0.2)
    for j in range(14):  # crackling arcs flickering off the rim
        a = 2 * math.pi * j / 14 + rng.uniform(-0.1, 0.1)
        e0 = rift_c + (Fz[:, 0] * math.cos(a) + Fz[:, 1] * math.sin(a) * 0.85) * 8.6
        if e0[2] < H + 1.5:
            continue
        pts = [e0]
        for k_ in range(3):
            out = Fz[:, 0] * math.cos(a) + Fz[:, 1] * math.sin(a) * 0.85
            pts.append(pts[-1] + out * 0.9 + rn * rng.uniform(-0.6, 0.6) + np.cross(rn, out) * rng.uniform(-0.6, 0.6))
        for q0, q1 in zip(pts[:-1], pts[1:]):
            f.add(Cone(q0, q1, rf(0.34), rf(0.3)), k=0.03)
    # the dissolving shell: cracks breaking up the abdomen as it nears the rift, and wisps trailing into it
    if not config.FDM:
        for j in range(8):
            a = 2 * math.pi * j / 8
            q0 = abd + np.array([4.0 * math.cos(a), -1.6, 3.6 * math.sin(a)])
            tp = f.surface_point(abd, _n(q0 - abd), t_max=8.0)
            if tp is not None:
                tg = _n(np.cross(_n(q0 - abd), (0, 1.0, 0)))
                f.sub(Cone(tp - tg * 1.2, tp + tg * 1.2 + np.array([0, 0.8, 0]), 0.14, 0.14), k=0.04)
    for j in range(6):
        a = 2 * math.pi * j / 6 + 0.3
        q0 = abd + np.array([3.4 * math.cos(a), -0.6, 3.0 * math.sin(a)])
        tp = f.surface_point(abd, _n(q0 - abd), t_max=8.0)
        if tp is None:
            continue
        out = _n(q0 - abd)
        f.apply_ops(bezier_tube_ops(tp, tp + out * 1.2 + np.array([0, 0.8, 0]), np.array([tp[0] + out[0] * 1.8, rift_c[1] + 0.2, tp[2] + out[2] * 1.8]),
                                    rf(0.4), rf(0.3), n=6, k=0.05))  # a wisp of the body streaming into the rift
    for _ in range(18):  # shards drifting where the body crosses the rift
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(1.0, 6.0)
        q = rift_c + np.array([r * math.cos(a), rng.uniform(-0.4, 1.4), r * math.sin(a) * 0.85])
        if q[2] < H + 1.0:
            continue
        f.add(Box(q, np.array([0.5, 0.5, 0.5]) * rng.uniform(0.9, 1.4), 0.08, rot_matrix(*rng.uniform(0, 90, 3))), k=0.05)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    tp = f.surface_point(ceph, (0, 0, 1), t_max=6.0)
    TOP = float(tp[2] - H) if tp is not None else float(ceph[2] + 2.6 - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- cavern floor: rocks, webs, a cocoon
    gops = []
    rocks = [np.array([-16.0, -12.0, Z(0.5)]), np.array([17.0, -9.0, Z(0.5)]), np.array([-16.0, 13.0, Z(0.5)])]
    for c in rocks:
        gops.append(("add", Ellipsoid(c, (2.6, 2.2, 2.4)), 0.3))
    rocks += [np.array([-6.0, -19.0, Z(0.5)]), np.array([19.0, 3.0, Z(0.5)])]
    for c in rocks[3:]:
        gops.append(("add", Ellipsoid(c, (2.0, 1.8, 1.9)), 0.3))
    for c, hgt in (((-19.0, -4.0), 5.0), ((-12.0, 17.0), 3.6), ((11.0, -17.0), 4.2), ((20.0, -3.0), 2.6)):  # stalagmites
        cc_ = np.array([c[0], c[1], Z(0.0)])
        gops += [("add", Cone(cc_, cc_ + np.array([0.3, 0.2, hgt]), 1.4, rf(0.4)), 0.3), ("add", Ellipsoid(cc_, (2.0, 2.0, 0.8)), 0.4)]
    wt = config.fdm_pick(0.62, 1.0)
    for a, b in ((0, 1), (2, 0), (0, 3)):  # web sheets slung between the rocks and the floor, strung with radial and spiral threads
        p0, p1 = rocks[a] + np.array([0, 0, 1.8]), rocks[b] + np.array([0, 0, 1.8])
        mid = (p0 + p1) / 2
        low = np.array([mid[0] * 0.92, mid[1] * 0.92, Z(0.1)])
        A_ = polyline([p0, (p0 + low) / 2 + np.array([0, 0, -0.3]), low])
        B_ = polyline([p1, (p1 + low) / 2 + np.array([0, 0, -0.3]), low])
        gops += membrane_ops(A_, B_, wt, nu=6, nv=4, sag=0.6, hint=(0, 0, 1.0), closed=True, k=0.04)
        hub = (p0 + p1 + low) / 3
        for q in (p0, p1, low, (p0 + p1) / 2, (p0 + low) / 2, (p1 + low) / 2):
            gops.append(("add", Cone(hub, q, rf(0.36), rf(0.36)), 0.03))
        for u in (0.35, 0.7):
            ring = [hub + (q - hub) * u for q in (p0, (p0 + p1) / 2, p1, (p1 + low) / 2, low, (p0 + low) / 2)]
            for q0, q1 in zip(ring, ring[1:] + ring[:1]):
                gops.append(("add", Cone(q0, q1, rf(0.34), rf(0.34)), 0.03))
    cc = np.array([15.0, 8.0, Z(1.2)])
    gops.append(("add", Ellipsoid(cc, (2.0, 4.0, 1.6), rot_matrix(0, 0, -30)), 0.2))
    for j in range(7):
        q = cc + rot_matrix(0, 0, -30) @ np.array([0, -3.2 + 1.05 * j, 0])
        gops.append(("add", Torus(q, rot_matrix(0, 0, -30) @ np.array([0, 1.0, 0]), 1.6 - 0.25 * abs(j - 3) ** 1.2 * 0.6, 0.3), 0.05))
    gf = field_from_ops(gops, config.vox(0.12), pad=0.8)
    Xg, Yg, Zg = gf.grid()
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(Zg, gf.d.shape)).astype(np.float32)
    gf.d = np.maximum(gf.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.4)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + gf.to_manifold() + m_fig


def measure_height(m):
    """Top of the cephalothorax above the base top (legs and rift excluded)."""
    return TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/phase_spider.py",
#  "items": [
#   {"id": "detail:phase_spider", "name": "Phase Spider", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 30.0, "preview": "dnd-minis/previews/detail/phase_spider.jpg", "hp": 32, "armor_class": 13, "challenge": 3.0, "stat_block": "Phase Spider (SRD 5.1)", "engraved": "HP 32",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing"],
#     "environment": ["astral-plane", "caves", "ethereal-plane", "feywild", "forest", "grassland", "hills", "mountain", "ruins", "shadowfell", "underdark", "urban"],
#     "features": ["eight legs", "ethereal rift", "fangs", "many eyes"],
#     "pose": ["lunging out of a rift"],
#     "race": ["phase spider"],
#     "role": ["ambusher"],
#     "weapons": ["bite"]}}
#  ]}
# ///
