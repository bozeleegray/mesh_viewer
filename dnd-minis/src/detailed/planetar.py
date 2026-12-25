"""Planetar, Large, 50 mm base: a towering celestial warrior in plate, standing guard on a broken marble
stair with a huge greatsword planted point-down before it, both gauntleted hands resting on the grip,
its grand feathered wings spread wide and half-raised behind it, a stern, ageless face under a radiant
crown, lifted in judgment.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `head_ops`), scaled to
Large: broad and upright. Armour: a muscled breastplate with a raised neck guard, layered pauldrons and
vambraces. A full skirt of double-lamed tassets with embossed ribs hangs all round from a sword belt (placed
with `bugbear.first_hit`) over a flowing under-robe. Ridged greaves, fanned poleyns at the knees and banded
sabatons. Greatsword (`blade_ops`): a broad blade with bevelled edges and a fuller down both faces, a
cross-guard swept up into a pair of feathered wings, a wire-bound grip and a gem pommel in a ring
setting. Wings (`grand_wing_ops`, built in the 25 mm frame and scaled with `vrock._scaled`): a jointed arm
with seven primaries fanning from the hand and separating at their tips, eight secondaries, scapulars
and two rows of coverts, each feather a flat vane of even thickness. Head: bald, ageless and stern, with
full cheeks, a level brow and brows drawn down over the eyes, a strong jaw, and a radiant crown (a
circlet with rays standing out like a sunburst).

Base (flagstone): a broken marble stair with veining, angular chips knocked off the step edges, fluted
column stumps and a fallen Ionic capital (abacus, echinus, volutes) lying in the broken corner.

Engraved HP 200 (SRD 5.1 Planetar).

Conventions: millimetres, Z up, the planetar faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Sphere, field_from_ops, rot_matrix
from detailed.bone_devil import _frame_z
from detailed.bugbear import first_hit
from detailed.canine import _n
from detailed.folk import Torus
from detailed.human import arm_ops, fist_ops, head_ops, leg_ops, solve_pose, torso_ops
from detailed.parts import bezier_tube_ops
from detailed.vrock import _scaled

META = {"name": "Planetar", "diam": 50.0, "size": "L", "height": 50.0, "color": (200, 210, 190)}
TAGS = {"category": "monster", "race": "planetar", "creature_type": "celestial", "role": "guardian",
        "weapons": ["greatsword"], "gear": ["greatsword"], "armor": "plate",
        "features": ["feathered wings", "plate armour", "bald", "greatsword"], "pose": "standing guard, sword planted"}
HEAD_TOP = None


def grand_wing_ops(sx, t_f, rf):
    """A grand feathered wing built round the origin (its root), spread wide and half-raised: a jointed arm
    (shoulder, elbow, wrist) with seven primaries fanning from the hand and separating at their tips, eight
    secondaries along the forearm, tertials, and two rows of coverts layered over the bones. Each feather is a
    flat vane of even thickness. Scale it with `vrock._scaled`."""
    root = np.zeros(3)
    elbow = root + np.array([sx * 3.0, 1.4, 2.0])
    wrist = elbow + np.array([sx * 3.0, 0.8, 3.0])
    wtip = wrist + np.array([sx * 1.3, 0.3, 2.8])
    ops = []
    for a_, b_, ra, rb in ((root, elbow, 0.75, 0.55), (elbow, wrist, 0.55, 0.45), (wrist, wtip, 0.45, 0.32)):
        ob = bezier_tube_ops(a_, (a_ + b_) / 2 + np.array([sx * 0.3, 0.3, 0.2]), b_, ra, rb, n=8, k=0.2)
        ops += ob[:1] + [(o, p_, 0.03) for o, p_, _ in ob[1:]]
    nrm = _n(np.cross(elbow - root, wrist - elbow) * sx)
    if nrm[1] < 0:
        nrm = -nrm

    def feather(a, d, L, w, kk=0.1):
        d = _n(d - nrm * (d @ nrm))
        x = _n(np.cross(nrm, d))
        return ("add", Box(a + d * L * 0.5, (w, t_f, L * 0.5), t_f * 0.95, np.stack([x, nrm, d], 1)), kk)
    out_dn = _n(np.array([sx * 0.75, 0.2, -1.0]))
    hdir = _n(wtip - wrist)
    for j in range(7):  # primaries fanning from the hand, separate at their tips
        t = 0.1 + 0.9 * j / 6
        a = wrist + (wtip - wrist) * t
        d = _n(out_dn * (1 - j / 6) * 1.1 + hdir * (j / 6) + np.array([sx * 0.6, 0, 0]))
        ops.append(feather(a, d, 4.6 + 0.4 * j, 0.55))
    for j in range(8):  # secondaries along the forearm
        t = j / 7
        a = elbow + (wrist - elbow) * t
        d = _n(out_dn + np.array([0, 0, -0.2 * (1 - t)]) - np.array([sx * 0.3 * (1 - t), 0, 0]))
        ops.append(feather(a, d, 4.0 + 0.4 * t, 0.6))
    for j in range(3):  # tertials (scapulars) over the shoulder
        a = root + (elbow - root) * (0.3 + 0.3 * j)
        ops.append(feather(a, _n(np.array([sx * 0.3, 0.35, -1.0])), 3.0 + 0.3 * j, 0.6))
    for off, L in ((0.2, 2.2), (0.85, 1.5)):  # two rows of coverts layered over the bones
        for seg in ((root, elbow), (elbow, wrist), (wrist, wtip)):
            for t in np.linspace(0.15, 0.85, 3):
                a = seg[0] + (seg[1] - seg[0]) * t
                ops.append(feather(a - out_dn * off, out_dn, L, 0.55, 0.12))
    return ops


def blade_ops(tip, up, flat, L, w0, th, rf):
    """A broad greatsword blade standing point-down: flat faces, a long point, and a fuller down both faces."""
    tip, up, flat = np.asarray(tip, float), _n(up), _n(flat)
    side = _n(np.cross(flat, up))
    M = np.stack([side, flat, up], 1)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        d = np.stack([X - tip[0], Y - tip[1], Z - tip[2]], -1) @ M
        x, y, z = np.abs(d[..., 0]), np.abs(d[..., 1]), d[..., 2]
        hw = w0 * (0.78 + 0.22 * np.clip(z / L, 0, 1)) * np.minimum(1.0, np.sqrt(np.clip(z / 3.2, 0, 1)) * 0.92 + 0.08)
        thz = th * np.minimum(1.0, 0.45 + 0.55 * np.clip(z / 3.2, 0, 1))
        bev = (x - hw) * 0.9 + (y - 0.35 * thz) * 0.45  # bevelled edges
        return np.maximum(np.maximum(np.maximum(x - hw, y - thz), bev), np.maximum(-z, z - L))
    e = max(w0, th) + 1.0
    lo = np.minimum(tip, tip + up * L) - e
    hi = np.maximum(tip, tip + up * L) + e
    ops = [("add", Func(fn, lo, hi), 0.0)]
    fd = config.fdm_pick(0.18, 0.18)
    for sg in (-1, 1):  # fuller down both faces
        ops.append(("sub", Box(tip + up * L * 0.62 + flat * sg * (th + 0.02), np.array([w0 * 0.22, fd * 1.4, L * 0.3]), 0.1, M), 0.05))
    return ops


def build(seed=1200):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.15)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    step = Z(2.0)  # it stands on the upper step
    S = 1.75
    sw_c = np.array([0.0, -7.2, step + 19.0])  # cross-guard centre
    pose = {"scale": S, "pelvis": (0.0, 1.0, step + 25.6), "pelvis_rot": (-2, 0, 0), "chest_rot": (-4, 0, 0),
            "head_rot": (-8, 0, 0), "span_mul": 1.1, "head_scale": 0.95,
            "ankle": {-1: (-4.4, 1.0, step + 3.0), 1: (4.4, 1.6, step + 3.0)},
            "toe": {-1: (-0.2, -1.0, 0.0), 1: (0.2, -1.0, 0.0)},
            "hand": {-1: tuple(sw_c + np.array([-1.3, 0.3, 1.6])), 1: tuple(sw_c + np.array([1.3, 0.3, 1.6]))},
            "elbow_pole": {-1: (-1.0, 0.4, -0.5), 1: (1.0, 0.4, -0.5)}}
    J = solve_pose(pose)
    s = J["s"]
    Rc, Rp = J["Rc"], J["Rp"]
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    Pp = lambda q: J["pelvis"] + Rp @ (np.asarray(q, float) * s)  # noqa: E731
    ops = torso_ops(J, belly=-0.2, chest_mul=1.15)
    det = []
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.1, bare_forearm=False)
        ops += leg_ops(J, sx, trouser=1.05)
        an, tf = J[("ankle", sx)], J[("toe", sx)]
        fc = np.array([an[0], an[1], step + 0.9]) + tf * 1.4
        ops += [("add", Ellipsoid(fc, (1.3, 2.6, 1.0), np.stack([np.cross(tf, (0, 0, 1)), tf, np.array([0, 0, 1.0])], 1)), 0.5),  # sabaton
                ("add", Cone(an, fc, 1.3, 1.2), 0.4)]
        fb, fd = fist_ops(J[("hand", sx)], np.array([0, 0, 1.0]), _n(np.array([sx * 0.3, -1.0, 0.2])), s=s * 0.9, rh=0.9)
        ops += fb
        det += fd
    hb, hd, P = head_ops(J, ears=True, hair=None, jaw=1.05)
    ops += hb
    det += hd
    # ---- greatsword planted point-down
    blade = 19.0
    up_ = np.array([0, 0, 1.0])
    flat = np.array([0, 1.0, 0])
    sword = blade_ops(sw_c - up_ * blade, up_, flat, blade - 0.4, 1.75, config.fdm_pick(0.55, 0.7), rf)
    sword += [("add", Box(sw_c, np.array([1.9, 0.75, 0.55]), 0.25), 0.15),  # guard block
              ("add", Ellipsoid(sw_c + np.array([0, -0.65, 0]), (0.55, 0.3, 0.55)), 0.1)]  # boss
    for sx in (-1, 1):  # the cross-guard swept up into a pair of feathered wings
        g0 = sw_c + np.array([sx * 1.6, 0, 0])
        g2 = g0 + np.array([sx * 3.6, 0, 1.8])
        ob = bezier_tube_ops(g0, g0 + np.array([sx * 2.0, 0, -0.4]), g2, 0.55, rf(0.34), n=8, k=0.15)
        sword += ob[:1] + [(o, p_, 0.03) for o, p_, _ in ob[1:]]
        for j in range(4):  # feathers along each wing of the guard, hanging down and out
            u = 0.25 + 0.22 * j
            q = (1 - u) ** 2 * g0 + 2 * (1 - u) * u * (g0 + np.array([sx * 2.0, 0, -0.4])) + u * u * g2
            dv = _n(np.array([sx * 0.35, 0, -1.0]))
            tf_ = config.fdm_pick(0.32, 0.5)
            sword.append(("add", Box(q + dv * 0.7, np.array([0.38, tf_, 0.8]), tf_ * 0.9, np.stack([np.cross(flat, dv), flat, dv], 1)), 0.08))
    sword += [("add", Cone(sw_c + up_ * 0.4, sw_c + up_ * 5.6, 1.0, 0.95), 0.1)]  # grip, filling both fists
    for t in np.linspace(0.6, 5.0, 7):
        sword.append(("add", Torus(sw_c + up_ * t, up_, 1.0, 0.22), 0.04))  # wire binding
    pm = sw_c + up_ * 6.5
    sword += [("add", Torus(pm, flat, 0.95, 0.3), 0.08),  # pommel ring setting
              ("add", Ellipsoid(pm, (0.8, 0.75, 0.95)), 0.06),  # the gem
              ("add", Cone(pm + up_ * 0.9, pm + up_ * 1.5, 0.35, rf(0.3)), 0.05)]
    # ---- wings half-raised
    wings = []
    t_f = config.fdm_pick(0.36, 0.6)
    for sx in (-1, 1):  # grand wings spread wide and half-raised
        root = Pc((sx * 1.2, 1.9, 1.9))
        wings += _scaled(grand_wing_ops(sx, t_f, rf), root, 1.75)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(58.0)), h)
    f.apply_ops(ops + sword + wings)
    for op, p, k in det:
        f.apply(p, op, k)
    hs, Rh = J["hs"], J["Rh"]
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)  # noqa: E731
    f.add(E((0, -1.95, 0.5), (1.3, 0.32, 0.24)), k=0.2)  # firm, level brow
    f.add(E((0, -1.5, -1.9), (1.15, 0.8, 0.55)), k=0.3)  # strong jaw
    for sx in (-1, 1):
        f.add(E((sx * 1.05, -1.7, -0.75), (0.6, 0.55, 0.65)), k=0.35)  # full, smooth cheeks: ageless, not gaunt
        f.add(Cone(P((sx * 0.25, -2.25, 0.4)), P((sx * 1.0, -2.1, 0.62)), 0.22 * hs, 0.2 * hs), k=0.08)  # stern brows, drawn down
    # radiant crown: a circlet round the brow with rays standing out from it like a sunburst
    cz = Rh @ np.array([0, 0, 1.0])
    ring = []
    for j in range(20):
        a = 2 * math.pi * j / 20
        dv = Rh @ np.array([math.sin(a), -math.cos(a), 0.0])
        tp = f.surface_point(P((0, 0, 1.05)), dv, t_max=4.0)
        if tp is not None:
            ring.append(tp + dv * 0.1)
    for a_, b_ in zip(ring, ring[1:] + ring[:1]):
        if np.linalg.norm(b_ - a_) < 2.0:
            f.add(Cone(a_, b_, 0.42, 0.42), k=0.1)
    for j, q in enumerate(ring):
        if j % 2 == 0:
            dv = _n(q - P((0, 0, 1.05)) + cz * 0.9)
            ln = 2.2 if j % 4 == 0 else 1.4
            f.add(Cone(q, q + dv * ln, 0.5, rf(0.34)), k=0.06)  # ray
    # ---- armour: muscled breastplate, neck guard, pauldrons, vambraces, tassets, robe, greaves
    f.add(Ellipsoid(Pc((0, -0.3, 0.3)), np.array([3.4, 2.4, 3.0]) * s, Rc), k=0.4)
    for sx in (-1, 1):
        f.add(Ellipsoid(Pc((sx * 1.3, -2.2, 1.2)), np.array([1.4, 0.5, 1.1]) * s, Rc), k=0.4)  # pectoral swells
    f.add(Cone(Pc((0, -2.55, 2.0)), Pc((0, -2.4, -1.8)), 0.4, 0.4), k=0.3)  # centre ridge
    f.add(Torus(Pc((0, 0.1, 3.0)), Rc @ np.array([0, 0, 1.0]), 1.6 * s, 0.5), k=0.2)  # neck guard
    for sx in (-1, 1):
        shp = J[("sh", sx)]
        for j in range(3):
            q = shp + Rc @ np.array([sx * 0.3 * j, 0, 0.8 - 0.6 * j]) * s
            f.add(Ellipsoid(q, np.array([1.7 - 0.1 * j, 1.6, 0.5]) * s, Rc @ rot_matrix(0, sx * 24, 0)), k=0.15)
        el, wr = J[("elbow", sx)], J[("wrist", sx)]
        f.add(Cone(el + (wr - el) * 0.25, wr, 0.9 * s, 0.75 * s), k=0.15)
        kn, an = J[("knee", sx)], J[("ankle", sx)]
        f.add(Cone(kn + (an - kn) * 0.1, an + (kn - an) * 0.2, 1.0 * s, 0.8 * s), k=0.15)
        f.add(Sphere(kn + np.array([0, -0.6, 0.2]), 0.95 * s), k=0.15)
    up = Rp @ np.array([0, 0, 1.0])
    belt = Pp((0, 0, -0.3))
    for j in range(10):  # a full armoured skirt of tassets all round, two overlapping lames each
        a = -math.pi + (j + 0.5) * 2 * math.pi / 10
        d = Rp @ np.array([math.sin(a), -math.cos(a), 0])
        tp = first_hit(f, belt, d, t_max=8.0)
        if tp is None:
            continue
        x_ = _n(np.cross(up, d))
        for lame in range(2):
            q = tp + d * (0.55 + 0.35 * lame) - up * (2.0 + 2.5 * lame)
            dn = _n(-up + d * 0.22)
            Rt = np.stack([x_, _n(np.cross(dn, x_)), dn], 1)
            f.add(Box(q, np.array([1.25, 0.42, 1.7]), 0.3, Rt), k=0.12)
            f.add(Cone(q - dn * 1.4 + Rt[:, 1] * 0.4, q + dn * 1.4 + Rt[:, 1] * 0.4, 0.22, 0.22), k=0.05)  # embossed rib
    f.add(Torus(belt, up, 2.95 * s, 0.6), k=0.15)  # sword belt over the waist
    for sx in (-1, 1):  # greaves: a raised ridge down the shin, a fanned poleyn at the knee, banded sabatons
        kn, an = J[("knee", sx)], J[("ankle", sx)]
        shin_f = kn + np.array([0, -1.0, 0]) * 1.0 * s
        f.add(Cone(kn + (an - kn) * 0.15 + np.array([0, -1.0 * s, 0]), an + (kn - an) * 0.2 + np.array([0, -0.85 * s, 0]), 0.35, 0.3), k=0.12)
        for j in range(3):
            f.add(Ellipsoid(kn + np.array([sx * (j - 1) * 0.6, -0.95 * s, 0.3 + 0.25 * abs(j - 1)]), (0.6, 0.35, 0.8),
                            rot_matrix(0, sx * (j - 1) * 25, 0)), k=0.12)  # poleyn fan
        tf = J[("toe", sx)]
        for j in range(4):
            c_ = np.array([an[0], an[1], step + 1.6 - 0.15 * j]) + tf * (0.6 + 0.85 * j)
            f.add(Ellipsoid(c_, (1.35 - 0.08 * j, 0.42, 0.95 - 0.1 * j), np.stack([np.cross(tf, (0, 0, 1)), tf, np.array([0, 0, 1.0])], 1)), k=0.1)  # sabaton lames
    for j in range(12):  # flowing under-robe beneath the tassets
        a = 2 * math.pi * j / 12
        d = np.array([math.sin(a), -math.cos(a), 0])
        top_ = Pp((0, 0, -1.2)) + d * 2.4 * s
        bot = np.array([J["pelvis"][0], J["pelvis"][1], step + 8.5]) + d * 4.8
        f.add(Cone(top_, bot, 1.0, 1.3 if j % 2 else 1.0), k=0.5)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(J["head"], (0, 0, 1), t_max=6.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else float(J["crown"][2] - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- broken marble stair and fluted column stumps
    gops = [("add", Box((0, 4.0, Z(0.9)), np.array([16.0, 12.0, 1.1]), 0.3), 0.0),
            ("add", Box((0, -11.0, Z(0.3)), np.array([14.0, 4.0, 0.5]), 0.3), 0.0),
            ("sub", Ellipsoid((13.5, -3.5, Z(2.6)), (3.2, 3.0, 1.8)), 0.3)]  # broken corner of the upper step
    crng = np.random.default_rng(seed + 3)
    for x, zt, yf in ((-12.0, Z(2.0), -8.0), (-6.0, Z(2.0), -8.0), (4.5, Z(2.0), -8.0), (9.0, Z(2.0), -8.0), (-9.0, Z(0.8), -15.0), (6.5, Z(0.8), -15.0)):
        # chipped and broken step edges: angular wedges knocked off the nosing
        w = crng.uniform(0.9, 2.0)
        gops.append(("sub", Box((x + crng.uniform(-0.8, 0.8), yf, zt), np.array([w, 0.65, 0.65]) * crng.uniform(0.8, 1.2), 0.08,
                                rot_matrix(crng.uniform(35, 55), crng.uniform(-12, 12), crng.uniform(-15, 15))), 0.06))
    if not config.FDM:  # marble veining: fine meandering cracks across the treads and risers
        for _ in range(9):
            p0 = np.array([crng.uniform(-14, 14), crng.uniform(-14, 14), 0.0])
            ang = crng.uniform(0, math.pi)
            pts = [p0]
            for _k in range(5):
                ang += crng.uniform(-0.6, 0.6)
                pts.append(pts[-1] + np.array([math.cos(ang), math.sin(ang), 0]) * 1.6)
            for a_, b_ in zip(pts[:-1], pts[1:]):
                for zz, ylim in ((Z(2.0), (-8.0, 16.0)), (Z(0.8), (-15.0, -7.0))):
                    if ylim[0] + 0.5 < a_[1] < ylim[1] - 0.5 and abs(a_[0]) < 13.5:
                        gops.append(("sub", Cone(np.array([a_[0], a_[1], zz]), np.array([b_[0], b_[1], zz]), 0.13, 0.13), 0.02))
    # a fallen Ionic capital lying in the broken corner: abacus slab, rounded echinus, scrolled volutes
    cpc = np.array([13.0, -4.6, Z(2.2)])
    Rcp = rot_matrix(0, 78, 25)
    CP = lambda q: cpc + Rcp @ np.asarray(q, float)  # noqa: E731
    gops += [("add", Box(CP((0, 0, 1.0)), np.array([3.0, 2.6, 0.5]), 0.2, Rcp), 0.1),
             ("add", Ellipsoid(CP((0, 0, 0.1)), (2.2, 2.0, 0.8), Rcp), 0.3),
             ("add", Cone(CP((0, 0, -0.4)), CP((0, 0, -1.6)), 2.0, 1.9), 0.2)]  # a stub of the shaft
    for sx in (-1, 1):
        gops.append(("add", Torus(CP((sx * 2.4, 0, 0.3)), Rcp @ np.array([0, 1.0, 0]), 0.75, 0.45), 0.1))  # volute scroll
        gops.append(("add", Sphere(CP((sx * 2.4, 0, 0.3)), 0.4), 0.08))  # its eye
    for c, hh in (((-15.0, 9.0), 6.0), ((15.0, 10.0), 3.4)):
        cc = np.array([c[0], c[1], Z(0.0)])
        gops.append(("add", Cone(cc, cc + np.array([0, 0, hh + 2.4]), 2.4, 2.3), 0.2))
        gops.append(("sub", Cone(cc + np.array([0, 0, hh + 3.9]), cc + np.array([0, 0, hh + 9.0]), 3.9, 3.9), 0.1))
        for j in range(10):
            a = 2 * math.pi * j / 10
            q = cc + np.array([2.4 * math.cos(a), 2.4 * math.sin(a), 0])
            gops.append(("sub", Cone(q, q + np.array([0, 0, hh + 1.0]), 0.32, 0.32), 0.05))
    ground = field_from_ops(gops, config.vox(0.12), pad=0.8)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.4)).astype(np.float32)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Crown of the head above the base top (wings excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/planetar.py",
#  "items": [
#   {"id": "detail:planetar", "name": "Planetar", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "preview": "dnd-minis/previews/detail/planetar.jpg", "hp": 200, "armor_class": 19, "challenge": 16.0, "stat_block": "Planetar (SRD 5.1)", "engraved": "HP 200",
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["celestial"],
#     "damage": ["radiant", "slashing"],
#     "environment": ["astral-plane", "temple"],
#     "features": ["bald", "feathered wings", "greatsword", "plate armour"],
#     "gear": ["greatsword"],
#     "pose": ["standing guard, sword planted"],
#     "race": ["planetar"],
#     "resistance": ["bludgeoning", "piercing", "radiant", "slashing"],
#     "role": ["guardian"],
#     "weapons": ["greatsword"]}}
#  ]}
# ///
