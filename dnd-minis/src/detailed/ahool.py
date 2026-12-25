"""Ahool, Large, 50 mm base: the giant bat cryptid of the Javan rainforest, a huge grey bat with a
monkey-like face, said to have a three-metre wingspan and to cry "ahOOOL" as it swoops over the
rivers. It hangs crouched on a jutting branch over a jungle stream, its vast wings half spread, its
big flat-faced head turned to shriek, and its clawed feet gripping the wood.

Body: a compact, furry, ape-like trunk crouched on the branch (`human.solve_pose`, `torso_ops`, short
legs and the arms forming the wing-bones), covered in shaggy fur (`magma_mephit.crust_fn`).
- Wings: two great membrane wings on the Bone Devil's wing kit (`bone_devil._wing`: arm, three
  finger bones and membranes, untorn) rooted at the shoulders, with the thumb claws hooked forward.
- Head: a large, flat, monkey-like face with big dark eyes, a squashed nose, small pointed ears, and
  a wide mouth open in a shriek with fangs.
- Feet: big clawed feet gripping the branch.

Base (earth): a gnarled jungle branch rising from the roots at the base edge and arching over a
stream slab, with ferns and hanging vines.

Cryptid (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.bone_devil import _wing
from detailed.canine import _n
from detailed.human import leg_ops, solve_pose, torso_ops
from detailed.magma_mephit import crust_fn
from detailed.undead import Tube

META = {"name": "Ahool", "diam": 50.0, "size": "L", "height": 30.0, "color": (96, 92, 90)}
TAGS = {"category": "monster", "race": "ahool", "creature_type": "monstrosity", "role": "predator",
        "weapons": ["claws", "bite"], "gear": [], "armor": "none",
        "features": ["bat wings", "monkey face", "fangs", "claws", "fur"], "pose": "perched on a branch, wings spread, shrieking"}
HEAD_TOP = None


def build(seed=1927):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.105)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    BR = H + 9.0  # branch top under the feet
    Z = lambda z: BR + z  # noqa: E731
    pose = {"scale": 1.0, "pelvis": (0.0, 0.8, Z(5.0)), "pelvis_rot": (20, 0, 0), "chest_rot": (14, 0, 0),
            "head_rot": (-26, 0, 12), "span_mul": 1.0, "head_scale": 1.0, "arm_mul": 1.0, "leg_mul": 0.6,
            "ankle": {-1: (-2.0, 0.2, Z(0.9)), 1: (2.0, 0.2, Z(0.9))},
            "knee_pole": {-1: (-0.4, -1.0, 0.0), 1: (0.4, -1.0, 0.0)},
            "hand": {-1: (-4.0, 0.0, Z(10.0)), 1: (4.0, 0.0, Z(10.0))}}
    J = solve_pose(pose)
    s, Rc = J["s"], J["Rc"]
    ops = torso_ops(J, belly=0.4, chest_mul=1.05)
    for sx in (-1, 1):
        ops += leg_ops(J, sx, trouser=1.1)
        an = J[("ankle", sx)]
        ft = np.array([an[0], an[1] - 0.6, Z(0.4)])
        ops.append(("add", Ellipsoid(ft, (0.9, 1.2, 0.5)), 0.3))
        for o in (-0.5, 0.0, 0.5):
            c0 = ft + np.array([o, -1.0, 0])
            ops.append(("add", Tube([c0, c0 + np.array([o * 0.3, -0.6, -0.6]), c0 + np.array([o * 0.3, -0.2, -1.4])], [0.3, 0.26, rf(0.2)]), 0.05))  # toes curling over the branch
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    t_mem = config.fdm_pick(0.85, 1.1)
    for sx in (-1, 1):
        w, _ = _wing(sx, Pc((sx * 2.4, 0.6, 2.0)), rng, t_mem, torn=False)
        ops += w
    # head: big flat monkey face, thrown open in a shriek
    hc, Rh = J["head"], J["Rh"]
    K = 1.3  # oversized head, so the face reads at table distance
    hc = hc + np.array([0.0, -0.3, 0.7])
    P = lambda q: hc + Rh @ (np.asarray(q, float) * K)  # noqa: E731
    E = lambda q, r, k: ("add", Ellipsoid(P(q), np.asarray(r, float) * K, Rh), k)  # noqa: E731
    ops += [E((0, 0.3, 0.3), (2.3, 2.1, 2.1), 0.6),  # skull
            E((0, -1.1, -0.1), (1.95, 1.0, 1.35), 0.5),  # flat face
            E((0, -1.55, -0.55), (1.15, 0.8, 0.7), 0.25),  # short muzzle
            E((0, -0.95, -2.45), (1.25, 1.15, 0.55), 0.25)]  # dropped lower jaw
    for sx in (-1, 1):
        ops.append(E((sx * 1.25, -0.9, -1.5), (0.55, 0.75, 1.2), 0.3))  # cheeks joining the jaw
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(26.0)), h)
    f.apply_ops(ops)
    fur = crust_fn(seed, amp=0.1, crack=0.0, cell=0.55)
    X, Y, Zg = f.grid()
    band = (np.abs(f.d) < 0.4) & (np.broadcast_to(np.abs(X), f.d.shape) < 5.0)
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    f.d[band] = (f.d[band] + fur(Xb, Yb, Zb)).astype(np.float32)

    def tuft(origin, aim, sweep, length, r):
        """A lock of fur: from the skin along `aim` it lies down towards `sweep`."""
        q = f.surface_point(origin, _n(aim), t_max=7.0)
        if q is None:
            return
        out = _n(aim)
        d = _n(_n(np.asarray(sweep, float)) + 0.1 * out)
        f.add(Cone(q - out * r * 0.7, q + d * length + out * 0.05, r, rf(0.16)), k=0.2)  # flat, tapering lock

    # shaggy coat: rows of locks down the trunk and thighs, and a ruff round the neck
    for row, z in enumerate(np.linspace(-3.6, 1.8, 7)):
        c = J["chest"] + Rc @ np.array([0.0, 0.2, z])
        for a in np.arange(0, 2 * math.pi, math.pi / 9) + row * 0.17:
            aim = (math.cos(a), math.sin(a), rng.uniform(-0.1, 0.1))
            tuft(c, aim, (0.0, 0.0, -1.0), rng.uniform(1.1, 1.7), 0.48)
    for sx in (-1, 1):
        mid = (J[("hip", sx)] + J[("knee", sx)]) / 2
        for a in np.arange(0, 2 * math.pi, math.pi / 4):
            tuft(mid, (math.cos(a), 0.3, math.sin(a)), (0.0, 0.3, -1.0), 1.1, 0.4)
    for a in np.arange(0, 2 * math.pi, math.pi / 10):
        aim = (math.cos(a), math.sin(a), -0.35)
        tuft(J["neck"] + np.array([0, 0, 0.3]), aim, (math.cos(a) * 0.5, math.sin(a) * 0.5, -1.0), 1.8, 0.55)
    for x, y in ((-0.7, -0.6), (0.0, -0.8), (0.7, -0.6), (-0.4, 0.4), (0.4, 0.4)):  # ragged tuft on the crown
        tuft(P((0, 0.3, 0.3)), (x, y * 0.6, 1.3), (x * 0.6, 0.8, 0.35), 0.8, 0.45)

    # open mouth with a tongue and four fangs
    f.sub(Ellipsoid(P((0, -2.0, -1.5)), np.array([1.1, 1.25, 0.95]) * K, Rh), k=0.08)
    f.add(Ellipsoid(P((0, -1.45, -2.15)), np.array([0.45, 0.8, 0.22]) * K, Rh), k=0.08)  # tongue
    for sx in (-1, 1):
        f.add(Cone(P((sx * 0.68, -2.05, -0.65)), P((sx * 0.64, -2.15, -1.25)), rf(0.28), rf(0.16)), k=0.02)  # upper fangs
        f.add(Cone(P((sx * 0.55, -1.9, -2.4)), P((sx * 0.53, -2.05, -1.95)), rf(0.24), rf(0.16)), k=0.02)  # lower fangs
        ec = P((sx * 0.82, -1.95, 0.35))
        f.sub(Sphere(ec, 0.72), k=0.08)
        f.add(Sphere(ec + Rh @ np.array([0, 0.2, 0]), 0.6), k=0.03)  # big dark eyes
        f.sub(Sphere(ec + Rh @ np.array([-sx * 0.05, -0.5, 0.02]), 0.22), k=0.02)  # pupils
        f.add(Tube([P((sx * 0.12, -1.95, 0.8)), P((sx * 0.85, -2.05, 1.08)), P((sx * 1.55, -1.45, 0.85))],
                   [0.34, 0.36, 0.26]), k=0.15)  # scowling brow
        # tall pointed ears with a hollow
        e0, e1, e2 = P((sx * 1.55, 0.3, 1.1)), P((sx * 2.35, 0.4, 2.2)), P((sx * 2.65, 0.6, 3.4))
        f.add(Tube([e0, e1, e2], [0.95, 0.7, rf(0.22)]), k=0.2)
        f.sub(Ellipsoid(e1 + Rh @ np.array([-sx * 0.1, -0.7, 0.05]), (0.34, 0.42, 0.85), Rh), k=0.08)
    f.add(Ellipsoid(P((0, -2.3, -0.4)), np.array([0.5, 0.3, 0.3]) * K, Rh), k=0.1)  # squashed nose
    for sx in (-1, 1):
        f.sub(Sphere(P((sx * 0.22, -2.55, -0.42)), 0.2), k=0.02)  # nostrils
    # ---- the jungle branch (part of the field), rising from the base edge and arching over the stream
    rn = crust_fn(seed + 3, amp=0.2, crack=0.06, cell=1.0)
    br = [np.array([14.0, 12.0, H - 0.4]), np.array([11.0, 8.0, H + 6.0]), np.array([5.0, 2.0, BR - 0.6]), np.array([-4.0, -0.6, BR - 0.8]), np.array([-11.0, -2.0, BR - 2.0])]
    f.add(Displace(Tube(br, [2.4, 1.8, 1.3, 1.0, 0.7]), rn, 0.2), k=0.3)
    f.add(Displace(Ellipsoid(np.array([14.0, 12.0, H + 1.0]), (3.2, 2.8, 2.2)), rn, 0.25), k=0.6)  # root flare
    for j in range(3):  # hanging vines
        q = br[2] + (br[3] - br[2]) * (0.3 * j) + np.array([0, 0.4, -0.6])
        f.add(Tube([q, q + np.array([0.3, 0.2, -2.6]), q + np.array([-0.2, 0.5, -4.8 - j])], [0.32, 0.3, 0.28]), k=0.04)
    # stream slab across the front
    wn = Noise3(0.6, seed + 7)
    W = H + 0.9
    f.add(Displace(Box(np.array([0, -10.0, (H - 0.6 + W) / 2]), np.array([R_top, 7.0, (W - H + 0.6) / 2]), 0.3),
                   lambda X, Y, Z: 0.05 * wn(X, Y, Z), 0.08), k=0.3)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(J["crown"][2] - H)
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        from manifold3d import Manifold
        m = Manifold()
        for q in parts:
            if q.volume() > 2.0:  # the figure-and-branch and the stream slab both rest on the base
                m = m + q
    gops = []
    for (x, y) in ((-14.0, 8.0), (6.0, 16.0), (-4.0, 12.0)):
        fc = np.array([x, y, H])
        for j in range(5):  # ferns
            a = 2 * math.pi * j / 5
            d = np.array([math.cos(a), math.sin(a), 0])
            pts = [fc, fc + d * 2.0 + np.array([0, 0, 2.4]), fc + d * 4.0 + np.array([0, 0, 1.6])]
            gops.append(("add", Tube(pts, [rf(0.38)] * 3), 0.05))
            for t in np.linspace(0.3, 0.9, 4):
                q = pts[0] + (pts[2] - pts[0]) * t + np.array([0, 0, 2.0 * math.sin(t * math.pi)])
                gops.append(("add", Ellipsoid(q, (0.6, 0.6, 0.34)), 0.03))
    gf = field_from_ops(gops, config.vox(0.105), pad=0.6)
    Xg, Yg, Zg2 = gf.grid()
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(Zg2, gf.d.shape)).astype(np.float32)
    gf.d = np.maximum(gf.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.4)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + gf.to_manifold() + m


def measure_height(m):
    """Top of the head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ahool.py",
#  "items": [
#   {"id": "detail:ahool", "name": "Ahool", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 30.0, "preview": "dnd-minis/previews/detail/ahool.jpg", "hp_note": "Cryptid", "engraved": "Cryptid",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["jungle"],
#     "features": ["bat wings", "claws", "fangs", "fur", "monkey face"],
#     "pose": ["perched on a branch, wings spread, shrieking"],
#     "race": ["ahool"],
#     "role": ["predator"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
