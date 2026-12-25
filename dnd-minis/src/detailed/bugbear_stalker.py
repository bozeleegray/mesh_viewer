"""Bugbear Stalker (#1049), Medium, 25 mm base: a bugbear ambusher sneaking up on its victim, bent low, the long
left arm stretched out with the claws open to seize it, the morningstar held back out of sight in the right hand.

SRD 5.2 (Bugbear Stalker): Medium fey, HP 65, gear chain shirt, six javelins and a morningstar; Quick Grapple and
Abduct (it seizes a creature and carries it off at no cost in speed). The figure carries exactly that gear.

Built on the Bugbear's kit (`bugbear.py`): the bearish head, muscled arms, clawed feet, gripping hand, morningstar
and the strand fur, which here shows on the head, neck, forearms and legs. The open left hand is `ghoul._hand`.

Chain shirt: a separate shell over the trunk and upper arms with short sleeves and a skirt hanging in folds to
the upper thigh (`goblin_boss.MailSkirt`), covered in staggered rows of rings laid round the trunk and round each
sleeve. A shaggy ruff falls over its collar. A belt with an iron buckle gathers it at the waist.
Javelins: six in a hide quiver slung across the back, leaf-shaped heads up over the right shoulder, on a baldric
crossing the chest. Earth base: a boot lost by its last victim, and stones.

Engraved HP 65 (SRD 5.2 Bugbear Stalker).

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, OpList, Sphere, field_from_ops, frame, rot_matrix
from detailed.biped import boot_ops, grad, lerp, limb_ops, rays_points, strap
from detailed.bugbear import CRANIUM, StrandFur, arm_ops, foot_ops, grip_hand_ops, head_ops, morningstar
from detailed.canine import _basis, _n, _tip, fur_pass
from detailed.ghoul import _hand
from detailed.goblin_boss import MailSkirt

META = {"name": "Bugbear Stalker", "diam": 25.0, "size": "M", "height": 33.0, "color": (128, 104, 84)}
TAGS = {"category": "monster", "race": "bugbear", "creature_type": "fey", "role": "ambusher",
        "weapons": ["morningstar", "javelins"], "gear": ["quiver", "belt", "baldric"], "armor": "mail",
        "features": ["fangs", "claws", "fur", "hunched", "muscular", "long arms"], "pose": "stalking, reaching to grab"}
HEAD_TOP = None


def rings(f, o, axis, front, ref, pitch, amp, band=0.35, z_min=-1e9):
    """Mail over the whole surface of f: staggered rows of rings round the axis through o; `ref` is the radius (mm)
    at which the rings are as wide as they are high. Below z_min (the hem) the surface stays plain and full thickness."""
    w = _n(axis)
    u = _n(np.asarray(front, float) - w * np.dot(front, w))
    v = np.cross(w, u)
    idx = np.nonzero(np.abs(f.d) < band)
    X = f.lo + f.h * np.stack(idx, 1).astype(np.float64) - np.asarray(o, float)
    n = max(8, round(2 * math.pi * ref / pitch))  # whole number of rings, so there is no seam
    a = np.arctan2(X @ v, X @ u) * n / (2 * math.pi)
    z = (X @ w) / (pitch * 0.72)
    row = np.round(z)
    st = 0.5 * (row % 2)
    du = (a - st - np.round(a - st)) * pitch
    dz = (z - row) * pitch * 0.72
    r = np.sqrt(du ** 2 + (dz * 1.15) ** 2)
    ring = np.clip(1.0 - np.abs(r - pitch * 0.33) / (pitch * 0.2), 0.0, 1.0)
    on = np.clip((f.lo[2] + f.h * idx[2] - z_min) / 0.3, 0.0, 1.0)
    f.d[idx] = (f.d[idx] - on * (amp * ring - amp * 0.4)).astype(np.float32)


def union(f, s):
    """Union of the smaller field s into f, resampled on f's grid."""
    i0, i1 = f._window(s.lo + 2 * f.h, s.lo + s.h * (s.n - 1) - 2 * f.h)
    sl = tuple(slice(p, q) for p, q in zip(i0, i1))
    P = np.stack(np.broadcast_arrays(*f.grid(i0, i1)), -1).reshape(-1, 3)
    f.d[sl] = np.minimum(f.d[sl], s.sample(P).reshape(tuple(i1 - i0)))


def javelin_ops(a, d, ln, ref):
    """Javelin from the butt a along d: shaft, socket and a leaf-shaped head with a midrib."""
    rf = config.r_feature
    d = _n(d)
    u, v, _w = frame(d, up=ref)
    b = a + d * ln
    M = np.stack([u, v, d], 1)
    return [("add", Cone(a, b, config.r_haft(0.46)), 0.0),
            ("add", Cone(b - d * 0.9, b + d * 0.3, rf(0.62), rf(0.5)), 0.08),
            ("add", Ellipsoid(b + d * 1.5, (config.fdm_pick(0.8, 1.0), config.fdm_pick(0.44, 0.68), 1.7), M), 0.1),
            ("add", Cone(b + d * 0.2, b + d * 3.0, rf(0.36), _tip(0.2)), 0.08)]


def build(seed=1049):
    global HEAD_TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    Z = lambda z: H + z  # noqa: E731
    g = H + 0.05
    lean = rot_matrix(40, 0, 0)
    ops, det = [], []
    # ---- trunk bent forward from the hips
    trunk = [((0, 4.6, Z(14.6)), (3.3, 2.6, 2.5), None, 0.0),
             ((0, 3.0, Z(18.6)), (3.4, 2.9, 3.0), None, 1.5),
             ((0, 0.9, Z(23.2)), (4.3, 3.0, 3.5), lean, 1.5),
             ((0, 2.8, Z(25.6)), (4.1, 2.8, 2.8), lean, 1.6)]
    for c, r, M, k in trunk:
        ops.append(("add", Ellipsoid(c, r, M), k))
    ops.append(("add", Cone((0, 0.4, Z(26.2)), (0, -3.0, Z(28.8)), 2.6, 2.0), 1.0))  # neck thrust forward
    sh = {sx: np.array([sx * 4.7, 0.4, Z(25.8)]) for sx in (-1, 1)}
    for sx in (-1, 1):
        ops.append(("add", Sphere(sh[sx], 1.95), 1.2))
        ops.append(("add", Ellipsoid((sx * 2.2, -0.9, Z(23.0)), (2.1, 1.4, 1.9), lean), 1.0))  # pectorals
    head_c = np.array([-0.2, -3.9, Z(30.2)])
    head_R = rot_matrix(6, 0, 10)
    hb, hd, ears, hinfo = head_ops(head_c, head_R)
    ops += hb
    det += hd
    # ---- legs in a long, crouched stride, left foot leading
    legs = {1: [np.array(q) for q in ((2.5, 4.4, Z(14.2)), (4.2, -2.0, Z(9.4)), (4.0, -1.3, Z(3.1)))],
            -1: [np.array(q) for q in ((-2.5, 4.6, Z(14.2)), (-4.4, 2.0, Z(8.0)), (-4.3, 6.9, Z(3.3)))]}
    for sx, J in legs.items():
        ops += limb_ops(J, [2.3, 1.7, 1.15], k=0.8)
        ops.append(("add", Ellipsoid(lerp(J[0], J[1], 0.45), (2.2, 2.3, 3.1), _basis(J[1] - J[0], (0, 1, 0))), 0.9))
        ops.append(("add", Ellipsoid(lerp(J[1], J[2], 0.35) + np.array([0, 0.5, 0]), (1.5, 1.6, 2.2), _basis(J[2] - J[1], (0, 1, 0))), 0.6))
        fo, fd = foot_ops(J[2], (0.12 * sx, -1.0, 0), s=1.05, ground=g)
        ops += fo
        det += fd
    # ---- arms: the left reaching, the right holding the morningstar low and back
    rh = config.r_haft(0.6)
    grip = np.array([-8.3, -1.6, Z(17.6)])
    ms_head = np.array([-7.0, 5.6, Z(12.6)])
    dms = _n(ms_head - grip)
    o_r = np.array([-0.7, 0.1, 0.9])
    o_r = _n(o_r - dms * (o_r @ dms))
    el_r = np.array([-8.2, 2.6, Z(21.4)])
    arms = {-1: [sh[-1], el_r, grip + o_r * (rh + 0.85) + _n(el_r - grip) * 1.1],
            1: [sh[1], np.array([7.5, -2.0, Z(20.6)]), np.array([5.2, -5.7, Z(23.4)])]}
    for J in arms.values():
        ops += arm_ops(J)
    los, his = zip(*[p.bbox() for op, p, _k in ops if op == "add"])
    lo, hi = np.min(los, 0) - 2.0, np.max(his, 0) + 2.0
    lo[:2] = np.minimum(lo[:2], -R_b)
    hi[:2] = np.maximum(hi[:2], R_b)
    hi[2] = Z(39.0)
    f = Field(lo, hi, config.vox(config.fdm_pick(0.118, 0.125)))
    f.apply_ops(ops)
    # ---- fur
    up = np.array([0, 0, 1.0])
    regions = [StrandFur([hinfo["muzzle"]], head_R @ np.array([0, 1.0, 0.35]), 0.28, 0.55, 0.08, seed),
               StrandFur([hinfo["skull"]], head_R @ np.array([0, 1.0, 0.1]), 0.35, 0.8, 0.12, seed + 1)]
    for sx in (-1, 1):
        S, E, W = arms[sx]
        hp = lambda q: head_c + head_R @ np.array(q)  # noqa: E731
        regions.append(StrandFur([(hp((sx * 1.8, -0.3, -1.2)), hp((sx * 1.8, 1.5, -1.6)), 1.4)],
                                 head_R @ np.array([sx * 0.5, 0.8, -0.6]), 0.45, 1.2, 0.2, seed + 2 + sx))
        regions.append(StrandFur([(E, lerp(E, W, 0.85), 1.9)], _n(E - W) - up * 0.9, 0.6, 1.8, 0.24, seed + 11 + sx))
        Hp, K, A = legs[sx]
        regions.append(StrandFur([(Hp, lerp(Hp, K, 0.85), 2.4)], (0, 0.2, -1.0), 0.5, 1.3, 0.19, seed + 14 + sx))
        regions.append(StrandFur([(K, A, 1.9)], (0, 0.3, -1.0), 0.6, 1.8, 0.24, seed + 17 + sx))
        regions.append(StrandFur([(A, A + np.array([0.15 * sx, -4.0, -2.0]), 1.6)], (0, -1.0, -0.4), 0.35, 0.7, 0.1, seed + 20 + sx))
    fur_pass(f, regions, StrandFur([], (0, 0.6, -1.0), 0.55, 1.4, 0.2, seed + 24), quiet=[hinfo["nose"], hinfo["lips"]], band=0.9)
    for op, p, k in det + ears:
        f.apply(p, op, k)
    # ---- chain shirt: trunk shell with its skirt, and a sleeve on each upper arm, each with its own rings
    pitch, amp, t = config.fdm_pick(0.72, 1.2), config.fdm_pick(0.11, 0.12), 0.5
    mail = [("add", Ellipsoid(c, np.array(r) + t, M), k) for c, r, M, k in trunk]
    for sx in (-1, 1):
        mail.append(("add", Ellipsoid((sx * 2.2, -0.9, Z(23.0)), (2.1 + t, 1.4 + t, 1.9 + t), lean), 1.0))
        mail.append(("add", Sphere(sh[sx], 1.95 + t * 0.6), 1.2))
    z_hem = Z(10.9)
    mail.append(("add", MailSkirt((0, 4.4), (0, 3.6), (3.6, 3.0), (4.9, 4.3), Z(16.6), z_hem, 9, 0.32, seed), 0.5))
    m = Field(lo, hi, f.h)
    m.apply_ops(mail)
    for sx in (-1, 1):
        S, E, _W = arms[sx]
        a = _n(E - S)
        s = field_from_ops([("add", Cone(S, lerp(S, E, 0.6), 2.15, 2.2), 0.0),
                            ("sub", Box(lerp(S, E, 0.6) + a * 2.0, (3.0, 3.0, 1.6), 0.0, np.stack(frame(a), 1)), 0.1)], f.h, pad=0.8)
        rings(s, S, a, (0, -1, 0), 2.2, pitch, amp)
        union(f, s)
    rings(m, (0, 3.6, Z(17.0)), (0, -0.22, 1.0), (0, -1, 0), 4.3, pitch, amp, z_min=z_hem + config.fdm_pick(0.35, 0.9))
    f.d = np.minimum(f.d, m.d)
    # ---- shaggy ruff over the collar
    nk = _n((0, -3.4, 2.6))
    Mn = np.stack(frame(nk), 1)
    r_ = field_from_ops([("add", Ellipsoid(np.array([0, 0.2, Z(26.7)]), (3.5, 3.2, 1.9), Mn), 0.0),
                         ("add", Ellipsoid(np.array([0, 2.6, Z(27.9)]), (2.7, 2.4, 1.2), lean), 1.0)], f.h, pad=1.0)
    fur_pass(r_, [], StrandFur([], (0, 0.75, -0.6), 0.6, 1.9, 0.34, seed + 30), band=0.9)
    union(f, r_)
    # ---- belt and buckle over the mail
    zb = 16.4
    belt = rays_points(f, [((0, 3.9, Z(zb)), (math.sin(a), -math.cos(a), 0.0)) for a in np.radians(np.arange(0, 360, 12))], t_max=6.0)
    strap(f, belt, 1.4, 0.55, closed=True)
    bp = f.surface_point((-0.2, 3.9, Z(zb)), (0, -1.0, 0), t_max=8.0)
    if bp is not None:
        bn = np.array([0, -1.0, 0])
        bt = np.array([1.0, 0, 0])
        Rb = np.stack([bt, bn, np.cross(bt, bn)], 1)
        bc = bp + bn * 0.1
        f.add(Box(bc, (1.05, 0.5, 1.05), 0.18, Rb), k=0.08)
        f.sub(Box(bc + bn * 0.45, (0.6, 0.32, 0.6), 0.1, Rb), k=0.04)
        f.add(Cone(bc + bt * 0.8 + bn * 0.2, bc - bt * 0.5 + bn * 0.25, config.r_feature(0.3)), k=0.04)
        f.add(Box(bp - bt * 1.9 + np.array([0, 0.1, -1.0]), (0.6, config.fdm_pick(0.5, 0.65), 1.5), 0.2, Rb), k=0.12)  # strap end
    # ---- six javelins in a hide quiver across the back, on a baldric
    qa, qb = np.array([2.5, 7.5, Z(17.0)]), np.array([-1.5, 6.9, Z(27.4)])
    qd = _n(qb - qa)
    qu, qv, _ = frame(qd, up=(0, 1, 0))
    Mq = np.stack([qu, qv, qd], 1)
    q_ops = [("add", Cone(qa, qb, 1.6, 1.85), 0.15)]
    for t_ in (0.08, 0.97):  # bound at the mouth and the foot
        q_ops.append(("add", Ellipsoid(lerp(qa, qb, t_), (2.12, 2.12, 0.55), Mq), 0.08))
    f.apply_ops(q_ops)
    f.sub(Box(qb + qd * 2.4, (2.6, 2.6, 1.6), 0.0, Mq), k=0.05)  # open mouth
    f.sub(Cone(qb - qd * 0.2, qb + qd * 2.0, 1.2), k=0.1)
    for j in range(6):
        a = 2 * math.pi * j / 5
        off = (qu * math.cos(a) + qv * math.sin(a)) if j < 5 else np.zeros(3)
        o = qb - qd * 3.0 + off * 0.95
        f.apply_ops(javelin_ops(o, qd + off * 0.11, 8.6 + (0.0, 0.9, 0.3, 1.1, 0.5, 1.9)[j], qv))
    for t_ in (0.3, 0.42, 0.54, 0.66, 0.78):  # laced seam down the outer side
        c = lerp(qa, qb, t_) + qv * (1.72 if qv[1] > 0 else -1.72)
        f.add(Cone(c - qu * 0.55 - qd * 0.25, c + qu * 0.55 + qd * 0.25, config.r_feature(0.3)), k=0.05)
    f.add(Ellipsoid(lerp(qa, qb, 0.45) - np.array([0, 1.8, 0]), (1.4, 1.6, 3.6), Mq), k=0.3)  # bedded on the back
    a0, a1 = np.array([-3.4, 0.6, Z(26.4)]), np.array([3.6, 3.4, Z(17.6)])
    strap(f, rays_points(f, [(lerp(a0, a1, q), _n((0.12 * (q - 0.3), -1.0, 0.25))) for q in np.linspace(0, 1, 13)], t_max=6.0), 1.25, 0.5)
    # ---- morningstar in the right hand
    morningstar(f, grip, ms_head)
    hops, hclaws = grip_hand_ops(grip, dms, o_r, rh, thumb_end=1)
    for op, p, k in hops + hclaws:
        f.apply(p, op, k)
    # ---- the open left hand
    _S, E, W = arms[1]
    lh = OpList()
    _hand(lh, W + _n(W - E) * 0.3, _n((-0.32, -0.75, 0.45)), (-0.45, -0.35, -0.85), s=config.fdm_pick(1.5, 1.42), spread=20.0, curl=20.0, talon=0.75, thumb_curl=24.0)
    f.apply_ops(lh.ops)
    # ---- ground: the lost boot, stones
    bo, bd = boot_ops((0.2, -7.6, Z(0.7)), (-1.0, -0.35, 0), s=1.0, ground=g)
    f.apply_ops(bo + bd + [("sub", Box((0.2, -7.6, Z(5.0)), (1.8, 1.8, 1.3), 0.0, rot_matrix(12, 14, 0)), 0.1),
                           ("sub", Cone((0.2, -7.6, Z(config.fdm_pick(2.4, 3.9))), (0.2, -7.6, Z(5.0)), config.fdm_pick(0.66, 0.6), 0.72), 0.1)])
    for x, y, r in ((8.6, 4.6, 1.3), (7.2, 6.8, 0.9), (0.6, 9.4, 1.0)):
        f.add(Ellipsoid((x, y, Z(0.2)), (r, r * 0.8, r * 0.7), rot_matrix(10, 15, 40 * x)), k=0.15)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    cz = head_c + head_R @ np.array(CRANIUM[0], float)
    HEAD_TOP = float(cz[2] + math.sqrt(sum((head_R[2, i] * r) ** 2 for i, r in enumerate(CRANIUM[1]))) - H)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + f.to_manifold()


def measure_height(m):
    """Crown of the head (ears and javelins excluded) above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bugbear_stalker.py",
#  "items": [
#   {"id": "detail:bugbear_stalker", "name": "Bugbear Stalker", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 33.0, "preview": "dnd-minis/previews/detail/bugbear_stalker.jpg", "hp": 65, "armor_class": 15, "challenge": 3.0, "stat_block": "Bugbear Stalker (SRD 5.2)", "engraved": "HP 65",
#    "tags": {
#     "armor": ["mail"],
#     "creature_type": ["fey"],
#     "damage": ["piercing"],
#     "environment": ["desert", "forest", "grassland", "hills", "jungle", "mountain", "swamp", "underdark"],
#     "features": ["claws", "fangs", "fur", "hunched", "long arms", "muscular"],
#     "gear": ["baldric", "belt", "quiver"],
#     "pose": ["stalking, reaching to grab"],
#     "race": ["bugbear"],
#     "role": ["ambusher"],
#     "weapons": ["javelins", "morningstar"]}}
#  ]}
# ///
