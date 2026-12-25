"""Magmin, Small, 25 mm base: a squat, round little fire imp of living magma capering on a smouldering
cinder field, grinning an extra-wide, gap-toothed grin, one stubby arm flung up with tongues of flame
dancing off its fingers, a crown of fire roaring off its bald head, its whole hide a cracked crust of
cooling rock over molten fissures, a heap of kindling and a barrel already blazing beside it.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `head_ops`), squat and round:
a great pot belly bulging forward, a short torso, stubby limbs (leg_mul 0.5, arm_mul 0.68), stubby
three-fingered hands and splayed round feet. Skin: a cracked lava crust (`crust`), slabs of cooled rock
split by wide, deep molten fissures, applied as a displacement band. Head: a big round head, an extra-wide
grin with its corners curling up into bunched cheeks, stubby gappy teeth, glowing ember eyes set deep in
their sockets, a heavy brow. Fire: sharp, flickering, forked tongues of flame (`tongue`: a finely
segmented capsule chain tapering evenly to a point) roaring off the scalp from one merged mass and off
the raised hand.

Base (rocky): a cinder field with smouldering lumps, scattered embers, a heap of kindling blazing up, a
barrel set alight (`doppelganger.barrel_ops`, its staves burnt to jagged ends, a hole burnt through its side,
flames pouring out of it), and blistered scorch crusts round both fires.

Engraved HP 9 (SRD 5.1 Magmin).

Conventions: millimetres, Z up, the magmin faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Field, Noise3, Sphere, field_from_ops
from detailed.canine import _n
from detailed.doppelganger import barrel_ops
from detailed.human import arm_ops, head_ops, leg_ops, solve_pose, torso_ops

META = {"name": "Magmin", "diam": 25.0, "size": "S", "height": 16.0, "color": (90, 70, 62)}
TAGS = {"category": "monster", "race": "magmin", "creature_type": "elemental", "role": "arsonist",
        "weapons": ["ignited touch"], "gear": [], "armor": "none",
        "features": ["magma body", "flame crown", "cracked crust", "grin"], "pose": "capering, flame raised"}
HEAD_TOP = None


def crust(seed, amp, crack, width, cell=1.1):
    """Cracked lava crust: slabby lumps of cooled rock split by wide, deep molten fissures."""
    n1, n2, n3 = Noise3(cell, seed), Noise3(cell * 0.6, seed + 1), Noise3(0.3, seed + 2)

    def fn(X, Y, Z):
        lump = amp * np.clip(n1(X, Y, Z) * 1.6, -1, 1) * 0.5 + 0.02 * n3(X, Y, Z)
        a = np.abs(n2(X, Y, Z))
        return lump + crack * np.clip(1.0 - a / width, 0.0, 1.0) ** 0.7
    return fn


def tongue(ops, root, d, L, r0, rng, fork=True, n=9, rmin=None):
    n = 2 * n  # fine segments, so the taper has no steps
    """A sharp, flickering tongue of flame: a capsule chain swaying in an S, tapering fast to a needle tip,
    with hard joints (no beads) and an optional forked side tongue."""
    rmin = config.r_feature(0.3) if rmin is None else rmin
    root, d = np.asarray(root, float), _n(d)
    side = _n(np.cross(d, (0.3, 0.2, 1.0))) if abs(d[2]) < 0.95 else _n(np.cross(d, (1.0, 0, 0)))
    ph = rng.uniform(0, 2 * math.pi)
    pts = [root + d * L * t + side * 0.35 * L * 0.25 * math.sin(ph + 5.5 * t) * t + np.cross(d, side) * 0.2 * math.sin(ph * 1.3 + 4.0 * t) * t
           for t in np.linspace(0, 1, n + 1)]
    for i in range(n):
        t0, t1 = i / n, (i + 1) / n
        ra, rb = max(r0 * (1 - 0.92 * t0), rmin), max(r0 * (1 - 0.92 * t1), rmin)  # an even taper to a point
        ops.append(("add", Cone(pts[i], pts[i + 1], ra, rb), 0.2 if i == 0 else 0.06))
    if fork:
        i = int(n * 0.45)
        q = pts[i]
        dv = _n(d + side * (0.9 if rng.uniform() < 0.5 else -0.9))
        tongue(ops, q, dv, L * 0.45, max(r0 * 0.5, rmin), rng, fork=False, n=4, rmin=rmin)
    return pts[-1]


def Rz(deg):
    a = math.radians(deg)
    return np.array([[math.cos(a), -math.sin(a), 0], [math.sin(a), math.cos(a), 0], [0, 0, 1.0]])


def build(seed=1009):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.074, 0.077))
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    pose = {"scale": 0.68, "pelvis": (0.0, 0.6, Z(5.4)), "pelvis_rot": (4, 0, 10), "chest_rot": (0, 0, 10),
            "head_rot": (-8, 0, -14), "span_mul": 1.2, "head_scale": 1.6, "leg_mul": 0.5, "arm_mul": 0.68, "torso_mul": 0.72,
            "ankle": {-1: (-2.2, -1.2, Z(1.0)), 1: (2.4, 2.0, Z(1.4))},
            "toe": {-1: (-0.2, -1.0, 0.0), 1: (0.3, -1.0, 0.0)},
            "hand": {-1: (-4.6, -1.0, Z(11.6)), 1: (4.4, -4.2, Z(5.0))},
            "elbow_pole": {-1: (-1.0, 0.2, -0.4), 1: (1.0, 0.2, -0.4)}}
    J = solve_pose(pose)
    s = J["s"]
    Rc = J["Rc"]
    ops = torso_ops(J, belly=1.0, chest_mul=1.2)
    ops.append(("add", Ellipsoid(J["chest"] + Rc @ np.array([0, -1.0, -2.6]) * s, np.array([4.7, 4.5, 4.3]) * s, Rc), 0.9))  # a great round pot belly
    ops.append(("add", Ellipsoid(J["chest"] + Rc @ np.array([0, -1.8, -2.4]) * s, np.array([3.6, 3.2, 3.4]) * s, Rc), 0.9))  # bulging forward
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.45, bare_forearm=False)
        ops += leg_ops(J, sx, trouser=1.5)
        an, tf = J[("ankle", sx)], J[("toe", sx)]
        ops.append(("add", Ellipsoid(np.array([an[0], an[1], an[2] - 0.5]) + tf * 0.6, (1.3, 1.6, 0.75)), 0.4))  # round, splayed foot
        wr = J[("wrist", sx)]
        fd = _n(J[("hand", sx)] - J[("elbow", sx)])
        hc = wr + fd * 0.6
        ops.append(("add", Ellipsoid(hc, (0.8, 0.8, 0.8)), 0.3))
        side = _n(np.cross(fd, (0, 0, 1)))
        for a in (-1, 0, 1):  # three stubby fingers
            d = _n(fd + side * a * 0.5)
            ops.append(("add", Cone(hc + d * 0.4, hc + d * 1.5, 0.42, 0.36), 0.12))
    hb, hd, P = head_ops(J, ears=False, hair=None, jaw=1.0)
    ops += hb
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(24.0)), h)
    f.apply_ops(ops)
    # ---- cracked lava crust over the whole body
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.45
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    skin = crust(seed, amp=0.12, crack=config.fdm_pick(0.16, 0.12), width=config.fdm_pick(0.2, 0.24), cell=1.6)  # deep molten cracks
    f.d[band] = (f.d[band] + skin(Xb, Yb, Zb)).astype(np.float32)
    hs, Rh = J["hs"], J["Rh"]
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)  # noqa: E731
    # ---- face: heavy brow, round eyes, wide gap-toothed grin
    f.add(E((0, -1.95, 0.45), (1.3, 0.38, 0.3)), k=0.15)
    for sx in (-1, 1):  # deep sockets with a glowing ember of an eye set well back in each
        f.sub(Ellipsoid(P((sx * 0.62, -2.2, 0.0)), np.array([0.48, 0.55, 0.42]) * hs, Rh), k=0.08)
        f.add(Sphere(P((sx * 0.62, -1.82, 0.0)), 0.26 * hs), k=0.03)
    f.sub(E((0, -2.15, -1.15), (1.55, 0.5, 0.36)), k=0.08)  # a wide, wide grin
    for sx in (-1, 1):
        f.sub(E((sx * 1.45, -1.9, -0.8), (0.35, 0.35, 0.3)), k=0.08)  # its corners curling up into the cheeks
        f.add(E((sx * 1.1, -1.95, -0.55), (0.5, 0.35, 0.35)), k=0.15)  # bunched cheeks
    for x in (-1.0, -0.55, -0.1, 0.4, 0.85):  # stubby, gappy teeth
        f.add(Cone(P((x, -2.05, -0.92)), P((x, -2.15, -1.25)), rf(0.33), rf(0.3)), k=0.03)
    # ---- fire: a crown roaring off the scalp and licks off the raised hand
    fire = []
    r0f = config.fdm_pick(0.95, 1.05)
    fire.append(("add", Ellipsoid(P((0, 0.2, 1.6)), np.array([1.6, 1.6, 1.0]) * hs, Rh), 0.4))  # the flames' roots merge in one roaring mass
    for j in range(9):  # a crown of sharp, flickering, forked tongues roaring off the scalp
        a = 2 * math.pi * j / 9
        root = P((1.25 * math.cos(a), 1.25 * math.sin(a) * 0.9 + 0.2, 1.5))
        tongue(fire, root, (0.35 * math.cos(a), 0.35 * math.sin(a) + 0.15, 1.0), rng.uniform(2.4, 3.8), r0f, rng, fork=j % 2 == 0)
    tongue(fire, P((0, 0.2, 1.8)), (0, 0.2, 1.0), 5.4, r0f * 1.15, rng, fork=True)
    hc = J[("wrist", -1)] + _n(J[("hand", -1)] - J[("elbow", -1)]) * 1.4
    for j in range(5):  # flames dancing off the raised fingers
        a = 2 * math.pi * j / 5
        tongue(fire, hc + np.array([0.4 * math.cos(a), 0.4 * math.sin(a), 0.3]), (0.25 * math.cos(a), 0.25 * math.sin(a), 1.0),
               rng.uniform(2.0, 3.4), r0f * 0.85, rng, fork=j % 2 == 1, n=7)
    f.apply_ops(fire)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(J["head"], (0, -1.0, 0.0), t_max=5.0)
    HEAD_TOP = float(J["crown"][2] - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- cinder field: smouldering lumps, a pile of kindling catching alight
    gops = []
    for _ in range(8):
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(5.0, 10.5)
        gops.append(("add", Ellipsoid((r * math.cos(a), r * math.sin(a), Z(0.1)), (rng.uniform(0.6, 1.1), rng.uniform(0.5, 0.9), 0.5)), 0.2))
    kc = np.array([6.0, -5.6, Z(0.4)])
    for j in range(7):  # a heap of kindling
        a = math.pi * j / 7
        d = np.array([math.cos(a), math.sin(a), 0.3 * (-1) ** j])
        gops.append(("add", Cone(kc - d * 2.0, kc + d * 2.0, config.fdm_pick(0.4, 0.52), config.fdm_pick(0.36, 0.5)), 0.05))
    for j in range(5):  # catching well now: a blaze of tongues
        a = 2 * math.pi * j / 5
        tongue(gops, kc + np.array([0.6 * math.cos(a), 0.6 * math.sin(a), 0.6]), (0.3 * math.cos(a), 0.3 * math.sin(a), 1.0),
               rng.uniform(2.0, 3.4), config.fdm_pick(0.6, 0.75), rng, fork=j % 2 == 0, n=7)
    # a barrel it has already set alight: staves burnt through to jagged ends, flames pouring out of it
    bc = np.array([-6.4, 5.4, Z(2.2)])
    brng = np.random.default_rng(seed + 5)
    gops += barrel_ops(bc, (0, 0, 1.0), 1.6, 2.2, 0.3, brng)
    for j in range(9):  # burnt-out bites from the rim
        a = 2 * math.pi * j / 9 + brng.uniform(-0.2, 0.2)
        gops.append(("sub", Ellipsoid(bc + np.array([1.85 * math.cos(a), 1.85 * math.sin(a), 2.2]), (0.55, 0.55, brng.uniform(0.6, 1.2))), 0.05))
    gops.append(("sub", Ellipsoid(bc + np.array([1.0, -1.3, 1.0]), (1.1, 0.9, 1.4)), 0.15))  # a hole burnt through the side
    for j in range(6):
        a = 2 * math.pi * j / 6
        tongue(gops, bc + np.array([1.0 * math.cos(a), 1.0 * math.sin(a), 1.9]), (0.35 * math.cos(a), 0.35 * math.sin(a), 1.0),
               brng.uniform(2.4, 3.8), config.fdm_pick(0.7, 0.8), brng, fork=j % 2 == 0, n=7)
    tongue(gops, bc + np.array([1.3, -1.6, 1.0]), (0.6, -1.0, 0.8), 2.2, config.fdm_pick(0.6, 0.75), brng, fork=False, n=6)  # out of the hole
    # embers scattered on the cinders, and scorch rings blistered round the two fires
    erng = np.random.default_rng(seed + 9)
    for _ in range(14):
        a, r = erng.uniform(0, 2 * math.pi), erng.uniform(3.5, 10.5)
        gops.append(("add", Sphere((r * math.cos(a), r * math.sin(a), Z(0.15)), config.fdm_pick(erng.uniform(0.32, 0.5), 0.55)), 0.05))
    for c_ in (kc, bc):
        for j in range(10):
            a = 2 * math.pi * j / 10 + erng.uniform(-0.2, 0.2)
            q = np.array([c_[0] + 3.0 * math.cos(a), c_[1] + 3.0 * math.sin(a), Z(0.05)])
            if np.hypot(q[0], q[1]) < R_top - 1.0:
                gops.append(("add", Ellipsoid(q, (erng.uniform(0.6, 1.1), 0.5, 0.25), Rz(math.degrees(a))), 0.2))  # blistered scorch crust
    ground = field_from_ops(gops, config.vox(0.07), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Crown of the head above the base top (flames excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/magmin.py",
#  "items": [
#   {"id": "detail:magmin", "name": "Magmin", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 16.0, "preview": "dnd-minis/previews/detail/magmin.jpg", "hp": 9, "armor_class": 14, "challenge": 0.5, "stat_block": "Magmin (SRD 5.1)", "engraved": "HP 9",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "damage": ["fire"],
#     "environment": ["caves", "desert", "laboratory", "mountain", "plane-of-fire"],
#     "features": ["cracked crust", "flame crown", "grin", "magma body"],
#     "immunity": ["fire"],
#     "pose": ["capering, flame raised"],
#     "race": ["magmin"],
#     "resistance": ["bludgeoning", "piercing", "slashing"],
#     "role": ["arsonist"],
#     "weapons": ["ignited touch"]}}
#  ]}
# ///
