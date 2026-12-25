"""Kurobozu, Medium, 25 mm base: the black monk of Japanese folklore, a pitch-black figure like a shaven-headed
monk that creeps into houses at night to suck the breath of sleepers and lick their faces with its long tongue.
It leans in over a sleeper on a futon, one hand planted on the bedding, the other spread over them, its robe
turning to smoke behind it.

Detail pass:
- Monk: a figure that reads as a monk. A robe with deep folds, a pleated kesa slung from the left shoulder
  round the back to the right hip, wide hanging sleeves and a string of prayer beads (it was a melted lump with
  tubes for arms).
- Head: a big smooth shaven skull with no eyes, only sunken hollows where they should be, and a wide mouth; the
  tongue uncoils down to the sleeper's face.
- Smoke: the hem breaks up into curling wisps that roll away over the mats.
- Sleeper: a face on a pillow, frowning in sleep, hair in a topknot, one arm flung out over a quilt with folds.
- Base: tatami mats with cloth borders and a woven grain, a paper lantern (andon) and an upset teacup.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix, smax
from detailed.canine import _n
from detailed.folk import Torus
from detailed.gray_ooze import _limb

META = {"name": "Kurobozu", "diam": 25.0, "size": "M", "height": 17.0, "color": (70, 70, 80)}
TAGS = {"category": "monster", "race": "kurobozu", "creature_type": "undead", "role": "breath thief",
        "weapons": [], "gear": ["prayer beads"], "armor": "none",
        "features": ["black monk", "featureless head", "long tongue", "smoke body"],
        "pose": "leaning over a sleeper on a futon, tongue reaching"}
HEAD_TOP = None


class _Robe(Func):
    """Robe draped round a bent axis: at each height the centre and the radii (across, deep) are interpolated from
    rows (z, cx, cy, rx, ry), with folds that deepen toward the hem."""

    def __init__(self, rows, H, seed):
        self.r = np.asarray(rows, float)
        self.H, self.nz = H, Noise3(2.2, seed)
        z, cx, cy, rx, ry = self.r.T
        super().__init__(self._d, (min(cx - rx) - 1.0, min(cy - ry) - 1.0, H + z[0] - 0.3), (max(cx + rx) + 1.0, max(cy + ry) + 1.0, H + z[-1] + 0.3))

    def _d(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        z = Z - self.H
        zr, cx, cy, rx, ry = self.r.T
        x, y = X - np.interp(z, zr, cx), Y - np.interp(z, zr, cy)
        a, b = np.interp(z, zr, rx), np.interp(z, zr, ry)
        th = np.arctan2(x / a, -y / b)
        k0 = np.sqrt((x / a) ** 2 + (y / b) ** 2) + 1e-6
        k1 = np.sqrt((x / a ** 2) ** 2 + (y / b ** 2) ** 2) + 1e-6
        d = k0 * (k0 - 1) / k1
        low = np.clip((zr[-1] - 1.5 - z) / (zr[-1] - 1.5), 0, 1)
        tw = th + 0.12 * np.sin(3 * th + 0.35 * z) + 0.12 * self.nz(X, Y, Z * 0.4)
        fold = (0.5 + 0.5 * np.cos(12 * tw + 0.25 * z)) ** 1.6 * 0.62 + 0.3 * (0.5 + 0.5 * np.cos(7 * tw - 0.2 * z + 1)) ** 2 - 0.3
        return smax((d - fold * low ** 0.7) * 0.72, np.maximum(zr[0] - z, z - zr[-1]), 0.3)


def build(seed=3838):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf, pick = config.r_feature, config.fdm_pick
    TT = 0.55  # top of the mats above the base top
    V = lambda x, y, z: np.array([x, y, H + TT + z], float)  # noqa: E731
    box = ((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 20.0))
    # ================================================= the room: mats, futon, sleeper, lantern
    g = Field(box[0], (R_top, R_top, H + 8.5), config.vox(0.088))

    def mats(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        seam = np.minimum(np.abs(Y - 1.9), np.where(Y > 1.9, np.abs(X + 2.0), 99.0))
        grain = 0.05 * np.sin(2 * math.pi * X / 0.7) * (seam > 1.15)
        edge = pick(0.12, 0.1) * (np.abs(Y - 1.9) < 1.1) * (np.abs(Y - 1.9) > 0.12)  # raised cloth borders
        top = H + TT + grain + edge - 0.28 * np.clip(1 - seam / 0.16, 0, 1)
        return np.maximum(Z - top, np.sqrt(X * X + Y * Y) - (R_top - 0.35)) * 0.8
    g.add(Func(mats, (-R_top, -R_top, H - 0.7), (R_top, R_top, H + TT + 0.4)))
    soft, crease = Noise3(2.0, seed), Noise3(1.3, seed + 1)
    puff = lambda X, Y, Z: 0.12 * soft(X, Y, Z)  # noqa: E731
    g.add(Displace(Box(V(-0.5, -5.2, 0.5), (6.9, 3.1, 0.65), 0.45), puff, 0.15), k=0.05)  # futon
    body = [V(-2.6, -5.4, 1.3), V(-0.6, -5.4, 1.6), V(2.0, -5.4, 1.4), V(4.0, -5.1, 1.75), V(5.5, -5.2, 1.35)]

    def quilt(X, Y, Z):
        w = 1.25 * X + 0.9 * Y * np.sin(0.4 * X) + 2.0 * crease(X * 0.6, Y * 0.6, Z * 0.6)
        return 0.2 * np.sin(w) * np.abs(np.sin(w * 0.5)) + 0.1 * soft(X, Y, Z)
    g.add(Displace(_limb(body, [1.35, 1.55, 1.35, 1.6, 1.1]), quilt, 0.35), k=0.6)  # the body under it
    g.add(Displace(Box(V(1.4, -5.2, 1.1), (5.1, 3.4, 0.62), 0.5), quilt, 0.35), k=0.9)
    g.add(_limb([V(-3.6, -8.6, 1.5), V(-3.7, -7.0, 2.2), V(-3.6, -5.4, 2.75), V(-3.7, -3.8, 2.2), V(-3.6, -2.2, 1.5)], [0.62, 0.68, 0.7, 0.68, 0.62]), k=0.3)  # turned-down edge
    g.add(Displace(Ellipsoid(V(-6.3, -5.4, 1.75), (1.7, 2.7, 0.95)), puff, 0.15), k=0.15)  # pillow
    # the sleeper lies on their back, head toward -x, face up
    hc = V(-6.1, -5.4, 3.25)
    F = np.stack([[0, -1.0, 0], [-1.0, 0, 0], [0, 0, 1.0]], 1)  # columns: across the face, toward the crown, out of the face
    F = rot_matrix(16, 0, 0) @ F  # turned a little to the viewer
    P = lambda x, y, z: hc + F @ np.array([x, y, z], float)  # noqa: E731
    E = lambda c, r: Ellipsoid(P(*c), r, F)  # noqa: E731
    g.add(E((0, 0, 0), (1.3, 1.6, 1.35)), k=0.1)
    g.add(E((0, -0.95, 0.2), (0.9, 0.85, 0.9)), k=0.35)  # jaw
    g.add(E((0, -0.25, 1.4), (0.27, 0.45, 0.36)), k=0.15)  # nose
    g.sub(E((0, -1.05, 1.15), (0.36, 0.26, 0.35)), k=0.06)  # open mouth
    for sx in (-1, 1):
        g.add(E((sx * 0.52, 0.12, 1.1), (0.4, 0.24, 0.24)), k=0.08)  # closed lid
        g.sub(_limb([P(sx * 0.2, 0.02, 1.42), P(sx * 0.52, -0.1, 1.38), P(sx * 0.86, 0.04, 1.15)], [0.11, 0.12, 0.1]), k=0.03) if not config.FDM else None
        g.add(_limb([P(sx * 0.2, 0.38, 1.32), P(sx * 0.6, 0.62, 1.2), P(sx * 0.95, 0.5, 0.95)], [0.24, 0.24, 0.2]), k=0.1)  # worried brow
        g.add(E((sx * 1.3, -0.1, 0.1), (0.25, 0.42, 0.38)), k=0.1)  # ear
    g.add(E((0, 0.75, -0.1), (1.42, 1.15, 1.4)), k=0.12)  # hair
    g.add(_limb([P(0, 1.7, 0.3), P(0, 2.35, 0.5), P(0, 2.2, 1.15)], [0.5, 0.42, 0.45]), k=0.1)  # topknot
    sh = V(-3.7, -7.6, 1.9)  # an arm flung out over the quilt
    g.add(_limb([sh, sh + (1.5, -0.5, 0.35), sh + (3.0, 0.1, 0.45)], [0.72, 0.6, 0.48]), k=0.2)
    hd = sh + (3.4, 0.2, 0.45)
    g.add(Ellipsoid(hd, (0.62, 0.55, 0.36)), k=0.12)
    for j in range(4):
        q = hd + (0.35, -0.42 + 0.29 * j, 0)
        g.add(_limb([q, q + (0.5, 0, 0.12), q + (0.85, 0, -0.15)], [pick(0.27, 0.42), pick(0.25, 0.4), pick(0.24, 0.4)]), k=0.04)
    # ---- andon lantern, teacup
    lc = V(8.0, 1.6, 0)
    y2 = rot_matrix(0, 0, 20)
    L = lambda x, y, z: lc + y2 @ np.array([x, y, z], float)  # noqa: E731
    g.add(Box(L(0, 0, 0.35), (1.55, 1.55, 0.4), 0.12, y2), k=0.05)
    g.add(Box(L(0, 0, 3.0), (1.12, 1.12, 2.6), 0.1, y2), k=0.03)  # paper shade
    pr = pick(0.32, 0.5)
    for sx in (-1, 1):
        for sy in (-1, 1):
            g.add(Box(L(sx * 1.2, sy * 1.2, 3.1), (pr, pr, 3.0), 0.06, y2), k=0.03)
    for z in (1.5, 3.4, 5.4):
        g.add(Box(L(0, 0, z), (1.36, 1.36, pick(0.24, 0.42)), 0.05, y2), k=0.03)
    g.add(Box(L(0, 0, 6.0), (1.5, 1.5, 0.32), 0.1, y2), k=0.04)
    g.add(_limb([L(-1.1, 0, 6.1), L(-0.8, 0, 7.2), L(0.8, 0, 7.2), L(1.1, 0, 6.1)], [pick(0.34, 0.5)] * 4), k=0.06)
    cp = V(3.4, -10.0, 0.62)
    ax = _n(np.array([0.8, 0.45, 0.05]))
    g.add(Cone(cp - ax * 0.5, cp + ax * 0.45, 0.55, 0.75), k=0.03)
    g.sub(Ellipsoid(cp + ax * 1.3, (0.62, 0.62, 0.62)), k=0.05)
    # ================================================= the black monk
    f = Field(*box, config.vox(0.088))
    f.add(_Robe([(0.0, -1.6, 4.6, 4.5, 3.9), (1.5, -1.6, 4.5, 3.9, 3.4), (5.0, -1.7, 4.0, 3.3, 2.9), (8.0, -2.0, 3.2, 3.2, 2.7),
                 (10.5, -2.5, 1.9, 3.3, 2.6), (12.4, -3.0, 0.4, 3.0, 2.4)], H + TT, seed))
    f.add(Ellipsoid(V(-3.0, 0.9, 11.6), (3.5, 2.7, 2.5), rot_matrix(32, 0, 0)), k=1.0)  # bowed shoulders
    f.add(Ellipsoid(V(-3.4, -0.9, 12.0), (2.3, 1.9, 1.9)), k=0.9)
    # smoke: the hem rolls away in wisps
    for a, L_, c, r in ((-28, 3.6, 1.0, 1.2), (14, 4.6, -1.0, 1.35), (50, 4.2, 1.1, 1.4), (88, 4.0, -1.0, 1.4), (124, 4.4, 1.0, 1.35), (160, 4.8, -1.1, 1.3), (196, 4.0, 1.0, 1.15)):
        u = math.radians(a)
        d, s = np.array([math.cos(u), math.sin(u), 0]), np.array([-math.sin(u), math.cos(u), 0]) * c
        b = V(-1.6, 4.2, 1.0) + d * 3.0
        rad = [r * 1.3, r, r * 0.8, r * 0.62, r * 0.5, pick(0.42, 0.55)]
        pts = [b, b + d * L_ * 0.4 + s * 0.5 + (0, 0, -0.3), b + d * L_ * 0.72 + s * 1.5 + (0, 0, 0.3), b + d * L_ * 0.72 + s * 2.4 + (0, 0, 1.4),
               b + d * L_ * 0.42 + s * 2.5 + (0, 0, 2.2), b + d * L_ * 0.28 + s * 1.9 + (0, 0, 1.7)]
        for i, p in enumerate(pts):
            n, room = math.hypot(p[0], p[1]), R_top - 0.75 - rad[i]
            if n > room:
                pts[i] = p * (room / n, room / n, 1)
        f.add(_limb(pts, rad), k=0.5)
    # ---- head
    hc = V(-4.6, -3.0, 13.2)
    M = rot_matrix(24, 6, -10)
    P = lambda x, y, z: hc + M @ np.array([x, y, z], float)  # noqa: E731
    E = lambda c, r: Ellipsoid(P(*c), r, M)  # noqa: E731
    f.add(_limb([V(-3.5, -0.9, 12.4), P(0, 0.8, -0.4)], [1.5, 1.3]), k=0.5)
    f.add(E((0, 0.2, 0.7), (1.95, 2.2, 2.1)), k=0.4)  # shaven skull
    f.add(E((0, -0.9, -0.9), (1.5, 1.35, 1.35)), k=0.7)  # heavy jaw
    for sx in (-1, 1):
        f.sub(E((sx * 0.82, -2.0, 0.55), (0.62, 0.5, 0.5)), k=0.35)  # hollows with nothing in them
        f.add(_limb([P(sx * 0.2, -1.95, 1.0), P(sx * 0.95, -1.75, 1.25), P(sx * 1.65, -0.95, 0.95)], [0.4, 0.45, 0.3]), k=0.35)  # brow
        f.add(E((sx * 1.85, 0.25, 0.1), (0.3, 0.6, 0.85)), k=0.15)  # ear
    f.sub(E((0, -2.15, -1.05), (1.15, 0.85, 0.52)), k=0.12)  # wide mouth
    f.add(_limb([P(-1.25, -1.75, -0.95), P(-0.6, -2.3, -0.5), P(0.6, -2.3, -0.5), P(1.25, -1.75, -0.95)], [pick(0.28, 0.42)] * 4), k=0.1)  # lips
    f.add(_limb([P(-1.25, -1.75, -1.1), P(-0.6, -2.1, -1.65), P(0.6, -2.1, -1.65), P(1.25, -1.75, -1.1)], [pick(0.28, 0.42)] * 4), k=0.1)
    tip = V(-5.4, -6.5, 4.35)  # on the sleeper's cheek
    r = pick(0.62, 0.72)
    tongue = [P(0, -1.2, -1.1), P(0, -2.6, -1.3), P(0.3, -3.5, -2.4), V(-3.7, -6.9, 9.2), V(-4.9, -8.2, 7.6), V(-6.0, -7.8, 6.0), tip]
    f.add(_limb(tongue, [r * 1.35, r * 1.3, r * 1.15, r * 1.05, r, r * 0.95, r]), k=0.12)
    f.add(Ellipsoid(tip, (0.95, 0.8, pick(0.5, 0.6)), rot_matrix(20, -10, 0)), k=0.25)
    # ---- arms: wide sleeves, long hands
    for sx, el, wr, dirn in ((1, V(2.4, -1.6, 8.0), V(1.4, -4.6, 4.7), (-0.1, -0.8, -0.35)), (-1, V(-7.0, -0.4, 7.6), V(-8.6, -2.6, 6.6), (0.35, -0.85, -0.3))):
        s0 = V(-3.0 + sx * 2.7, 0.8, 11.6)
        f.add(_limb([s0, (s0 + el) / 2 + (sx * 0.3, 0, 0.2), el, wr], [1.7, 1.55, 1.35, 1.05]), k=0.7)
        dw = _n(wr - el)
        hang = wr - dw * 0.5
        f.add(_limb([el + (0, 0.3, -0.4), hang + (0, 0.3, -1.6)], [1.1, 0.75]), k=0.6)  # the sleeve's hanging bag
        f.add(_limb([hang, hang + (0, 0.2, -1.7)], [1.0, 0.7]), k=0.4)
        f.add(Torus(wr + dw * 0.1, dw, 0.95, pick(0.35, 0.5)), k=0.2)  # cuff
        d = _n(np.array(dirn))
        side = _n(np.cross(d, (0, 0, 1.0)))
        h0 = wr + dw * 0.9
        f.add(_limb([wr, h0], [0.62, 0.55]), k=0.15)
        f.add(Ellipsoid(h0 + d * 0.4, (0.85, 0.8, 0.5)), k=0.2)
        for j, a in enumerate((-1.5, -0.5, 0.5, 1.5)):
            t = _n(d + side * a * 0.32)
            q = h0 + d * 0.7 + side * a * 0.38
            rr = pick(0.32, 0.5)
            f.add(_limb([q, q + t * 1.2 + (0, 0, 0.45), q + t * 2.2 + (0, 0, -0.1), q + t * 2.6 + (0, 0, -0.75)], [rr * 1.1, rr, rr * 0.95, rf(rr * 0.9)]), k=0.06)
    # ---- kesa, beads
    def skin(origin, d, lift):
        q = f.surface_point(np.asarray(origin, float), d, t_max=7.0)
        return None if q is None else q + _n(np.asarray(d, float)) * lift
    kesa = []
    for u in np.linspace(0, 1, 15):  # from the left shoulder across the back down to the right hip
        a = math.radians(-60 + 215 * u)
        o = V(-2.6 - 0.2 * u, 2.4 + 1.0 * u, 11.2 - 5.2 * u)
        q = skin(o, (math.cos(a), math.sin(a), 0.15 - 0.1 * u), -0.05)
        if q is not None:
            kesa.append(q)
    if len(kesa) > 3:
        for off, rr in ((-1.1, 0.5), (-0.35, 0.55), (0.4, 0.55), (1.15, 0.5)):  # its pleats
            f.add(_limb([q + (0, 0, off) for q in kesa], [rr] * len(kesa), 3), k=0.12)
    beads = [V(-6.4, -1.4, 10.4), V(-5.8, -3.0, 9.0), V(-4.6, -3.4, 8.2), V(-3.0, -3.2, 8.0), V(-1.6, -2.4, 8.6), V(-0.8, -1.2, 10.0)]
    C = _limb(beads, [0.4] * 6, 8)
    pts = [c.a for c in C.segs] + [C.segs[-1].b]
    acc, last = 0.0, None
    f.add(C, k=0.1)
    for a, b in zip(pts[:-1], pts[1:]):
        acc += float(np.linalg.norm(b - a))
        if last is None or acc - last >= 0.98:
            last = acc
            f.add(Sphere(b, pick(0.56, 0.62)), k=0.04)
    HEAD_TOP = float(P(0, 0.2, 2.6)[2] - H)
    m = bevel_base(META["diam"])
    for q in (g, f):
        X, Y, Zg = q.grid()
        q.d = np.maximum(q.d, (H - 0.6) - np.broadcast_to(Zg, q.d.shape)).astype(np.float32)
        q.d = np.maximum(q.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.3)).astype(np.float32)
        q.d[q.d == 0] = 1e-4
        m = m + q.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m = max(parts, key=lambda q: q.volume())
    return m


def measure_height(m):
    """Top of the bowed head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/kurobozu.py",
#  "items": [
#   {"id": "detail:kurobozu", "name": "Kurobozu", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 17.0, "preview": "dnd-minis/previews/detail/kurobozu.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["urban"],
#     "features": ["black monk", "featureless head", "long tongue", "smoke body"],
#     "gear": ["prayer beads"],
#     "origin": ["japanese"],
#     "pose": ["leaning over a sleeper on a futon, tongue reaching"],
#     "race": ["kurobozu"],
#     "role": ["breath thief"]}}
#  ]}
# ///
