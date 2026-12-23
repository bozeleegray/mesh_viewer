"""Firebird, Medium, 25 mm base: the radiant fire-plumed bird of Slavic folklore, whose feathers glow like
flame and who steals the golden apples from the tsar's orchard. It perches on a branch of the golden
-apple tree with its wings half raised. Its crest of flame plumes stands up, and its long tail of
flame-tipped feathers cascades in arcs down to the ground.

Built from primitives plus the Gynosphinx's feathered wing kit (`gynosphinx.feather_wing_ops`, thickened
for this scale, as on the Siren):
- Body: a plump, peacock-like body and arched neck with a scale-feather texture.
- Head: a small head with a hooked golden beak, bright eyes, and a crest of three tall plumes each
  tipped with a licking flame (`flameskull.lick`).
- Tail: five long tail plumes sweeping back and down in arcs to the ground, each widening into an
  eye-spotted fan tip licked by flames.
- Feet: talons gripping the branch.

Base (earth): the trunk of the golden-apple tree rising at the edge, its branch with leaves and three
golden apples, and a fallen apple and feather on the ground.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.flameskull import lick
from detailed.folk import Torus
from detailed.gynosphinx import feather_wing_ops
from detailed.magma_mephit import crust_fn
from detailed.undead import Tube

META = {"name": "Firebird", "diam": 25.0, "size": "M", "height": 20.0, "color": (214, 120, 52)}
TAGS = {"category": "monster", "race": "firebird", "creature_type": "celestial", "role": "omen",
        "weapons": ["talons", "fire"], "gear": ["golden apples"], "armor": "none",
        "features": ["flame plumes", "feathered wings", "long tail", "crest", "golden apples"],
        "pose": "perched on a branch, wings half raised"}
HEAD_TOP = None


def build(seed=1902):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.075)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    Z = lambda z: H + z  # noqa: E731
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(24.0)), h)
    BRz = Z(8.0)
    # ---- tree trunk at the edge and its branch (part of the field)
    bn = crust_fn(seed + 2, amp=0.18, crack=0.08, cell=0.9)
    trunk = [np.array([8.6, 6.0, H - 0.4]), np.array([8.0, 5.0, Z(4.0)]), np.array([7.0, 3.6, BRz - 0.2])]
    f.add(Displace(Tube(trunk, [1.8, 1.5, 1.2]), bn, 0.2), k=0.3)
    branch = [trunk[-1], np.array([3.0, 1.6, BRz - 0.4]), np.array([-2.0, 0.6, BRz - 0.6]), np.array([-6.4, -0.6, BRz + 0.6])]
    f.add(Displace(Tube(branch, [1.0, 0.8, 0.7, 0.5]), bn, 0.15), k=0.3)
    for j, t in enumerate((0.2, 0.55, 0.9)):
        q = branch[1] + (branch[3] - branch[1]) * t
        stem = q + np.array([0.2, -0.4, -1.4])
        f.add(Cone(q, stem, rf(0.24), rf(0.22)), k=0.02)
        f.add(Sphere(stem + np.array([0, 0, -0.7]), 0.85), k=0.05)  # golden apples
        f.add(Ellipsoid(q + np.array([0.6, 0.4, 0.4]), (0.9, 0.5, 0.2), rot_matrix(20, 0, 30 * j)), k=0.03)  # leaves
    # ---- body perched over the branch centre
    bc = np.array([0.0, 1.0, BRz + 2.0])
    f.add(Ellipsoid(bc, (1.7, 2.4, 1.8), rot_matrix(-25, 0, 0)), k=0.0)
    nk = [bc + np.array([0, -1.4, 0.8]), bc + np.array([0, -2.0, 2.8]), bc + np.array([0, -1.6, 4.6])]
    f.add(Tube(nk, [1.1, 0.8, 0.7]), k=0.4)
    hc = nk[-1] + np.array([0, -0.4, 0.6])
    f.add(Ellipsoid(hc, (0.75, 0.9, 0.75)), k=0.3)
    f.add(Cone(hc + np.array([0, -0.7, -0.1]), hc + np.array([0, -1.6, -0.5]), 0.36, rf(0.18)), k=0.08)  # hooked beak
    for sx in (-1, 1):
        f.add(Sphere(hc + np.array([sx * 0.55, -0.35, 0.2]), rf(0.24)), k=0.02)  # eyes
    # scale-feather texture on body and neck
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.35
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    v = Zb * 2.2
    row = np.floor(v)
    u = Xb * 2.2 + 0.5 * (row % 2)
    sd = np.clip(np.sqrt((u - np.floor(u) - 0.5) ** 2 + (v - row - 0.3) ** 2), 0, 0.6)
    near = (np.abs(Xb) < 2.0) & (np.abs(Yb - 0.0) < 3.6) & (Zb > BRz + 0.4)
    f.d[band] = (f.d[band] + np.where(near, 0.12 * sd ** 2 * 2.5, 0.0)).astype(np.float32)
    # feet gripping the branch
    for sx in (-1, 1):
        k0 = bc + np.array([sx * 0.7, 0.2, -1.4])
        ft = np.array([sx * 0.7, 0.9, BRz + 0.2])
        f.add(Cone(k0, ft, 0.32, 0.26), k=0.1)
        for a in (-30, 0, 30):
            d = rot_matrix(0, 0, a) @ np.array([0, -1.0, 0])
            f.add(Tube([ft, ft + d * 0.6 + np.array([0, 0, -0.3]), ft + d * 0.7 + np.array([0, 0, -0.9])], [0.24, rf(0.22), rf(0.18)]), k=0.03)
    # wings half raised (thickened)
    for sx in (-1, 1):
        sh = bc + np.array([sx * 1.3, -0.6, 1.0])
        for op, p, k in feather_wing_ops(sx, sh):
            f.apply(Displace(p, lambda X, Y, Z: np.full(np.broadcast(X, Y, Z).shape, -0.14, np.float32), 0.16) if op == "add" else p, op, k)
    # crest plumes with flame tips
    fops = []
    for j, a in enumerate((-20, 0, 20)):
        r0 = hc + np.array([0, 0.2, 0.6])
        d = _n(np.array([math.sin(math.radians(a)), 0.5, 1.0]))
        tip = r0 + d * 2.0
        f.add(Cone(r0, tip, 0.26, rf(0.22)), k=0.05)
        lick(fops, tip, d, 1.2, rf(0.4), rng, curl=(0, 1.0, 0.3), fork=False, n=6)
    # long tail plumes sweeping back and down to the ground, fan tips with eye-spots and flames
    tail0 = bc + np.array([0, 2.0, -0.6])
    for j, a in enumerate((-36, -18, 0, 18, 36)):
        ang = math.radians(a)
        d = np.array([math.sin(ang), math.cos(ang), 0])
        end = tail0 + d * (8.0 - abs(a) * 0.05) + np.array([0, 0, 0])
        end[2] = H + 0.4
        p1 = tail0 + d * 2.6 + np.array([0, 0, 1.6])
        p2 = tail0 + d * 5.4 + np.array([0, 0, 0.4])
        pts = [tail0, p1, p2, end + np.array([0, 0, 0.6]), end]
        f.add(Tube(pts, [0.5, 0.5, 0.45, 0.42, 0.42]), k=0.15)
        for t in np.linspace(0.15, 0.85, 6):  # feather vane along the plume
            seg = int(t * 3)
            q = pts[seg] + (pts[seg + 1] - pts[seg]) * (t * 3 - seg)
            ax = _n(pts[seg + 1] - pts[seg])
            Rv = np.stack([_n(np.cross(ax, (0, 0, 1.0))), ax, _n(np.cross(_n(np.cross(ax, (0, 0, 1.0))), ax))], 1)
            f.add(Ellipsoid(q, (0.75, 0.9, 0.3), Rv), k=0.1)
        tipc = end + np.array([0, 0, 0.6]) + d * 0.4
        f.add(Ellipsoid(tipc, (0.9, 1.1, 0.55), rot_matrix(0, 0, -a)), k=0.1)  # fan tip
        f.add(Torus(tipc + np.array([0, 0, 0.5]), (0, 0, 1.0), 0.45, rf(0.14)), k=0.02)  # eye-spot
        lick(fops, tipc + d * 0.6, d + np.array([0, 0, 0.8]), 1.6, rf(0.45), rng, curl=(0, 0.5, 1.0), fork=j % 2 == 0, n=6)
    for op, p, k in fops:
        f.apply(p, op, k)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(hc[2] + 0.75 - H)
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m = max(parts, key=lambda q: q.volume())
    gops = [("add", Sphere(np.array([-5.0, -6.0, H + 0.7]), 0.85), 0.1),
            ("add", Ellipsoid(np.array([3.4, -8.0, H + 0.2]), (0.5, 1.6, 0.2), rot_matrix(0, 0, 30)), 0.05)]  # fallen apple, feather
    gf = field_from_ops(gops, config.vox(0.075), pad=0.6)
    Xg, Yg, Zg2 = gf.grid()
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(Zg2, gf.d.shape)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + gf.to_manifold() + m


def measure_height(m):
    """Top of the head above the base top (crest excluded)."""
    return HEAD_TOP
