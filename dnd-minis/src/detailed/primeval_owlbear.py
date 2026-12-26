"""Primeval Owlbear (#1152), 50 mm base: an old, hulking owlbear on all fours, both forepaws planted
on a toppled standing stone, the head thrust out low over it, glaring under a heavy brow.

It is a new sculpt, not the Owlbear (#73) scaled up: a quadruped with a long, low back, a towering
shoulder hump and bowed, heavy forelimbs. What marks it as primeval: a tall crest of blade feathers
running from the crown down the spine to the rump, longest over the hump; heavier ear tufts and beak;
and two broken spear shafts from old hunts still standing in its flank. The stone it has pushed over
is carved with a spiral and banded grooves and patched with moss; a horned beast skull lies beside it.

It reuses the Owlbear's head, paws, limbs and feather and fur passes.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Field, Noise3, Box, Sphere, field_from_ops, rot_matrix
from detailed.bugbear import LockFur
from detailed.canine import FlatCone, _n, fur_pass, surface_groove
from detailed.owlbear import (FeatherFur, face_details, foreleg_ops, forepaw_ops, grad, head_ops,
                              hindfoot_ops, hindleg_ops, lerp)

META = {"name": "Primeval Owlbear", "diam": 50.0, "size": "L", "height": 42.0, "color": (128, 112, 94)}
TAGS = {"category": "monster", "race": "owlbear", "creature_type": "monstrosity", "role": "monster",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["fur", "feathers", "claws", "beak", "crest", "broken spears", "standing stone",
                     "skull"],
        "pose": "braced on all fours"}
HEAD_TOP = None

STONE_A, STONE_B = np.array([-15.0, -11.0]), np.array([13.5, -15.0])  # ends of the toppled stone


def spine_point(f, y, z0=4.0):
    """Top of the back on the midline at y."""
    return f.surface_point((0.0, y, z0), (0, 0, 1), t_max=60.0)


def crest(f, H, head_c):
    """Blade feathers standing in a row down the spine, raked back, longest over the shoulder hump,
    with a shorter row either side. Each is rooted below the surface."""
    t = config.fdm_pick(0.85, 1.2)
    rows = [(0.0, np.linspace(head_c[1] + 4.0, 13.0, 11), 1.0),
            (-2.3, np.linspace(-5.0, 10.5, 7), 0.6),
            (2.3, np.linspace(-5.0, 10.5, 7), 0.6)]
    hits = []
    for x, ys, scale in rows:  # find every root before adding any blade, so blades do not stack
        for y in ys:
            p = f.surface_point((x, y, H + 14.0), (0, 0, 1), t_max=50.0)
            if p is not None:
                hits.append((x, p, scale))
    for x, p, scale in hits:
        y = p[1]
        ln = scale * (3.2 + 4.6 * math.exp(-((y + 1.5) / 7.5) ** 2))
        d = _n(np.array([x * 0.12, 0.75, 0.68]))
        root = p - d * 1.4 + np.array([0, 0, -0.5])
        mid = p + d * ln * 0.5
        tip = mid + _n(d + np.array([0, 0.45, -0.3])) * ln * 0.5
        side = np.array([1.0, 0, 0])
        f.add(FlatCone(root, mid, 1.25 * (0.6 + 0.4 * scale), 1.0 * (0.6 + 0.4 * scale), t, side=np.cross(side, d),
                       rr=0.3 * t), k=0.3)
        f.add(FlatCone(mid, tip, 1.0 * (0.6 + 0.4 * scale), config.r_feature(0.2), t, side=np.cross(side, tip - mid),
                       rr=0.3 * t), k=0.1)
        # resin: a raised quill and slanting barb grooves on both faces (too fine for FDM)
        if not config.FDM:
            for face in (-1.0, 1.0):
                off = side * face * t * 0.5
                f.add(Cone(root + off, mid + off + _n(tip - mid) * ln * 0.25, 0.22, 0.14), k=0.04)
                across = _n(np.cross(side, d))
                for u in (0.25, 0.5, 0.75):
                    c = lerp(p, tip, u * 0.85)
                    for up in (-1.0, 1.0):
                        f.sub(Cone(c + off * 1.15, c + off * 1.15 + d * 0.9 + across * up * 0.9, 0.11), k=0.02)


def broken_spears(f, H):
    """Two old spear shafts snapped off in the left flank and hump."""
    r = config.r_feature(0.75)
    for o, d, ln in (((2.0, 1.0, H + 24.0), (1.0, 0.25, 0.62), 9.5), ((2.0, 7.5, H + 18.0), (1.0, 0.55, 0.45), 7.8)):
        d = _n(d)
        p = f.surface_point(o, d, t_max=30.0)
        if p is None:
            continue
        end = p + d * ln
        f.add(Cone(p - d * 1.5, end, r), k=0.15)
        f.add(Sphere(p + d * 0.2, r + 0.35), k=0.7)  # puckered scar around the shaft
        u = _n(np.cross(d, (0, 0, 1)))
        for off, ex in ((u * r * 0.45, 1.5), (-u * r * 0.5, 0.8)):  # splintered break
            f.add(Cone(end + off - d * 0.3, end + off * 1.3 + d * ex, r * 0.6, config.r_feature(0.2)), k=0.08)
        for s in (0.55, 0.68):  # old binding
            c = p + d * ln * s
            f.add(Cone(c, c + d * 0.45, r + 0.22), k=0.05)


def stone_ops(g):
    """The toppled standing stone: a long, squared-off boulder lying across the front."""
    a = np.array([STONE_A[0], STONE_A[1], g + 3.4])
    b = np.array([STONE_B[0], STONE_B[1], g + 3.4])
    axis = _n(b - a)
    across = np.cross((0, 0, 1.0), axis)
    M = np.stack([axis, across, np.array([0, 0, 1.0])], 1)
    ln = np.linalg.norm(b - a)
    mid = 0.5 * (a + b)
    ops = [("add", Box(mid, (ln / 2, 3.7, 3.7), 1.1, M), 0.0),  # squared shaft
           ("add", Box(a + axis * ln * 0.44 + np.array([0, 0, 0.2]), (ln * 0.3, 4.1, 3.9), 1.3, M), 0.3),
           ("sub", Box(b + axis * 1.0 + np.array([0, 0, 4.0]), (3.0, 7.0, 2.2), 0.3,
                            M @ rot_matrix(0, 32, 0)), 0.15),  # broken-off corner
           ("sub", Box(a - axis * 0.8 + np.array([0, -4.0, 3.2]), (2.6, 2.6, 2.2), 0.3,
                            M @ rot_matrix(25, -30, 0)), 0.15)]
    return ops, a, axis, across, ln


def build_stone(g, seed):
    ops, a, axis, across, ln = stone_ops(g)
    lo = np.array([-21.0, -21.0, g - 1.0])
    hi = np.array([20.0, -4.0, g + 10.0])
    f = Field(lo, hi, config.vox(0.14))
    f.apply_ops(ops)
    X, Y, Z = f.grid()
    noise = Noise3(2.3, seed)
    f.d = (f.d + 0.28 * noise(X, Y, Z)).astype(np.float32)  # weathered faces
    front = -across if across[1] > 0 else across  # the face turned to -Y
    # banded grooves round the stone near both ends
    for t in (0.07, 0.14, 0.87, 0.93):
        c = a + axis * ln * t
        ring = [c + (front * math.cos(q) + np.array([0, 0, 1.0]) * math.sin(q)) for q in np.linspace(-0.6, 3.4, 18)]
        for p0, p1 in zip(ring[:-1], ring[1:]):
            surface_groove(f, c, _n(p0 - c), _n(p1 - c), config.fdm_pick(0.28, 0.45), 0.2, n=3)
    # a carved spiral on the front face
    c = a + axis * ln * 0.5
    pts = []
    step, end = config.fdm_pick((0.2, 4.6 * math.pi), (0.34, 2.4 * math.pi))  # FDM: fewer, wider turns
    for q in np.linspace(0.3, end, 60):
        r = step * q
        tgt = c + axis * r * math.cos(q) + np.array([0, 0, 1.0]) * (r * math.sin(q) - 0.2) + front * 4.3
        pts.append(tgt)
    for p0, p1 in zip(pts[:-1], pts[1:]):
        d0, d1 = _n(p0 - c), _n(p1 - c)
        surface_groove(f, c, d0, d1, config.fdm_pick(0.28, 0.42), 0.22, n=3)
    # a crack
    for t0, t1, z0, z1 in ((0.68, 0.71, 4.5, 1.5), (0.71, 0.69, 1.5, -0.5), (0.69, 0.73, -0.5, -3.0)):
        p0 = a + axis * ln * t0 + front * 4.0 + np.array([0, 0, z0])
        p1 = a + axis * ln * t1 + front * 4.0 + np.array([0, 0, z1])
        for u in np.linspace(0, 1, 6):
            q = lerp(p0, p1, u)
            o = a + axis * float((q - a) @ axis)
            s = f.surface_point(o, _n(q - o), t_max=12.0)
            if s is not None:
                f.sub(Sphere(s, config.fdm_pick(0.34, 0.5)), k=0.1)
    # moss patches
    rng = np.random.default_rng(seed)
    for t in (0.02, 0.27, 0.33, 0.66, 0.98):
        o = a + axis * ln * t
        for _ in range(9):
            d = _n(np.array([rng.normal(0, 0.45), rng.normal(0, 0.45), 1.0]))
            s = f.surface_point(o, d, t_max=12.0)
            if s is not None:
                f.add(Sphere(s - d * 0.35, rng.uniform(0.55, 0.9)), k=0.25)
    Z = f.grid()[2]
    f.d = np.maximum(f.d, (g - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    return f.to_manifold()


def skull_ops(c, g):
    """A horned beast skull lying on the ground, muzzle toward -Y."""
    c = np.array([c[0], c[1], g + 1.3])
    P = lambda x, y, z: c + np.array([x, y, z])
    rf = config.r_feature
    ops = [("add", Ellipsoid(P(0, 0.4, 0), (1.9, 2.0, 1.6)), 0.0),
           ("add", Cone(P(0, -0.6, -0.1), P(0, -3.6, -0.7), 1.3, 0.8), 0.6)]
    for sx in (-1, 1):
        ops.append(("sub", Sphere(P(sx * 1.1, -1.4, 0.75), 0.65), 0.1))
        ops.append(("add", Cone(P(sx * 1.3, 0.4, 0.6), P(sx * 3.2, 0.8, 0.5), rf(0.75), rf(0.55)), 0.3))
        ops.append(("add", Cone(P(sx * 3.2, 0.8, 0.5), P(sx * 3.9, -0.6, 1.4), rf(0.55), rf(0.28)), 0.1))
    return ops


def build(seed=1152):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(0.165)
    g = H + 0.15
    ops, det = [], []
    # ---- torso: a long, low back rising to a towering shoulder hump
    ops += [("add", Ellipsoid((0, 10.5, H + 16.0), (8.0, 6.8, 6.8)), 0.0),  # haunches
            ("add", Ellipsoid((0, 6.0, H + 18.0), (7.6, 6.6, 6.6), rot_matrix(-18, 0, 0)), 2.5),  # loins
            ("add", Ellipsoid((0, 0.5, H + 20.0), (9.2, 7.6, 8.0), rot_matrix(-20, 0, 0)), 2.5),  # deep ribcage
            ("add", Ellipsoid((0, -5.0, H + 21.0), (7.6, 4.6, 6.2), rot_matrix(-20, 0, 0)), 2.2),  # chest
            ("add", Ellipsoid((0, -2.5, H + 25.0), (10.2, 6.0, 5.6)), 2.5),  # shoulder girdle
            ("add", Ellipsoid((0, -0.8, H + 27.5), (6.8, 6.0, 5.6), rot_matrix(-20, 0, 0)), 2.5),  # hump
            ("add", Ellipsoid((0, -8.0, H + 25.0), (6.0, 5.2, 5.2), rot_matrix(12, 0, 0)), 2.5)]  # thick neck
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid((sx * 8.2, -4.0, H + 22.5), (4.3, 5.0, 5.6), rot_matrix(15, 0, 0)), 2.0))  # shoulders
    head_c = np.array([0.0, -12.4, H + 25.6])
    head_R = rot_matrix(5, 0, 0) @ rot_matrix(0, -6, 0) @ rot_matrix(0, 0, -11)
    hb, hd, info = head_ops(head_c, head_R, s=1.34)
    ops += hb
    det += hd
    # ---- hind legs on long plantigrade feet
    legs = {}
    for sx, dy in ((-1, 0.8), (1, -1.2)):
        J = [(sx * 5.8, 10.8, H + 15.0), (sx * 8.0, 5.2 + dy, H + 9.0), (sx * 8.4, 11.0 + dy, g + 2.6)]
        legs[sx] = J
        ops += hindleg_ops(J, sx)
        b, d = hindfoot_ops((sx * 8.5, 12.4 + dy, g - 0.15), (sx * 0.14, -1.0, 0), sx, s=1.18, g=g)
        ops += b
        det += d
    # ---- forelimbs: bowed, elbows out, paws on the stone
    arms = {}
    for sx, lift in ((-1, 0.0), (1, 0.4)):
        yy = -11.6 if sx < 0 else -14.4  # follow the slant of the stone
        J = [(sx * 8.4, -4.0, H + 22.5), (sx * 12.4, -3.0, H + 16.0), (sx * 11.0, yy + 2.6, H + 10.8 + lift)]
        pc = (sx * 10.6, yy - 0.2, g + 8.3 + lift)
        arms[sx] = (J, pc)
        ops += foreleg_ops(J, (sx * 0.25, 0.8, -0.6))
        for a, b_ in ((J[0], J[1]), (J[1], J[2])):  # thicker than the Owlbear's arms
            ops.append(("add", Cone(a, b_, 3.9, 3.0), 1.0))
        b, d = forepaw_ops(pc, (sx * 0.12, -1.0, -0.12), (0, -0.12, 1.0), s=1.55, spread=1.12)
        ops += b
        det += d
    ops.append(("add", Ellipsoid((0, 16.6, H + 16.0), (1.6, 1.4, 1.4)), 1.4))  # stub tail
    # ---- field
    los, his = zip(*[p.bbox() for op, p, _k in ops + det if op == "add"])
    lo, hi = np.min(los, 0) - 1.5, np.max(his, 0) + 1.5
    hi = hi + np.array([3.0, 3.0, 9.0])  # room for the crest and the spear shafts
    f = Field(lo, hi, h)
    f.apply_ops(ops)
    # ---- feathers on the head, neck and breast, fur elsewhere
    hc, hR = head_c, head_R
    arm_caps = lambda a, b, r: [(lerp(J[0], J[1], a), lerp(J[1], J[2], b), r) for J, _ in arms.values()]
    regions = [
        FeatherFur([(hc + hR @ np.array([0, -1.0, 3.0]), hc + hR @ np.array([0, 3.5, 2.0]), 5.0)],
                   hR @ np.array([0, 1.0, -0.15]), 0.85, 0.75, 0.15, seed),  # crown
        FeatherFur([(hc + hR @ np.array([0, 4.0, -1.0]), (0, -2.0, H + 28.0), 5.4)], (0, 1.0, -0.4), 1.25, 1.15,
                   0.24, seed + 1),  # nape and ruff
        FeatherFur([((0, -11.0, H + 20.0), (0, -6.0, H + 14.5), 5.6)], (0, 0.35, -1.0), 1.55, 1.35, 0.3,
                   seed + 2),  # throat and breast
        LockFur([((0, -0.5, H + 30.0), (0, 9.0, H + 23.0), 6.0)], (0, 0.8, -0.55), 0.65, 2.4, 0.36, seed + 3),  # back
        LockFur([((sx * 8.0, 0.0, H + 22.0), (sx * 7.0, 8.0, H + 14.0), 5.0) for sx in (-1, 1)], (0, 0.5, -1.0),
                0.6, 2.2, 0.34, seed + 4),  # flanks
        LockFur(arm_caps(0.1, 0.0, 4.4), (0, 0.4, -1.0), 0.55, 1.8, 0.3, seed + 5),
        LockFur(arm_caps(1.0, 0.75, 4.0), (0, 0.7, -0.7), 0.6, 2.3, 0.36, seed + 6),
        LockFur([(np.asarray(J[2]), np.asarray(pc), 2.9) for J, pc in arms.values()], (0, -1.0, -0.3), 0.3, 0.5,
                0.06, seed + 7),  # paws
        LockFur([(np.asarray(J[0]), np.asarray(J[1]), 5.0) for J in legs.values()], (0, 0.35, -1.0), 0.55, 1.9, 0.32,
                seed + 8),
        LockFur([(np.asarray(J[1]), np.asarray(J[2]), 3.0) for J in legs.values()], (0, 0.2, -1.0), 0.4, 0.9, 0.14,
                seed + 9),
        LockFur([(np.asarray(J[2]) + (0, 0, -1.5), np.asarray(J[2]) + (0, -7.0, -1.6), 2.5) for J in legs.values()],
                (0, 0.0, -1.0), 0.28, 0.4, 0.05, seed + 10),  # feet
    ]
    body_fur = LockFur([], (0, 0.4, -1.0), 0.55, 1.8, 0.28, seed + 11)
    fur_pass(f, regions, body_fur, quiet=[(info["face"], info["beak"], 2.0)], band=1.0)
    for op, p, k in det:
        f.apply(p, op, k)
    face_details(f, info)
    crest(f, H, head_c)
    broken_spears(f, H)
    Z = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    global HEAD_TOP
    top = f.surface_point(head_c, (0, 0, 1))
    HEAD_TOP = float(top[2] - H) if top is not None else None
    # ---- the ground: the stone, the skull and a few rocks
    rng = np.random.default_rng(seed)
    gops = list(skull_ops((17.0, -4.0), g))
    for (x, y) in ((-17.0, -2.0), (17.5, 7.0), (-13.0, 15.0), (2.0, 20.0), (13.0, 17.0)):
        rad = np.array([rng.uniform(1.3, 2.1), rng.uniform(1.1, 1.7), rng.uniform(0.8, 1.2)])
        gops.append(("add", Ellipsoid((x, y, H + 0.1), rad, rot_matrix(0, 0, rng.uniform(0, 180))), 0.2))
    ground = field_from_ops(gops, config.vox(0.12), pad=0.6)
    Z = ground.grid()[2]
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Z, ground.d.shape)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + build_stone(g, seed) + ground.to_manifold() + m_body


def measure_height(m):
    """Crown of the head above the base top (crest and ear tufts excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/primeval_owlbear.py",
#  "items": [
#   {"id": "detail:primeval_owlbear", "name": "Primeval Owlbear", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 42.0, "preview": "dnd-minis/previews/detail/primeval_owlbear.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["feywild", "forest", "hills", "jungle", "mountain"],
#     "features": ["beak", "broken spears", "claws", "crest", "feathers", "fur", "skull", "standing stone"],
#     "pose": ["braced on all fours"],
#     "race": ["owlbear"],
#     "role": ["monster"]}}
#  ]}
# ///
