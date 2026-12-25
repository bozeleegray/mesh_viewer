"""Human Monk (#30), Medium, 25 mm base: a martial-arts monk in a deep horse stance (feet wide, toes
turned out, knees bent out over the toes, hips low, back upright), the right fist driven straight
forward at chest height (palm down) and the left fist chambered at the hip (palm up, elbow back).

Head: bald, with ears; a focused expression (brows drawn down and together, a crease between them,
a set mouth), the chin a little down, eyes on the punch.

Body: a wrapped gi jacket whose crossed lapels (a raised collar band, left over right) run from behind
the neck down across the chest to the opposite hip; the jacket skirt below the sash, closed with an
overlap edge; sleeves ending just below the elbow in a hemmed, open cuff, with long folds and a slight sag. A wide sash round the waist
tied in a knot at the left front with two hanging ends. Loose trousers bloused at mid-shin. Forearms
and shins wrapped in bandage turns. Bare feet with five toes and nail dents. Flagstone base.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Sphere
from detailed import bandit_kit as kit
from detailed.biped import grad, lerp
from detailed.canine import _basis, _n
from detailed.folk import Torus, bare_foot_ops, cloth_noise
from detailed.human import Skirt, add_strap, arm_ops, head_ops, leg_ops, sleeve_folds, solve_pose, surface_ring, torso_ops
from detailed.tailor import strip_along

META = {"name": "Human Monk", "diam": 25.0, "size": "M", "height": 31.0, "color": (136, 126, 112)}
TAGS = {"category": "hero", "race": "human", "creature_type": "humanoid", "role": "monk",
        "weapons": [], "gear": ["sash", "bandage wraps"], "armor": "none", "features": ["bald", "gi", "barefoot"], "pose": "horse stance"}
INFO = {}
CROWN = 30.2


def pose(H):
    s = 1.2
    g = H - 0.15
    za = g + 1.35 * s
    p = {"scale": s, "pelvis": (0.0, 0.5, 0.0), "pelvis_rot": (4, 0, 6), "chest_rot": (-5, 0, -10),
         "head_rot": (5, 0, 4),
         "ankle": {1: (6.1, 0.9, za), -1: (-6.1, 0.2, za)},
         "toe": {1: (0.5, -0.87, 0), -1: (-0.5, -0.87, 0)},
         "knee_pole": {1: (1.0, -0.45, 0.0), -1: (-1.0, -0.45, 0.0)},
         "hand": {1: (4.2, 0.6, 0.0), -1: (-1.0, -9.3, 0.0)},
         "elbow_pole": {1: (0.35, 1.0, -0.3), -1: (-0.5, 0.2, -1.0)}}
    J0 = solve_pose(p)
    pz = H + CROWN - (J0["crown"][2] - J0["pelvis"][2])
    p["pelvis"] = (0.0, 0.5, pz)
    J0 = solve_pose(p)
    zc = J0["chest"][2]
    p["hand"] = {1: (4.0, 0.4, pz + 1.9 * s), -1: (-1.0, -9.3, zc + 2.0 * s)}
    return p, g


def fist(c, fw, bk, thumb, s=1.0):
    """Closed fist at c: knuckles toward fw (the punching face), back of the hand toward bk, thumb on the
    `thumb` side (handedness is set by the caller). Returns (body, detail) ops."""
    fw = _n(fw)
    bk = _n(np.asarray(bk, float) - fw * (np.asarray(bk, float) @ fw))
    ax = np.asarray(thumb, float)
    ax = _n(ax - fw * (ax @ fw) - bk * (ax @ bk))
    c = np.asarray(c, float)
    rf = config.r_feature
    body = [("add", Ellipsoid(c + bk * 0.1 * s, np.array([1.0, 0.82, 0.98]) * s, np.stack([fw, bk, ax], 1)), 0.25 * s),
            ("add", Ellipsoid(c - fw * 0.55 * s, np.array([0.7, 0.62, 0.85]) * s, np.stack([fw, bk, ax], 1)), 0.3 * s)]
    det = []
    for i in range(4):
        z = (-0.66 + 0.44 * i) * s
        r_k = rf((0.29 - 0.02 * i) * s)
        det.append(("add", Sphere(c + ax * z + bk * 0.5 * s + fw * 0.78 * s, r_k), 0.1 * s))  # knuckles
        det.append(("add", Cone(c + ax * z + fw * 0.95 * s + bk * 0.25 * s, c + ax * z + fw * 0.7 * s - bk * 0.65 * s,
                                rf(0.27 * s), rf(0.25 * s)), 0.1 * s))  # first finger joints, curled under
        det.append(("add", Cone(c + ax * z + fw * 0.7 * s - bk * 0.65 * s, c + ax * z + fw * 0.15 * s - bk * 0.72 * s,
                                rf(0.24 * s)), 0.1 * s))  # finger tips tucked into the palm
    for i in range(3):  # grooves between the fingers
        z = (-0.44 + 0.44 * i) * s
        det.append(("sub", Cone(c + ax * z + fw * 1.12 * s + bk * 0.45 * s, c + ax * z + fw * 0.95 * s - bk * 0.75 * s, 0.06 * s), 0.04 * s))
    # thumb: from the base of the palm across the front of the first two fingers
    det.append(("add", Cone(c - ax * 0.15 * s - fw * 0.5 * s - bk * 0.45 * s + ax * 1.05 * s,
                            c + ax * 0.75 * s + fw * 0.4 * s - bk * 0.55 * s, rf(0.33 * s), rf(0.27 * s)), 0.12 * s))
    det.append(("add", Cone(c + ax * 0.75 * s + fw * 0.4 * s - bk * 0.55 * s, c + ax * 0.05 * s + fw * 0.95 * s - bk * 0.62 * s,
                            rf(0.27 * s), rf(0.24 * s)), 0.1 * s))
    return body, det


def lapel_path(f, J, pts_local):
    """Surface points of the chest along rays from the chest centre toward local chest-frame targets."""
    s, Rc = J["s"], J["Rc"]
    o = J["chest"] + Rc @ (np.array([0, 0.25, 0.4]) * s)
    out = []
    for q in pts_local:
        d = _n(Rc @ np.asarray(q, float))
        p = f.surface_point(o, d, t_max=8.0)
        if p is not None:
            out.append(p)
    return out


def wraps(f, a, b, r0, r1, n, rr, slant=0.22, side=(0, 0, 1)):
    """Bandage turns round a limb from a to b: n slanted rings of tube radius rr whose radius runs from
    r0 to r1."""
    ax = _n(np.asarray(b, float) - np.asarray(a, float))
    M = _basis(ax, side)
    for i in range(n):
        t = (i + 0.5) / n
        c = lerp(a, b, t)
        tilt = slant * (1 if i % 2 == 0 else 0.6)
        nax = _n(ax + M[:, 0] * tilt)
        f.add(Torus(c, nax, r0 + (r1 - r0) * t + 0.02, rr), k=0.06)


def build(seed=30):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.1, 0.105))
    rf = config.r_feature
    p, g = pose(H)
    J = solve_pose(p)
    s, hs = J["s"], J["hs"]
    Rp, Rc, Rh = J["Rp"], J["Rc"], J["Rh"]
    pel = J["pelvis"]
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)
    up_c = Rc @ np.array([0, 0, 1.0])
    fwd_c = Rc @ np.array([0, -1.0, 0])
    ops, det = [], []
    ops += torso_ops(J, chest_mul=1.02)
    ops += kit.torso_extra_ops(J)
    ops.append(("add", Ellipsoid(Pc((0, 0.0, -0.4)), np.array([3.45, 2.45, 3.0]) * s, Rc), 0.8))  # loose jacket body
    feet = []
    for sx in (-1, 1):
        ops += kit.arm_ops(J, sx, sleeve=1.0, bare_forearm=True)
        ops += kit.leg_ops(J, sx, trouser=1.1)
        an = J[("ankle", sx)]
        fb, fd = bare_foot_ops(an, J[("toe", sx)], g, s=s * 0.95)
        ops += fb
        feet += fd
    hb, hd, P = kit.head_ops(J, ears=True, hair=None, jaw=1.0)
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)
    face = []
    for sx in (-1, 1):  # brows drawn down toward the nose
        face.append(("add", Cone(P((sx * 0.22, -2.2, 0.22)), P((sx * 1.05, -2.0, 0.5)), rf(0.17 * hs), rf(0.13 * hs)), 0.07))
        face.append(("sub", Cone(P((sx * 0.35, -2.4, -1.15)), P((sx * 0.62, -2.28, -1.62)), 0.06 * hs), 0.04))  # nasolabial lines
    face.append(("sub", Cone(P((0, -2.36, 0.18)), P((0, -2.3, 0.62)), 0.06 * hs), 0.03))  # crease between the brows
    # ---- jacket skirt (below the sash), overlap edge at the front, slightly to the left
    waist = pel + Rp @ (np.array([0, 0, 1.45]) * s)
    skirt = Skirt((pel[0], pel[1] - 0.05, 0), 3.35 * s, 2.55 * s, waist[2] + 0.2, pel[2] - 2.6 * s, config.fdm_pick(0.8, 1.15),
                  flare=0.32, open0=0.0, open1=0.0, folds=(0.16, 11), hem_amp=0.18, vent=0.0, yaw=14)
    # ---- fists
    lh, rh = J[("hand", 1)], J[("hand", -1)]
    rfw = _n(rh - J[("wrist", -1)])
    rb, rd = fist(rh + rfw * 0.15, rfw, (0, 0, 1.0), (1.0, 0, 0), s=s * 0.95)  # right: palm down, thumb toward the midline
    lfw = _n(lh - J[("wrist", 1)])
    lb, ld = fist(lh + lfw * 0.1, lfw, (0, 0, -1.0), (1.0, 0, 0), s=s * 0.95)  # left: palm up, thumb outward
    allops = ops + hb + hd + rb + lb + [("add", skirt, 0)]
    los, his = zip(*[q.bbox() for op, q, _k in allops if op == "add"])
    lo, hi = np.min(los, 0) - 1.6, np.max(his, 0) + 1.6
    lo[:2] = np.minimum(lo[:2], -R_top)
    hi[:2] = np.maximum(hi[:2], R_top)
    lo[2] = max(lo[2], H - 1.0)
    f = Field(lo, hi, h)
    for op, q, k in ops:
        q.pad = max(q.pad, 2.5)
        f.apply(q, op, k)
    for op, q, k in feet:
        f.apply(q, op, k)
    f.apply(skirt, "add", 0.3)
    # ---- wide gi sleeves to just below the elbow, open at the cuff
    for sx in (-1, 1):
        sh, el, wr = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
        af = _n(wr - el)
        end = el + af * 1.5 * s
        f.add(Cone(sh + _n(el - sh) * 0.45 * s - up_c * 0.1 * s, el, 1.12 * s, 1.22 * s), k=0.5)  # sleeve starts below the deltoid cap, no ball shoulder
        f.add(Cone(el, end, 1.22 * s, 1.55 * s), k=0.3)
        f.add(Ellipsoid(lerp(el, end, 0.55) - up_c * 0.45 * s, np.array([1.2, 1.2, 1.05]) * s, _basis(af, up_c)), k=0.35)  # sleeve sagging below the forearm
        for j in range(3):  # long folds down the sleeve
            th = math.radians(-60 + 60 * j)
            M = _basis(el - sh, up_c)
            rad = math.cos(th) * M[:, 1] + math.sin(th) * M[:, 0]
            q0 = f.surface_point(lerp(sh, el, 0.3), rad, t_max=3.0)
            q1 = f.surface_point(lerp(el, end, 0.5), _n(rad - af * (rad @ af)), t_max=3.0)
            if q0 is not None and q1 is not None:
                f.sub(Cone(q0, q1, 0.09 * s), k=0.06)
        f.add(Torus(end - af * 0.12, af, 1.5 * s, rf(0.22 * s)), k=0.08)  # hem
        f.sub(Cone(end - af * 0.7 * s, end + af * 0.4, 0.7 * s, 1.55 * s - 0.78), k=0.1)  # open cuff
        # forearm (bare, then wrapped) from inside the sleeve to the wrist
        f.add(Cone(el + af * 0.4 * s, wr, 0.8 * s, 0.6 * s), k=0.2)
        f.add(Ellipsoid(el + (wr - el) * 0.32, np.array([0.84, 0.84, 1.4]) * s, _basis(af, (0, 0, 1))), k=0.3)
        wraps(f, el + af * 1.7 * s, wr + af * 0.15, 0.82 * s, 0.62 * s, 6, rf(0.19 * s), side=(0, 0, 1))
        sleeve_folds(f, el, sh, 1.3 * s, n=3, s=s, side=wr - el)
    # ---- trousers bloused at mid-shin; shins wrapped down to the ankle
    for sx in (-1, 1):
        kn, an, hp = J[("knee", sx)], J[("ankle", sx)], J[("hip", sx)]
        sd = _n(an - kn)
        bl = lerp(kn, an, 0.42)
        f.add(Ellipsoid(bl, np.array([1.32, 1.32, 1.0]) * s, _basis(sd, (0, -1, 0))), k=0.35)
        f.add(Torus(bl + sd * 0.55 * s, sd, 1.0 * s, rf(0.2 * s)), k=0.25)  # gathered hem
        wraps(f, bl + sd * 0.9 * s, an + sd * 0.1, 0.98 * s, 0.76 * s, 6, rf(0.2 * s), side=(0, -1, 0))
        sleeve_folds(f, kn, hp, 1.6 * s, n=3, s=s, side=an - kn)
        for k_ in range(3):  # drape folds down the loose trouser from the knee
            a0 = math.radians(-40 + 40 * k_)
            M = _basis(sd, (0, -1, 0))
            dd = math.cos(a0) * M[:, 1] + math.sin(a0) * M[:, 0]
            q0 = f.surface_point(lerp(kn, an, 0.08), dd, t_max=4.0)
            q1 = f.surface_point(lerp(kn, an, 0.36), dd, t_max=4.0)
            if q0 is not None and q1 is not None:
                f.sub(Cone(q0, q1, 0.09 * s), k=0.06)
    cloth_noise(f, J, seed, amp=0.04, cell=1.3, keep_clear=[(J["head"], 3.2 * hs), (lh, 2.2), (rh, 2.2)])
    # ---- crossed lapels: under lapel (right panel) first, then the outer (left panel) over it
    under = lapel_path(f, J, [(0.55, 0.95, 3.0), (1.3, -0.2, 2.85), (1.15, -1.6, 1.6), (0.55, -2.2, 0.4), (-0.25, -2.3, -0.6)])
    outer = lapel_path(f, J, [(-1.3, -0.2, 2.85), (-1.1, -1.6, 1.7), (-0.45, -2.2, 0.55), (0.45, -2.3, -0.65),
                              (1.35, -2.0, -1.8), (2.2, -1.4, -2.75)])
    lw, lt = 1.15 * s, config.fdm_min(0.38, 0.6)
    strip_along(f, under, lw, lt, k=0.1)
    col = [Pc((math.sin(a) * 1.5, 0.3 + math.cos(a) * 1.4, 2.95 - 0.12 * abs(a))) for a in np.linspace(-1.75, 1.75, 15)]
    for a_, b_ in zip(col[:-1], col[1:]):  # collar band standing round the back of the neck
        f.add(Cone(a_, b_, 0.5 * s), k=0.15)
    strip_along(f, outer, lw, lt + 0.06, k=0.08)
    for a_, b_ in zip(outer[:-1], outer[1:]):  # edge line along the inner side of the outer lapel
        f.sub(Cone(a_ + grad(f, a_) * 0.05, b_ + grad(f, b_) * 0.05, 0.06), k=0.02)
    # ---- sash: wide band round the waist, knot at the left front, two hanging ends
    belt = surface_ring(f, waist, Rp @ np.array([0, 0, 1.0]), Rp @ np.array([0, -1.0, 0]), 0.4, n=44, out=0.06)
    add_strap(f, belt, waist, 1.5 * s, config.fdm_min(0.5, 1.0), k=0.12)
    kd = _n(Rp @ np.array([0.5, -1.0, 0.0]))
    kq = f.surface_point(waist, kd, t_max=8.0)
    if kq is not None:
        INFO["knot"] = True
        kc = kq + kd * 0.35 * s
        Mk = _basis(kd, (0, 0, 1))
        f.add(Ellipsoid(kc, np.array([0.55, 0.85, 0.7]) * s, _basis((0, 0, 1), kd)), k=0.15)  # knot
        f.sub(Cone(kc + kd * 0.5 * s - Mk[:, 0] * 0.6 * s, kc + kd * 0.5 * s + Mk[:, 0] * 0.6 * s, 0.06 * s), k=0.03)
        et = config.fdm_min(0.78, 1.1)
        for j, (ang, L) in enumerate(((14.0, 4.6), (-12.0, 3.6))):
            a = math.radians(ang)
            pts = [kc]
            for t in np.linspace(0.25, 1.0, 4):
                o = kc + np.array([math.sin(a) * L * t, 0, -L * t]) * 1.0 + kd * 0.8
                q = f.surface_point(o, -kd, t_max=3.0)
                pts.append(q + kd * (et * 0.5 + 0.05) if q is not None else o - kd * 0.6)
            for a_, b_ in zip(pts[:-1], pts[1:]):
                Lg = float(np.linalg.norm(b_ - a_))
                M = _basis(b_ - a_, kd)
                f.add(Box(lerp(a_, b_, 0.5), np.array([0.62 * s, et / 2, Lg / 2 + 0.1]), min(0.12, 0.45 * et), M), k=0.12)
            tip = pts[-1]
            f.sub(Cone(tip + kd * et * 0.6 - _basis(tip - pts[-2], kd)[:, 0] * 0.4 * s + (tip - pts[-2]) * 0.0,
                       pts[1] + kd * et * 0.6, 0.06), k=0.02)  # a fold line down each end
    # ---- head and face
    for op, q, k in hb + hd:
        q.pad = max(q.pad, 0.5)
        f.apply(q, op, k)
    for op, q, k in face:
        f.apply(q, op, k)
    # ---- fists
    for op, q, k in rb + rd + lb + ld:
        f.apply(q, op, k)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    INFO["crown"] = float(J["crown"][2] - H)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + m_body


def measure_height(m):
    """Crown of the bald head above the base top."""
    return INFO.get("crown")


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), INFO, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/human_monk.py",
#  "items": [
#   {"id": "detail:human_monk", "name": "Human Monk", "kind": "hero", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/human_monk.jpg", "hp_note": "Player character", "engraved": "Player character",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "environment": ["any"],
#     "features": ["bald", "barefoot", "gi"],
#     "gear": ["bandage wraps", "sash"],
#     "pose": ["horse stance"],
#     "race": ["human"],
#     "role": ["monk"]}}
#  ]}
# ///
