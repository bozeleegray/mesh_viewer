"""Grendel, Large, 50 mm base: the man-eating monster of the Old English poem Beowulf, the Anglo-Saxon epic of
Britannic legend, a descendant of Cain who stalks out of the fens and misty moors by night to raid Heorot, the
mead-hall of King Hrothgar of the Danes, and carry off his thanes, until the hero Beowulf tears off his arm.
No blade can bite him; his hand ends in nails like steel, and from his eyes shines an unlovely light like
flame. He is shown inside the hall, lurching forward across the floorboards, one clawed hand reaching for
the next sleeper, the other dragging a mead bench he has wrenched aside by its end.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `head_ops`) scaled to Large:
a hulking, stooped man-shape, broader and heavier than the Troll, with a deep chest, massive shoulders and
a hunched upper back, long heavy arms and thick legs with sinew. A shaggy, matted pelt grows in hanging
locks over the shoulders, back, upper arms, forearms, hips and thighs; the chest, belly, hands and face
are bare hide.
- Head: low and thrust forward, a heavy overhanging brow, deep sockets with big domed eyes (for the flame
  light), a broad flat nose, a wide gaping mouth with uneven fangs and a tongue, small flat ears, and a
  matted mane down the back of the neck.
- Hands: long-fingered and knuckled with long hooked nails (`ghoul._hand`, scaled up); the left reaches
  forward, fingers spread; the right is clenched round the end of the bench seat. Feet: splayed and clawed.

Base: the plank floor of Heorot, boards with seams, nail heads and wear; the dragged mead bench, its far
end still on the floor; a thane's round shield with a boss, dropped flat; a sword that could not bite him;
a drinking horn spilled on the boards.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Noise3, OpList, Sphere
from detailed.canine import _n, _tip
from detailed.folk import Torus
from detailed.ghoul import _hand
from detailed.human import arm_ops, head_ops, leg_ops, solve_pose, torso_ops
from detailed.parts import bezier_tube_ops, sword_ops
from detailed.troll import _foot, _frame
from detailed.undead import Tube

META = {"name": "Grendel", "diam": 50.0, "size": "L", "height": 44.0, "color": (96, 88, 74)}
TAGS = {"category": "monster", "race": "grendel", "creature_type": "giant", "role": "brute",
        "weapons": ["claws", "bite"], "gear": [], "armor": "none",
        "features": ["shaggy pelt", "steel-like nails", "glowing eyes", "fangs", "hunched back",
                     "mead hall", "mead bench", "dropped shield", "sword"],
        "pose": "lurching forward, one claw reaching, dragging a mead bench"}
HEAD_TOP = None

FLOOR = 0.7   # top of the floorboards above the base top
BOARD = 3.3   # board width


def _bench(low_feet_xy, hand, H):
    """Seat axis a, seat normal n, side w and the seat's low end, solved so the low end's leg pair stands on
    the floor at low_feet_xy and the high end lies in the hand."""
    leg = 4.6
    g = np.array([low_feet_xy[0], low_feet_xy[1], H + FLOOR])
    lo = g + np.array([0, 0, leg])
    for _ in range(8):
        a = _n(hand - lo)
        w = _n(np.cross(a, (0, 0, 1.0)))
        n = _n(np.cross(w, a))
        if n[2] < 0:
            n = -n
        lo = g + n * (leg + 0.6) - a * 2.6  # the leg pair sits 2.6 mm in from the end
    return a, n, w, lo


def build(seed=1017):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.15)
    Z = lambda z: H + z  # noqa: E731
    G = FLOOR
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    hand_r = np.array([-12.8, 3.2, Z(16.5)])   # right fist on the bench end
    pose = {"scale": 1.72, "pelvis": (0.0, 2.6, Z(22.0)), "pelvis_rot": (16, 0, 6), "chest_rot": (26, 0, -4),
            "head_rot": (-38, 0, 6), "arm_mul": 1.22, "leg_mul": 1.02, "span_mul": 1.08, "torso_mul": 1.05,
            "head_scale": 0.98,
            "ankle": {-1: (-5.6, 12.5, Z(G + 2.6)), 1: (5.2, -6.5, Z(G + 2.6))},
            "toe": {-1: (-0.25, -1.0, 0.0), 1: (0.2, -1.0, 0.0)},
            "knee_pole": {-1: (-0.3, -1.0, 0.0), 1: (0.35, -1.0, 0.0)},
            "hand": {-1: tuple(hand_r), 1: (9.5, -16.0, Z(27.0))},
            "elbow_pole": {-1: (-0.8, 0.6, -0.1), 1: (1.0, 0.2, -0.5)}}
    J = solve_pose(pose)
    s = J["s"]
    ops, det = [], []
    ops += torso_ops(J, belly=0.2, chest_mul=1.08)
    Pp = lambda q: J["pelvis"] + J["Rp"] @ (np.asarray(q, float) * s)  # noqa: E731
    Pc = lambda q: J["chest"] + J["Rc"] @ (np.asarray(q, float) * s)  # noqa: E731
    ops.append(("add", Ellipsoid(Pc((0, 1.3, 1.6)), np.array([3.6, 2.0, 2.7]) * s, J["Rc"]), 1.0 * s))  # hunched upper back
    ops.append(("add", Ellipsoid(Pc((0, -1.3, 0.2)), np.array([3.1, 1.3, 2.2]) * s, J["Rc"]), 0.9 * s))  # deep chest
    for sx in (-1, 1):
        ops.append(("add", Sphere(J[("sh", sx)] + J["Rc"] @ np.array([0, 0.2, 0.3]) * s, 1.75 * s), 0.8 * s))  # massive shoulders
        ops += arm_ops(J, sx, sleeve=1.08, bare_forearm=False)
        ops += leg_ops(J, sx, trouser=1.05)
        ops.append(("add", Sphere(J[("elbow", sx)], 1.0 * s), 0.3 * s))
        ops.append(("add", Sphere(J[("knee", sx)] + np.array([0, -0.35, 0]) * s, 1.15 * s), 0.3 * s))
        _foot(ops, J[("ankle", sx)], J[("toe", sx)], s * 0.95)
    hb, hd, P = head_ops(J, ears=False, hair=None, jaw=1.2)
    ops += hb
    det += [d for d in hd if d[0] == "sub"]  # keep the kit's eye sockets; the face is rebuilt below
    hs = J["hs"]
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, J["Rh"])  # noqa: E731
    hops = OpList()
    # left hand reaching forward, fingers spread; right hand clenched round the bench end
    wl = J[("wrist", 1)]
    _hand(hops, wl, _n(J[("hand", 1)] - J[("elbow", 1)]), np.array([-0.3, -0.6, -0.75]), s=s * 1.3, spread=24.0,
          curl=26.0, talon=1.35)
    wr = J[("wrist", -1)]
    _hand(hops, wr, _n(J[("hand", -1)] - J[("elbow", -1)]), np.array([1.0, -0.2, 0.1]), s=s * 1.3, spread=8.0,
          curl=78.0, talon=1.2, thumb_curl=60.0)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(50.0)), h)
    f.apply_ops(ops)
    for op, p, k in det + hops.ops:
        f.apply(p, op, k)
    # ---- the face: heavy brow, glowing domed eyes, broad flat nose, gaping fanged mouth, small flat ears
    f.add(E((0, -1.9, 0.5), (1.5, 0.45, 0.34)), k=0.45)  # overhanging brow
    for sx in (-1, 1):
        f.sub(Sphere(P((sx * 0.62, -2.05, -0.05)), 0.46 * hs), k=0.12)  # deep sockets
        f.add(Sphere(P((sx * 0.62, -1.92, -0.08)), 0.36 * hs), k=0.04)  # big domed eyes: the flame light
        f.add(E((sx * 0.62, -2.02, 0.2), (0.44, 0.2, 0.12)), k=0.06)  # heavy upper lids
        f.add(E((sx * 1.95, 0.2, -0.35), (config.fdm_pick(0.32, 0.45), 0.5, 0.62)), k=0.15)  # small flat ears
        f.add(E((sx * 0.95, -1.75, -0.85), (0.55, 0.42, 0.42)), k=0.2)  # heavy cheeks
    f.add(E((0, -2.35, -0.55), (0.62, 0.42, 0.55)), k=0.2)  # broad flat nose
    for sx in (-1, 1):
        f.add(Sphere(P((sx * 0.48, -2.4, -0.9)), 0.3 * hs), k=0.12)  # flared nostril wings
        f.sub(Sphere(P((sx * 0.3, -2.62, -0.95)), 0.13 * hs), k=0.04)  # nostrils
    f.add(E((0, -1.0, -3.05), (1.45, 1.2, 0.62)), k=0.4)  # heavy lower jaw, dropped open
    f.add(E((0, -1.65, -2.15), (1.35, 0.8, 0.85)), k=0.35)  # lips framing the gape
    f.sub(E((0, -1.55, -2.2), (1.0, 1.3, 0.62)), k=0.12)  # the gaping mouth
    f.sub(E((0, -0.6, -2.1), (0.62, 0.7, 0.38)), k=0.1)  # throat
    f.add(E((0, -1.2, -2.72), (0.58, 0.85, 0.16)), k=0.12)  # tongue
    for j in range(6):  # uneven fangs, long ones at the corners
        x = -0.8 + 0.32 * j
        ln = 0.55 if j in (0, 5) else 0.28 + 0.1 * ((j * 7) % 3) / 2
        f.add(Cone(P((x, -2.07, -1.62)), P((x * 1.05, -2.14, -1.62 - ln)), rf(0.15 * hs), _tip(0.08)), k=0.03)
        f.add(Cone(P((x * 0.95, -1.97, -2.75)), P((x, -2.06, -2.75 + ln * 0.8)), rf(0.14 * hs), _tip(0.08)), k=0.03)
    # ---- sinew: forearm bellies, calves and quads, and a furrowed brow
    for sx in (-1, 1):
        el, wr_ = J[("elbow", sx)], J[("wrist", sx)]
        ax = _n(wr_ - el)
        side = _n(np.cross(ax, (0, 0, 1.0)) + 1e-6)
        for v in (side, -side):
            tp = f.surface_point(el + (wr_ - el) * 0.35, v, t_max=6.0)
            if tp is not None:
                f.add(Ellipsoid(tp - v * 0.3 * s, np.array([0.5, 0.5, 1.7]) * s, _frame(ax, v)), k=0.35)
        kn, an = J[("knee", sx)], J[("ankle", sx)]
        ax = _n(an - kn)
        back = np.array([0, 1.0, 0]) - ax * ax[1]
        back = _n(back)
        sd = _n(np.cross(ax, back))
        for v in (sd, -sd):
            tp = f.surface_point(kn + (an - kn) * 0.3, _n(back + 0.6 * v), t_max=6.0)
            if tp is not None:
                f.add(Ellipsoid(tp - back * 0.35 * s, np.array([0.6, 0.55, 1.6]) * s, _frame(ax, back)), k=0.35)
    for j in range(3):
        a, b = P((-0.9, -2.15, 0.95 + 0.2 * j)), P((0.9, -2.15, 0.95 + 0.2 * j))
        f.sub(Tube([a, P((0, -2.3, 0.88 + 0.2 * j)), b], [0.06 * hs] * 3), k=0.03)
    # ---- shaggy pelt: hanging matted locks over the shoulders, back, arms, hips and thighs
    regions = []  # (origin, direction spread centre, weight)
    for sx in (-1, 1):
        regions += [(J[("sh", sx)], np.array([sx * 0.6, 0.4, 0.6]), 3),
                    (J[("sh", sx)] * 0.5 + J[("elbow", sx)] * 0.5, np.array([sx * 1.0, 0.5, 0.0]), 3),
                    (J[("elbow", sx)] * 0.55 + J[("wrist", sx)] * 0.45, np.array([sx * 0.6, 0.6, 0.4]), 2),
                    (J[("hip", sx)] * 0.6 + J[("knee", sx)] * 0.4, np.array([sx * 0.9, 0.3, 0.0]), 3),
                    (J[("hip", sx)], np.array([sx * 0.7, 0.4, 0.0]), 2)]
    regions += [(Pc((0, 0.6, 1.0)), np.array([0, 1.0, 0.3]), 5), (Pc((0, 0.4, -1.5)), np.array([0, 1.0, 0.0]), 4),
                (Pp((0, 0.4, 1.0)), np.array([0, 1.0, 0.0]), 3), (Pp((0, -0.5, 0.0)), np.array([0, -1.0, -0.2]), 2)]
    wts = np.array([r[2] for r in regions], float)
    wts /= wts.sum()
    down = np.array([0, 0, -1.0])
    for i in range(240):
        o, dc, _ = regions[rng.choice(len(regions), p=wts)]
        d = _n(_n(dc) + rng.normal(size=3) * 0.45)
        tp = f.surface_point(o, d, t_max=8.0)
        if tp is None or tp[2] < Z(G + 6.0):
            continue
        out = _n(d)
        ln = rng.uniform(2.0, 4.2)
        r0 = rf(rng.uniform(0.42, 0.6))
        p0 = tp - out * 0.25
        p1 = p0 + out * 0.9 + down * 0.4
        p2 = p0 + out * 0.6 + down * ln + rng.normal(size=3) * 0.35
        f.apply_ops(bezier_tube_ops(p0, p1, p2, r0, rf(0.2), n=6, k=0.18))
    # matted mane down the back of the skull and neck
    for j in range(9):
        a = math.radians(-100 + 200 * j / 8 + rng.uniform(-8, 8))
        q0 = P((1.6 * math.sin(a), 0.7 + 1.1 * math.cos(a), 1.4 - 0.4 * abs(math.sin(a))))
        out = _n(J["Rh"] @ np.array([0.6 * math.sin(a), 1.0, 0.2]))
        ln = rng.uniform(4.0, 7.0)
        q2 = q0 + out * ln * 0.5 + np.array([0, 0, -ln * 0.8]) + _n(np.cross(out, (0, 0, 1.0)) + 1e-6) * rng.uniform(-1, 1)
        f.apply_ops(bezier_tube_ops(q0, q0 + out * 1.6, q2, rf(0.7), rf(0.3), n=8, k=0.22))
    # coarse hide texture in a thin band around the surface
    n1 = Noise3(1.4, seed + 3)
    band = np.abs(f.d) < 0.5
    Xb, Yb, Zb = [np.broadcast_to(g, f.d.shape)[band] for g in f.grid()]
    f.d[band] = (f.d[band] + 0.07 * n1(Xb, Yb, Zb)).astype(np.float32)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H + G - 0.4) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.3)).astype(np.float32)
    tp = f.surface_point(J["head"], J["Rh"] @ np.array([0, 0.2, 1.0]), t_max=6.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else None
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        print("figure pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m_fig = max(parts, key=lambda q: q.volume())

    # ---- Heorot's floor, the dragged bench, a shield, a sword, a spilled horn
    gops = []
    nb = int(math.ceil(2 * R_top / BOARD)) + 1
    for i in range(nb):
        y = -R_top + (i + 0.5) * BOARD
        dz = rng.uniform(-0.08, 0.08)
        gops.append(("add", Box((0.0, y, H + (G + dz - 0.9) / 2), (R_top, BOARD / 2 - 0.12, (G + dz + 0.9) / 2), 0.12), 0.0))
    ground = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(20.0)), config.vox(0.1))
    ground.apply_ops(gops)
    for i in range(nb):  # butt joints, nail heads, wear and grain
        y0 = -R_top + i * BOARD
        xj = rng.uniform(-14, 14)
        ground.sub(Box((xj, y0 + BOARD / 2, H + G), (0.1, BOARD / 2 - 0.1, 0.25)), k=0.03)
        for xn in (xj - 1.0, xj + 1.0):
            for yy in (0.8, BOARD - 0.8):
                ground.add(Sphere((xn, y0 + yy, H + G - 0.12), rf(0.3)), k=0.04)
        for _ in range(3):
            xa = rng.uniform(-R_top, R_top)
            yy = y0 + rng.uniform(0.6, BOARD - 0.6)
            ground.sub(Cone((xa, yy, H + G + 0.05), (xa + rng.uniform(3, 7), yy + rng.uniform(-0.15, 0.15), H + G + 0.05),
                            0.08), k=0.02)
    # the mead bench: low end's legs on the boards, high end in his fist
    a, n, w, lo = _bench((-15.5, -11.5), hand_r, H)
    L = float(np.linalg.norm(hand_r - lo)) + 0.8
    Mb = np.stack([w, a, n], 1)
    ground.add(Box(lo + a * L / 2, np.array([1.75, L / 2, 0.6]), 0.2, Mb), k=0.05)  # seat
    ground.sub(Cone(lo + n * 0.62 + a * 0.6, lo + n * 0.62 + a * (L - 0.6), 0.09), k=0.02)  # seat plank seam
    for t in (2.6, L - 2.6):
        for sw in (-1, 1):
            top = lo + a * t + w * sw * 1.1 - n * 0.4
            foot = top - n * 4.6 + w * sw * 1.2
            ground.add(Cone(top, foot, rf(0.55), rf(0.45)), k=0.1)  # splayed legs
        ground.add(Cone(lo + a * t - n * 2.6 - w * 1.55, lo + a * t - n * 2.6 + w * 1.55, rf(0.3)), k=0.05)  # stretcher
    # a thane's round shield lying flat, boss up
    sc = np.array([11.5, 9.0, H + G + 0.35])
    from detailed.faerie_dragon import _FlatEllipse
    us, vs, sn = np.array([0.94, 0.34, 0.0]), np.array([-0.34, 0.94, 0.0]), np.array([0.0, 0.0, 1.0])
    ground.add(_FlatEllipse(sc, us, vs, sn, 5.2, 5.2, 0.4), k=0.05)
    ground.add(Torus(sc + sn * 0.2, sn, 5.05, rf(0.42)), k=0.05)  # rim
    ground.add(Sphere(sc + sn * 0.2, 1.3), k=0.15)  # boss
    for j in (-3, -2, -1, 1, 2, 3):
        ground.sub(Box(sc + us * j * 1.45 + sn * 0.42, np.array([0.07, 4.6 * math.sqrt(max(0.0, 1 - (j * 1.45 / 5.2) ** 2)), 0.08]),
                       0.02, np.stack([us, vs, sn], 1)), k=0.02)  # board seams
    for q in (sc + us * 3.9 + vs * 2.4, sc - us * 1.8 - vs * 4.3):
        ground.sub(Sphere(q + sn * 0.45, 0.6), k=0.04)  # gouges from his nails
    # a sword that could not bite him, dropped by the shield
    tip = np.array([16.0, -4.0, H + G + 0.55])
    sd = _n(np.array([-0.55, 0.83, 0.0]))
    for op, q, k in sword_ops(tip, sd, blade_len=12.5, spin=0.0):
        ground.apply(q, op, k)
    # a drinking horn spilled on the boards, with its puddle
    hb0 = np.array([-3.0, -16.5, H + G + 0.75])
    ground.add(Tube([hb0, hb0 + np.array([2.0, -0.6, 0.0]), hb0 + np.array([3.8, 0.2, 0.25]), hb0 + np.array([4.8, 1.6, 0.6])],
                    [0.85, 0.7, 0.5, rf(0.3)]), k=0.1)
    ground.add(Torus(hb0 - np.array([0.1, 0, 0]), np.array([-0.95, 0.3, 0.0]), 0.8, rf(0.2)), k=0.04)  # rim band
    ground.add(Ellipsoid(hb0 + np.array([-1.6, 0.0, -0.75]), (2.2, 1.5, 0.12)), k=0.1)  # spilled mead
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Crown of the head above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/grendel.py",
#  "items": [
#   {"id": "detail:grendel", "name": "Grendel", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 44.0, "preview": "dnd-minis/previews/detail/grendel.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["giant"],
#     "environment": ["grassland", "swamp", "urban"],
#     "features": ["dropped shield", "fangs", "glowing eyes", "hunched back", "mead bench", "mead hall", "shaggy pelt", "steel-like nails", "sword"],
#     "origin": ["britannic"],
#     "pose": ["lurching forward, one claw reaching, dragging a mead bench"],
#     "race": ["grendel"],
#     "role": ["brute"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
