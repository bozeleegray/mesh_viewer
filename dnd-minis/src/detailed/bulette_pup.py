"""Bulette Pup, Medium, 25 mm base: a young land shark, half dug out of its burrow and very pleased with the boot it
found, forequarters down and rump up like a dog at play, the boot swinging from its jaws.

Kept distinct from the Bulette (a carapace of worn scutes erupting from a field, seen only to the waist): the whole
pup is on show, with a pup's proportions: a head too big for it, large round eyes, thick short legs, paws it has yet
to grow into, a stub of a tail, and a crest that is still a low, soft sail.

Body: a loft from the croup to the neck (`loft.Loft`, `muscle`). Armor: overlapping bands of plates (`_Plate`) from the
nape to the tail, each plate a rounded, keeled tile proud at its rear edge; between the bands the hide is pebbled.
Head: a blunt bullet snout with a plated brow, nostril slits, a row of peg teeth along each lip.
Paws: three broad digging claws on each foot.

Base: turned earth, the mouth of the burrow behind it with thrown soil, clods and a half-buried bone.

No SRD stat block, so the base carries the name only. The size (Medium) is as listed on aidedd.org for
the 2024 rules; it was not checked against the book.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Local, Noise3, Prim, rot_matrix, smax
from detailed.canine import _n
from detailed.loft import Loft, cord, muscle
from detailed.parts import bone_ops

META = {"name": "Bulette Pup", "diam": 25.0, "size": "M", "height": 17.0, "color": (128, 118, 100)}
TAGS = {"category": "monster", "race": "bulette", "creature_type": "monstrosity", "role": "burrowing predator",
        "weapons": ["bite", "claws"], "gear": ["boot"], "armor": "none",
        "features": ["armour plates", "low dorsal crest", "oversized head", "digging claws", "stolen boot", "burrow"],
        "pose": "play bow, forequarters down, a boot in its jaws"}
HEAD_TOP = None


class _Plate(Prim):
    """A keeled tile at c lying in the plane of (s, a), a pointing to its rear, n outward: half width w, half length l,
    half thickness t, curved over the body with radius rad."""

    def __init__(self, c, s, a, n, w, l, t, rad):
        self.c, self.B, self.w, self.l, self.t, self.rad = np.asarray(c, float), (s, a, n), w, l, t, rad

    def bbox(self):
        e = math.hypot(self.w, self.l) + self.t + 0.4
        return self.c - e, self.c + e

    def __call__(self, X, Y, Z):
        d = [X - self.c[0], Y - self.c[1], Z - self.c[2]]
        x, y, z = (sum(e[i] * d[i] for i in range(3)) for e in self.B)
        z = z + (x * x) / (2 * self.rad)
        edge = ((np.abs(x) / self.w) ** 3 + (np.abs(y) / self.l) ** 3 + 1e-9) ** (1 / 3) - 1
        th = self.t + 0.12 * np.exp(-(x / 0.28) ** 2) - 0.08 * np.clip(-y / self.l, 0, 1)
        return smax(edge * min(self.w, self.l), np.abs(z) - th, 0.14) * 0.9


def _paw(f, wr, c, yaw, s):
    """Broad digging paw, c the middle of the sole, with three heavy claws."""
    a = math.radians(yaw)
    F, S = np.array([math.sin(a), -math.cos(a), 0]), np.array([math.cos(a), math.sin(a), 0])
    up = np.array([0, 0, 1.0])
    f.add(Cone(wr, c + up * 0.75 * s, 1.0 * s, 1.1 * s), k=0.4)
    f.add(Ellipsoid(c + up * 0.55 * s + F * 0.2 * s, (1.4 * s, 1.4 * s, 0.75 * s), rot_matrix(0, 0, yaw)), k=0.35)
    rt, rc = config.fdm_pick(0.2, 0.52), config.fdm_pick(0.44, 0.56)
    for k in (-1, 0, 1):
        d = _n(F + S * 0.34 * k)
        r = c + S * k * 0.85 * s + d * 0.9 * s
        f.add(Ellipsoid(r + up * 0.62 * s, (0.55 * s, 0.75 * s, 0.6 * s), rot_matrix(0, 0, yaw)), k=0.15)
        q = r + d * 0.5 * s + up * 0.62 * s
        f.add(cord([q, q + d * 0.85 * s + up * 0.12 * s, q + d * 1.75 * s - up * 0.42 * s], [rc * s, rc * 0.93 * s, rt]), k=0.06)


def _boot(f, L):
    """A soft leather boot held by the shaft: L is its frame, +z up the shaft and -y toward the toe."""
    fp = config.fdm_pick
    f.add(L.cone((0, 0, 0.4), (0, 0.1, 3.2), 0.95, 1.1), k=0.0)
    f.add(L.ell((0, -0.2, 0.0), (0.95, 1.2, 0.85)), k=0.3)
    f.add(L.ell((0, -1.5, -0.2), (0.85, 1.4, 0.7)), k=0.35)
    f.sub(L.cone((0, 0.12, 2.2), (0, 0.12, 4.0), fp(0.45, 0.35), fp(0.68, 0.45)), k=0.05)
    f.add(L.box((0, -1.1, -0.85), (0.92, 1.75, fp(0.28, 0.46)), 0.2), k=0.04)       # sole
    f.add(L.box((0, 0.65, -1.1), (0.8, 0.55, fp(0.32, 0.5)), 0.1), k=0.04)         # heel
    for z, r in ((2.75, 1.16), (1.2, 1.02)):      # turned-down top, ankle strap
        f.add(cord([L.p((r * math.cos(t), 0.08 + r * math.sin(t), z)) for t in np.linspace(0, 2 * math.pi, 15)], [fp(0.26, 0.4)] * 15), k=0.05)
    f.add(L.box((1.05, -0.3, 1.2), (0.2, 0.36, 0.4), 0.08), k=0.04)       # buckle
    f.sub(L.cone((-1.2, -2.0, -0.55), (1.2, -2.3, -0.55), 0.16), k=0.05)   # the sole coming away


def build(seed=3307):
    global HEAD_TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    fp = config.fdm_pick
    h = config.vox(0.094)
    rng = np.random.default_rng(seed)
    V = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    f = Field((-R_b, -R_b, H - 0.6), (R_b, R_b, H + 19.0), h)
    up = _n(np.array([0, -0.3, 1.0]))
    body = Loft([(*V(0, 8.4, 8.6), 1.7, 1.6, 1.7), (*V(0, 6.6, 9.0), 3.1, 2.7, 2.9), (*V(0, 3.6, 8.8), 3.8, 3.1, 3.4),
                 (*V(0, 0.4, 7.6), 4.0, 3.2, 3.4), (*V(0, -2.6, 6.4), 3.7, 3.1, 3.0), (*V(0, -5.0, 6.2), 3.0, 2.7, 2.6)], up, n=34)
    f.add(body)
    tail = Loft([(*V(0, 7.4, 9.2), 1.7, 1.6, 1.6), (*V(0.4, 9.2, 10.2), 1.15, 1.1, 1.1), (*V(1.0, 10.2, 11.8), 0.75, 0.75, 0.75), (*V(1.3, 10.3, 13.0), 0.42, 0.42, 0.42)], None, n=16)
    f.add(tail, k=0.8)
    # ---- legs: forelegs stretched out in front, hind legs braced under the rump
    fore = {1: (V(2.9, -2.6, 5.2), V(4.6, -1.4, 3.0), V(4.9, -4.0, 1.7), V(5.0, -5.4, 0.35), 14),
            -1: (V(-2.9, -2.4, 5.2), V(-4.7, -0.8, 3.0), V(-5.3, -3.2, 1.7), V(-5.6, -4.5, 0.35), -20)}
    hind = {1: (V(2.5, 5.0, 7.6), V(4.2, 3.2, 5.0), V(4.0, 5.9, 2.9), V(4.2, 5.0, 0.35), 10),
            -1: (V(-2.5, 5.4, 7.6), V(-4.2, 4.2, 5.0), V(-4.0, 7.2, 2.9), V(-4.3, 6.4, 0.35), -14)}
    for sx in (-1, 1):
        sh, el, wr, pa, yaw = fore[sx]
        f.add(muscle(sh + [0, 0.2, 1.2], el, 1.5, 2.0, 0.7), k=0.7)
        f.add(Cone(el, wr, 1.35, 1.15), k=0.4)
        _paw(f, wr, pa, yaw, 1.05)
        hp, st, ho, pa, yaw = hind[sx]
        f.add(muscle(hp + [0, 0.4, 0.9], st, 1.75, 2.5, 0.72), k=0.8)
        f.add(Cone(st, ho, 1.4, 1.0), k=0.45)
        f.add(Cone(ho, pa + [0, 0, 1.1], 1.0, 1.0), k=0.3)
        _paw(f, pa + [0, 0.2, 1.4], pa, yaw, 1.0)
    # ---- the big head, tipped to one side
    K = Local(V(0.5, -7.0, 8.0), rot_matrix(0, 0, 14) @ rot_matrix(4, 0, 0) @ rot_matrix(0, 13, 0), 1.0)
    f.add(K.ell((0, 1.0, 0.3), (3.0, 3.1, 2.7)), k=0.9)
    f.add(K.ell((0, -1.6, 0.35), (2.35, 3.0, 1.75)), k=0.8)       # upper jaw: a blunt bullet
    f.add(K.ell((0, -0.6, -1.75), (2.15, 3.0, 0.95)), k=0.35)     # lower jaw
    # pebbled hide, before the plates go on
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.3
    Q = [np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg)]
    f.d[band] += (fp(0.07, 0.05) * np.abs(Noise3(0.55, seed, n=64)(*Q)) + 0.05 * Noise3(1.5, seed + 1)(*Q)).astype(np.float32)
    # mouth: a gape round the boot, open at the front and sides
    gp = [K.p((sx * 2.5, -0.6, -1.0)) for sx in (-1, 1)]
    for a, b, r in ((K.p((0, -0.8, -1.0)), K.p((0, -5.4, -1.05)), 0.62), (gp[0], K.p((-1.1, -4.6, -1.05)), 0.5), (gp[1], K.p((1.1, -4.6, -1.05)), 0.5)):
        f.sub(Cone(a, b, r * 0.8, r), k=0.12)
    f.sub(K.ell((0, -2.6, -1.0), (2.6, 2.4, 0.55)), k=0.12)
    for sx in (-1, 1):
        for i in range(5):      # peg teeth, upper and lower
            a = 0.35 + 0.31 * i
            x, y = sx * 2.0 * math.cos(a * 0.9), -1.6 - 2.45 * math.sin(a * 0.98)
            f.add(K.cone((x, y, -0.35), (x * 0.98, y, -0.98), fp(0.32, 0.5), fp(0.24, 0.46)), k=0.05)
            if i % 2 == 0:
                f.add(K.cone((x * 0.93, y + 0.35, -1.7), (x * 0.93, y + 0.35, -1.05), fp(0.32, 0.5), fp(0.24, 0.46)), k=0.05)
        # eyes: large, round and wide open under a plated brow
        f.sub(K.ell((sx * 2.05, -1.1, 1.05), (0.85, 1.05, 1.0)), k=0.12)
        f.add(K.sphere((sx * 1.6, -1.1, 1.05), 0.98), k=0.02)
        f.sub(K.sphere((sx * 2.48, -1.5, 1.15), 0.3), k=0.03)
        f.add(cord([K.p(q) for q in ((sx * 1.0, -2.0, 1.75), (sx * 1.75, -1.55, 2.1), (sx * 2.3, -0.5, 1.95), (sx * 2.55, 0.5, 1.3))], [0.3, 0.42, 0.42, 0.3]), k=0.12)
        f.add(cord([K.p(q) for q in ((sx * 1.4, -2.2, 0.45), (sx * 2.15, -1.2, 0.1), (sx * 2.6, -0.1, 0.45))], [0.28, 0.3, 0.28]), k=0.15)
        f.sub(K.ell((sx * 0.62, -4.15, 0.95), (0.18, 0.5, 0.26), rot_matrix(-35, 0, sx * 25)), k=0.05)      # nostril slit
    # ---- plates
    def plate(p, n, back, w, l, rad, lift=0.2):
        n = _n(n)
        a = _n(back - n * float(back @ n))
        a, n = _n(a * math.cos(lift) + n * math.sin(lift)), _n(n * math.cos(lift) - a * math.sin(lift))
        f.add(_Plate(p + n * fp(0.10, 0.14) + a * l * 0.15, np.cross(a, n), a, n, w, l, fp(0.3, 0.42), rad), k=0.06)
    for i, t in enumerate(np.linspace(0.90, 0.09, 10)):     # bands from the nape to the croup
        r = body.at(t)[4]
        m = 9
        for j in range(m):
            ang = (j - (m - 1) / 2) * 27.0 * 1.0
            sx = 1 if ang >= 0 else -1
            p, q = body.surf(t, abs(ang), sx), body.surf(t, abs(ang), sx, 0.5)
            if abs(ang) > 100:
                continue
            plate(p, q - p, -body.at(t)[1], 0.86 * (r[0] / 3.8) + 0.14, 1.0, 2.6, 0.2 + rng.uniform(-0.03, 0.05))
    for t in np.linspace(0.12, 0.72, 4):        # tail
        _c, T, U, S_, r = tail.at(t)
        for a in (-1.3, -0.45, 0.45, 1.3):
            n = U * math.cos(a) + S_ * math.sin(a)
            plate(_c + n * r[0], n, T, 0.62 * (r[0] / 1.2) + 0.2, 0.75, 1.0)
    for x, y, z, w, l in ((0, 2.9, 2.35, 1.1, 0.95), (-1.6, 2.6, 2.0, 0.95, 0.95), (1.6, 2.6, 2.0, 0.95, 0.95), (0, 1.3, 2.9, 1.15, 0.95), (-1.65, 1.1, 2.5, 0.95, 0.95),
                          (1.65, 1.1, 2.5, 0.95, 0.95), (0, -0.4, 2.7, 1.05, 0.95), (0, -2.0, 2.0, 0.95, 0.9), (0, -3.3, 1.55, 0.8, 0.8)):      # skull and snout
        o = K.p((x * 0.4, y * 0.8, 0.0))
        p = f.surface_point(o, K.p((x, y, z)) - o, t_max=4.5)
        if p is not None:
            plate(p, K.R @ np.array([x * 0.45, y * 0.12, 1.0]), K.R @ np.array([0, 1.0, 0]), w, l, 2.2, 0.16)
    for legs, nb in ((fore, 3), (hind, 3)):     # shoulder, thigh and shin plates
        for sx, (a, b, c, _pa, _y) in legs.items():
            for j in range(nb):
                o = a + (b - a) * (0.15 + 0.38 * j)
                n = _n(np.array([sx * 1.0, -0.1, 0.35]))
                p = f.surface_point(o, n, t_max=4.0)
                if p is not None:
                    plate(p, n, b - a, 1.15 - 0.12 * j, 0.95, 1.8, 0.2)
            o, n = b + (c - b) * 0.6, _n(np.array([sx * 0.5, -0.6 if legs is fore else 0.4, 0.8]))
            p = f.surface_point(o, n, t_max=3.0)
            if p is not None:
                plate(p, n, c - b, 0.85, 0.75, 1.3, 0.16)
    # ---- the crest: a low sail of joined, blunt spines behind the head
    ct = np.linspace(0.84, 0.42, 8)
    pp = pt = None
    for i, t in enumerate(ct):
        p, n, T = body.surf(t, 0, 1), body.at(t)[2], body.at(t)[1]
        ht = 1.0 + 1.9 * math.sin(math.pi * (i + 0.8) / 8.6)
        top = p + n * ht - T * ht * 0.45
        f.add(Cone(p - n * 0.4, top, fp(0.46, 0.6), fp(0.34, 0.5)), k=0.22)
        if i:
            f.add(Cone((p + pp) / 2 - n * 0.3, 0.12 * (p + pp) + 0.38 * (top + pt), fp(0.4, 0.55), fp(0.32, 0.5)), k=0.3)
        pp, pt = p, top
    HEAD_TOP = float(K.p((0, 1.0, 3.0))[2] - H)
    # ---- the boot, gripped by its shaft
    B = Local(K.p((-2.3, -3.9, -1.2)), K.R @ np.stack([[0, 1.0, 0], [0, 0, 1.0], [1.0, 0, 0]], 1) @ rot_matrix(0, 6, 0), 1.0)
    _boot(f, B)
    # ---- ground: burrow mouth behind it, thrown soil, clods, a bone
    n1 = Noise3(1.1, seed + 5)
    soil = lambda X, Y, Z: 0.28 * n1(X, Y, Z)  # noqa: E731
    g = Field((-R_b, -R_b, H - 0.6), (R_b, R_b, H + 5.0), h)
    bc = np.array([-0.3, 7.6])
    for i in range(22):
        a = 2 * math.pi * i / 22
        c = V(bc[0] + 3.5 * math.cos(a), bc[1] - 0.6 + 2.6 * math.sin(a), 0.35)
        g.add(Displace(Ellipsoid(c, (1.25, 0.95, 0.85 + 0.35 * (i % 3 == 0)), rot_matrix(0, 0, math.degrees(a) + 90)), soil, 0.3), k=0.4)
    for i in range(30):     # soil thrown out to both sides
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(4.5, 11.2)
        x, y = r * math.cos(a), r * math.sin(a)
        s = rng.uniform(0.35, 0.85)
        g.add(Displace(Box(V(x, y, 0.25), (s * 1.1, s, s * 0.75), 0.15 * s, rot_matrix(*rng.uniform(-35, 35, 2), rng.uniform(0, 180))), soil, 0.3), k=0.12)
    g.sub(Ellipsoid(V(bc[0], bc[1] - 0.5, 0.9), (2.5, 1.7, 1.45)), k=0.3)
    g.apply_ops(bone_ops(V(6.8, -1.6, 0.5), V(9.4, 1.4, 0.7), r=0.42, knob=0.7))
    n = min(f.n[2], g.n[2])
    f.d[:, :, :n] = np.minimum(f.d[:, :, :n], g.d[:, :, :n])
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, (H - 0.55) - Z).astype(np.float32)
    rad = np.sqrt(X ** 2 + Y ** 2)
    f.d = np.maximum(f.d, np.where(Z < H + 0.4, rad - (R_top - 0.2), rad - (R_b - 0.1))).astype(np.float32)
    f.d -= fp(0.02, 0.05)
    f.fill_voids()
    base, _ = textured_base(D, "earth", seed=seed)
    parts = (base + f.to_manifold()).decompose()
    if len(parts) > 1:
        print("pieces", [(round(p.volume(), 2), [round(c, 1) for c in p.bounding_box()]) for p in parts])
    return max(parts, key=lambda q: q.volume())


def measure_height(m):
    """Top of the skull above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bulette_pup.py",
#  "items": [
#   {"id": "detail:bulette_pup", "name": "Bulette Pup", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 17.0, "preview": "dnd-minis/previews/detail/bulette_pup.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["desert", "forest", "grassland", "hills", "mountain", "plane-of-earth", "ruins", "urban"],
#     "features": ["armour plates", "burrow", "digging claws", "low dorsal crest", "oversized head", "stolen boot"],
#     "gear": ["boot"],
#     "pose": ["play bow, forequarters down, a boot in its jaws"],
#     "race": ["bulette"],
#     "role": ["burrowing predator"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
