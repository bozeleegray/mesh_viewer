"""Saci, Small, 25 mm base: the one-legged trickster of Tupi and Guarani (Brazilian, Latin American)
folklore, a black boy with one leg who smokes a pipe and wears a magical red cap that lets him vanish
and reappear wherever he wishes, usually in the middle of a dust devil; he has a hole in each palm, and
whoever traps him in a corked bottle or steals his cap can make him grant wishes. Here he hops on his
one leg at the heart of a whirlwind of dust, pipe clenched in his teeth, his right hand thrown up to
show the hole in its palm and his left fist on his hip.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `head_ops`) at child
proportions (a large head and the child's face, `child.face_ops`), with the left leg only: the knee bent for the hop and a bare foot
(`folk.bare_foot_ops`).
- Clothes: short trousers, the right leg of them empty and folded under.
- Cap: a soft, pointed cap pulled down over the crown, its tip flopping back over to his left.
- Pipe: a clay pipe in the left corner of the mouth, the bowl held out in front of the chin.
- Hands: the right open (`child.waving_hand`), palm to the front with the hole sunk in it; the left
  a fist on the hip (`human.fist_ops`).
- The dust devil: four spiralling ribbons of dust rising from a swirl on the ground and widening up to
  his waist.

Base (earth): a farmyard, with a corked bottle lying on the ground (the trap) and fallen leaves.

FDM: the whole figure grows 0.12 mm (the child's wrists and ankle), and the dust ribbons are thicker.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Noise3, Sphere, field_from_ops
from detailed.canine import _n
from detailed.child import face_ops, waving_hand
from detailed.folk import Torus, bare_foot_ops
from detailed.human import arm_ops, fist_ops, head_ops, leg_ops, solve_pose, torso_ops
from detailed.undead import Tube

META = {"name": "Saci", "diam": 25.0, "size": "S", "height": 19.0, "color": (92, 70, 58)}
TAGS = {"category": "monster", "race": "saci", "creature_type": "fey", "role": "trickster",
        "weapons": [], "gear": ["red cap", "pipe", "short trousers"], "armor": "none",
        "features": ["one leg", "red cap", "pipe", "holes in palms", "dust devil", "bottle"],
        "pose": "hopping on one leg in a whirlwind, hand raised"}
HEAD_TOP = None


def _leaf(c, n, ln=0.9, w=0.5):
    """Small flat leaf at c, its blade lying across the normal n."""
    n = _n(n)
    u = _n(np.cross(n, (0.3, 0.7, 0.2)))
    M = np.stack([u, np.cross(n, u), n], 1)
    return [("add", Ellipsoid(c, (ln, w, config.fdm_pick(0.2, 0.3)), M), 0.05)]


def build(seed=1917):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.075, 0.08))
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    pose = {"scale": 0.62, "head_scale": 1.6, "span_mul": 0.9, "pelvis": (0.2, 0.4, Z(8.8)), "pelvis_rot": (6, 0, -8),
            "chest_rot": (-8, 4, 10), "head_rot": (-6, -6, 12),
            "ankle": {1: (1.5, 0.1, Z(0.95)), -1: (-1.2, 0.6, Z(6.0))},
            "toe": {1: (0.25, -1.0, 0.0), -1: (-0.2, -1.0, 0.0)},
            "knee_pole": {1: (0.3, -1.0, 0.0), -1: (-0.2, -1.0, 0.0)},
            "hand": {-1: (-4.0, -1.4, Z(18.0)), 1: (2.7, 0.9, Z(9.4))},
            "elbow_pole": {-1: (-1.0, 0.3, -0.6), 1: (1.0, 0.8, 0.0)}}
    J = solve_pose(pose)
    s = J["s"]
    ops = torso_ops(J, belly=0.2, chest_mul=0.92)
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=0.9, bare_forearm=True)
    ops += leg_ops(J, 1, trouser=0.95)
    fb, fd = bare_foot_ops(J[("ankle", 1)], J[("toe", 1)], H - 0.05, s=0.78)
    ops += fb
    det = list(fd)
    # short trousers: the left leg to above the knee, the right one empty and folded under
    hp, kn = J[("hip", 1)], J[("knee", 1)]
    ops.append(("add", Cone(hp, hp + (kn - hp) * 0.62, 1.95 * s, 1.55 * s), 0.4))
    ops.append(("add", Ellipsoid(J["pelvis"] + J["Rp"] @ (np.array([0, 0.1, 0.2]) * s), np.array([3.3, 2.35, 1.9]) * s, J["Rp"]), 0.5))
    hr = J[("hip", -1)]
    stump = hr + J["Rp"] @ (np.array([-0.2, 0.0, -1.6]) * s)
    ops.append(("add", Cone(hr, stump, 1.95 * s, 1.6 * s), 0.4))
    ops.append(("add", Ellipsoid(stump, np.array([1.55, 1.6, 0.9]) * s, J["Rp"]), 0.4))
    hb, hd, P = head_ops(J, ears=True, hair="short", jaw=0.92)
    ops += hb
    det += hd
    fo, fdd = face_ops(J, P)  # the child's face: full cheeks, snub nose, big eyes, an open grin
    ops += fo
    det += fdd
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(26.0)), h)
    f.apply_ops(ops)
    sk = Noise3(1.4, seed)
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.4
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    f.d[band] = (f.d[band] + 0.03 * sk(Xb, Yb, Zb)).astype(np.float32)
    for op, q, k in det:
        f.apply(q, op, k)
    Rp = J["Rp"]
    f.add(Torus(J["pelvis"] + Rp @ (np.array([0, 0.05, 1.75]) * s), Rp @ np.array([0, 0, 1.0]), 2.95 * s, rf(0.22)), k=0.08)  # waistband
    f.add(Torus(hp + (kn - hp) * 0.6, _n(kn - hp), 1.6 * s, rf(0.2)), k=0.06)  # trouser hem
    for j in range(3):  # creases where the empty leg is folded under
        q = stump + Rp @ (np.array([-0.9 + 0.9 * j, -1.0, 0.2]) * s)
        f.sub(Cone(q, q + Rp @ (np.array([0.15, 0.6, -0.6]) * s), rf(0.12)), k=0.05)
    # ---- hands
    Rh, hs = J["Rh"], J["hs"]
    wr = J[("wrist", -1)]
    up = _n(J[("hand", -1)] - J[("elbow", -1)] + np.array([0, 0, 0.6]))
    palm = np.array([0.15, -1.0, 0.0])
    hc = wr + up * 0.55
    for op, q, k in waving_hand(hc, up, palm, s=0.85):
        f.apply(q, op, k)
    pn = _n(palm - up * (palm @ up))
    p = f.surface_point(hc - pn * 0.3, pn)
    if p is not None:
        f.sub(Sphere(p + pn * 0.05, config.fdm_pick(0.24, 0.3)), k=0.03)  # the hole in his palm
    fb, fd = fist_ops(J[("hand", 1)], (0.1, -0.4, 1.0), (1.0, 0.3, 0.0), s=0.72)
    for op, q, k in fb + fd:
        f.apply(q, op, k)
    # ---- cap: soft and pointed, pulled down over the crown, the tip flopping back to his left
    f.add(Ellipsoid(P((0, 0.4, 0.95)), np.array([2.2, 2.45, 1.75]) * hs, Rh), k=0.2)
    f.add(Torus(P((0, 0.3, 0.45)), Rh @ _n((0, -0.2, 1.0)), 2.1 * hs, rf(0.3 * hs)), k=0.1)  # turned-up edge
    f.add(Tube([P((0, 0.55, 1.7)), P((0.1, 1.1, 3.1)), P((0.5, 2.0, 3.9)), P((1.1, 3.0, 3.5)), P((1.5, 3.5, 2.4))],
               [1.55 * hs, 1.15 * hs, 0.8 * hs, 0.55 * hs, 0.4 * hs]), k=0.35)
    # ---- clay pipe in the left corner of the mouth
    m0 = P((0.5, -2.2, -1.5))
    b0 = P((1.55, -3.35, -2.2))
    f.add(Cone(m0, b0, rf(0.34), rf(0.36)), k=0.05)  # stem
    up_h = Rh @ np.array([0, 0, 1.0])
    f.add(Cone(b0 - up_h * 0.25, b0 + up_h * 1.0, 0.52, 0.66), k=0.08)  # bowl
    f.sub(Sphere(b0 + up_h * 1.12, 0.26), k=0.04)
    # ---- the dust devil: four spiralling ribbons of dust widening up to his waist
    c0 = np.array([0.3, 0.4])
    dn = Noise3(0.9, seed + 4)
    for i in range(4):  # each band a ribbon of overlapping flattened puffs, taller than it is thick
        ph = 2 * math.pi * i / 4 + 0.4
        pts = []
        for t in np.linspace(0.0, 1.0, 24):
            a = ph + t * 2 * math.pi * 1.0
            r = 2.7 + 2.8 * t
            pts.append(np.array([c0[0] + r * math.cos(a), c0[1] + r * math.sin(a), Z(0.3 + (8.6 - 0.8 * (i % 2)) * t)]))
        for j in range(len(pts) - 1):
            t = j / (len(pts) - 2)
            tg = _n(pts[j + 1] - pts[j])
            rad_ = _n(np.array([pts[j][0] - c0[0], pts[j][1] - c0[1], 0.0]))
            M = np.stack([tg, rad_, np.cross(tg, rad_)], 1)
            thick = config.fdm_pick(0.52, 0.6) * (1 - 0.12 * t)
            tall = 1.15 * (1 - t) + 0.5 * t
            ln = np.linalg.norm(pts[j + 1] - pts[j]) * 0.8
            f.add(Displace(Ellipsoid((pts[j] + pts[j + 1]) / 2, (ln, thick, tall), M), lambda X, Y, Z: 0.06 * dn(X, Y, Z), 0.08), k=0.3)
    f.add(Displace(Ellipsoid((c0[0], c0[1], H), (3.6, 3.4, 0.9)), lambda X, Y, Z: 0.15 * dn(X * 1.7, Y * 1.7, Z), 0.2), k=0.6)  # swirl of dust
    f.d -= config.fdm_pick(0.0, 0.12)  # FDM: the whole figure grows 0.12 mm (the child's slender wrists and ankle)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    HEAD_TOP = float(J["crown"][2] - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- corked bottle (the trap) and fallen leaves
    bc = np.array([-6.4, -5.6, H + 0.55])
    bd = _n((0.9, -0.45, 0.0))
    gops = [("add", Cone(bc - bd * 1.6, bc + bd * 0.8, 0.95, 0.95), 0.2),  # body
            ("add", Cone(bc + bd * 0.8, bc + bd * 1.7, 0.95, 0.4), 0.25),  # shoulder
            ("add", Cone(bc + bd * 1.7, bc + bd * 2.7, 0.4, 0.4), 0.05),  # neck
            ("add", Torus(bc + bd * 2.6, bd, 0.42, rf(0.12)), 0.03),  # lip
            ("add", Cone(bc + bd * 2.7, bc + bd * 3.2, 0.33, 0.36), 0.03)]  # cork
    for _ in range(7):
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(6.5, 10.0)
        c = np.array([math.cos(a) * r, math.sin(a) * r, H + 0.15])
        gops += _leaf(c, (rng.uniform(-0.2, 0.2), rng.uniform(-0.2, 0.2), 1.0), ln=0.85, w=0.45)
    ground = field_from_ops(gops, config.vox(0.07), pad=0.5)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the head above the base top (the cap excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/saci.py",
#  "items": [
#   {"id": "detail:saci", "name": "Saci", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 19.0, "preview": "dnd-minis/previews/detail/saci.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["forest", "grassland"],
#     "features": ["bottle", "dust devil", "holes in palms", "one leg", "pipe", "red cap"],
#     "gear": ["pipe", "red cap", "short trousers"],
#     "origin": ["latin american"],
#     "pose": ["hopping on one leg in a whirlwind, hand raised"],
#     "race": ["saci"],
#     "role": ["trickster"]}}
#  ]}
# ///
