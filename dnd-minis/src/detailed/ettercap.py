"""Ettercap, Medium, 25 mm base: a hunched spider-thing in humanoid shape crouched beside its web in a
dark forest, spindly arms raised with hooked claws, its fanged mandibles spread wide, a fat bulbous
abdomen sagging behind, a victim cocooned in silk hanging from the web strands.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`), thin and hunched, with a narrow
waist into a fat abdomen: transverse bands, a dorsal folium of chevrons (resin) and shaggy hair (`bodyfur.LockFur`),
three jointed spinnerets at its tip. Limbs: spindly with knobbly joints, stiff hair lying along the forearms and
shins (resin), long hooked claws (`ghoul._hand`), splayed three-clawed feet. Head: a bulbous dome with eight eyes in
a spider's layout, two separate chelicerae (basal segments with tooth rows, curved fangs) and palps. Chitin: a
cellular plate displacement over the torso and head (`_plates`).

Base (earth): an orb web (frame threads, radii at even angles, a capture spiral, guy lines) strung between two
broken stumps with bark furrows, splintered tops and roots; a victim hanging from the hub in a cocoon with its
shape under crossing silk wraps; a bone.

Engraved HP 44 (SRD 5.1 Ettercap).

Conventions: millimetres, Z up, the ettercap faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Field, Func, OpList, Sphere, field_from_ops
from detailed.bodyfur import LockFur, limb_regions
from detailed.canine import FurRegion, _n, _tip, fur_pass
from detailed.ghoul import _hand
from detailed.human import arm_ops, leg_ops, solve_pose, torso_ops
from detailed.parts import bezier_tube_ops, bone_ops

META = {"name": "Ettercap", "diam": 25.0, "size": "M", "height": 25.0, "color": (96, 90, 70)}
TAGS = {"category": "monster", "race": "ettercap", "creature_type": "monstrosity", "role": "ambusher",
        "weapons": ["claws", "bite", "web"], "gear": ["web", "cocoon"], "armor": "none",
        "features": ["mandibles", "eight eyes", "spider abdomen", "spines", "webs"], "pose": "crouched, claws raised"}
HEAD_TOP = None


def _ss(x):
    x = np.clip(x, 0.0, 1.0)
    return x * x * (3.0 - 2.0 * x)


def _cyl(c, r, h):
    """Flat-ended upright cylinder from c up to c + h."""
    c = np.asarray(c, float)
    return Func(lambda X, Y, Z: np.maximum(np.sqrt((X - c[0]) ** 2 + (Y - c[1]) ** 2) - r, np.abs(Z - c[2] - h / 2) - h / 2),
                c - np.array([r, r, 0.1]), c + np.array([r, r, h + 0.1]))


def _plates(f, seeds, mask_fn, groove, dome):
    """Chitin plates: a Worley (cellular) displacement of the surface band, grooved along the seams
    between neighbouring seed cells and gently domed in each plate's middle."""
    idx = np.nonzero(np.abs(f.d) < 0.45)
    P = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    m = mask_fn(P)
    sel = m > 1e-3
    d, _ = cKDTree(seeds).query(P[sel], k=2)
    gap = d[:, 1] - d[:, 0]
    disp = groove * _ss(1.0 - gap / 0.16) - dome * _ss(gap / 0.7)
    v = f.d[idx]
    v[sel] = v[sel] + m[sel] * disp
    f.d[idx] = v.astype(np.float32)


def _stump(c, r, h, rng):
    """A broken tree stump: flat-sided trunk with bark furrows, a jagged splintered top, flaring roots."""
    c = np.asarray(c, float)
    ops = [("add", _cyl(c, r, h), 0.0)]
    for j in range(9):  # bark furrows
        a = 2 * math.pi * j / 9 + rng.uniform(-0.15, 0.15)
        e = np.array([math.cos(a), math.sin(a), 0.0]) * (r + 0.05)
        ops.append(("sub", Cone(c + e + np.array([0, 0, 0.3]), c + e + np.array([0, 0, h - 0.4]), 0.16), 0.06))
    for j in range(7):  # splinters round the broken top
        a = 2 * math.pi * j / 7 + rng.uniform(-0.2, 0.2)
        e = np.array([math.cos(a), math.sin(a), 0.0]) * (r - 0.35)
        top = c + e + np.array([0, 0, h])
        ops.append(("add", Cone(top - np.array([0, 0, 0.6]), top + np.array([0, 0, rng.uniform(0.5, 1.6)]) + e * 0.1,
                                config.fdm_pick(0.5, 0.65), config.fdm_pick(0.3, 0.6)), 0.1))
    for j in range(4):  # flaring roots
        a = 2 * math.pi * (j + 0.3) / 4 + rng.uniform(-0.3, 0.3)
        e = np.array([math.cos(a), math.sin(a), 0.0])
        ops.append(("add", Cone(c + e * (r - 0.2) + np.array([0, 0, 1.4]), c + e * (r + 1.5) + np.array([0, 0, 0.05]), 0.55, rf_(0.35)), 0.35))
    return ops


def rf_(r):
    return config.r_feature(r)


def build(seed=4444):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.085)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    pose = {"scale": 0.9, "pelvis": (0.0, 1.8, Z(9.8)), "pelvis_rot": (18, 0, 0), "chest_rot": (28, 0, 8),
            "head_rot": (-30, 0, -6), "span_mul": 0.85, "arm_mul": 1.25, "head_scale": 1.0,
            "ankle": {-1: (-3.6, 3.4, Z(1.6)), 1: (3.4, -0.6, Z(1.6))},
            "toe": {-1: (-0.4, -1.0, 0.0), 1: (0.4, -1.0, 0.0)},
            "knee_pole": {-1: (-0.9, -0.6, 0.0), 1: (0.9, -0.6, 0.0)},
            "hand": {-1: (-6.0, -4.0, Z(18.0)), 1: (5.6, -5.6, Z(16.0))},
            "elbow_pole": {-1: (-1.0, 0.4, -0.5), 1: (1.0, 0.4, -0.5)}}
    J = solve_pose(pose)
    s = J["s"]
    Rp = J["Rp"]
    ops = torso_ops(J, belly=-0.5, chest_mul=0.85)
    Pp = lambda q: J["pelvis"] + Rp @ (np.asarray(q, float) * s)  # noqa: E731
    ac = Pp((0, 3.6, 0.6))
    arad = np.array([2.8, 3.4, 2.6]) * s
    ops.append(("add", Ellipsoid(ac, arad, Rp), 0.8))  # bulbous abdomen
    ops.append(("add", Ellipsoid(Pp((0, 1.3, 0.3)), np.array([1.3, 1.0, 1.2]) * s, Rp), 0.5))  # narrow pedicel waist into it
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=0.72, bare_forearm=True)
        ops += leg_ops(J, sx, trouser=0.72)
        ops += [("add", Sphere(J[("elbow", sx)], 0.72 * s), 0.2), ("add", Sphere(J[("knee", sx)], 0.9 * s), 0.25)]
        an, tf = J[("ankle", sx)], J[("toe", sx)]
        sd = np.cross(tf, (0, 0, 1))
        ball = np.array([an[0], an[1], Z(0.4)]) + tf * 1.0
        ops.append(("add", Cone(an, ball, 0.5, 0.42), 0.2))
        for a in (-1, 0, 1):
            d = _n(tf + sd * a * 0.6)
            ops += [("add", Cone(ball, ball + d * 1.3, 0.32, 0.28), 0.08),
                    ("add", Cone(ball + d * 1.3, ball + d * 2.0 + np.array([0, 0, -0.35]), 0.28, rf(0.25)), 0.04)]
    # ---- head: bulbous dome over a jutting face plate
    Rh = J["Rh"]
    hc = J["head"]
    hs = J["hs"]
    P = lambda q: hc + Rh @ (np.asarray(q, float) * hs)  # noqa: E731
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)  # noqa: E731
    ops += [("add", E((0, 0.2, 0.4), (1.9, 2.3, 2.0)), 0.0), ("add", E((0, -1.2, -0.9), (1.4, 1.2, 1.0)), 0.6),
            ("add", Cone(J["neck"] - np.array([0, 0, 0.6]), P((0, 0.3, -1.4)), 0.9 * s, 0.8 * s), 0.4)]
    hops = OpList()
    for sx in (-1, 1):
        wr = J[("wrist", sx)]
        _hand(hops, wr, _n(J[("hand", sx)] - J[("elbow", sx)] + np.array([0, 0, 0.4])), np.array([0, -0.6, -0.6]),
              s=1.0, spread=20.0, curl=48.0, talon=0.9)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(24.0)), h)
    f.apply_ops(ops)
    # ---- chitin plates over the torso and head dome (cellular seams), replacing the knobbled lumps
    pts = []
    for _ in range(140):
        d = _n(rng.normal(size=3))
        o = J["chest"] if rng.uniform() < 0.7 else hc
        tp = f.surface_point(o, d, t_max=8.0)
        if tp is not None:
            pts.append(tp)
    ch = J["chest"]

    def plate_mask(Pq):
        dsp = np.minimum(np.linalg.norm(Pq - ch, axis=1) / (3.4 * s), np.linalg.norm(Pq - hc, axis=1) / (2.6 * hs))
        da = np.linalg.norm((Pq - ac) @ Rp / arad, axis=1)
        return _ss((1.0 - dsp) / 0.2) * _ss((da - 1.05) / 0.15)
    _plates(f, np.array(pts), plate_mask, config.fdm_pick(0.09, 0.12), 0.04)
    # ---- coarse hair: shaggy on the abdomen, stiff and lying along the forearms and shins
    regs = [LockFur([(Pp((0, 1.8, 0.4)), Pp((0, 6.0, 0.3)), 3.0 * s)], Rp @ np.array([0, 1.0, -0.25]), 0.24, 0.38, 0.07, seed + 1)]
    segs = []
    for sx in (-1, 1):
        segs += [(J[("elbow", sx)], J[("wrist", sx)], 0.75), (J[("knee", sx)], J[("ankle", sx)], 0.8)]
    if not config.FDM:  # (on FDM the limb hair would only blur the 1 mm feet and claws)
        regs += limb_regions(segs, seed + 10, 0.2, 0.34, 0.07)
    fur_pass(f, regs, FurRegion([], (0, 0, -1), 0.3, 2.0, 0.0, seed + 20))
    # ---- abdomen: transverse bands, deeper over the back, and a dorsal folium of chevrons (resin)
    if not config.FDM:
        idx = np.nonzero(np.abs(f.d) < 0.45)
        Pq = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
        ql = ((Pq - ac) @ Rp) / arad
        on = _ss((1.25 - np.linalg.norm(ql, axis=1)) / 0.15) * _ss((ql[:, 1] + 0.55) / 0.2)
        top = _ss((ql[:, 2] + 0.2) / 0.5)
        band = _ss((np.sin(ql[:, 1] * 11.0 + 0.6) - 0.55) / 0.35)
        chev = _ss((np.sin((ql[:, 1] + 1.6 * np.abs(ql[:, 0])) * 14.0) - 0.4) / 0.4) * _ss((0.35 - np.abs(ql[:, 0])) / 0.12) * top
        f.d[idx] = (f.d[idx] + on * (0.07 * band * (0.4 + 0.6 * top) + 0.06 * chev)).astype(np.float32)
    for op, p, k in hops.ops:
        f.apply(p, op, k)
    # ---- eight eyes in a spider's layout: two big principal eyes, smaller laterals, a posterior arc
    for x, y, z, r in ((0.3, -2.13, 0.45, 0.46), (0.9, -1.9, 0.3, 0.33), (0.42, -1.72, 1.4, 0.34), (1.25, -1.2, 1.15, 0.3)):
        for sx in (-1, 1):
            q = P((sx * x, y, z))
            out = _n(q - P((0, 0.0, 0.3)))
            f.sub(Sphere(q + out * 0.05, rf(r) + 0.06), k=0.08)  # socket
            f.add(Sphere(q - out * 0.05, rf(r)), k=0.02)  # glossy dome
    # ---- two separate chelicerae: stout basal segments with tooth rows, curved fangs hooking inward
    for sx in (-1, 1):
        b0, b1 = P((sx * 0.55, -1.9, -1.35)), P((sx * 0.62, -2.35, -2.15))
        f.add(Cone(b0, b1, 0.55 * hs, 0.45 * hs), k=0.15)  # basal segment
        for j in range(3):  # teeth along its inner edge
            q = b0 + (b1 - b0) * (0.35 + 0.25 * j) + Rh @ np.array([-sx * 0.38, -0.1, 0.0]) * hs
            f.add(Cone(q, q + Rh @ np.array([-sx * 0.3, -0.1, -0.1]) * hs, rf(0.3), _tip(0.1)), k=0.03)
        f.apply_ops(bezier_tube_ops(b1, P((sx * 0.85, -2.95, -2.5)), P((sx * 0.48, -3.05, -3.05)), rf(0.38), rf(0.3), n=7, k=0.1))
        f.add(Cone(P((sx * 0.48, -3.05, -3.05)), P((sx * 0.32, -2.85, -3.3)), rf(0.3), _tip(0.1)), k=0.04)  # fang tip
        f.apply_ops(bezier_tube_ops(P((sx * 0.95, -1.75, -1.4)), P((sx * 1.35, -2.4, -1.9)), P((sx * 1.15, -2.55, -2.6)),
                                    rf(0.3), rf(0.3), n=5, k=0.06))  # palps, outside the fangs
        f.add(Sphere(P((sx * 1.15, -2.55, -2.6)), rf(0.36)), k=0.05)
    # ---- spinnerets: three jointed finger-like spinnerets and a small anal tubercle at the abdomen tip
    tipa = Pp((0, 6.75, -0.35))
    for sx in (-1, 0, 1):
        d = _n(Rp @ np.array([sx * 0.45, 0.8, -0.55 if sx else -0.25]))
        j0 = tipa + Rp @ np.array([sx * 0.35, 0, -0.15 if sx else 0.2])
        j1 = j0 + d * 0.55
        f.add(Cone(j0 - d * 0.2, j1, rf(0.42), rf(0.36)), k=0.08)
        f.add(Sphere(j1, rf(0.38)), k=0.03)
        f.add(Cone(j1, j1 + _n(d + np.array([0, 0, -0.3])) * 0.5, rf(0.34), rf(0.3)), k=0.03)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(hc, (0, 0, 1), t_max=4.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else None
    m_fig = f.to_manifold()
    # ---- an orb web between two broken stumps: frame threads, radii, a spiral, guy lines to the floor
    sA, sB = np.array([-8.6, 5.0, Z(0.0)]), np.array([8.2, 6.4, Z(0.0)])
    gops = _stump(sA, 1.35, 9.0, rng) + _stump(sB, 1.25, 7.0, rng)
    hub = np.array([-0.2, 6.2, Z(4.3)])
    frame = [sA + np.array([1.1, 0.1, 8.2]), sA + np.array([1.2, 0.1, 4.6]), sA + np.array([1.3, 0.2, 1.2]),
             np.array([-3.4, 6.2, Z(0.25)]), np.array([3.2, 6.6, Z(0.25)]), sB + np.array([-1.2, 0.0, 1.0]),
             sB + np.array([-1.1, 0.0, 3.8]), sB + np.array([-1.05, 0.0, 6.5])]
    tr = rf(0.27)
    loop = frame + frame[:1]
    for a_, b_ in zip(loop[:-1], loop[1:]):  # frame threads
        gops.append(("add", Cone(a_, b_, tr), 0.04))
    # radii: from the hub at even angles in the web's plane out to the frame
    ends = []
    for th in np.linspace(0, 2 * math.pi, 15)[:-1] + 0.1:
        dv = np.array([math.cos(th), math.sin(th)])
        best = None
        for a_, b_ in zip(loop[:-1], loop[1:]):
            A2, B2, O2 = a_[[0, 2]], b_[[0, 2]], hub[[0, 2]]
            M = np.array([dv, A2 - B2]).T
            if abs(np.linalg.det(M)) < 1e-9:
                continue
            tt, uu = np.linalg.solve(M, A2 - O2)
            if tt > 0 and -1e-6 <= uu <= 1 + 1e-6 and (best is None or tt < best[0]):
                best = (tt, a_ + (b_ - a_) * uu)
        if best is not None:
            ends.append(best[1])
    for e_ in ends:
        gops.append(("add", Cone(hub, e_, tr), 0.04))
    sp = []
    nsp = len(ends)
    for k in range(int(nsp * 4.2)):  # the capture spiral, widening from the hub
        fr = 0.2 + 0.72 * k / (nsp * 4.2)
        sp.append(hub + (ends[k % nsp] - hub) * fr)
    for a_, b_ in zip(sp[:-1], sp[1:]):
        gops.append(("add", Cone(a_, b_, tr), 0.04))
    for a_, b_ in ((frame[3], np.array([-5.6, 3.0, Z(0.2)])), (frame[4], np.array([5.4, 3.6, Z(0.2)])),
                   (frame[0], sA + np.array([-0.2, -1.6, 0.4]) + np.array([0, 0, 0.0]))):
        gops.append(("add", Cone(a_, b_, tr), 0.04))  # guy lines to the floor
    gops += bone_ops((4.0, -8.6, Z(0.4)), (7.4, -6.2, Z(0.4)), r=0.38, knob=0.65)
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    # ---- the cocoon: a victim's shape (head, shoulders, arms bound to the body, legs, a boot poking out)
    # under crossing wraps of silk, slung from the hub
    cc = hub + np.array([0.3, -0.2, -2.6])
    cops = [("add", Sphere(cc + np.array([0, 0, 2.0]), 0.75), 0.0),
            ("add", Ellipsoid(cc + np.array([0, 0, 1.05]), (1.2, 0.85, 0.6)), 0.45),
            ("add", Ellipsoid(cc + np.array([0, 0, 0.0]), (1.0, 0.8, 1.2)), 0.45),
            ("add", Ellipsoid(cc + np.array([0, 0, -1.5]), (0.85, 0.7, 1.15)), 0.4),
            ("add", Ellipsoid(cc + np.array([0, -0.1, -2.5]), (0.6, 0.6, 0.55)), 0.3),
            ("add", Cone(cc + np.array([0.25, -0.2, -2.7]), cc + np.array([0.35, -1.0, -2.85]), 0.42, 0.35), 0.1),  # boot toe
            ("add", Cone(cc + np.array([0, 0, 2.5]), hub, tr * 1.3), 0.15)]  # the hanging strand
    for sx in (-1, 1):
        cops.append(("add", Ellipsoid(cc + np.array([sx * 0.95, -0.05, 0.1]), (0.35, 0.45, 1.0)), 0.25))  # bound arms
    cops.append(("sub", Ellipsoid(cc + np.array([0, -0.75, -1.6]), (0.12, 0.2, 1.0)), 0.15))  # cleft between the legs
    cf = field_from_ops(cops, config.vox(0.08), pad=0.6)
    if not config.FDM:
        for direc in (1, -1):  # silk wraps spiralling both ways round the bundle, as raised strands
            prev = None
            for t in np.linspace(0, 1, 90):
                a = direc * 2 * math.pi * 7.0 * t
                o = cc + np.array([0, 0, 2.2 - 4.9 * t])
                q = cf.surface_point(o, (math.cos(a), math.sin(a), 0.25 * direc), t_max=3.0)
                if q is not None and prev is not None and np.linalg.norm(q - prev) < 0.9:
                    cf.add(Cone(prev, q, 0.12), k=0.03)
                prev = q
    else:
        for j in range(6):
            cf.add(Ellipsoid(cc + np.array([0, 0, -1.9 + 0.8 * j]), (1.1, 0.9, 0.35)), k=0.2)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + ground.to_manifold() + cf.to_manifold() + m_fig


def measure_height(m):
    """Top of the head above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ettercap.py",
#  "items": [
#   {"id": "detail:ettercap", "name": "Ettercap", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/ettercap.jpg", "hp": 44, "armor_class": 13, "challenge": 2.0, "stat_block": "Ettercap (SRD 5.1)", "engraved": "HP 44",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing", "poison", "slashing"],
#     "environment": ["forest", "jungle", "swamp"],
#     "features": ["eight eyes", "mandibles", "spider abdomen", "spines", "webs"],
#     "gear": ["cocoon", "web"],
#     "pose": ["crouched, claws raised"],
#     "race": ["ettercap"],
#     "role": ["ambusher"],
#     "weapons": ["bite", "claws", "web"]}}
#  ]}
# ///
