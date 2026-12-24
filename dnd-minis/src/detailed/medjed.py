"""Medjed, Medium, 25 mm base: the obscure god of the Egyptian Book of the Dead (spell 17) "who shoots
with his eyes, yet is unseen". As the papyri draw him, he is a dome, a shroud or shapeless body, with
two great eyes, a knotted belt below them and two human feet showing under the hem. He stands on a
temple floor beside an oil jar.

Built here:
- Body: a tall round dome of cloth, its hem lifted just clear of the ankles, with shallow vertical
  folds on the lower half and a rolled hem.
- Eyes: two large almond eyes with raised rims, round irises, a heavy brow line arching over each and
  a cosmetic line running back from the outer corner.
- Belt: a cord belt round the dome under the eyes, tied in a knot at the front with two hanging ends.
- Feet: two bare human feet (`folk.bare_foot_ops`) and the ankles above them, the left a little ahead.

Base (flagstone): a squat oil jar with a rolled rim and a cord round its neck.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Noise3, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus, bare_foot_ops
from detailed.undead import Tube

META = {"name": "Medjed", "diam": 25.0, "size": "M", "height": 22.0, "color": (214, 206, 186)}
TAGS = {"category": "monster", "race": "medjed", "creature_type": "celestial", "role": "smiter",
        "weapons": ["gaze"], "gear": ["knotted belt", "oil jar"], "armor": "none",
        "features": ["dome body", "shroud", "two eyes", "human feet"], "pose": "standing"}
HEAD_TOP = None
RD, R0, ZC, HZ = 5.2, 5.6, 10.5, 7.2  # dome radius, hem radius, dome centre height above the base top, dome half height


def dome_r(z):
    """Body radius at height z above the base top: a slightly flaring drum below ZC, a half ellipsoid above."""
    if z < ZC:
        return R0 + (RD - R0) * (z / ZC)
    q = (z - ZC) / HZ
    return RD * math.sqrt(max(0.0, 1.0 - q * q))


def surf(a, z):
    """Point on the dome at azimuth a (0 = front, -Y; positive toward its left) and height z, and the outward normal."""
    r = dome_r(z)
    d = np.array([math.sin(a), -math.cos(a), 0.0])
    dz = (R0 - RD) / ZC if z < ZC else (z - ZC) / HZ ** 2 * RD ** 2 / max(r, 0.3)
    return d * r, _n(d + np.array([0, 0, dz]))


def build(seed=1717):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    rf = config.r_feature
    Z = lambda z: H + z  # noqa: E731
    hem = 3.6
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(24.0)), config.vox(0.08))
    f.add(Ellipsoid((0, 0, Z(ZC)), (RD, RD, HZ)), k=0.0)
    f.add(Cone((0, 0, Z(hem - 1.0)), (0, 0, Z(ZC)), R0 + (RD - R0) * (hem - 1.0) / ZC, RD), k=0.3)  # drum
    f.sub(Box((0, 0, Z(hem - 6.0)), np.array([8.0, 8.0, 6.0]), 0.0), k=0.4)  # cut at the hem
    cloth = Noise3(1.5, seed)
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.4
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    f.d[band] = (f.d[band] + 0.05 * cloth(Xb, Yb, Zb)).astype(np.float32)
    # ---- folds and hem
    for j in range(14):
        a = 2 * math.pi * (j + 0.5) / 14
        p0, n0 = surf(a, hem + 0.3)
        p1, n1 = surf(a + 0.05, 7.6)
        f.add(Cone(p0 + np.array([0, 0, Z(hem + 0.3)]), p1 + np.array([0, 0, Z(7.6)]) - n1 * 0.3, 0.55, 0.25), k=0.5)
    f.add(Torus((0, 0, Z(hem + 0.25)), (0, 0, 1.0), dome_r(hem + 0.25) + 0.15, 0.4), k=0.3)
    f.sub(Ellipsoid((0, 0, Z(hem - 0.3)), (dome_r(hem) - 0.9, dome_r(hem) - 0.9, 1.4)), k=0.3)  # hollow under the hem
    # ---- legs and feet
    for sx, y in ((-1, 0.9), (1, -0.7)):
        an = np.array([sx * 1.5, y, Z(1.35)])
        f.add(Cone(an, np.array([sx * 1.4, y + 0.1, Z(hem + 1.6)]), 0.72, 0.85), k=0.3)
        fb, fd = bare_foot_ops(an, (sx * 0.12, -1.0, 0), H - 0.05, s=1.0)
        f.apply_ops(fb)
        for op, q, k in fd:
            f.apply(q, op, k)
    # ---- belt with a knot
    zb = 8.0
    f.add(Torus((0, 0, Z(zb)), (0, 0, 1.0), dome_r(zb) + 0.05, rf(0.38)), k=0.15)
    kc, kn = surf(0.0, zb)
    kc = kc + np.array([0, 0, Z(zb)]) + kn * 0.35
    f.add(Ellipsoid(kc, (0.75, 0.5, 0.6)), k=0.1)  # knot
    for sx in (-1, 1):
        f.add(Ellipsoid(kc + np.array([sx * 0.75, 0.05, 0.05]), (0.55, 0.35, 0.4), rot_matrix(0, sx * 30, 0)), k=0.1)  # loops
        ends = [kc + np.array([sx * 0.2, -0.2, -0.4]), kc + np.array([sx * 0.55, -0.15, -1.8]), kc + np.array([sx * 0.75, 0.3, -3.4])]
        f.add(Tube(ends, [rf(0.34), rf(0.32), rf(0.3)]), k=0.08)
        f.add(Ellipsoid(ends[-1] + np.array([0, 0, -0.25]), (0.4, 0.4, 0.45)), k=0.05)  # frayed end knot
    # ---- eyes
    ze = 12.6
    for sx in (-1, 1):
        a = sx * math.radians(23)
        c, n = surf(a, ze)
        c = c + np.array([0, 0, Z(ze)])
        side = _n(np.cross((0, 0, 1.0), n)) * (-1)  # toward the figure's left
        up = _n(np.cross(side, n))
        M = np.stack([side, n, up], 1)
        f.add(Ellipsoid(c, (2.2, 0.5, 1.15), M), k=0.1)  # raised rim
        f.sub(Ellipsoid(c + n * 0.32, (1.85, 0.4, 0.86), M), k=0.04)  # almond hollow
        f.add(Ellipsoid(c + n * 0.02, (0.82, 0.5, 0.82), M), k=0.04)  # iris
        brow = [c + up * 1.4 - side * 2.0, c + up * 2.0, c + up * 1.5 + side * 2.1]
        f.add(Tube([b - n * 0.15 for b in brow], [rf(0.3), rf(0.34), rf(0.28)]), k=0.12)  # brow line
        outer = c - side * sx * 2.0
        tail = surf(a + sx * math.radians(26), ze - 0.2)
        f.add(Tube([outer - n * 0.1, tail[0] + np.array([0, 0, Z(ze - 0.2)]) - tail[1] * 0.12], [rf(0.26), rf(0.22)]), k=0.08)  # cosmetic line
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    HEAD_TOP = ZC + HZ
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m = max(parts, key=lambda q: q.volume())
    # ---- oil jar
    g = Field((4.0, -10.6, H - 0.7), (10.6, -4.0, Z(5.0)), config.vox(0.08))
    jc = np.array([7.4, -7.0, H])
    g.add(Ellipsoid(jc + np.array([0, 0, 1.7]), (1.9, 1.9, 1.9)), k=0.0)
    g.add(Cone(jc + np.array([0, 0, 3.0]), jc + np.array([0, 0, 3.8]), 0.85, 0.75), k=0.3)
    g.add(Torus(jc + np.array([0, 0, 3.85]), (0, 0, 1.0), 0.85, config.fdm_pick(0.3, 0.45)), k=0.1)  # rolled rim
    mouth = ((3.4, 0.45, 0.5) if not config.FDM else (3.7, 0.3, 0.35))  # FDM: rim wall about 1 mm
    g.sub(Cone(jc + np.array([0, 0, mouth[0]]), jc + np.array([0, 0, 4.6]), mouth[1], mouth[2]), k=0.05)
    g.add(Torus(jc + np.array([0, 0, 3.15]), (0, 0, 1.0), 1.0, rf(0.22)), k=0.05)  # cord
    g.d = np.maximum(g.d, (H - 0.6) - np.broadcast_to(g.grid()[2], g.d.shape)).astype(np.float32)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + g.to_manifold() + m


def measure_height(m):
    """Top of the dome above the base top."""
    return HEAD_TOP
