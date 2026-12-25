"""Sea Hag, Medium, 25 mm base: a withered, fish-like crone of the drowned shallows, hunched on a
barnacled tide-rock with one webbed claw raised to cast her dreadful gaze and the other gripping a
gnarled driftwood staff hung with shells, her hair a mass of dripping kelp, her rags of netting and
weed trailing into a tide pool.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `head_ops`), bony and hunched,
with a hump, thin limbs, webbed long-fingered claws (`ghoul._hand`, the raised one spread wide with webs
between the fingers), splayed webbed feet, a pocked hide, and warts and barnacles crusting the face and
shoulders. Head: a long, lank, fish-like face with great bulging eyes in fleshy rims, a wide gaping fish
mouth between thick lips with needle teeth, gill slits on the neck and a ragged fin crest. Hair and rags:
flat, wavy kelp fronds with gas bladders (`kelp_ops`). Clothing: a draped mesh of knotted fishing net over
the shoulders and hump, with loose ends hanging. Staff: a twisted driftwood staff with a crook, hung with
shells.

Base (rocky): a pitted, eroded tide-rock with barnacles, mussel clusters and seaweed draped over it, a tide
pool with flat water and ripples inside a rocky lip, a crab and a starfish.

Engraved HP 52 (SRD 5.1 Sea Hag).

Conventions: millimetres, Z up, the hag faces -Y, x > 0 is her left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Noise3, OpList, Sphere, field_from_ops
from detailed.bone_devil import _frame_z
from detailed.canine import _n
from detailed.folk import Torus
from detailed.ghoul import _hand
from detailed.human import arm_ops, fist_ops, head_ops, leg_ops, solve_pose, torso_ops
from detailed.membrane import membrane_ops, polyline
from detailed.parts import bezier_tube_ops

META = {"name": "Sea Hag", "diam": 25.0, "size": "M", "height": 25.0, "color": (96, 120, 100)}
TAGS = {"category": "monster", "race": "sea hag", "creature_type": "fey", "role": "witch",
        "weapons": ["claws", "dreadful gaze", "staff"], "gear": ["staff", "fishing net", "shells"], "armor": "none",
        "features": ["webbed claws", "kelp hair", "bulging eyes", "gills", "fin crest", "barnacles"], "pose": "hunched on a rock, claw raised"}
HEAD_TOP = None


def kelp_ops(p0, p1, p2, width, rng, n=10, t=None, bladders=True, hint=(0, -1.0, 0)):
    """A flat, wavy kelp frond along a quadratic Bezier: a ribbon of thin rounded plates of even thickness,
    rippling side to side, narrowing to a ragged tip, with gas bladders along it. Nearly hard joints along
    its length (a smooth union of overlapping segments beads a ribbon)."""
    t = config.fdm_pick(0.34, 0.62) if t is None else t
    p0, p1, p2 = (np.asarray(q, float) for q in (p0, p1, p2))
    ts = np.linspace(0, 1, n + 1)
    pts = [(1 - u) ** 2 * p0 + 2 * (1 - u) * u * p1 + u * u * p2 for u in ts]
    ph = rng.uniform(0, 2 * math.pi)
    ops = []
    for i in range(n):
        a, b = pts[i], pts[i + 1]
        zz = _n(b - a)
        xx = _n(np.cross(zz, hint)) if np.linalg.norm(np.cross(zz, hint)) > 1e-3 else _n(np.cross(zz, (1.0, 0, 0)))
        tw = 0.3 * math.sin(ph + 1.6 * ts[i])  # the frond twists gently as it hangs
        xr = xx * math.cos(tw) + np.cross(zz, xx) * math.sin(tw)
        w = max(width * (1.0 - config.fdm_pick(0.55, 0.3) * ts[i]), t * 1.4) * (0.85 + 0.15 * math.sin(ph + 7.0 * ts[i]))
        c = (a + b) / 2 + xr * 0.12 * math.sin(ph + 4.0 * ts[i])
        ops.append(("add", Box(c, (w, t, np.linalg.norm(b - a) * 0.5 + 0.4), t * 0.95, np.stack([xr, np.cross(zz, xr), zz], 1)), 0.15 if i == 0 else 0.1))
        if bladders and i in (n // 3, (2 * n) // 3):
            ops.append(("add", Sphere(c + np.cross(zz, xr) * t * 0.6, config.fdm_pick(0.38, 0.5)), 0.05))  # a gas bladder
    return ops


def build(seed=1052):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.082, 0.088))
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    rock_c = np.array([1.0, 2.0, Z(1.0)])
    pose = {"scale": 0.9, "pelvis": (0.4, 1.6, Z(11.8)), "pelvis_rot": (16, 0, 6), "chest_rot": (36, 0, -6),
            "head_rot": (-38, 0, 10), "span_mul": 0.86, "head_scale": 1.0, "leg_mul": 0.9,
            "ankle": {-1: (-2.4, -2.4, Z(3.2)), 1: (2.8, 2.0, Z(4.0))},
            "toe": {-1: (-0.3, -1.0, 0.0), 1: (0.3, -1.0, 0.0)},
            "knee_pole": {-1: (-0.5, -1.0, 0.2), 1: (0.6, -1.0, 0.2)},
            "hand": {-1: (-5.8, -6.0, Z(13.4)), 1: (4.4, -5.6, Z(18.6))},
            "elbow_pole": {-1: (-0.8, 0.4, -0.6), 1: (1.0, 0.4, -0.6)}}
    J = solve_pose(pose)
    s = J["s"]
    Rc = J["Rc"]
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    ops = torso_ops(J, belly=-0.6, chest_mul=0.82)
    ops.append(("add", Ellipsoid(Pc((0, 1.6, 1.6)), np.array([2.4, 1.8, 2.0]) * s, Rc), 0.8))  # hump
    det = []
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=0.76, bare_forearm=True)
        ops += leg_ops(J, sx, trouser=0.78)
        an, tf = J[("ankle", sx)], J[("toe", sx)]
        sd = np.cross(tf, (0, 0, 1))
        fc = an + tf * 0.8 + np.array([0, 0, -0.6])
        ops.append(("add", Ellipsoid(fc, (1.0, 1.3, config.fdm_pick(0.45, 0.6)), np.stack([sd, tf, np.array([0, 0, 1.0])], 1)), 0.3))  # webbed foot
        for a in (-1, 0, 1):
            d = _n(tf + sd * a * 0.5)
            ops.append(("add", Cone(fc + d * 0.8, fc + d * 2.0 + np.array([0, 0, -0.2]), config.fdm_pick(0.36, 0.5), rf(0.28)), 0.08))
    hb, hd, P = head_ops(J, ears=False, hair=None, jaw=0.9)
    ops += hb
    det += hd
    # ---- staff in the right fist: twisted driftwood with a crook
    gh = J[("hand", -1)]
    sax = _n(np.array([-0.1, 0.05, 1.0]))
    fb, fd = fist_ops(gh, sax, _n(np.array([-1.0, 0.0, 0.2])), s=0.9, rh=0.42)
    ops += fb
    det += fd
    foot_ = np.array([gh[0] - 0.5, gh[1] + 0.3, Z(0.2)])
    topst = gh + sax * 7.0
    rhh = config.r_haft(0.42)
    pts = [foot_ + (topst - foot_) * t + np.array([0.25 * math.sin(t * 14), 0.25 * math.cos(t * 11), 0]) for t in np.linspace(0, 1, 16)]
    for i in range(len(pts) - 1):
        ops.append(("add", Cone(pts[i], pts[i + 1], rhh * 1.05, rhh), 0.1))
    ops += bezier_tube_ops(topst, topst + np.array([0.0, -1.8, 1.6]), topst + np.array([0.2, -2.6, 0.0]), rhh, rhh * 0.9, n=8, k=0.1)  # crook
    # ---- raised left claw, webbed
    hops = OpList()
    wl = J[("wrist", 1)]
    fwd = _n(J[("hand", 1)] - J[("elbow", 1)])
    _hand(hops, wl, fwd, np.array([0, -1.0, 0.3]), s=1.05, spread=60.0, curl=12.0, talon=1.0)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(28.0)), h)
    f.apply_ops(ops)
    # ---- scaly, barnacle-pocked hide
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.4
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    n1 = Noise3(0.45, seed)
    f.d[band] = (f.d[band] + 0.05 * np.abs(n1(Xb, Yb, Zb))).astype(np.float32)
    for op, p, k in det + hops.ops:
        f.apply(p, op, k)
    # web between the claw fingers: a membrane fan from the wrist
    sd = _n(np.cross(fwd, np.array([0, -1.0, 0.3])))
    tips = [wl + _n(fwd + sd * a * 0.95) * 3.1 for a in (-1.0, -0.33, 0.33, 1.0)]  # spread wide so the webbing reads
    for a in range(3):
        f.apply_ops(membrane_ops(polyline([wl + fwd * 0.6, tips[a]]), polyline([wl + fwd * 0.6, tips[a + 1]]), config.fdm_pick(0.75, 1.0),
                                 nu=4, nv=2, scallop=0.35, sag=0.1, hint=(0, -1.0, 0.3)))
    hs, Rh = J["hs"], J["Rh"]
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)  # noqa: E731
    # ---- fish-like face: bulging round eyes, wide lipless mouth with needle teeth, gills, fin crest
    f.add(E((0, -1.2, -1.6), (1.5, 1.6, 1.05)), k=0.4)  # long, wide jaw
    f.add(E((0, -2.15, -1.3), (1.35, 0.38, 0.22)), k=0.12)  # a thick upper lip, fish-like
    f.add(E((0, -2.1, -1.85), (1.25, 0.4, 0.22)), k=0.12)  # and lower
    f.sub(E((0, -2.4, -1.57), (1.3, 0.55, 0.24)), k=0.08)  # a wide, gaping fish mouth
    for j in range(6):
        x = -0.85 + 0.34 * j
        f.add(Cone(P((x, -2.2, -1.38)), P((x, -2.3, -1.66)), rf(0.33), rf(0.3)), k=0.03)
    for sx in (-1, 1):
        f.add(Sphere(P((sx * 0.95, -1.95, 0.15)), 0.78 * hs), k=0.12)  # great bulging eyes
        f.add(Torus(P((sx * 0.98, -2.0, 0.15)), Rh @ _n(np.array([sx * 0.45, -1.0, 0.1])), 0.72 * hs, rf(0.3)), k=0.08)  # a fleshy rim round each
        f.sub(Sphere(P((sx * 1.08, -2.72, 0.17)), 0.28), k=0.04)  # pupil
        for j in range(3):  # gill slits
            q = J["neck"] + Rc @ np.array([sx * 1.1, -0.4 + 0.4 * j, -0.2]) * s
            f.sub(Ellipsoid(q, (0.25, 0.25, 0.8), Rc), k=0.08)
    for j in range(6):  # ragged fin crest
        q = P((0, -0.8 + 0.7 * j, 2.2 - 0.12 * j * j * 0.6))
        tc = config.fdm_pick(0.3, 0.56)
        f.add(Box(q + Rh @ np.array([0, 0.2, 0.4]), (tc, 0.55 * hs, 0.6 * hs), tc * 0.95, Rh), k=0.12)  # an even-thickness fin plate
    # ---- warts and barnacles crusting the face and shoulders
    for _ in range(14):
        o = [J["head"], J[("sh", -1)], J[("sh", 1)], Pc((0, 1.6, 1.6))][rng.integers(4)]
        d = _n(rng.normal(size=3) + np.array([0, -0.3, 0.6]))
        tp = f.surface_point(o, d, t_max=5.0)
        if tp is None:
            continue
        if rng.uniform() < 0.5:
            f.add(Sphere(tp, rng.uniform(0.3, 0.4)), k=0.1)  # a wart
        else:
            f.add(Cone(tp - d * 0.1, tp + d * 0.45, 0.42, config.fdm_pick(0.32, 0.45)), k=0.08)  # a barnacle
            f.sub(Sphere(tp + d * config.fdm_pick(0.55, 0.75), 0.17), k=0.03)
    # ---- kelp hair: flat, wavy fronds with bladders, hanging wet
    for j in range(10):
        a = -1.4 + 2.8 * j / 9
        root = P((1.7 * math.sin(a), 1.2 * math.cos(a) * 0.6 + 0.6, 0.9))
        out = _n(root - J["head"])
        end = root + out * 1.2 + np.array([rng.uniform(-0.3, 0.3), rng.uniform(0, 0.6), -6.0 - rng.uniform(0, 2.0)])
        f.apply_ops(kelp_ops(root, root + out * 1.4 + np.array([0, 0, -1.0]), end, 0.62, rng, n=10, hint=out))
    # ---- fishing-net shawl over the hump and kelp rags at the hips
    nodes = {}
    for i in range(9):  # a draped mesh of netting over the shoulders and hump: diamond meshes, knotted at the nodes
        for j in range(7):
            x = -3.2 + 0.8 * i + (0.4 if j % 2 else 0.0)
            zq = 3.0 - 0.75 * j
            d = _n(Rc @ np.array([x * 0.28, 1.0, 0.55 - 0.1 * j]))
            tp = f.surface_point(Pc((x * 0.85, 0.0, zq)), d, t_max=8.0)
            if tp is not None:
                nodes[(i, j)] = tp + d * 0.18
    cr = config.fdm_pick(0.27, 0.54)
    for (i, j), q in nodes.items():
        f.add(Sphere(q, rf(0.33)), k=0.04)  # knot
        for di, dj in ((0, 1), (1 if j % 2 else -1, 1)):  # cords to the two nodes below, making diamonds
            q2 = nodes.get((i + di, j + dj))
            if q2 is not None and np.linalg.norm(q2 - q) < 2.2:
                sag = (q + q2) / 2 - _n(q - J["chest"]) * 0.0 + np.array([0, 0, -0.12])
                f.add(Cone(q, sag, cr, cr), k=0.03)
                f.add(Cone(sag, q2, cr, cr), k=0.03)
    for i in (0, 3, 6, 8):  # loose ends of net hanging below its edge
        q = nodes.get((i, 6))
        if q is not None:
            f.add(Cone(q, q + np.array([0, 0.2, -1.4]), cr, rf(0.3)), k=0.03)
    pel = J["pelvis"]
    for j in range(11):
        a = 2 * math.pi * j / 11
        d = J["Rp"] @ np.array([math.sin(a), -math.cos(a), 0])
        top_ = pel + d * 2.2 * s
        ln = rng.uniform(3.0, 5.0)
        f.apply_ops(kelp_ops(top_, top_ + d * 0.8 + np.array([0, 0, -ln * 0.5]), top_ + d * 1.0 + np.array([rng.uniform(-0.5, 0.5), 0.3, -ln]),
                             0.75, rng, n=8, hint=d, bladders=(j % 2 == 0)))  # rags of weed and kelp
    # shells and a fish skull hung from the staff
    for t in (0.72, 0.82):
        q = foot_ + (topst - foot_) * t + np.array([0.5, -0.3, 0])
        f.add(Cone(q + np.array([-0.5, 0.3, 0.3]), q, rf(0.28), rf(0.28)), k=0.05)
        f.add(Ellipsoid(q + np.array([0, 0, -0.5]), (0.55, 0.3, 0.55)), k=0.1)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(J["head"], (0, 0, 1), t_max=4.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else float(J["crown"][2] - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- tide-rock (textured, with mussel clusters and draped seaweed), a tide pool with flat water, crab, starfish
    pool = np.array([-6.0, -6.0])
    gops = [("add", Ellipsoid(rock_c + np.array([-1.0, -1.0, 0.6]), (4.2, 3.6, 2.8)), 0.4),
            ("add", Ellipsoid(rock_c + np.array([2.2, 1.0, 1.2]), (3.0, 2.8, 3.0)), 0.4),
            ("add", Ellipsoid(rock_c + np.array([0.6, -2.6, 0.0]), (2.0, 1.6, 1.4)), 0.3),
            ("add", Ellipsoid(np.r_[pool, Z(-0.1)], (4.2, 3.4, 0.7)), 0.4),  # the pool's rocky lip
            ("sub", Ellipsoid(np.r_[pool, Z(0.55)], (3.5, 2.7, 0.6)), 0.25),  # its hollow
            ("add", Ellipsoid(np.r_[pool, Z(-0.45)], (3.4, 2.6, 0.75)), 0.2)]  # flat water filling it
    for R0 in (1.2, 2.1):
        gops.append(("add", Torus(np.r_[pool, Z(0.3)], (0, 0, 1), R0, config.fdm_pick(0.32, 0.52)), 0.08))  # ripples on it
    for _ in range(14):  # barnacles on the rock
        d = _n(np.array([rng.normal(), rng.normal(), abs(rng.normal()) + 0.3]))
        q = rock_c + np.array([-0.4, -0.2, 0.8]) + d * np.array([4.0, 3.4, 2.8])
        gops += [("add", Cone(q, q + d * 0.5, 0.45, config.fdm_pick(0.3, 0.45)), 0.08), ("sub", Sphere(q + d * config.fdm_pick(0.55, 0.75), 0.18), 0.03)]
    for _ in range(4):  # mussel clusters clinging low on the rock: blue-black shells in a fan
        a = rng.uniform(0, 2 * math.pi)
        base_ = rock_c + np.array([3.6 * math.cos(a) - 0.5, 3.0 * math.sin(a), -0.2])
        for k_ in range(5):
            dv = _n(np.array([math.cos(a + 0.5 * (k_ - 2)), math.sin(a + 0.5 * (k_ - 2)), 0.6]))
            gops.append(("add", Ellipsoid(base_ + dv * 0.7, (config.fdm_pick(0.32, 0.5), config.fdm_pick(0.32, 0.5), 0.75), _frame_z(dv)), 0.06))
    srng = np.random.default_rng(seed + 4)
    wops = []  # seaweed goes on after the stone texture, so the noise does not erode it
    for _ in range(4):  # seaweed draped over the rock, trailing to the floor
        a = srng.uniform(0, 2 * math.pi)
        top_ = rock_c + np.array([-0.6 + 2.4 * math.cos(a), -0.5 + 2.0 * math.sin(a), 3.0])
        out = _n(np.array([math.cos(a), math.sin(a), 0]))
        wops += kelp_ops(top_, top_ + out * 2.6 + np.array([0, 0, -0.8]), top_ + out * 4.6 + np.array([0, 0, -3.6]), 0.7, srng, n=8, hint=(0, 0, 1.0))
    sc_ = np.array([7.0, -6.5, Z(0.3)])
    for j in range(5):
        a = 2 * math.pi * j / 5
        gops.append(("add", Cone(sc_, sc_ + np.array([1.4 * math.cos(a), 1.4 * math.sin(a), 0]), 0.42, config.fdm_pick(0.28, 0.5)), 0.15))  # starfish
    cc = np.array([-8.0, 3.0, Z(0.5)])
    gops.append(("add", Ellipsoid(cc, (1.2, 0.9, 0.5)), 0.1))  # crab
    for sx in (-1, 1):
        gops.append(("add", Cone(cc + np.array([sx * 0.9, -0.6, 0]), cc + np.array([sx * 1.4, -1.4, 0.2]), rf(0.3), rf(0.3)), 0.08))
        gops.append(("add", Ellipsoid(cc + np.array([sx * 1.4, -1.6, 0.25]), (0.45, 0.35, 0.3)), 0.06))
    ground = field_from_ops(gops, config.vox(config.fdm_pick(0.082, 0.088)), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    band = np.abs(ground.d) < 0.5  # rock texture: pitted, eroded stone
    Xr, Yr, Zr = (np.broadcast_to(A, ground.d.shape)[band] for A in (Xg, Yg, Zg))
    near = np.hypot(Xr - rock_c[0] - 0.5, Yr - rock_c[1]) < 5.5
    nr = Noise3(0.9, seed + 11)
    ground.d[band] = (ground.d[band] + np.where(near & (Zr > Z(0.4)), 0.14 * np.abs(nr(Xr, Yr, Zr)) - 0.05, 0.0)).astype(np.float32)
    ground.apply_ops(wops)
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Crown of the head above the base top (staff and raised claw excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/sea_hag.py",
#  "items": [
#   {"id": "detail:sea_hag", "name": "Sea Hag", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/sea_hag.jpg", "hp": 52, "armor_class": 14, "challenge": 2.0, "stat_block": "Sea Hag (SRD 5.1)", "engraved": "HP 52",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "damage": ["slashing"],
#     "environment": ["coast", "desert", "feywild", "plane-of-water", "water"],
#     "features": ["barnacles", "bulging eyes", "fin crest", "gills", "kelp hair", "webbed claws"],
#     "gear": ["fishing net", "shells", "staff"],
#     "pose": ["hunched on a rock, claw raised"],
#     "race": ["sea hag"],
#     "role": ["witch"],
#     "weapons": ["claws", "dreadful gaze", "staff"]}}
#  ]}
# ///
