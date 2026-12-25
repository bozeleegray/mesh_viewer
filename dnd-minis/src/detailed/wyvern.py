"""Wyvern, Large, 50 mm base: a two-legged dragon kin rearing on a rocky ledge, its great wings (its
only forelimbs) spread and raised, jaws open in a hiss, and its long tail arched high over its back
like a scorpion's, the venomous stinger poised forward over its head, a bead of venom at the point.
A broken lance is jammed into the boulder in front of it.

Built on the Young Dragon kit (`young_dragon.py`: seamless spine tube, dragon head with horns, crest
and frills, digitigrade hind legs, wings on four finger bones with billowing membranes and fold
creases, overlapping-scale pass, dorsal spines), with no forelegs: the wings are the arms, each with a
clawed thumb at the wrist. The spine is re-laid so the tail rises from the hips in a high arc over the
back; the dorsal direction along the arc points away from its centre, so the scales and spines follow
it. The tail ends in a curved stinger: a swollen venom bulb, a long hooked barb and a venom drop.

Base (rocky): the Young Dragon's boulder and stones, a broken lance with a pennon jammed into the boulder.

Engraved HP 110 (SRD 5.1 Wyvern).

Conventions: millimetres, Z up, the wyvern faces -Y, x > 0 is its left side.

Detail pass: a plainer head than the dragon's (the webbed frills and skull-crest fins left off); the
lance laid across the top of the boulder, snapped, with its vamplate, a splintered break and the torn
pennon draped over the rock (it read as a pole stuck in the rock); voxel 0.13 -> 0.14 (866k
triangles and 43 MB, near both caps).

Second detail pass (#62): the head turns 22 degrees toward its left, to the viewer. The kit's horn
growth rings were full discs cut across each horn, which severed the tip once the head was off the
voxel grid; here they are replaced by shallow ring grooves (tori, resin only) cut into the horn's
surface, and the turned head is a single body with nothing dropped. The wing claws still do not reach
the boulder (the wings are raised; reaching it needs the wing re-posed in the kit).
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Sphere, rot_matrix
from detailed.canine import FlatCone, _n, _tip
from detailed.undead import Tube, tube_chunks
from detailed import young_dragon as yd
from detailed.folk import Torus

META = {"name": "Wyvern", "diam": 50.0, "size": "L", "height": 40.0, "color": (110, 118, 92)}
TAGS = {"category": "monster", "race": "wyvern", "creature_type": "dragon", "role": "flying predator",
        "weapons": ["bite", "stinger"], "gear": ["broken lance", "boulder"], "armor": "none",
        "features": ["wings", "stinger", "horns", "open mouth", "scales", "spines", "claws"],
        "pose": "rearing, wings spread, tail arched to sting"}
HEAD_TOP = None
HEAD_YAW = 22.0  # degrees: the head turns toward its left, to the viewer
ARC_C = (0.0, 10.5, 19.0)  # centre of the tail's arc (y, z relative to the base top)


def spine(H):
    """Spine from the back of the head over the hips and up into the arched tail."""
    Z = lambda x, y, z: (x, y, H + z)  # noqa: E731
    ctrl = [Z(0, -5.0, 31.2), Z(0, -3.3, 29.0), Z(0, -2.3, 26.2), Z(0, -2.5, 23.4), Z(0, -1.7, 20.2),
            Z(0, 0.7, 16.2), Z(0, 3.4, 12.0), Z(0, 6.6, 8.9), Z(0, 10.6, 7.4), Z(0, 14.6, 9.2), Z(0, 17.4, 13.6),
            Z(0, 18.2, 19.4), Z(0, 16.6, 25.4), Z(0, 13.0, 30.2), Z(0, 8.4, 33.6), Z(0, 4.0, 35.2)]
    P = yd.catmull(ctrl, 8)
    s = yd.arclen(P)
    T = np.gradient(P, axis=0)
    T /= np.linalg.norm(T, axis=1)[:, None]
    sk = np.array([0.0, 4.0, 8.0, 11.5, 16.0, 21.0, 25.0, 32.0, 44.0, s[-1]])
    rk = np.array([1.75, 2.05, 2.5, 3.6, 3.9, 3.4, 2.6, 1.9, 1.2, 0.75])
    r = np.interp(s, sk, rk)
    r = np.maximum(r + config.fdm_pick(0.0, 0.12), config.r_haft(0.5))
    return P, r, s, T


def dorsal_dirs(P, T, H):
    """Dorsal direction: up-and-back on the neck and body; on the tail, away from the arc's centre."""
    c = np.array([0.0, ARC_C[0], H + ARC_C[1]])
    out = []
    for p, t in zip(P, T):
        w = np.clip((p[1] - 5.0) / 4.0, 0.0, 1.0)
        hint = (1 - w) * _n((0, 0.75, 0.66)) + w * _n(p - c)
        d = hint - t * (hint @ t)
        out.append(_n(d))
    return np.asarray(out)


def stinger_ops(P, T, dors):
    """Swollen venom bulb, a long hooked barb curving down and forward, a bead of venom at the point."""
    rf = config.r_feature
    p, t, d = P[-1], T[-1], dors[-1]
    bulb = p + t * 1.2
    ops = [("add", Ellipsoid(bulb, (1.6, 2.0, 1.5), np.stack([np.cross(t, d), t, d], 1)), 0.6)]
    pts = []
    for u in np.linspace(0, 1, 12):
        a = u * 1.4  # the barb curls down (against the dorsal side) as it runs on
        pts.append(bulb + (t * math.cos(a) - d * math.sin(a)) * (1.0 + 4.2 * u) - d * 0.3 * u)
    rs = [rf(1.05 - 0.9 * u) for u in np.linspace(0, 1, 12)]
    ops.append(("add", Tube(pts, rs, exact=True), 0.25))
    ops.append(("add", Sphere(pts[-1] - d * 0.25, rf(0.34)), 0.08))  # venom drop
    return ops


def build(seed=110):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.14, 0.142))  # (0.13 sat near the triangle and file-size caps)
    t_fin = config.fdm_pick(0.7, 1.1)
    P, r, s, T = spine(H)
    dors = dorsal_dirs(P, T, H)
    ops, det = [], []
    ops += [("add", tb, 0.1) for tb in tube_chunks(P, r, 20, exact=True)]
    ops += [("add", Ellipsoid((0, -2.0, H + 19.6), (4.0, 3.4, 4.2), rot_matrix(22, 0, 0)), 1.5),  # chest
            ("add", Ellipsoid((0, 0.6, H + 15.6), (3.6, 3.4, 3.8), rot_matrix(32, 0, 0)), 1.5),  # belly
            ("add", Ellipsoid((0, 3.7, H + 11.6), (3.5, 3.3, 3.2), rot_matrix(40, 0, 0)), 1.2),  # hips
            ("add", Ellipsoid((0, -3.6, H + 24.0), (2.2, 2.2, 2.8), rot_matrix(-5, 0, 0)), 1.2)]  # throat
    head_c = np.array([0.0, -7.1, H + 33.6])
    head_R = rot_matrix(10, 0, HEAD_YAW)
    hb, hd, info = yd.head_ops(head_c, head_R, jaw_open=34.0)
    ops += hb
    # a wyvern's head is plainer than a dragon's: the webbed frills behind and under the jaw and the
    # skull crest fins are left off, keeping the horns, the cheek spikes and the bare fin rays
    # The kit's horn growth rings are full discs cut across the horn: they sever the tip as soon as the
    # head is turned off the voxel grid (#62). They are replaced by shallow ring grooves (tori) cut
    # into the horn's surface, so the head can turn.
    def _ring_disc(op, p_):
        return op == "sub" and isinstance(p_, Ellipsoid) and abs(p_.rad[2] - 0.08) < 1e-6
    det += [(op, p_, k_) for op, p_, k_ in hd if not isinstance(p_, FlatCone) and not _ring_disc(op, p_)]
    if not config.FDM:
        for b0, b1, b2 in info["horns"]:
            for t in (0.16, 0.28, 0.4, 0.52):
                q = (1 - t) ** 2 * b0 + 2 * (1 - t) * t * b1 + t * t * b2
                t2 = t + 0.01
                q2 = (1 - t2) ** 2 * b0 + 2 * (1 - t2) * t2 * b1 + t2 * t2 * b2
                r_h = 0.82 + (_tip(0.14) - 0.82) * t
                det.append(("sub", Torus(q, _n(q2 - q), r_h + 0.02, 0.1), 0.04))
    ops.append(("add", Tube(yd.catmull([P[0], head_c + head_R @ np.array([0, 1.4, -0.4])], 4),
                            list(np.linspace(r[0], 1.75, 5)), exact=True), 0.7))
    for sx in (-1, 1):
        b, d = yd.hind_leg(sx, H)
        ops += b
        det += d
        ops.append(("add", Ellipsoid(np.array([sx * 2.9, -0.6, H + 21.0]), (1.9, 2.4, 2.4)), 1.0))  # wing shoulders
    wings = []
    for sx in (-1, 1):
        wb, wm = yd.wing(sx, H)
        wings += wb + wm
    spines = yd.dorsal_spines(P, r, s, T, dors, t_fin)
    sting = stinger_ops(P, T, dors)
    rock = yd.rock_ops(H, seed)
    # broken lance across the boulder, with a torn pennon
    # the lance lies across the top of the boulder, snapped in two: the butt half with its vamplate,
    # and a splintered break where the shaft gave way
    lc = np.array([1.0, -12.0, yd.rock_z(1.0, -12.0, H) + 0.45])
    la = _n(np.array([1.0, -0.25, 0.0]))
    brk = lc + la * 3.4
    rl = config.r_haft(0.55)
    lance = [("add", Cone(lc - la * 4.2, brk, rl, rl * 0.95), 0.1),
             ("add", Cone(lc - la * 4.6, lc - la * 3.4, 1.0, 0.62), 0.05),  # vamplate (the hand guard)
             ("add", Cone(lc - la * 6.2, lc - la * 4.6, rl * 1.05, rl), 0.05)]  # the butt end
    sd_ = _n(np.cross((0, 0, 1.0), la))
    for j, (o, ln) in enumerate(((0.0, 1.5), (0.6, 1.0), (-0.6, 1.2), (0.3, 0.7))):  # splinters at the break
        d_ = _n(la + sd_ * o * 0.35 + np.array([0, 0, 0.15 * (j % 2)]))
        q0 = brk + sd_ * o * rl * 0.6
        lance.append(("add", Cone(q0, q0 + d_ * ln, config.fdm_pick(0.3, 0.45), config.fdm_pick(0.18, 0.4)), 0.04))
    lance += [
             ("add", Box(lc - la * 2.4 + np.array([0, 0, 0.55]) + sd_ * 0.9, (1.1, 0.9, config.fdm_pick(0.3, 0.55)), 0.1,
                         np.stack([la, sd_, np.array([0, 0, 1.0])], 1) @ rot_matrix(12, 0, 0)), 0.1)]  # the torn pennon, draped
    # ---- field
    los, his = zip(*[p.bbox() for op, p, _k in ops + det + wings + sting if op == "add"])
    lo, hi = np.min(los, 0) - 1.0, np.max(his, 0) + 1.0
    lo[2] = max(lo[2], H - 1.0)
    f = Field(lo, hi, h)
    f.apply_ops(ops)
    quiet = [(info["mouth0"], info["mouth1"], 0.9)]
    yd.scale_pass(f, P, r, s, T, dors, quiet, seed=seed)
    for op, p, k in det + spines + sting + wings:
        f.apply(p, op, k)
    yd.eye_details(f, info)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.3)).astype(np.float32)
    m_body = max(f.to_manifold().decompose(), key=lambda m: m.volume())  # safeguard against stray slivers
    global HEAD_TOP
    top = f.surface_point(info["top"], (0, 0, 1), t_max=4.0)
    HEAD_TOP = float(top[2] - H) if top is not None else None
    # the boulder and the lance stand apart from the figure, so they get their own field
    los, his = zip(*[p.bbox() for op, p, _k in rock + lance if op == "add"])
    g = Field(np.maximum(np.min(los, 0) - 0.8, (-R_top, -R_top, H - 1.0)), np.max(his, 0) + 0.8, config.vox(0.12))
    g.apply_ops(rock + lance)
    Zg = g.grid()[2]
    g.d = np.maximum(g.d, (H - 0.6) - np.broadcast_to(Zg, g.d.shape)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + g.to_manifold() + m_body


def measure_height(m):
    """Crown of the skull above the base top (horns, crest and tail excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/wyvern.py",
#  "items": [
#   {"id": "detail:wyvern", "name": "Wyvern", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 40.0, "preview": "dnd-minis/previews/detail/wyvern.jpg", "hp": 110, "armor_class": 13, "challenge": 6.0, "stat_block": "Wyvern (SRD 5.1)", "engraved": "HP 110",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["hills", "mountain"],
#     "features": ["claws", "horns", "open mouth", "scales", "spines", "stinger", "wings"],
#     "gear": ["boulder", "broken lance"],
#     "origin": ["britannic"],
#     "pose": ["rearing, wings spread, tail arched to sting"],
#     "race": ["wyvern"],
#     "role": ["flying predator"],
#     "weapons": ["bite", "stinger"]}}
#  ]}
# ///
