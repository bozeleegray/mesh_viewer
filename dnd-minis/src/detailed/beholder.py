"""Beholder, Large, 50 mm base: the floating eye tyrant hovering over its hoard in an Underdark cavern,
leaning forward and glaring down with its great central eye, its fanged maw split in a wide grin,
ten eyestalks writhing off its crown in every direction, one of them loosing a disintegration ray
that is punching a hole through the shield of the last adventurer to come looking for its treasure.

Body: a slightly flattened sphere armoured in overlapping chitin plates (`ChitinBody`: a spherical
Voronoi of plates with sunk seams, a slight dome on each plate and a per-plate tilt so the trailing
edge of each stands proud of the next, shingle-fashion), fading into wrinkled, leathery flesh round
the eye and the mouth. A heavy bony ridge arches over the central eye; two healed gouges with
puckered edges scar the back.

Central eye: a large eyeball in a deep socket between a heavy upper lid and a lower lid (each a
shell hugging the eyeball, `LidCap`), both with rolled rims meeting at fleshy corners; the gaze turned
a little down and to its left, independent of the lids; a raised iris with radial striations and a
sunk limbus ring, a deep round pupil, and swollen veins running over the white from the corners.

Mouth: a wide, grinning maw across the lower front, its corners turned up, cut as a curved slot that
follows the body; rolled lips bunched into cheeks at the corners; an upper and a lower row of irregular, curved teeth with
longer fangs that overlap the lips; a grooved tongue lolling to one side over the lower lip, and
strings of drool between the jaws.

Eyestalks: ten ribbed stalks rising from fleshy collars on the crown, each a cubic curve that rises
off the body and then bends away in its own direction (forward over the brow, to the sides, behind,
and up), tapering to a flared neck and a small eye with its own lids, iris and pupil, each looking a
different way. One stalk on the left is bent down at the floor: its eye fires the ray.

Disintegration ray: a straight core beam wrapped by three helical strands, with four energy rings
along it, striking a round shield lying on the floor. Where it strikes, the shield has a ragged hole
with a scorched crater beneath, shards flung up round it and a ring of dust.

Base (rocky): an Underdark cavern floor. The beholder rests its underside on the snapped tip of a
fluted stalagmite (lopsided, broken flowstone bands, drip knobs, a lobed flowstone skirt and two
smaller sister stalagmites at its foot); a small iron-bound chest with a lock plate lies open at the
back left, heaped with coins, more coins spilling across the floor; the bones of an adventurer
(skull, ribs, long bones) and a dropped sword lie at the front right; a cluster of crystals, a clump of Underdark mushrooms,
low stalagmites and rubble round the edge.

The Beholder has no SRD stat block, so the base carries the name only.

Resolution: the body, eye and maw on a 0.13 mm voxel; the eyestalks on their own 0.16 mm field (the
collars at their roots hide the seam); the ray 0.14 mm; the floor dressing 0.18 mm (FDM: stalks
0.17 mm, floor 0.19 mm), to stay under the 900k triangle limit for Large figures. FDM also thickens
the chest walls and lid, the shield, the flowstone lobes and the stalagmite tips, and drops the
crumbling edge of the shield hole.

Conventions: millimetres, Z up, the beholder faces -Y, x > 0 is its left side.
"""
import math

from scipy.spatial import cKDTree
import numpy as np

from detailed.canine import _n
from detailed.folk import Torus
from detailkit import config
from detailkit import rustmodel
from detailkit.sdf import Cone, Ellipsoid, Noise3, Prim, Sphere

META = {"name": "Beholder", "diam": 50.0, "size": "L", "height": 46.0, "color": (150, 116, 124)}
TAGS = {"category": "monster", "race": "beholder", "creature_type": "aberration", "role": "tyrant",
        "weapons": ["eye rays", "bite"], "gear": ["treasure chest", "coins", "shield", "sword", "bones"],
        "armor": "none",
        "features": ["central eye", "ten eyestalks", "fanged maw", "chitin plates", "floating", "eye ray"],
        "pose": "hovering over its hoard, firing a disintegration ray"}
INFO = {}


def build():
    return rustmodel.build("beholder", INFO)  # dnd-models/src/models/beholder.rs


# used by other figures
RAD = np.array([11.4, 11.0, 10.4])  # body semi-axes (local x side, y front-back, z up)


def _dir(az, el):
    """Local unit direction: az from the front (-Y) toward its left (+X), el up from the equator."""
    return np.array([math.sin(az) * math.cos(el), -math.cos(az) * math.cos(el), math.sin(el)])


def _surf(u):
    """Point of the body ellipsoid along local direction u, and the outward normal there."""
    u = _n(u)
    t = 1.0 / math.sqrt(float(np.sum((u / RAD) ** 2)))
    p = u * t
    return p, _n(p / RAD ** 2)


def _cubic(c, t):
    return (1 - t) ** 3 * c[0] + 3 * (1 - t) ** 2 * t * c[1] + 3 * (1 - t) * t * t * c[2] + t ** 3 * c[3]


def _cubic_d(c, t):
    return 3 * (1 - t) ** 2 * (c[1] - c[0]) + 6 * (1 - t) * t * (c[2] - c[1]) + 3 * t * t * (c[3] - c[2])


class ChitinBody(Prim):
    """The body ellipsoid with overlapping chitin plates displaced into its surface: seams sunk between
    the cells of a spherical Voronoi, each plate domed and tilted (trailing edge proud), fading into
    wrinkled flesh within the given cones round the eye and the mouth."""

    def __init__(self, c, R, rad, n_plates, seed, bare):
        self.c, self.R, self.rad = np.asarray(c, float), np.asarray(R, float), np.asarray(rad, float)
        self.ell = Ellipsoid(c, rad, R)
        rng = np.random.default_rng(seed)
        i = np.arange(n_plates) + 0.5
        phi = np.arccos(1 - 2 * i / n_plates)
        th = math.pi * (1 + 5 ** 0.5) * i
        s = np.stack([np.cos(th) * np.sin(phi), np.sin(th) * np.sin(phi), np.cos(phi)], 1)
        s += rng.normal(0, 0.09, s.shape)
        self.seeds = s / np.linalg.norm(s, axis=1, keepdims=True)
        self.tree = cKDTree(self.seeds)
        # each plate's tilt: the edge toward the back and bottom stands proud (scales lie back off the face)
        back = np.array([0.0, 1.0, -0.5])
        t = back - self.seeds * (self.seeds @ back)[:, None]
        self.tilt = t / (np.linalg.norm(t, axis=1, keepdims=True) + 1e-9)
        self.cell = math.sqrt(4 * math.pi / n_plates)
        self.bare = [(_n(d), math.cos(a0), math.cos(a1)) for d, a0, a1 in bare]  # (dir, cos inner, cos outer)
        self.noise_a, self.noise_b = Noise3(0.55, seed + 1), Noise3(1.6, seed + 2)

    def bbox(self):
        e = self.rad.max() + 0.8
        return self.c - e, self.c + e

    def __call__(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        d = self.ell(X, Y, Z).astype(np.float32)
        m = np.abs(d) < 1.3
        if not m.any():
            return d
        p = np.stack([X[m] - self.c[0], Y[m] - self.c[1], Z[m] - self.c[2]], 1) @ self.R  # to local
        q = p / self.rad
        q /= np.linalg.norm(q, axis=1, keepdims=True) + 1e-9
        dist, idx = self.tree.query(q, k=2)
        gap = dist[:, 1] - dist[:, 0]
        i0 = idx[:, 0]
        rel = q - self.seeds[i0]
        seam = 0.34 * np.clip(1.0 - gap / 0.05, 0.0, 1.0) ** 1.5
        dome = -0.14 * np.clip(1.0 - (dist[:, 0] / (0.62 * self.cell)) ** 2, 0.0, 1.0)
        tilt = -0.11 * np.clip(np.sum(rel * self.tilt[i0], 1) / (0.5 * self.cell), -1.0, 1.0)
        plate = seam + dome + tilt
        w = np.ones(len(q))
        for dn, ci, co in self.bare:  # plates give way to bare flesh round the eye and the mouth
            cs = q @ dn
            w = np.minimum(w, np.clip((ci - cs) / (ci - co), 0.0, 1.0))
        px, py, pz = X[m], Y[m], Z[m]
        flesh = 0.07 * self.noise_a(px, py, pz) + 0.1 * np.abs(self.noise_b(px, py, pz)) - 0.04
        disp = w * plate + (1 - w) * flesh
        disp *= np.clip((1.3 - np.abs(d[m])) / 0.4, 0.0, 1.0)
        d[m] = d[m] + disp.astype(np.float32)
        return d


class LidCap(Prim):
    """Eyelid: a shell of radius rl round the eyeball at c, kept only beyond the almond opening line
    (upper lid: sgn 1, local y above op * (1 - (x / w)^2); lower lid: sgn -1, below its mirror)."""

    def __init__(self, c, rl, Rl, sgn, op, w):
        self.c, self.rl, self.Rl, self.sgn, self.op, self.w = np.asarray(c, float), rl, Rl, sgn, op, w

    def bbox(self):
        return self.c - self.rl, self.c + self.rl

    def __call__(self, X, Y, Z):
        dx, dy, dz = X - self.c[0], Y - self.c[1], Z - self.c[2]
        R = self.Rl
        lx = R[0, 0] * dx + R[1, 0] * dy + R[2, 0] * dz
        ly = R[0, 1] * dx + R[1, 1] * dy + R[2, 1] * dz
        ds = np.sqrt(dx * dx + dy * dy + dz * dz) - self.rl
        cut = self.op * np.clip(1.0 - (lx / self.w) ** 2, 0.0, 1.0) - self.sgn * ly
        return np.maximum(ds, cut)


def _eye(f, c, re, look, up_hint, rng, lid_up=0.5, lid_lo=0.45, pupil=True, rim=None, gaze=None):
    """Eyeball of radius re centred at c, looking along `look`, between rolled upper and lower lids
    opening `lid_up` / `lid_lo` (fractions of re above and below the centre), with a raised iris,
    a sunk limbus ring, radial striations and a round pupil."""
    rf = config.r_feature
    look = _n(look)  # axis of the lid opening
    up = _n(up_hint - look * (up_hint @ look))
    side = np.cross(up, look)
    Rl = np.stack([side, up, look], 1)
    f.add(Sphere(c, re), k=0.1)
    rim = rf(max(0.38, 0.16 * re)) if rim is None else rim
    for sgn, op in ((1, lid_up), (-1, lid_lo)):  # lid skin: a shell hugging the eyeball past the opening
        f.add(LidCap(c, re + (0.65 if re > 3 else config.fdm_pick(0.15, 0.35)), Rl, sgn, op * re, re * 0.97), k=0.12)
        pts = []
        for s in np.linspace(-1, 1, 11):  # rolled lid rim, an almond arc from corner to corner
            y = sgn * op * (1 - s * s) ** 0.8
            x = 0.96 * s * math.sqrt(max(0.0, 1 - y * y))
            z = math.sqrt(max(0.0, 1 - x * x - y * y))
            pts.append(c + re * 1.08 * (side * x + up * y + look * z))
        for a, b in zip(pts[:-1], pts[1:]):
            f.add(Cone(a, b, rim), k=0.12)
    for sx in (-1, 1):  # fleshy corners where the lids meet
        f.add(Sphere(c + side * sx * re * 0.98 + look * re * 0.12, rim * 1.25), k=0.2)
    # iris, limbus, striations, pupil: on the actual gaze, which may wander from the lid opening
    if gaze is not None:
        look = _n(gaze)
        up = _n(up - look * (up @ look))
        side = np.cross(up, look)
        Rl = np.stack([side, up, look], 1)
    ri = re * 0.5
    ic = c + look * re * 0.985
    f.add(Ellipsoid(ic, (ri, ri, max(0.16, re * 0.05)), Rl), k=0.05)
    f.sub(Torus(c + look * re * math.cos(math.asin(min(0.95, ri / re))), look, ri, max(0.09, re * 0.03)), k=0.03)
    if re > 2.5:
        for j in range(16):
            a = 2 * math.pi * j / 16 + rng.uniform(-0.08, 0.08)
            dv = side * math.cos(a) + up * math.sin(a)
            f.sub(Cone(ic + dv * ri * 0.42 + look * 0.16, ic + dv * ri * 0.92 + look * 0.1, 0.1, 0.07), k=0.02)
    if pupil:
        f.sub(Sphere(c + look * re * 1.08, re * 0.24), k=0.06)


def _stalk(f, root, n0, out, L, rng, r0=1.25, r1=0.72):
    """A ribbed eyestalk from `root` (on the body, normal n0) rising and bending toward `out`.
    Returns the tip point and the tangent there."""
    rf = config.r_feature
    side = _n(np.cross(n0, out) + 1e-6)
    wig = rng.uniform(0.18, 0.32) * (1 if rng.uniform() < 0.5 else -1)
    ctrl = [root - n0 * 0.6, root + n0 * L * 0.42, root + n0 * L * 0.5 + out * L * 0.32 + side * wig * L,
            root + n0 * L * 0.38 + out * L * 0.78 - side * wig * L * 0.5]
    n = max(12, int(L / 0.32))
    ts = np.linspace(0, 1, n + 1)
    pts = [_cubic(ctrl, t) for t in ts]
    arc = np.concatenate([[0], np.cumsum([np.linalg.norm(b - a) for a, b in zip(pts[:-1], pts[1:])])])
    for i in range(n):
        t0, t1 = ts[i], ts[i + 1]
        ra = r0 + (r1 - r0) * t0 ** 0.8
        rb = r0 + (r1 - r0) * t1 ** 0.8
        ra *= 1 + 0.09 * math.cos(2 * math.pi * arc[i] / 0.85)  # annular ribs
        rb *= 1 + 0.09 * math.cos(2 * math.pi * arc[i + 1] / 0.85)
        f.add(Cone(pts[i], pts[i + 1], rf(ra), rf(rb)), k=0.9 if i < 2 else 0.12)
    f.add(Torus(root + n0 * 0.15, n0, r0 * 1.15, 0.5), k=0.5)  # fleshy collar where it leaves the body
    f.add(Torus(root + n0 * 0.75, n0, r0 * 0.95, 0.32), k=0.3)
    tan = _n(_cubic_d(ctrl, 1.0))
    return pts[-1], tan


def measure_height(m):
    """Top of the body above the base top (eyestalks excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/beholder.py",
#  "items": [
#   {"id": "detail:beholder", "name": "Beholder", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 46.0, "preview": "dnd-minis/previews/detail/beholder.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "environment": ["caves", "underdark"],
#     "features": ["central eye", "chitin plates", "eye ray", "fanged maw", "floating", "ten eyestalks"],
#     "gear": ["bones", "coins", "shield", "sword", "treasure chest"],
#     "pose": ["hovering over its hoard, firing a disintegration ray"],
#     "race": ["beholder"],
#     "role": ["tyrant"],
#     "weapons": ["bite", "eye rays"]}}
#  ]}
# ///
