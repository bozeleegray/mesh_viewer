"""Grick, Medium, 25 mm base: a stone-skinned cave worm rearing out of its coil over the gear of its last
victim, four thorned tentacles spread like a grasping claw round a gaping, hooked beak.

Detail pass:
- Body: one seamless rubbery tube (`Worm`). The tail tip lies at the front right; the coil runs round the right
  flank, across the back and down the left, turns in to the middle and rises in a cocked S. Annuli waver round
  the body with breathing spacing, fading on a flattened crawling sole; stony plates sit sunk in the skin in a
  double row down the back, with smaller ones on the flanks.
- Head: a rolled collar fold, an eyeless head under lapped stony plates (grooved on resin), thick lips round a
  round mouth, and a two-part hooked beak gaping out of it.
- Tentacles: four, set in an X, each one tapering tube with a muscular swelling that curls out, forward and in;
  hooked thorns raked back down the inner face, three spines on the back and a barbed hook tip.
- Base (rocky): a stalagmite inside the coil, a dropped shortsword, a dented open helm, two bones and pebbles.

Engraved HP 27 (SRD 5.1 Grick).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Func, Local, Noise3, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.magma_mephit import crust_fn
from detailed.parts import bone_ops
from detailed.swarm_of_bats import stalagmite
from detailed.undead import Tube, spline

META = {"name": "Grick", "diam": 25.0, "size": "M", "height": 18.0, "color": (110, 112, 96)}
TAGS = {"category": "monster", "race": "grick", "creature_type": "monstrosity", "role": "ambusher",
        "weapons": ["tentacles", "beak"], "gear": ["shortsword", "helm"], "armor": "none",
        "features": ["worm body", "tentacles", "beak", "segments", "stony plates", "stalagmite", "bones"],
        "pose": "reared out of its coil, tentacles spread to strike"}
HEAD_TOP = None

# centreline (x, y, height above the floor, radius), tail tip to the back of the head
PATH = [(-3.6, -6.3, 0.45, 0.55), (-6.3, -4.0, 0.8, 0.95), (-7.3, 0.4, 1.05, 1.3), (-5.2, 5.2, 1.3, 1.6),
        (0.0, 7.4, 1.5, 1.85), (5.2, 5.6, 1.65, 2.0), (7.2, 1.0, 1.75, 2.1), (5.2, -3.1, 2.0, 2.15),
        (1.8, -2.9, 4.1, 2.15), (0.3, 0.2, 7.6, 2.05), (0.0, 1.9, 11.2, 1.95), (0.0, 0.6, 14.6, 1.9),
        (0.0, -2.2, 15.9, 1.95)]


class Worm(Func):
    """Seamless tube along a dense centreline. The nearest centreline point is found by power distance
    (d^2 - r^2, as a fourth KD-tree coordinate), so touching coils of different thickness meet cleanly."""

    def __init__(self, Q, r, dorsal, spacing, seed, relief=1.0, reach=1.0):
        self.Q, self.r, self.dorsal, self.relief, self.reach = Q, r, dorsal, relief, reach
        self.rmax = float(r.max())
        self.tree = cKDTree(np.c_[Q, np.sqrt(np.maximum(self.rmax ** 2 - r ** 2, 0.0))])
        ds = np.r_[0.0, np.linalg.norm(np.diff(Q, axis=0), axis=1)]
        self.phase = np.cumsum(ds / spacing)
        self.warp, self.skin = Noise3(1.7, seed), crust_fn(seed + 1, amp=0.1, crack=0.07, cell=0.8)
        super().__init__(self._d, (Q - r[:, None]).min(0) - 0.3, (Q + r[:, None]).max(0) + 0.3)

    def _d(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        P = np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1)
        dist, i = self.tree.query(np.c_[P, np.zeros(len(P))], distance_upper_bound=self.rmax + self.reach, workers=-1)
        out = np.full(len(P), self.reach, np.float64)
        ok = np.isfinite(dist)
        P, i = P[ok], i[ok]
        v = P - self.Q[i]
        rad = np.linalg.norm(v, axis=1) + 1e-9
        d = rad - self.r[i]
        near = np.abs(d) < 0.6
        p, j = P[near], i[near]
        cosv = np.einsum("ij,ij->i", v[near], self.dorsal[j]) / rad[near]
        ph = self.phase[j] + 0.2 * self.warp(p[:, 0], p[:, 1], p[:, 2])
        x = np.abs(2.0 * (ph % 1.0) - 1.0)  # 0 in the middle of an annulus, 1 in the groove
        groove = np.clip((x - 0.45) / 0.55, 0, 1) ** 2
        sole = 1.0 - 0.75 * np.clip((-cosv - 0.45) / 0.4, 0, 1)
        size = np.clip(self.r[j] / 1.9, 0.4, 1.0)
        d[near] += self.relief * size * (0.32 * groove * sole - 0.08) + 0.7 * self.skin(p[:, 0], p[:, 1], p[:, 2])
        out[ok] = d
        return out.reshape(X.shape)


def worm_line(H):
    """Dense centreline, radii, dorsal vectors and tangents."""
    pts = np.array(spline([np.array(p) for p in PATH], 160))
    Q, r = pts[:, :3] + (0, 0, H), pts[:, 3]
    T = np.gradient(Q, axis=0)
    T /= np.linalg.norm(T, axis=1, keepdims=True)
    up = np.clip((Q[:, 2] - H - 2.2) / 3.5, 0, 1)[:, None]  # on the floor the back is up, on the neck it is behind
    hint = (1 - up) * np.array([0, 0, 1.0]) + up * np.array([0, 0.8, 0.6])
    dor = hint - T * np.einsum("ij,ij->i", hint, T)[:, None]
    dor /= np.linalg.norm(dor, axis=1, keepdims=True)
    return Q, r, dor, T


def plate_ops(worm, T, seed):
    """Flattened stony plates sunk in the skin: a double row on the back, one per annulus, and smaller flank ones."""
    rng = np.random.default_rng(seed)
    rock = crust_fn(seed, amp=0.14, crack=0.05, cell=0.6)
    ops = []
    for m in range(4, int(worm.phase[-1]) - 1):
        i = int(np.searchsorted(worm.phase, m + 0.5))
        r, d, t = worm.r[i], worm.dorsal[i], T[i]
        s = np.cross(t, d)
        rows = [(-21, 0.36), (21, 0.36)] + ([(-62, 0.22), (62, 0.22)] if m % 2 else [])
        for a, q in rows:
            a = math.radians(a + rng.uniform(-4, 4))
            n = d * math.cos(a) + s * math.sin(a)
            w = max(q * r * rng.uniform(0.85, 1.12), 0.3)
            R = np.stack([np.cross(n, t), t, n], 1)
            c = worm.Q[i] + n * (r - 0.02) + t * rng.uniform(-0.1, 0.1)
            ops.append(("add", Displace(Ellipsoid(c, (w * 0.85, w * 1.0, 0.24 + 0.4 * w), R), rock, 0.12), 0.05))
    return ops


def tentacle_ops(L, a, seed, k_reach=1.0):
    """One tentacle in the head frame L (x side, y forward, z up); a: its angle round the mouth (deg)."""
    rf, rng = config.r_feature, np.random.default_rng(seed)
    a = math.radians(a)
    out, tan = np.array([math.cos(a), 0, math.sin(a)]), np.array([-math.sin(a), 0, math.cos(a)])
    fw = np.array([0, 1.0, 0])
    tw = rng.uniform(-0.7, 0.7)
    c = [(1.3, 0.7, 0), (3.1, 0.9, 0), (5.1, 1.7, 0.4), (6.5, 3.4, 0.9), (6.5, 5.3, 1.2), (5.2, 6.5, 1.0), (3.9, 6.1, 0.6)]
    Q = [L.p((o * k_reach) * out + y * fw + tw * z * tan) for o, y, z in c]
    Q = np.array(spline(Q, 80))
    u = np.linspace(0, 1, len(Q))
    r = 0.95 * (1 - u) ** 0.9 + 0.32 * u + 0.12 * np.exp(-((u - 0.34) / 0.12) ** 2)
    r = np.maximum(r, rf(0.34))
    T = np.gradient(Q, axis=0)
    T /= np.linalg.norm(T, axis=1, keepdims=True)
    side = L.R @ tan
    inner = np.cross(side, T)
    inner *= np.sign(np.einsum("ij,j->i", inner, L.R @ (fw * 0.8 - out)))[:, None][len(Q) // 3]
    ops = [("add", Worm(Q, r, -inner, 0.3 + 0.35 * r, seed, relief=0.9), 0.4)]  # wrinkled, smooth on the grasping face
    for i in range(100, len(Q) - 60, config.fdm_pick(52, 75)):  # thorns, hooked back towards the mouth
        n, t = inner[i], T[i]
        ln = 1.45 * (1 - 0.35 * u[i])
        p = Q[i] + n * r[i] * 0.55
        ops.append(("add", Tube([p, p + n * (0.4 + ln * 0.45), p + n * (0.35 + ln * 0.95) - t * ln * 0.55],
                                [rf(0.5), rf(0.34), rf(0.2)]), 0.06))
    q = config.fdm_pick(1.0, 0.75)  # stubbier spines, not long pegs, at the FDM minimum
    for i in (150, 235, 320):  # spines on the back
        n, t = -inner[i], T[i]
        p = Q[i] + n * r[i] * 0.55
        ops.append(("add", Tube([p, p + (n * 0.8 - t * 0.15) * q, p + (n * 1.35 - t * 0.75) * q], [rf(0.55), rf(0.4), rf(0.2)]), 0.08))
    n, t = -inner[-1], T[-1]  # barb behind the hook tip
    ops.append(("add", Cone(Q[-25], Q[-25] + n * 1.0 - t * 0.7, rf(0.36), rf(0.2)), 0.08))
    return ops


def head_ops(L, seed):
    """Head in the frame L: local +Y forward, +Z up, origin at the skull centre."""
    rf, fdm = config.r_feature, config.FDM
    rock = crust_fn(seed, amp=0.12, crack=0.07, cell=0.8)
    lipn = Noise3(0.9, seed + 3)
    E = lambda q, e, R=None: L.ell(q, e, R)  # noqa: E731
    fwd = L.R[:, 1]
    ops = [("add", Displace(Torus(L.p((0, -1.75, 0)), fwd, 2.02, 0.62), lambda X, Y, Z: 0.16 * lipn(X, Y, Z), 0.17), 0.3),
           ("add", Displace(E((0, -0.1, 0), (2.4, 2.5, 2.25)), lambda X, Y, Z: 0.6 * rock(X, Y, Z), 0.12), 0.25)]
    # lapped stony plates over the crown, front plate on top
    for y, z, w, l, tilt in ((-1.0, 2.1, 1.35, 1.0, 12), (0.15, 2.15, 1.5, 1.0, 4), (1.2, 1.88, 1.25, 0.95, -14)):
        ops.append(("add", Displace(E((0, y, z), (w, l, 0.55), rot_matrix(tilt)), rock, 0.12), 0.05))
        for sx in (-1, 1):
            ops.append(("add", Displace(E((sx * 1.55, y - 0.1, z - 0.75), (0.75, l * 0.85, 0.5), rot_matrix(tilt, sx * 48)),
                                        rock, 0.12), 0.05))
    if not fdm:
        for sx in (-0.45, 0.45):  # scute grooves
            ops.append(("sub", Tube([L.p((sx, -1.5, 2.62)), L.p((sx * 1.2, 0.2, 2.68)), L.p((sx, 1.7, 2.18))], [0.13] * 3), 0.05))
    return ops


def mouth_ops(L, seed):
    """Lips, throat and beak; after the tentacles, so their roots do not fill the mouth."""
    rf, fdm = config.r_feature, config.FDM
    lipn = Noise3(0.6, seed + 5)
    fwd = L.R[:, 1]
    ops = [("add", Displace(Torus(L.p((0, 2.0, 0)), fwd, 1.62, 0.52), lambda X, Y, Z: 0.12 * lipn(X, Y, Z), 0.13), 0.15),
           ("sub", L.ell((0, 2.3, 0), (1.35, 1.5, 1.35)), 0.08)]
    if not fdm:  # creases across the lips
        for j in range(14):
            a = 2 * math.pi * (j + 0.5) / 14
            e = np.array([math.cos(a), 0, math.sin(a)])
            ops.append(("sub", Cone(L.p(e * 1.3 + (0, 2.6, 0)), L.p(e * 2.1 + (0, 2.35, 0)), 0.1), 0.06))
    up = [(0, 0.6, 0.62), (0, 2.2, 0.86), (0, 3.4, 0.66), (0, 4.1, 0.0), (0, 4.15, -0.5)]
    lo = [(0, 0.6, -0.66), (0, 2.0, -0.98), (0, 2.9, -0.95), (0, 3.45, -0.6)]
    ops.append(("add", Tube([L.p(q) for q in up], [0.7, 0.68, 0.52, rf(0.34), rf(0.2)], exact=True), 0.05))
    for sx in (-1, 1):  # cutting edges: the beak is broad at the root and closes to the hook
        ops.append(("add", Tube([L.p((sx * 0.75, 0.6, 0.45)), L.p((sx * 0.62, 2.3, 0.45)), L.p((sx * 0.2, 3.75, 0.2))], [rf(0.34)] * 3), 0.1))
        ops.append(("add", Tube([L.p((sx * 0.7, 0.6, -0.75)), L.p((sx * 0.5, 2.1, -0.72)), L.p((sx * 0.1, 3.2, -0.6))], [rf(0.3)] * 3), 0.1))
    ops.append(("add", Tube([L.p(q) for q in lo], [0.62, 0.6, 0.48, rf(0.28)], exact=True), 0.05))
    ops.append(("add", Tube([L.p((0, 1.5, 1.3)), L.p((0, 2.9, 1.2)), L.p((0, 3.95, 0.4))], [rf(0.26)] * 3), 0.12))  # keel
    return ops


def sword_ops(p, q):
    """Shortsword lying from pommel p to tip q."""
    p, q = np.asarray(p, float), np.asarray(q, float)
    rf = config.r_feature
    y = _n(q - p)
    x = _n(np.cross(y, (0, 0, 1.0)))
    L = Local(p, np.stack([x, y, np.cross(x, y)], 1))
    n = float(np.linalg.norm(q - p))
    ops = [("add", L.sphere((0, 0, 0), 0.52), 0.0), ("add", L.cone((0, 0.3, 0), (0, 2.0, 0), rf(0.33)), 0.03)]
    ops += [("add", Torus(L.p((0, y0, 0)), y, 0.27, 0.13), 0.02) for y0 in (0.65, 1.05, 1.45, 1.85)]  # wrap
    ops.append(("add", L.box((0, 2.2, 0), (1.35, 0.32, 0.38), 0.12), 0.03))

    slope = config.fdm_pick(1.1, 0.7)

    def blade(X, Y, Z):
        v = [X - p[0], Y - p[1], Z - p[2]]
        a, b, c = (sum(L.R[k, i] * v[k] for k in range(3)) for i in range(3))
        w = np.minimum(config.fdm_pick(0.72, 0.95), (n - b) * 0.55)
        edge = (np.abs(a) + slope * np.abs(c) - w) * 0.67
        return np.maximum(np.maximum(edge, np.abs(c) - config.fdm_pick(0.45, 0.6)), 2.2 - b)
    m = np.minimum(L.p((0, 2, 0)), q) - 1.0
    ops.append(("add", Func(blade, m, np.maximum(L.p((0, 2, 0)), q) + 1.0), 0.02))
    if not config.FDM:
        ops.append(("sub", L.cone((0, 2.9, 0.5), (0, n - 2.0, 0.5), 0.14), 0.04))  # fuller
    return ops


def helm_ops(c, yaw, pitch, roll):
    """Dented open helm lying on its side: bowl, rim band, crest, nasal and rivets. It faces local -Y."""
    L = Local(c, rot_matrix(pitch, roll, yaw))
    rf = config.r_feature
    ops = [("add", L.ell((0, 0, 0.3), (1.65, 1.85, 1.95)), 0.0),
           ("sub", L.box((0, 0, -2.3), (3, 3, 1.6)), 0.05),
           ("add", Torus(L.p((0, 0, -0.55)), L.R[:, 2], 1.55, 0.36), 0.05),
           ("sub", L.ell((0, -0.1, -0.75), config.fdm_pick((1.1, 1.3, 1.45), (0.7, 0.85, 0.7))), 0.05),  # hollow, shallow on FDM
           ("add", Tube([L.p((0, -1.75, 0.2)), L.p((0, -1.35, 1.7)), L.p((0, 0, 2.3)), L.p((0, 1.4, 1.7)), L.p((0, 1.8, 0.2))],
                        [rf(0.3)] * 5), 0.08),  # crest
           ("add", L.cone((0, -1.75, -0.2), (0, -1.75, -1.75), 0.42, rf(0.34)), 0.08)]  # nasal
    ops.append(("sub", L.sphere((1.95, -0.7, 1.45), 0.75), 0.15))  # dent
    for j in range(8):
        a = 2 * math.pi * (j + 0.5) / 8
        ops.append(("add", L.sphere((1.86 * math.cos(a), 1.86 * math.sin(a), -0.5), 0.2), 0.03))
    return ops


def build(seed=2711):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    f = Field((-R_top - 0.2, -R_top - 0.2, H - 0.7), (R_top + 0.2, R_top + 0.2, H + 24.0), config.vox(0.08))
    rock = crust_fn(seed, amp=0.2, crack=0.06, cell=1.0)
    rng = np.random.default_rng(seed)
    # ---- cave floor and the last victim's gear
    ops = [("add", stalagmite(-2.6, 2.4, H, 7.2, 0.62, seed), 0.0),
           ("add", stalagmite(-7.1, 6.5, H, 3.4, config.fdm_pick(0.42, 0.55), seed + 2), 0.0)]
    for _ in range(16):
        a, d, q = rng.uniform(0, 2 * math.pi), rng.uniform(8.6, 10.6), rng.uniform(0.35, 0.7)
        ops.append(("add", Displace(Ellipsoid((d * math.cos(a), d * math.sin(a), H + 0.15), (q * 1.25, q, q * 0.8)),
                                    rock, 0.1), 0.12))
    ops += sword_ops((0.6, -9.6, H + 0.55), (9.3, -5.0, H + 0.5))
    ops += helm_ops(np.array([-3.4, -8.6, H + 1.3]), -25, -38, 14)
    ops += bone_ops(np.array([-9.2, -4.3, H + 0.4]), np.array([-6.9, -7.2, H + 0.4]), r=0.42, knob=0.75)
    ops += bone_ops(np.array([2.4, 9.8, H + 0.4]), np.array([6.4, 7.9, H + 0.4]), r=0.42, knob=0.75)
    f.apply_ops(ops)
    # ---- the worm
    Q, r, dor, T = worm_line(H)
    worm = Worm(Q, r, dor, 0.32 + 0.42 * r, seed)
    f.add(worm, 0.0)
    f.apply_ops(plate_ops(worm, T, seed + 7))
    fw = _n(np.array([0.05, -1.0, -0.10]))
    s = _n(np.cross(fw, (0, 0, 1.0)))
    L = Local(Q[-1] + fw * 1.0, np.stack([s, fw, np.cross(s, fw)], 1))
    ops = head_ops(L, seed + 11)
    for j, (a, k) in enumerate(((38, 1.0), (142, 1.04), (218, 0.96), (322, 1.0))):
        ops += tentacle_ops(L, a, seed + 20 + j, k)
    f.apply_ops(ops + mouth_ops(L, seed + 11))
    HEAD_TOP = float(L.p((0, 0, 2.5))[2] - H)
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - Z).astype(np.float32)
    f.d = np.where(Z < H + 3.0, np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25)), f.d).astype(np.float32)
    m = f.to_manifold()
    if config.QUALITY == "print":
        m = m.simplify(0.008)  # merges the flat faces, under 0.01 mm off
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + m


def measure_height(m):
    """Top of the head plates above the base top (tentacles excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/grick.py",
#  "items": [
#   {"id": "detail:grick", "name": "Grick", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 18.0, "preview": "dnd-minis/previews/detail/grick.jpg", "hp": 27, "armor_class": 14, "challenge": 2.0, "stat_block": "Grick (SRD 5.1)", "engraved": "HP 27",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["caves", "forest", "mountain", "plane-of-earth", "ruins", "sewer", "tomb", "underdark"],
#     "features": ["beak", "bones", "segments", "stalagmite", "stony plates", "tentacles", "worm body"],
#     "gear": ["helm", "shortsword"],
#     "pose": ["reared out of its coil, tentacles spread to strike"],
#     "race": ["grick"],
#     "resistance": ["bludgeoning", "piercing", "slashing"],
#     "role": ["ambusher"],
#     "weapons": ["beak", "tentacles"]}}
#  ]}
# ///
