"""Siren, Medium, 25 mm base: the bird-bodied, woman-headed singer of Greek myth perched on a wave-worn sea
rock among the bones of drowned sailors, great feathered wings half raised, a small lyre held in one taloned
foot, head lifted in song.

Body: a large bird: a deep, feathered breast, a body tapering to a fanned tail of long feathers, strong
legs with scaly shanks and eagle feet (`gynosphinx.talon_ops`), one gripping the rock and one raised to
hold a lyre. Feathers: rows of overlapping breast and flank feathers as small flattened scales. Wings: the
Gynosphinx's feathered wings (`gynosphinx.feather_wing_ops`) raised half open. Head: the Gynosphinx's
woman's head (`gynosphinx.woman_head_ops`: a composed face, long beaded braids, a jewelled circlet),
lifted and turned, on a feathered neck ruff.

Lyre: a small tortoise-shell lyre with two curved arms, a crossbar and strings.

Base (rocky): a sea rock with barnacles, a wrecked spar and a sailor's skull, surf foam at its foot.

Mythological creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.canine import FlatCone, _n
from detailed.faerie_dragon import _FlatEllipse
from detailed.folk import Torus
from detailed.gynosphinx import feather_wing_ops, talon_ops, woman_head_ops
from detailed.magma_mephit import crust_fn
from detailed.parts import skull_ops

META = {"name": "Siren", "diam": 25.0, "size": "M", "height": 20.0, "color": (176, 160, 140)}
TAGS = {"category": "monster", "race": "siren", "creature_type": "monstrosity", "role": "lure",
        "weapons": ["talons", "song"], "gear": ["lyre", "circlet"], "armor": "none",
        "features": ["feathered wings", "human head", "bird body", "braided hair", "talons"], "pose": "perched, singing"}
HEAD_TOP = None


def build(seed=480):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.075)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    rock = crust_fn(seed, amp=0.22, crack=0.08, cell=1.2)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 24.0), h)
    # sea rock
    rc = np.array([0.4, 1.4, H + 2.6])
    f.add(Displace(Ellipsoid(rc, (5.4, 4.6, 3.4)), rock, 0.3), k=0.0)
    T = rc[2] + 3.0
    for _ in range(9):  # barnacles
        a = rng.uniform(0, 2 * math.pi)
        d = _n(np.array([math.cos(a), math.sin(a), rng.uniform(-0.4, 0.4)]))
        tp = f.surface_point(rc, d, t_max=7.0)
        if tp is not None:
            f.add(Cone(tp, tp + d * 0.45, 0.42, 0.25), k=0.05)
    # bird body perched upright-ish
    br = np.array([0.0, -0.4, T + 4.6])  # breast
    f.add(Ellipsoid(br, (2.4, 2.3, 3.0), rot_matrix(-18, 0, 0)), k=0.3)
    f.add(Ellipsoid(br + np.array([0, 2.0, -0.8]), (2.0, 2.6, 2.0), rot_matrix(30, 0, 0)), k=0.8)  # body
    # fanned tail
    tb = br + np.array([0, 4.0, -2.0])
    for j in range(7):
        a = math.radians(-36 + 12 * j)
        d = _n(np.array([math.sin(a), 1.0, -0.5]))
        f.add(FlatCone(tb, tb + d * 4.2, 0.65, rf(0.34), config.fdm_pick(0.7, 0.8), side=np.cross(d, (0, 0, 1.0)) + np.array([0, 0, 0.001]), rr=0.15), k=0.15)
    # breast and flank feathers
    for _ in range(40):
        d = _n(rng.normal(size=3) + np.array([0, -0.6, 0]))
        tp = f.surface_point(br, d, t_max=5.0)
        if tp is None or tp[2] < T + 2.0:
            continue
        dn = _n(np.array([0, 0, -1.0]) - d * (-d[2]))
        f.add(_FlatEllipse(tp - d * 0.05, dn, np.cross(d, dn), d, 0.55, 0.42, config.fdm_pick(0.3, 0.34)), k=0.03)
    # legs and feet: one gripping the rock, one raised holding the lyre
    for sx, raised in ((-1, False), (1, True)):
        hip = br + np.array([sx * 1.2, 1.0, -2.2])
        if raised:
            ft = np.array([sx * 2.8, -3.4, T + 3.0])
        else:
            ft = np.array([sx * 1.6, -1.0, T + 0.5])
        f.add(Cone(hip, (hip + ft) / 2 + np.array([0, 0.6, 0]), 0.9, 0.55), k=0.3)  # feathered thigh
        f.add(Cone((hip + ft) / 2 + np.array([0, 0.6, 0]), ft, 0.5, 0.42), k=0.15)  # scaly shank
        for op, p, k in talon_ops(ft, (0, -1.0, 0), raised):
            f.apply(p, op, k)
    # lyre in the raised foot
    lc = np.array([2.8, -4.6, T + 4.6])
    f.add(Ellipsoid(lc - np.array([0, 0, 1.0]), (1.0, 0.45, 0.8)), k=0.1)  # tortoise-shell sound box
    for sg in (-1, 1):
        arm = [lc + np.array([sg * 0.6, 0, -0.7]), lc + np.array([sg * 1.1, 0, 0.6]), lc + np.array([sg * 0.7, 0, 1.8])]
        f.add(Cone(arm[0], arm[1], 0.3, 0.28), k=0.05)
        f.add(Cone(arm[1], arm[2], 0.28, 0.26), k=0.05)
    f.add(Cone(lc + np.array([-0.8, 0, 1.8]), lc + np.array([0.8, 0, 1.8]), 0.26, 0.26), k=0.05)  # crossbar
    for x in (-0.3, 0.0, 0.3):
        f.add(Cone(lc + np.array([x, 0, -0.4]), lc + np.array([x, 0, 1.7]), rf(0.3), rf(0.3)), k=0.01)  # strings
    # wings, half raised
    for sx in (-1, 1):
        sh = br + np.array([sx * 1.5, 0.8, 1.6])
        for op, p, k in feather_wing_ops(sx, sh):  # thickened a little for printing at this scale
            f.apply(Displace(p, lambda X, Y, Z: np.full(np.broadcast(X, Y, Z).shape, -0.14, np.float32), 0.16) if op == "add" else p, op, k)
    # neck ruff and the woman's head, lifted in song
    nk = br + np.array([0, -0.8, 2.6])
    f.add(Cone(br + np.array([0, -0.6, 1.4]), nk + np.array([0, 0, 0.8]), 1.4, 0.75), k=0.4)
    for j in range(10):
        a = 2 * math.pi * j / 10
        d = np.array([math.cos(a), math.sin(a), -0.3])
        q = nk + d * 0.95
        f.add(Cone(q, q + _n(d) * 0.9 + np.array([0, 0, -0.5]), 0.4, rf(0.22)), k=0.1)  # ruff
    hc = nk + np.array([0, -0.4, 2.0])
    Rh = rot_matrix(-22, 0, -14)
    for op, p, k in woman_head_ops(hc, Rh):
        f.apply(p, op, k)
    f.sub(Ellipsoid(hc + Rh @ np.array([0, -1.6, -0.75]), (0.22, 0.14, 0.14), Rh), k=0.03)  # mouth open in song
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(hc[2] + 1.6 - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m_fig = max(parts, key=lambda q: q.volume())
    # wrecked spar, sailor's skull, surf foam
    gops = []
    gops.append(("add", Cone(np.array([-9.6, -3.0, H + 0.6]), np.array([-3.0, -8.4, H + 0.8]), 0.8, 0.7), 0.1))  # spar
    gops.append(("add", Torus(np.array([-6.4, -5.7, H + 0.7]), _n(np.array([1.0, -0.8, 0])), 0.95, rf(0.3)), 0.03))  # rope wrap
    gops += skull_ops(np.array([6.6, -6.4, H + 1.0]), yaw=30.0, pitch=-10.0, scale=0.6)
    foam = Noise3(0.6, seed + 3)
    for c in ((-7.0, 5.6), (7.2, 4.8), (2.0, 9.0)):
        gops.append(("add", Displace(Ellipsoid((c[0], c[1], H + 0.2), (2.6, 1.4, 0.6)), lambda X, Y, Z: 0.15 * foam(X, Y, Z), 0.2), 0.3))
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the head above the base top (wings excluded)."""
    return HEAD_TOP
