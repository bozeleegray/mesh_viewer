"""Arch-hag, Large, 50 mm base: the apex crone of the Feywild, tall and upright in a gown of moss and bramble,
wearing a crown of antler tines and thorn, leaning on a long thorned staff topped with a seed-pod orb, the free
hand raised in a gesture of binding with spread, clawed fingers.

Body on the clothed human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `head_ops`, `fist_ops`) at
Large scale (1.45), the same frame as the Frost Giant and Balor. Less stooped than the Green Hag: the back is
long and straight, the chin lifted, the shoulders wide and bony. Face: a long hooked nose, high sunken cheeks,
a sharp jutting chin, deep-set eyes under a heavy brow with a glint in each, pointed fey ears, a thin mouth.
Hair: long grey-green locks streaming back over the shoulders and down the back, matted with burrs.
The free hand is the ghoul's long knuckled hand (`ghoul._hand`), palm out, fingers spread.
Clothing: a long gown in pipe folds that falls to a moss-fringed hem above bare feet, a mantle of moss and
leaves over the shoulders with thorned edges, and sleeves that hang from the elbow in tatters.
Staff: a bramble-wrapped branch with knots and a seed-pod orb caged in four thorns.

Base (earth): a fairy ring of toadstools around her feet, moss-covered stones, a fern clump, a cracked stag skull
with antlers half-buried in the loam, and two thorny bramble runners.

No SRD stat block, so the base is engraved with the name only. Size (Large) and type (fey) are from the
2024 Monster Manual summary at https://www.aidedd.org/monster/arch-hag; the pose and the scene are original.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is her left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Field, OpList, Sphere, field_from_ops
from detailed.canine import _n, _tip
from detailed.ghoul import _hand
from detailed.human import arm_ops, fist_ops, head_ops, leg_ops, solve_pose, torso_ops
from detailed.parts import bezier_tube_ops, skull_ops

META = {"name": "Arch-hag", "diam": 50.0, "size": "L", "height": 44.0, "color": (92, 116, 98)}
TAGS = {"category": "monster", "race": "arch-hag", "creature_type": "fey", "role": "spellcaster",
        "weapons": ["claws", "staff"], "gear": ["thorn crown", "moss mantle", "seed-pod staff", "tatters"],
        "armor": "none", "features": ["antler crown", "thorns", "pointed ears", "long hair", "clawed hand", "moss gown"],
        "pose": "standing tall, staff planted, free hand raised in a binding gesture"}
HEAD_TOP = None


def _leaf(c, d, w, ln, t):
    """Flat leaf-shaped ellipsoid centred at c, its long axis along d, its flat face turned by t radians."""
    d = _n(d)
    u = _n(np.cross(d, (0, 0, 1.0)))
    side = np.cross(d, u)
    s = math.cos(t) * u + math.sin(t) * side
    return Ellipsoid(c, (ln, w, 0.5), np.stack([d, s, np.cross(d, s)], 1))


def build(seed=1099):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    fp = config.fdm_pick
    h = config.vox(config.fdm_pick(0.12, 0.125))
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    pose = {"scale": 1.45, "pelvis": (0.3, 1.0, Z(20.0)), "pelvis_rot": (3, 0, 4), "chest_rot": (-6, 0, -4),
            "head_rot": (-10, 0, 5), "head_scale": 1.06, "span_mul": 1.0, "arm_mul": 1.1, "leg_mul": 1.0,
            "ankle": {-1: (-2.7, 3.4, Z(1.8)), 1: (2.7, 1.8, Z(1.8))},
            "toe": {-1: (-0.2, -1.0, 0.0), 1: (0.2, -1.0, 0.0)},
            "knee_pole": {-1: (-0.2, -1.0, 0.0), 1: (0.2, -1.0, 0.0)},
            "hand": {-1: (-6.8, -4.6, Z(17.2)), 1: (8.4, -6.4, Z(24.6))},
            "elbow_pole": {-1: (-0.9, 0.4, -0.5), 1: (1.2, 0.5, 0.2)}}
    J = solve_pose(pose)
    s, hs, Rc, Rp, Rh = J["s"], J["hs"], J["Rc"], J["Rp"], J["Rh"]
    ops, det = [], []
    ops += torso_ops(J, belly=-0.3, chest_mul=0.95)
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=0.9, bare_forearm=True)
        ops += leg_ops(J, sx, trouser=0.85)
    hb, hd, P = head_ops(J, ears=False, hair=None, jaw=0.8)
    ops += hb
    det += hd
    E = lambda q, r, M=None: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh if M is None else Rh @ M)  # noqa: E731
    Pp = lambda q: J["pelvis"] + Rp @ (np.asarray(q, float) * s)  # noqa: E731
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)  # noqa: E731

    # ---- gown: a long skirt in pipe folds to a moss-fringed hem, falling clear of the bare feet
    ops.append(("add", Cone(Pp((0, 0, 0.8)), np.array([0.4, 1.0, Z(4.2)]), 2.9 * s, 4.6 * s), 0.6))
    for j in range(16):
        a = 2 * math.pi * j / 16
        top = Pp((2.6 * math.cos(a), 1.8 * math.sin(a), 0.6))
        bot = np.array([0.4 + 4.9 * math.cos(a), 1.0 + 4.0 * math.sin(a), Z(4.4)])
        ops.append(("add", Cone(top, bot, 0.55 * s, 0.85 * s), 0.25))
    kc = (J[("knee", -1)] + J[("knee", 1)]) / 2
    ops.append(("add", Ellipsoid(kc + np.array([0, 0.2, 0]), np.array([3.2, 1.8, 2.4]) * s / 1.45, J["Rp"]), 0.8))
    # the gown pulled to each knee, sagging folds slung between them
    for sx in (-1, 1):
        kn = J[("knee", sx)] + np.array([0, -0.7, 0.2])
        for a in np.radians((-50, -15, 20)):
            d = np.array([math.sin(a) * 0.25, -0.1, -1.0])
            ops.append(("add", Cone(kn + d * 0.3, kn + d * (kn[2] - Z(4.4)), 0.45, 0.75), 0.3))
    for j, dz in enumerate((-0.6, -1.8)):
        a0, a1 = J[("knee", -1)] + np.array([0.3, -0.8, dz]), J[("knee", 1)] + np.array([-0.3, -0.8, dz])
        ops += bezier_tube_ops(a0, (a0 + a1) / 2 + np.array([0, -0.6 - 0.2 * j, -1.2 - 0.3 * j]), a1, 0.42, 0.42, n=8, k=0.25)

    # ---- mantle of moss over the shoulders, with leaves and thorned edges
    ops.append(("add", Ellipsoid(Pc((0, 0.5, 1.2)), np.array([4.6, 3.4, 2.2]) * s / 1.45 * 1.0, Rc), 0.7))
    for j, sx in enumerate((-1, 1)):
        ops.append(("add", Ellipsoid(Pc((sx * 3.4, 0.0, 1.8)), np.array([2.2, 2.0, 1.4]), Rc), 0.5))

    # ---- the staff, planted at her right, gripped at the hand
    gR = J[("hand", -1)]
    butt = np.array([-8.0, -5.2, Z(0.2)])
    ax = _n(gR - butt)
    top = gR + ax * 10.5
    fb, fd = fist_ops(gR, ax, _n(np.array([-1.0, 0.2, 0.2])), s=1.0, rh=0.55)
    ops += fb
    det += fd
    staff = bezier_tube_ops(butt, (butt + top) / 2 + np.array([0.5, 0.3, 0.0]), top, config.r_haft(0.55),
                            config.r_haft(0.45), n=12, k=0.1)

    # ---- the free hand, raised and open
    hops = OpList()
    _hand(hops, J[("wrist", 1)], _n(J[("hand", 1)] - J[("elbow", 1)] + np.array([0, 0, 0.4])), np.array([0.0, 0.2, -1.0]),
          s=1.2, spread=24.0, curl=18.0, talon=1.0)

    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(56.0)), h)
    f.apply_ops(ops + staff)
    for op, p, k in det + fd + hops.ops:
        f.apply(p, op, k)

    # ---- the face: long hooked nose, high cheekbones, sharp chin, fey ears
    f.add(Cone(P((0, -2.1, 0.3)), P((0, -3.5, -0.95)), rf(0.36 * hs), rf(0.22 * hs)), k=0.25)  # long nose
    f.add(Cone(P((0, -3.5, -0.95)), P((0, -3.2, -1.35)), rf(0.22 * hs), fp(_tip(0.1), 0.45)), k=0.1)  # its hook
    f.add(E((0, -2.0, -2.1), (0.5, 0.45, 0.45)), k=0.3)  # sharp chin
    for sx in (-1, 1):
        f.sub(E((sx * 1.25, -1.6, -0.95), (0.4, 0.5, 0.55)), k=0.25)  # sunken cheeks under high bones
        f.add(E((sx * 0.62, -2.05, 0.4), (0.5, 0.25, 0.2)), k=0.12)  # heavy brow
        f.add(Sphere(P((sx * 0.6, -2.1, 0.1)), rf(0.2)), k=0.03)  # a glint in each eye
        b0, tip = P((sx * 1.85, 0.2, -0.1)), P((sx * 3.9, 0.6, 1.2))  # long pointed fey ears
        f.add(Cone(b0, tip, rf(0.5), _tip(0.12)), k=0.2)
    f.sub(Cone(P((-0.7, -2.2, -1.55)), P((0.7, -2.2, -1.55)), 0.1 * hs), k=0.05)  # thin mouth

    # ---- antler crown of thorned tines round the skull
    for j in range(7):
        a = 2 * math.pi * j / 7 + 0.2
        base = P((1.9 * math.cos(a), 0.5 + 1.9 * math.sin(a), 1.9))
        dirn = _n(Rh @ np.array([0.55 * math.cos(a), 0.55 * math.sin(a), 1.0]))
        ln = 4.6 if j % 2 == 0 else 2.6  # tall and short tines alternate
        q = [base, base + dirn * ln * 0.45 + np.array([0, 0, 0.2]), base + dirn * ln * 0.85, base + dirn * ln]
        q = spline_pts(q)
        f.apply_ops(bezier_tube_ops(q[0], q[len(q) // 3], q[-1], rf(0.42), _tip(0.2), n=6, k=0.1))
        if j % 2 == 0:  # a thorn on the tall tine
            m = q[len(q) // 2]
            f.add(Cone(m, m + _n(dirn + np.array([0, 0, 0.5])) * 1.2, rf(0.26), _tip(0.1)), k=0.06)
    band = [P((2.2 * math.cos(a), 0.5 + 2.2 * math.sin(a), 2.2)) for a in np.linspace(0, 2 * math.pi, 16)]
    for i in range(len(band)):
        f.add(Cone(band[i], band[(i + 1) % len(band)], rf(0.34), rf(0.34)), k=0.1)  # circlet of bramble

    # ---- long grey-green hair streaming back, matted with burrs
    for j in range(16):
        a = math.radians(-140 + 280 * j / 15)
        q0 = P((1.9 * math.sin(a), 0.4 + 1.5 * math.cos(a) * 0.6, 1.0))
        out = _n(Rh @ np.array([math.sin(a), 0.4 * math.cos(a) + 0.3, 0.0]))
        ln = rng.uniform(7.0, 10.0)
        q2 = q0 + out * 1.6 + np.array([0, 0, -ln])
        q2[2] = max(q2[2], Z(4.5))
        q1 = q0 + out * 1.8 + np.array([0, 0, -1.2])
        f.apply_ops(bezier_tube_ops(q0, q1, q2, rf(0.45), rf(0.26), n=8, k=0.12))
        for t in rng.uniform(0.35, 0.9, 2):  # matted knots and burrs
            c = (1 - t) ** 2 * q0 + 2 * (1 - t) * t * q1 + t * t * q2
            f.add(Sphere(c, rf(0.42)), k=0.14)

    # ---- the staff: wrapping bramble, knots, thorns and a seed-pod orb in a cage of tines
    for t in (0.2, 0.42, 0.66, 0.84):
        q = butt + (top - butt) * t
        f.add(Sphere(q + np.array([0.3, 0.2, 0]), rf(0.55)), k=0.15)
        for j in range(4):
            a = 2 * math.pi * j / 4 + t * 7
            side = _n(np.cross(ax, (0, 0, 1.0)))
            d = _n(math.cos(a) * side + math.sin(a) * np.cross(ax, side) + ax * 0.2)
            f.add(Cone(q + d * 0.3, q + d * 1.5, rf(0.22), _tip(0.08)), k=0.04)  # bramble thorns
    orb = top + ax * 1.6
    f.add(Ellipsoid(orb, (1.5, 1.5, 2.0)), k=0.2)  # seed-pod orb
    for j in range(4):
        a = 2 * math.pi * j / 4
        side = _n(np.cross(ax, (0, 0, 1.0)))
        d = _n(math.cos(a) * side + math.sin(a) * np.cross(ax, side))
        c0 = orb + d * 1.3 + ax * 0.3
        f.apply_ops(bezier_tube_ops(c0, c0 + d * 0.8 + ax * 1.0, orb + d * 2.0 + ax * 2.4, rf(0.3), _tip(0.1), n=5, k=0.06))

    # ---- sleeves hanging in tatters, the mantle's thorned edge
    for sx in (-1, 1):
        el = J[("elbow", sx)]
        for j in range(4):
            a = rng.uniform(-0.6, 0.6)
            q = el + np.array([sx * 0.8 + a, 0.2, 0.0])
            f.add(Cone(q, q + np.array([sx * 0.3, 0.1, -rng.uniform(2.6, 3.6)]), rf(0.7), rf(0.42)), k=0.12)
    for j in range(8):
        a = 2 * math.pi * j / 8
        q = np.array([0.4 + 4.4 * math.cos(a), 1.0 + 3.4 * math.sin(a), Z(4.5)])
        f.add(Cone(q, q + np.array([0.25 * math.cos(a), 0.25 * math.sin(a), -rng.uniform(0.7, 1.2)]), rf(0.5), rf(0.32)), k=0.12)
    for j in range(6):  # leaves on the gown's hem
        a = 2 * math.pi * (j + 0.5) / 6
        q = np.array([0.4 + 5.3 * math.cos(a), 1.0 + 4.3 * math.sin(a), Z(3.2)])
        d = _n(np.array([math.cos(a), math.sin(a), -0.6]))
        f.add(_leaf(q, d, 0.9, 1.5, 0.3 * j), k=0.08)

    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25)).astype(np.float32)
    HEAD_TOP = float(P((0, 0.15, 3.75))[2] - H)
    m_fig = f.to_manifold()

    # ---- the fairy ring: toadstools, moss stones, a fern, a stag skull and bramble runners
    gops = []
    for j in range(7):
        a = 2 * math.pi * j / 7 + 0.3
        c = np.array([12.6 * math.cos(a), 12.6 * math.sin(a) - 1.0, Z(0.0)])
        r = rng.uniform(1.0, 1.5)
        gops += [("add", Cone(c, c + np.array([0, 0, 2.8 * r / 1.2]), rf(0.5 * r), rf(0.4 * r)), 0.15),
                 ("add", Ellipsoid(c + np.array([0, 0, 2.8 * r / 1.2 + 0.2]), (1.5 * r, 1.5 * r, 0.7 * r)), 0.15)]
        for k in range(3):  # spots on the cap
            b = c + np.array([0.6 * r * math.cos(k * 2.1), 0.6 * r * math.sin(k * 2.1), 2.8 * r / 1.2 + 0.85 * r])
            gops.append(("add", Sphere(b, 0.22 * r), 0.06))
    for x, y, r, ht in ((-13.6, -7.4, 2.3, 4.0), (9.8, 11.4, 2.0, 3.2), (-6.4, 14.2, 1.8, 2.6), (15.8, -6.2, 1.7, 2.4)):
        gops.append(("add", Ellipsoid(np.array([x, y, Z(0.4)]), (r * 1.2, r, ht * 0.5)), 0.45))  # moss stones
    for j in range(5):  # a fern clump: fronds from the root
        a = 2 * math.pi * j / 5
        root = np.array([-10.2, 9.0, Z(0.2)])
        tip = root + np.array([2.6 * math.cos(a), 2.6 * math.sin(a), 2.4])
        gops += bezier_tube_ops(root, (root + tip) / 2 + np.array([0, 0, 1.2]), tip, 0.4, 0.3, n=6, k=0.06)
    for a, b in (((-2.0, -18.0, Z(0.3)), (-7.6, -16.0, Z(0.3))), ((9.0, -14.0, Z(0.3)), (11.6, -18.5, Z(0.3)))):
        gops += bezier_tube_ops(np.array(a), (np.array(a) + np.array(b)) / 2 + np.array([0, 0, 0.9]), np.array(b), rf(0.5), rf(0.3), n=8, k=0.1)
    ground = field_from_ops(gops, config.vox(0.09), pad=0.6)
    for op, p, k in skull_ops(np.array([-6.8, 14.8, Z(1.4)]), yaw=40, pitch=-14, scale=0.9):
        ground.apply(p, op, k)  # the stag skull, half in the loam
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + ground.to_manifold() + m_fig


def spline_pts(q):
    """Sample a short bend through the control points q (a plain Catmull-Rom style curve)."""
    q = [np.asarray(p, float) for p in q]
    out = []
    for i in range(len(q) - 1):
        for t in np.linspace(0, 1, 6)[:-1]:
            out.append((1 - t) * q[i] + t * q[i + 1])
    out.append(q[-1])
    return out


def measure_height(m):
    """Crown of the head above the base top (the staff and the tines excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/arch_hag.py",
#  "items": [
#   {"id": "detail:arch_hag", "name": "Arch-hag", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 44.0, "preview": "dnd-minis/previews/detail/arch_hag.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["feywild", "forest", "swamp"],
#     "features": ["antler crown", "clawed hand", "long hair", "moss gown", "pointed ears", "thorns"],
#     "gear": ["moss mantle", "seed-pod staff", "tatters", "thorn crown"],
#     "pose": ["standing tall, staff planted, free hand raised in a binding gesture"],
#     "race": ["arch-hag"],
#     "role": ["spellcaster"],
#     "weapons": ["claws", "staff"]}}
#  ]}
# ///
