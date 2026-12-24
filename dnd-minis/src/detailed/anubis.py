"""Anubis, Medium, 25 mm base: the jackal-headed god of the dead of Egyptian myth, guardian of tombs
and of the embalming of the dead, shown black. He stands in the striding pose of an Egyptian temple
statue, left foot forward, a was-sceptre planted in his right hand and the flail (nekhakha) held in
the crook of his left arm against the chest.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`) upright and slender, with
bare feet (`folk.bare_foot_ops`). Head: the Jackalwere's jackal skull (`jackalwere.py`: domed cranium,
long tapering muzzle, nose pad, almond eyes under a sharp brow, tall cupped ears), here with the mouth
closed and a short throat ruff. Shared with the Sobek (`sobek.py`) through `god_build`:
- A pleated linen kilt (shendyt) under a sash belt, a broad collar of three bead rows, arm bands and
  wristlets.
- The was-sceptre: a straight shaft with a forked foot on the ground and an angled animal-head top.
- Flail: a short handle over the left shoulder with three strings of beads falling behind it.

Base (flagstone): a temple floor with a canopic jar whose lid is a jackal head.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.canine import FlatCone, _n
from detailed.folk import Torus, bare_foot_ops
from detailed.human import arm_ops, fist_ops, leg_ops, solve_pose, torso_ops
from detailed.undead import Tube

META = {"name": "Anubis", "diam": 25.0, "size": "M", "height": 30.0, "color": (62, 58, 54)}
TAGS = {"category": "monster", "race": "anubis", "creature_type": "celestial", "role": "guardian of the dead",
        "weapons": ["was-sceptre"], "gear": ["flail", "kilt", "broad collar", "arm bands"], "armor": "none",
        "features": ["jackal head", "tall ears", "black"], "pose": "striding, sceptre planted, flail in the crook of the arm"}
HEAD_TOP = None


def god_pose(Z, left="crook"):
    """Striding temple-statue pose. left: 'crook' (hand at the chest) or 'down' (arm hanging, hand forward)."""
    hand_l = (1.7, -2.5, Z(19.4)) if left == "crook" else (4.4, -1.4, Z(12.6))
    pole_l = (1.0, 0.4, -1.0) if left == "crook" else (0.6, 1.0, -0.2)
    return {"scale": 0.95, "pelvis": (0.0, -0.2, Z(14.6)), "pelvis_rot": (0, 0, 0), "chest_rot": (-3, 0, 0),
            "head_rot": (2, 0, 0), "span_mul": 1.0, "head_scale": 0.92, "arm_mul": 1.02,
            "ankle": {-1: (-1.5, 2.2, Z(1.35)), 1: (1.5, -3.0, Z(1.35))},
            "toe": {-1: (-0.05, -1.0, 0.0), 1: (0.05, -1.0, 0.0)},
            "knee_pole": {-1: (0.0, -1.0, 0.0), 1: (0.0, -1.0, 0.0)},
            "hand": {-1: (-5.0, -2.6, Z(14.2)), 1: hand_l},
            "elbow_pole": {-1: (-1.0, 0.8, -0.4), 1: pole_l}}


def jackal_head_ops(J):
    """Jackal head (the Jackalwere's), mouth closed. Returns (body ops, detail ops, P, crown point)."""
    C, Rh, hs = J["head"], J["Rh"], J["hs"]
    P = lambda q: C + Rh @ (np.asarray(q, float) * hs)  # noqa: E731
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)  # noqa: E731
    rf = config.r_feature
    body = [("add", E((0, 0.5, 0.2), (1.8, 2.2, 1.9)), 0.0),  # cranium
            ("add", Cone(P((0, -1.0, -0.2)), P((0, -4.6, -0.7)), 1.25 * hs, 0.55 * hs), 0.6),  # muzzle
            ("add", Cone(P((0, -1.0, -1.0)), P((0, -4.0, -1.05)), 0.95 * hs, 0.42 * hs), 0.4),  # lower jaw, closed
            ("add", Cone(P((0, 0.6, -1.4)), J["neck"], 1.4 * hs, 1.9 * J["s"]), 0.6)]  # throat
    det = [("sub", Cone(P((0, -4.3, -0.98)), P((0, -1.6, -0.9)), 0.06 * hs), 0.03),  # mouth line
           ("add", E((0, -4.65, -0.5), (0.45, 0.4, 0.35)), 0.08)]  # nose pad
    for sx in (-1, 1):
        det += [("sub", Ellipsoid(P((sx * 0.75, -1.55, 0.3)), np.array([0.42, 0.3, 0.24]) * hs, Rh), 0.06),  # eye socket
                ("add", Sphere(P((sx * 0.72, -1.45, 0.28)), 0.26 * hs), 0.03),  # eye
                ("add", Cone(P((sx * 0.25, -1.9, 0.62)), P((sx * 1.15, -1.3, 0.75)), rf(0.28), rf(0.24)), 0.1)]  # brow
        b0, tip = P((sx * 0.95, 0.6, 1.5)), P((sx * 1.4, 0.9, 5.0))
        opening = Rh @ _n(np.array([sx * 0.2, -1.0, 0.1]))
        side = np.cross(opening, tip - b0)
        t = config.fdm_pick(0.7, 1.05)
        det.append(("add", FlatCone(b0, tip, 0.95, rf(0.18), t, side=side, rr=0.3 * t), 0.25))  # tall ear
        cut = opening * (t * 0.5 + 0.1)
        det.append(("sub", FlatCone(b0 + (tip - b0) * 0.15 + cut, b0 + (tip - b0) * 0.8 + cut, 0.6, 0.12, 0.6, side=side), 0.12))
    for j in range(7):  # short ruff at the throat
        a = math.radians(-60 + 20 * j)
        q = P((math.sin(a) * 1.4, -0.4 - math.cos(a) * 0.3, -1.8))
        det.append(("add", Cone(q, q + Rh @ np.array([math.sin(a) * 0.2, -0.3, -0.7]), 0.4, rf(0.22)), 0.12))
    return body, det, P, P((0, 0.5, 2.1))


def was_sceptre(f, hand, ground_z):
    """Straight shaft through the fist, forked foot on the ground, angled animal-head top."""
    rh = config.r_haft(0.32)
    foot = np.array([hand[0], hand[1], ground_z])
    top = np.array([hand[0], hand[1], hand[2] + 10.5])
    f.add(Cone(foot + np.array([0, 0, 1.2]), top, rh, rh), k=0.05)
    for sg in (-1, 1):  # forked foot
        f.add(Cone(foot + np.array([0, 0, 1.4]), foot + np.array([0, sg * 0.55, 0.0]), rh, rh * 0.9), k=0.1)
    hd = _n(np.array([0, -1.0, 0.55]))  # head leaning forward
    f.add(Cone(top - hd * 0.3, top + hd * 1.6, rh * 1.25, rh * 0.85), k=0.12)
    f.add(Cone(top + hd * 0.2, top + np.array([0, 0.25, 0.9]), config.r_feature(0.24), config.r_feature(0.2)), k=0.05)  # ear


def god_build(head_fn, seed, left="crook", left_item=None, head_extra=None, ground_ops=None, base_style="flagstone"):
    """Build an Egyptian god on the human kit. head_fn(J) -> (body, det, P, crown); left_item(f, J);
    head_extra(f, J, P); ground_ops(H, rng) -> list of ops. Returns (manifold, head-top height)."""
    D = 25.0
    R, H, R_top = base_dims(D)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    J = solve_pose(god_pose(Z, left))
    s, Rc, Rp = J["s"], J["Rc"], J["Rp"]
    ops = torso_ops(J, belly=-0.4, chest_mul=1.02)
    det = []
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=0.9, bare_forearm=True)
        ops += leg_ops(J, sx, trouser=0.94)
        fb, fd = bare_foot_ops(J[("ankle", sx)], J[("toe", sx)], H - 0.05, s=0.95)
        ops += fb
        det += fd
    hb, hd, P, crown = head_fn(J)
    ops += hb
    det += hd
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(36.0)), config.vox(0.08))
    f.apply_ops(ops)
    X, Y, Zg = f.grid()
    skin = Noise3(1.8, seed)
    band = np.abs(f.d) < 0.4
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    f.d[band] = (f.d[band] + 0.04 * skin(Xb, Yb, Zb)).astype(np.float32)
    for op, q, k in det:
        f.apply(q, op, k)
    if head_extra is not None:
        head_extra(f, J, P)
    # ---- right hand: the was-sceptre
    hr = J[("hand", -1)]
    fb, fd = fist_ops(hr, (0, 0, 1.0), (-1.0, 0.3, 0.0), s=s, rh=config.r_haft(0.32))
    for op, q, k in fb + fd:
        f.apply(q, op, k)
    was_sceptre(f, hr, H - 0.1)
    if left_item is not None:
        left_item(f, J)
    # ---- kilt, sash, broad collar, arm bands
    pel = J["pelvis"]
    upp = Rp @ np.array([0, 0, 1.0])
    for j in range(18):  # pleated kilt from flat pleat panels, the front panel longer
        a = 2 * math.pi * j / 18
        d = Rp @ np.array([math.cos(a), math.sin(a), 0])
        drop = 3.4 + 0.6 * max(0.0, -math.sin(a))
        f.add(Cone(pel + upp * 0.5 + d * 2.5 * s, pel - upp * drop + d * 3.05 * s, 0.5, 0.42), k=0.25)
    f.add(Torus(pel + upp * 0.7, upp, 2.6 * s, rf(0.42)), k=0.15)  # sash
    f.add(Box(pel + upp * 0.4 + Rp @ np.array([0, -2.7 * s, 0]), np.array([0.45, 0.25, 0.7]), 0.12, Rp), k=0.08)  # knot
    nk = J["neck"]
    upc = Rc @ np.array([0, 0, 1.0])
    for i, ring in enumerate((1.6, 2.05, 2.5)):  # broad collar, three bead rows
        c = nk - upc * (0.45 + 0.42 * i)
        f.add(Torus(c, upc + Rc @ np.array([0, -0.25, 0]), ring * s, rf(0.3)), k=0.12)
    for sx in (-1, 1):
        sh, el, wr = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
        f.add(Torus(sh + (el - sh) * 0.5, _n(el - sh), 1.0 * s, rf(0.28)), k=0.05)  # arm band
        f.add(Torus(wr - (wr - el) * 0.15, _n(wr - el), 0.72 * s, rf(0.32)), k=0.05)  # wristlet
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    top = float(crown[2] - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m_fig = max(parts, key=lambda q: q.volume())
    base, _ = textured_base(D, base_style, seed=seed)
    gops = ground_ops(H, rng) if ground_ops is not None else []
    if gops:
        ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
        Xg, Yg, Zg = ground.grid()
        ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
        ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
        base = base + ground.to_manifold()
    return base + m_fig, top


def _flail(f, J):
    """Flail in the crook of the left arm: handle up over the shoulder, three bead strings behind it."""
    s = J["s"]
    hl = J[("hand", 1)]
    ax = _n(np.array([0.3, 0.55, 1.0]))
    fb, fd = fist_ops(hl, ax, (0.2, -1.0, 0.0), s=s, rh=config.r_haft(0.3))
    for op, q, k in fb + fd:
        f.apply(q, op, k)
    rh = config.r_haft(0.3)
    a, b = hl - ax * 1.4, hl + ax * 5.4
    f.add(Cone(a, b, rh, rh), k=0.05)
    for t in (0.35, 0.6, 0.85):  # banded handle
        f.add(Torus(a + (b - a) * t, ax, rh + 0.05, config.r_feature(0.18)), k=0.03)
    f.add(Sphere(b, rh * 1.5), k=0.05)
    for j, dx in enumerate((-0.6, 0.0, 0.6)):  # bead strings falling behind the shoulder
        end = b + np.array([dx, 1.1, -3.4])
        pts = [b, b + np.array([dx * 0.6, 0.8, -0.8]), end]
        f.add(Tube(pts, [config.r_feature(0.22)] * 3), k=0.03)
        for t in np.linspace(0.25, 1.0, 4):
            q = pts[1] + (end - pts[1]) * t if t > 0.3 else pts[0] + (pts[1] - pts[0]) * (t / 0.3)
            f.add(Sphere(q, config.r_feature(0.34)), k=0.04)


def _canopic(H, rng):
    """A canopic jar with a jackal-head lid, beside the left foot."""
    c = np.array([6.6, -4.4, H])
    ops = [("add", Cone(c + np.array([0, 0, 0.1]), c + np.array([0, 0, 3.2]), 1.15, 1.45), 0.3),  # jar
           ("add", Cone(c + np.array([0, 0, 3.1]), c + np.array([0, 0, 3.5]), 1.3, 1.1), 0.1),  # rim
           ("add", Ellipsoid(c + np.array([0, 0, 4.3]), (0.95, 1.0, 0.9)), 0.2),  # lid head
           ("add", Cone(c + np.array([0, -0.4, 4.2]), c + np.array([0, -1.8, 4.0]), 0.55, 0.28), 0.2)]  # muzzle
    for sx in (-1, 1):
        ops.append(("add", Cone(c + np.array([sx * 0.45, 0.1, 4.8]), c + np.array([sx * 0.6, 0.2, 6.1]),
                                config.fdm_pick(0.42, 0.55), config.r_feature(0.2)), 0.1))  # ears
    for z in (1.0, 2.2):
        ops.append(("sub", Torus(c + np.array([0, 0, z]), (0, 0, 1.0), 1.32 + 0.1 * z, 0.08), 0.03))  # bands
    return ops


def build(seed=7301):
    global HEAD_TOP
    m, HEAD_TOP = god_build(jackal_head_ops, seed, left="crook", left_item=_flail, ground_ops=_canopic)
    return m


def measure_height(m):
    """Top of the skull above the base top (ears excluded)."""
    return HEAD_TOP
