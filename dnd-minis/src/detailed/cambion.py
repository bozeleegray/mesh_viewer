"""Cambion, Medium, 25 mm base: a half-fiend mercenary striding forward with a greatsword held low in the right fist,
its left hand open and raised, bat wings half-raised behind, and a tapering tail with a spade tip.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `head_ops`, `boot_ops`), lean and
heavy in the shoulders, with a bare chest and sinewy forearms. Head: a sharp, heavy-browed face with slanted eyes,
a hard grin with two fangs, pointed ears and two short ram-like horns that curl back over the temples. Wings: bat
wings with an arm, a thumb claw and three finger bones, the skin between them hollowed by membrane panels. Tail:
a tapering cord ending in a spade. Sword: a long arming sword in the right fist, point up at the front.

Base (rocky): broken hellstone with cracks and a few loose stones.

Cambion has no SRD stat block, so the base carries the name only. The sculpt is original.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Field, OpList, Sphere, field_from_ops, frame, rot_matrix
from detailed.canine import _n, _tip
from detailed.human import arm_ops, boot_ops, fist_ops, head_ops, leg_ops, solve_pose, torso_ops
from detailed.membrane import Slab, membrane_ops, polyline
from detailed.parts import bezier_tube_ops, sword_ops
from detailed.ghoul import _hand
from detailed.undead import spline

META = {"name": "Cambion", "diam": 25.0, "size": "M", "height": 31.0, "color": (96, 62, 62)}
TAGS = {"category": "monster", "race": "cambion", "creature_type": "fiend", "role": "mercenary",
        "weapons": ["greatsword", "claws", "tail"], "gear": ["sword"], "armor": "none",
        "features": ["bat wings", "curled horns", "spade tail", "fangs", "pointed ears", "bare chest"],
        "pose": "striding, sword low in the right fist, left palm raised"}
HEAD_TOP = None


def _cubic(c, t):
    return (1 - t) ** 3 * c[0] + 3 * (1 - t) ** 2 * t * c[1] + 3 * (1 - t) * t * t * c[2] + t ** 3 * c[3]


def _wing(sx, root, up, fp, rf):
    """Raised bat wing: an arm from the shoulder to a high wrist, three finger bones fanning to the tips, and the
    membrane between them, pinned to the flank. `up` lifts the wrist. Returns ops."""
    v = lambda x, y, z: root + np.array([sx * x, y, z], float)  # noqa: E731
    el, wr = v(3.0, 2.0, 2.0 + 0.4 * up), v(5.4, 1.6, 8.4 + 1.2 * up)
    w = fp(1.0, 0.86)  # FDM: the tips end inside the rim of the base, which would pare the membrane down to a sliver
    tips = [v(9.6 * w, 0.0, 7.6 + 1.0 * up), v(10.4 * w, 1.3, 1.2 + 0.6 * up), v(8.6 * w, 2.4, -4.8 + 0.3 * up)]
    lines = []
    for i, tp in enumerate(tips):
        mid = (wr + tp) / 2 + np.array([sx * (0.8 - 0.2 * i), 0.6, 1.2 - 0.25 * i])
        pts = [np.array(p) for p in spline([wr, (wr + mid) / 2 + np.array([0, 0.12, 0.22]), mid,
                                            (mid + tp) / 2 + np.array([sx * 0.2, 0.1, 0.1]), tp], 5)]
        lines.append(pts)
    flank = [np.array(p) for p in spline([wr, el + np.array([sx * 0.1, 0.3, -0.7]), v(1.9, 1.6, -1.6), v(2.6, 1.9, -5.0)], 6)]
    lines.append(flank)
    t = fp(0.7, 1.3)
    ops = []
    for a, sg in zip(range(3), (0.5, 0.65, 0.7)):
        ops += membrane_ops(polyline(lines[a]), polyline(lines[a + 1]), t, nu=12, nv=6, scallop=0.2, sag=sg, hint=(0, 1.0, 0), k=0.0)
    ops += membrane_ops(polyline([root + (0, 0.2, 0), v(1.9, 1.6, -1.6), v(2.6, 1.9, -5.0)]),
                        polyline([root + (0, 0.2, 0), v(0.4, 0.9, -2.4), v(0.8, 0.9, -4.4)]), t, nu=8, nv=4, k=0.0)
    ops += membrane_ops(polyline([root, el, wr]), polyline([root, (root + wr) / 2 + np.array([-sx * 0.1, -0.6, 0.8]), wr]),
                        t, nu=10, nv=4, sag=0.1, closed=True, k=0.0)
    ops += [("add", Sphere(el, fp(0.62, 0.72)), 0.15), ("add", Sphere(wr, fp(0.52, 0.6)), 0.15)]
    ops += bezier_tube_ops(root, root + np.array([sx * 1.2, 1.2, 0.4]), el, rf(0.7), rf(0.5), n=8, k=0.2)
    ops += bezier_tube_ops(el, (el + wr) / 2 + np.array([sx * 0.25, 0.1, 0.0]), wr, rf(0.5), rf(0.42), n=8, k=0.15)
    for i, pts in enumerate(lines[:3]):  # finger bones
        ops += bezier_tube_ops(wr, pts[len(pts) // 3], pts[-1], fp(0.62, 0.5), fp(0.6, 0.5), n=8, k=0.1)
        ops.append(("add", Sphere(pts[len(pts) // 2], fp(0.4, 0.46)), 0.08))
        d = _n(pts[-1] - pts[-3])
    return ops


def build(seed=1404):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.095, 0.1))
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    fp = config.fdm_pick
    pose = {"scale": 0.97, "pelvis": (0.0, 0.8, Z(13.4)), "pelvis_rot": (4, 0, -8), "chest_rot": (6, 0, 12),
            "head_rot": (-8, 0, -6), "span_mul": 1.0, "head_scale": 1.02,
            "ankle": {-1: (-2.4, -3.6, Z(1.6)), 1: (2.4, 3.8, Z(1.6))},
            "toe": {-1: (-0.2, -1.0, 0.0), 1: (0.3, -1.0, 0.0)},
            "hand": {-1: (-4.8, -6.4, Z(10.0)), 1: (5.4, -2.2, Z(15.0))},
            "elbow_pole": {-1: (-1.0, 0.5, -0.4), 1: (0.8, 0.4, -0.6)}}
    J = solve_pose(pose)
    s = J["s"]
    Rc, Rp = J["Rc"], J["Rp"]
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    Pp = lambda q: J["pelvis"] + Rp @ (np.asarray(q, float) * s)  # noqa: E731
    ops = torso_ops(J, belly=-0.3, chest_mul=1.0)
    det = []
    for sx in (-1, 1):  # heavy shoulders, pectorals and a hard abdomen under the bare skin
        ops.append(("add", Ellipsoid(Pc((sx * 1.5, -1.1, 1.2)), np.array([1.2, 0.6, 0.85]) * s, Rc), 0.3))
        for r_ in range(3):
            ops.append(("add", Ellipsoid(Pc((sx * 0.5, -1.45, -0.6 - 0.8 * r_)), np.array([0.42, 0.28, 0.34]) * s, Rc), 0.16))
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=0.92, bare_forearm=True)
        ops += leg_ops(J, sx, trouser=0.9)
        bb, bd = boot_ops(J, sx, cuff=False, top=0.45, ground=H)
        ops += bb
        det += bd
    hb, hd, P = head_ops(J, ears=True, hair=None, jaw=0.95)
    ops += hb
    det += hd
    # ---- greatsword held low in the right fist, point up at the front
    sh = J[("hand", -1)]
    sax = _n(np.array([-0.25, -1.0, 0.3]))  # from the hilt toward the point
    fb, fd = fist_ops(sh, -sax, _n(np.array([-1.0, 0.3, 0.2])), s=0.95, rh=0.45)
    ops += fb
    det += fd
    L = 10.5
    tip = sh + sax * (2.0 + L)
    tip_b = tip - sax * 1.7  # the stock blade stops short; a tapered point is added to reach `tip`
    sword = sword_ops(tip_b, -sax, blade_len=L - 1.7, spin=40.0)
    u_, v_, w_ = frame(-sax)
    Rs = np.stack([u_, v_, w_], 1) @ rot_matrix(0, 0, 40.0)
    T = max(0.5, config.min_feature() / 2 + 0.2)
    sword_det = [("add", Ellipsoid(tip_b - sax * 0.9, (0.95, T, 2.3), Rs), 0.1),
                 ("add", Cone(tip_b + sax * 0.6, tip, rf(0.45), rf(0.15)), 0.1)]
    for sg in (-1, 1):
        a0 = tip_b - sax * 0.2 + Rs[:, 1] * sg * (T + 0.1)
        a1 = tip_b - sax * 6.0 + Rs[:, 1] * sg * (T + 0.1)
        sword_det.append(("sub", Cone(a0, a1, fp(0.28, 0.3), fp(0.3, 0.32)), 0.06))
    # ---- open left hand raised, palm out
    hops = OpList()
    wr = J[("wrist", 1)]
    _hand(hops, wr, _n(J[("hand", 1)] - J[("elbow", 1)]), np.array([0, -0.2, -1.0]), s=1.05, spread=20.0, curl=26.0, talon=0.85)
    # ---- wings, half-raised, the right a little higher than the left
    wing_ops = []
    for sx, up in ((-1, 0.4), (1, 0.0)):
        wing_ops += _wing(sx, Pc((sx * 1.4, 1.6, 1.6)), up, fp, rf)
    # ---- tail: a tapering cord over the hip, curling up behind, ending in a spade
    tc = [Pp((0, 2.0, -0.8)), np.array([-1.0, 8.6, Z(4.0)]), np.array([4.6, 9.6, Z(2.4)]), np.array([7.4, 5.2, Z(4.4)])]
    tpts = [_cubic(tc, t) for t in np.linspace(0, 1, 26)]
    tail_ops = []
    for i in range(25):
        r0, r1 = 0.62 - 0.28 * i / 25, 0.62 - 0.28 * (i + 1) / 25
        tail_ops.append(("add", Cone(tpts[i], tpts[i + 1], max(r0, fp(0.34, 0.55)), max(r1, fp(0.34, 0.55))), 0.15 if i else 0.5))
    end = tpts[-1]
    td = _n(tpts[-1] - tpts[-3])
    sd = _n(np.cross(td, (0, 0, 1)))
    spade = [(1.5, 0.0), (0.0, 1.0), (-1.5, 0.0), (0.0, -1.0)]  # the spade: a diamond about `ctr` in the plane of sd
    ctr = end + td * 0.8
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(34.0)), h)
    f.apply_ops(ops + wing_ops + tail_ops)
    for op, p, k in det + sword_det + hops.ops:
        f.apply(p, op, k)
    f.apply_ops(sword)
    for (a0, b0), (a1, b1) in zip(spade, spade[1:] + spade[:1]):
        f.add(Slab(ctr, ctr + td * a0 + sd * b0, ctr + td * a1 + sd * b1, fp(0.6, 0.95)), k=0.02)  # fan from the centre
    hs = J["hs"]
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, J["Rh"])  # noqa: E731
    # ---- face: heavy brow, slanted eyes, a hard grin with two fangs, curled horns
    f.add(E((0, -1.9, 0.5), (1.3, 0.4, 0.32)), k=0.3)
    f.sub(E((0, -2.1, -1.5), (1.0, 0.34, 0.26)), k=0.08)
    for sx in (-1, 1):
        f.add(Cone(P((sx * 0.7, -2.2, -1.25)), P((sx * 0.8, -2.4, -1.8)), fp(0.36, 0.55), _tip(0.14)), k=0.03)  # fang
        sl = J["Rh"] @ rot_matrix(0, -sx * 26, 0)
        ec = P((sx * 0.55, -2.0, 0.15))
        f.sub(Ellipsoid(ec, np.array([0.4, 0.2, 0.15]) * hs, sl), k=0.05)
        f.add(Ellipsoid(P((sx * 0.6, -2.08, 0.42)), np.array([0.5, 0.2, 0.13]) * hs, sl), k=0.12)  # brow over it
        f.apply_ops(bezier_tube_ops(P((sx * 1.0, -0.6, 1.8)), P((sx * 2.1, 0.2, 2.7)), P((sx * 1.6, 1.8, 3.2)),
                                    rf(0.42), rf(0.22), n=9, k=0.12))  # short curled ram horns
        f.add(Cone(P((sx * 1.85, 0.1, -0.1)), P((sx * 2.8, 0.7, 0.45)), rf(0.32), rf(0.24)), k=0.12)  # pointed ears
    # ---- hellstone base follows
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(J["head"], (0, 0, 1), t_max=5.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else None
    m_fig = f.to_manifold()
    # ---- base: broken hellstone shards and a few loose stones
    gops = []
    for c, r in (((-7.6, -5.0), 0.9), ((8.4, -4.4), 0.7), ((-8.6, 3.4), 0.8), ((-3.6, -9.2), 0.6), ((3.0, -10.0), 0.55)):
        gops.append(("add", Ellipsoid((c[0], c[1], Z(0.1)), (r * 1.3, r, r * 0.8)), 0.2))
    for j in range(4):
        a = 2 * math.pi * j / 4 + 0.6
        pts = [np.array([2.8 * math.cos(a), 2.8 * math.sin(a), Z(0.05)])]
        for _ in range(4):
            a += rng.uniform(-0.4, 0.4)
            pts.append(pts[-1] + np.array([math.cos(a), math.sin(a), 0.0]) * rng.uniform(1.2, 1.6))
        for q0, q1 in zip(pts[:-1], pts[1:]):
            if np.linalg.norm(q1[:2]) < R_top - 1.0:
                gops.append(("sub", Cone(q0 + np.array([0, 0, 0.2]), q1 + np.array([0, 0, 0.2]), 0.22, 0.18), 0.05))
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Crown of the head above the base top (horns, wings and the raised sword excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/cambion.py",
#  "items": [
#   {"id": "detail:cambion", "name": "Cambion", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/cambion.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "environment": ["nine-hells", "urban"],
#     "features": ["bare chest", "bat wings", "curled horns", "fangs", "pointed ears", "spade tail"],
#     "gear": ["sword"],
#     "pose": ["striding, sword low in the right fist, left palm raised"],
#     "race": ["cambion"],
#     "role": ["mercenary"],
#     "weapons": ["claws", "greatsword", "tail"]}}
#  ]}
# ///
