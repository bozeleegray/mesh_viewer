"""Bennu, Medium, 25 mm base: the sun bird of Egyptian myth, linked with Ra, creation and rebirth, drawn
in New Kingdom art as a great grey heron with a long beak and a crest of two feathers. It stands on
the benben stone, the first mound of creation, with a sun disc on its head.

Built here:
- Body: a heron standing upright on long, thin legs, its body tilted up toward the breast, a long
  neck bent in an S, a small head with a long, dagger-shaped beak, eyes, and a short tail.
- Wings: folded along the flanks, the primaries crossing over the tail; a fall of plumes hangs from
  the breast.
- Crest: two long, thin feathers trailing back from the nape.
- Sun disc: an upright disc resting on the crown of the head.
- Feet: three long toes forward and one back, spread on the stone.

Base (flagstone): the benben stone, a squat stepped-back pyramid frustum of rough stone.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.magma_mephit import crust_fn
from detailed.undead import Tube

META = {"name": "Bennu", "diam": 25.0, "size": "M", "height": 22.0, "color": (150, 156, 160)}
TAGS = {"category": "monster", "race": "bennu", "creature_type": "celestial", "role": "sun bird",
        "weapons": ["beak"], "gear": ["sun disc", "benben stone"], "armor": "none",
        "features": ["heron", "long beak", "two-feathered crest", "folded wings", "long legs"], "pose": "standing on the benben stone"}
HEAD_TOP = None
Y0, W0, W1, HT = 1.2, 4.6, 1.7, 4.2  # benben: centre y, half width at foot and top, height


def frustum(H):
    b = (W0 - W1) / HT
    k = math.sqrt(1 + b * b)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        w = W0 - b * (Z - H)
        return np.maximum.reduce([(np.abs(X) - w) / k, (np.abs(Y - Y0) - w) / k, Z - (H + HT), (H - 0.6) - Z])
    return Func(fn, (-W0 - 0.5, Y0 - W0 - 0.5, H - 0.7), (W0 + 0.5, Y0 + W0 + 0.5, H + HT + 0.5))


def build(seed=8383):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    rf = config.r_feature
    B = H + HT
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, B + 19.0), config.vox(0.07))
    f.add(Displace(frustum(H), crust_fn(seed, amp=0.12, crack=0.06, cell=1.0), 0.2), k=0.0)
    # ---- legs and feet
    Rb = rot_matrix(-35, 0, 0)
    bc = np.array([0, 1.8, B + 7.0])
    for sx in (-1, 1):
        ft, ak, kn = np.array([sx * 0.75, 1.5, B + 0.25]), np.array([sx * 0.7, 1.9, B + 3.4]), np.array([sx * 0.65, 1.6, B + 5.6])
        f.add(Tube([ft, ak], [config.r_haft(0.26), config.r_haft(0.28)]), k=0.05)  # tarsus
        f.add(Tube([ak, kn], [config.r_haft(0.3), 0.55]), k=0.1)  # tibia
        f.add(Sphere(ak, config.r_haft(0.33)), k=0.05)
        for a in (-35, 0, 35):
            d = rot_matrix(0, 0, a) @ np.array([sx * 0.1, -1.0, 0])
            f.add(Cone(ft, ft + d * 1.9 + np.array([0, 0, -0.1]), config.r_haft(0.22), config.r_haft(0.16)), k=0.05)  # front toes
        f.add(Cone(ft, ft + np.array([0, 1.1, -0.1]), config.r_haft(0.2), config.r_haft(0.16)), k=0.05)  # hind toe
    # ---- body, wings, tail
    E = lambda q, r: Ellipsoid(bc + Rb @ np.asarray(q, float), r, Rb)  # noqa: E731
    f.add(E((0, 0, 0), (1.75, 3.6, 1.9)), k=0.3)
    f.add(E((0, -2.4, 0.3), (1.45, 1.6, 1.5)), k=0.6)  # breast
    for sx in (-1, 1):
        f.add(E((sx * 1.3, 0.6, 0.45), (0.55, 3.4, 1.55)), k=0.3)  # folded wing
        for j in range(4):
            a = bc + Rb @ np.array([sx * (1.1 - 0.12 * j), 2.6, 0.9 - 0.35 * j])
            f.add(Cone(a, a + Rb @ np.array([-sx * 0.35, 3.0 + 0.2 * j, -0.2]), 0.42, rf(0.18)), k=0.08)  # primaries
        for j in range(3):  # covert rows on the folded wing
            q = bc + Rb @ np.array([sx * 1.82, -1.2 + 1.0 * j, 0.9 - 0.25 * j])
            f.sub(Cone(q, q + Rb @ np.array([0, 0.2, -1.6]), 0.07), k=0.04)
    f.add(E((0, 4.4, -0.3), (0.9, 1.5, 0.35)), k=0.3)  # tail
    for j in range(5):  # breast plumes
        x = -0.6 + 0.3 * j
        a = bc + Rb @ np.array([x, -3.2, -0.2])
        f.add(Cone(a, a + np.array([x * 0.3, -0.25, -2.0]), 0.3, rf(0.14)), k=0.1)
    # ---- neck and head
    neck = [bc + Rb @ np.array([0, -2.8, 1.2]), np.array([0, -1.4, B + 10.3]), np.array([0, -0.6, B + 12.1]),
            np.array([0, -0.9, B + 13.7]), np.array([0, -1.6, B + 14.6])]
    f.add(Tube(neck, [0.95, 0.72, 0.6, 0.55, 0.55]), k=0.35)
    hc = np.array([0, -1.9, B + 14.9])
    f.add(Ellipsoid(hc, (0.6, 0.95, 0.62)), k=0.3)
    bk0, bk1 = hc + np.array([0, -0.7, -0.05]), hc + np.array([0, -4.0, -0.55])
    f.add(Cone(bk0, bk1, config.fdm_pick(0.34, 0.55), rf(0.12)), k=0.15)  # dagger beak
    if not config.FDM:  # bill line (0.09 mm; on FDM it only hollows the beak)
        f.sub(Cone(bk0 + np.array([0, -0.4, -0.12]), bk1 + np.array([0, 0.5, 0.03]), 0.045), k=0.02)
    noise = Noise3(1.2, seed)
    X, Y, Zg = f.grid()
    for sx in (-1, 1):
        f.add(Sphere(hc + np.array([sx * 0.5, -0.4, 0.15]), 0.17), k=0.03)  # eye
        crest = [hc + np.array([sx * 0.15, 0.6, 0.35]), hc + np.array([sx * 0.25, 1.9, 0.35]), hc + np.array([sx * 0.35, 3.2, -0.2])]
        f.add(Tube(crest, [rf(0.24), rf(0.2), rf(0.16)]), k=0.06)  # two-feathered crest
    # ---- sun disc on the head
    f.add(Ellipsoid(hc + np.array([0, 0.15, 1.55]), (1.3, config.fdm_pick(0.3, 0.5), 1.3)), k=0.1)
    band = np.abs(f.d) < 0.3
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    f.d[band] = (f.d[band] + 0.025 * noise(Xb, Yb, Zb)).astype(np.float32)
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    HEAD_TOP = float(hc[2] + 0.62 - H)
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m = max(parts, key=lambda q: q.volume())
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + m


def measure_height(m):
    """Top of the head above the base top (sun disc excluded)."""
    return HEAD_TOP
