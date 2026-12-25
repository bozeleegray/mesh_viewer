"""Nian, Large, 50 mm base: the beast of Chinese mythology that comes out of its hiding place under the sea
or in the mountains once a year, at the beginning of the Chinese New Year, to feed on crops, livestock and
villagers. It resembles a flat-faced lion with prominent incisors, two long horns and many sharp teeth, and
it fears loud noises, fire and the colour red, so villagers hung red lanterns and set off firecrackers to
drive it away. Here it stalks into a village with a forepaw raised, head turned aside and jaws open, as a
string of firecrackers bursts under that paw and a red lantern lies at the roadside.

Built on the Lion (`lion.py`: the Panther body scaled 1.9x, heavy mane, tufted tail, stalking pose), with:
- Head (`head_ops` here, in place of the lion's): the muzzle shortened and broadened into a flat face, a broad
  flat nose; four prominent chisel incisors in each jaw; a full row of sharp cheek teeth behind the canines;
  two long ringed horns rising from the brow and sweeping back over the mane.
- Pose: the lion's skeleton with the head turned away to its right, flinching from the bursts.
- Ground, in place of the lion's plain rocky top: a string of firecrackers on a cord, bursting in flashes of
  spikes under the raised forepaw and halfway along; torn paper shreds; a ribbed paper lantern on its side,
  with end caps, a carrying ring and a tassel. The lion's boulder, bone and grass tufts stay.

FDM: no growth-ring grooves on the horns and no paper bands on the crackers; fewer, thicker burst spikes,
a thicker lantern ring and paper shreds.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import FAR, Box, Cone, Ellipsoid, Prim, Sphere, field_from_ops, frame, rot_matrix
from detailed import lion
from detailed.canine import FlatCone, _n, _tip
from detailed.chuul import Cyl
from detailed.folk import Torus
from detailed.parts import bezier_tube_ops

META = {"name": "Nian", "diam": 50.0, "size": "L", "height": 24.0, "color": (176, 128, 84)}
TAGS = {"category": "monster", "race": "nian", "creature_type": "monstrosity", "role": "devourer",
        "weapons": ["bite", "horns", "claws"], "gear": [], "armor": "none",
        "features": ["two horns", "flat face", "prominent incisors", "mane", "fangs", "firecrackers",
                     "red lantern"],
        "pose": "stalking, paw raised, flinching from firecrackers"}


class _Bounds(Prim):
    """No geometry: widens the field built from the body ops so the horns, applied later, are not clipped."""

    def __init__(self, lo, hi):
        self.lo, self.hi = np.asarray(lo, float), np.asarray(hi, float)

    def bbox(self):
        return self.lo, self.hi

    def __call__(self, X, Y, Z):
        return np.full(np.broadcast(X, Y, Z).shape, FAR, np.float32)


def _bez(p0, p1, p2, t):
    return (1 - t) ** 2 * p0 + 2 * (1 - t) * t * p1 + t * t * p2


def head_ops(c, R, s=1.0, jaw_open=34.0):
    """The lion's snarling head with a short, flat face, buck incisors, many teeth and two long horns
    (local -Y forward, +X the figure's left). Returns (body ops, detail ops, ear and horn ops, info)."""
    C = np.asarray(c, float)
    P = lambda q: C + s * (R @ np.asarray(q, float))  # noqa: E731
    E = lambda q, rad, rr=None: Ellipsoid(P(q), np.asarray(rad, float) * s, R if rr is None else R @ rr)  # noqa: E731
    rf = config.r_feature
    body, det, ears = [], [], []
    body.append(("add", E((0, 0.25, 0.1), (1.5, 1.55, 1.25)), 0.0))  # rounded cranium
    body.append(("add", E((0, 1.1, 0.55), (0.4, 0.9, 0.45)), 0.35 * s))  # sagittal crest
    body.append(("add", E((0, -0.7, 0.45), (1.15, 0.72, 0.68)), 0.4 * s))  # forehead
    for sx in (-1, 1):
        body.append(("add", E((sx * 1.25, -0.45, -0.35), (0.76, 1.0, 0.74)), 0.4 * s))  # broad cheeks
        body.append(("add", E((sx * 0.72, -1.25, 0.6), (0.52, 0.36, 0.26), rot_matrix(0, -sx * 14, 0)), 0.2 * s))  # heavy brows
        body.append(("add", E((sx * 0.56, -1.72, -0.5), (0.55, 0.5, 0.47)), 0.25 * s))  # whisker pads
    body.append(("add", E((0, -1.35, -0.2), (0.96, 0.72, 0.7)), 0.4 * s))  # short, broad muzzle
    body.append(("add", E((0, -1.55, 0.14), (0.56, 0.55, 0.38)), 0.3 * s))  # nose bridge, pushed in
    body.append(("sub", E((0, -1.45, -0.98), (0.7, 1.0, 0.3), rot_matrix(jaw_open * 0.45, 0, 0)), 0.1 * s))  # gape
    piv = np.array([0, -0.2, -0.75])
    Rj0 = rot_matrix(jaw_open, 0, 0)
    J = lambda q: C + s * (R @ (piv + Rj0 @ (np.asarray(q, float) - piv)))  # noqa: E731
    Rj = R @ Rj0
    body.append(("add", Ellipsoid(J((0, -1.05, -1.05)), np.array([0.84, 0.98, 0.4]) * s, Rj), 0.3 * s))  # lower jaw
    body.append(("add", Ellipsoid(J((0, -1.65, -1.08)), np.array([0.55, 0.38, 0.34]) * s, Rj), 0.2 * s))  # broad chin
    body.append(("add", Ellipsoid(J((0, -1.25, -0.86)), np.array([0.46, 0.85, 0.16]) * s, Rj), 0.08 * s))  # tongue
    # ---- crisp details: a broad, flat nose
    det.append(("add", E((0, -2.08, -0.06), (0.46, 0.22, 0.26)), 0.1 * s))
    for sx in (-1, 1):
        det.append(("sub", Sphere(P((sx * 0.2, -2.28, -0.12)), 0.1 * s), 0.03 * s))  # nostrils
    det.append(("sub", Cone(P((0, -2.24, -0.3)), P((0, -2.1, -0.6)), 0.06 * s), 0.04 * s))  # philtrum
    if not config.FDM:
        for k in range(3):  # snarl wrinkles across the short nose bridge
            y = -1.25 - 0.2 * k
            det.append(("sub", Cone(P((-0.46, y, 0.3 - 0.03 * k)), P((0.46, y, 0.3 - 0.03 * k)), 0.05 * s), 0.04 * s))
    eyes = []
    for sx in (-1, 1):
        sl = rot_matrix(0, -sx * 12, 0)
        ec = (sx * 0.7, -1.22, 0.22)
        det.append(("sub", E((ec[0], ec[1] - 0.08, ec[2]), (0.46, 0.28, 0.28), sl), 0.08 * s))  # socket
        det.append(("add", Sphere(P(ec), 0.33 * s), 0.03 * s))  # bulging eyeball
        det.append(("add", E((ec[0], ec[1] - 0.15, ec[2] + 0.26), (0.44, 0.22, 0.12), sl), 0.06 * s))  # glaring upper lid
        det.append(("add", E((ec[0], ec[1] - 0.14, ec[2] - 0.24), (0.38, 0.2, 0.09), sl), 0.05 * s))  # lower lid
        if not config.FDM:
            det.append(("sub", Cone(P((ec[0], ec[1] - 0.34, ec[2] - 0.15)), P((ec[0], ec[1] - 0.34, ec[2] + 0.15)), 0.05 * s), 0.02 * s))
        # canines
        det.append(("add", Cone(P((sx * 0.5, -1.88, -0.75)), P((sx * 0.48, -1.84, -1.6)), rf(0.21 * s), _tip(0.07 * s)), 0.05 * s))
        det.append(("add", Cone(J((sx * 0.46, -1.62, -0.92)), J((sx * 0.45, -1.66, -0.28)), rf(0.19 * s), _tip(0.07 * s)), 0.05 * s))
        # lips drawn back from the teeth
        det += bezier_tube_ops(P((sx * 0.88, -0.85, -0.82)), P((sx * 0.8, -1.45, -0.84)), P((sx * 0.36, -2.02, -0.8)),
                               0.17 * s, 0.14 * s, n=6, k=0.06 * s)
        det += bezier_tube_ops(J((sx * 0.7, -0.8, -1.0)), J((sx * 0.64, -1.35, -0.98)), J((sx * 0.28, -1.78, -0.95)),
                               0.16 * s, 0.13 * s, n=6, k=0.06 * s)
        for k in range(4):  # many sharp cheek teeth in both jaws
            yk = -1.48 + 0.26 * k
            xk = sx * (0.66 + 0.05 * k)
            det.append(("add", Cone(P((xk, yk, -0.78)), P((xk, yk, -1.12)), rf(0.13 * s), _tip(0.06 * s)), 0.03 * s))
            det.append(("add", Cone(J((xk * 0.9, yk + 0.1, -0.95)), J((xk * 0.9, yk + 0.1, -0.64)), rf(0.12 * s), _tip(0.06 * s)), 0.03 * s))
        eyes.append(P(ec))
    # prominent incisors: four broad chisel blades in each jaw, the upper ones jutting below the lip
    for k in range(4):
        x = -0.33 + 0.22 * k
        det.append(("add", Box(P((x, -2.0, -1.02)), (rf(0.1 * s), rf(0.07 * s), 0.3 * s), 0.03 * s, R @ rot_matrix(-12, 0, 0)), 0.03 * s))
        det.append(("add", Box(J((x * 0.9, -1.74, -0.7)), (rf(0.09 * s), rf(0.07 * s), 0.24 * s), 0.03 * s, Rj @ rot_matrix(10, 0, 0)), 0.03 * s))
    # ears: small, rounded, laid back
    t = config.fdm_pick(0.6, 1.1)
    for sx in (-1, 1):
        b0 = P((sx * 1.05, 0.6, 0.85))
        tip = P((sx * 1.65, 1.3, 1.4))
        opening = R @ _n((sx * 0.6, -0.6, 0.45))
        side = np.cross(opening, tip - b0)
        ears.append(("add", FlatCone(b0, tip, 0.62 * s, rf(0.32 * s), t, side=side, rr=0.35 * t), 0.2 * s))
        cut = opening * (t * 0.5 + 0.08)
        ears.append(("sub", FlatCone(b0 + (tip - b0) * 0.15 + cut, b0 + (tip - b0) * 0.85 + cut, 0.42 * s, 0.15 * s, 0.5 * s,
                                     side=side), 0.1 * s))
    # two long horns from the brow, rising and sweeping back over the mane, ringed with growth ridges
    for sx in (-1, 1):
        b0, b1, b2 = P((sx * 0.62, -0.6, 0.92)), P((sx * 1.6, 0.1, 4.1)), P((sx * 2.6, 3.4, 5.0))
        ears += bezier_tube_ops(b0, b1, b2, 0.5 * s, _tip(0.13 * s), n=18, k=0.25 * s)
        body.append(("add", _Bounds(np.minimum(b0, b2) - 0.6, np.maximum(b1, b2) + 0.6), 0.0))
        if not config.FDM:
            for tt in (0.12, 0.22, 0.32, 0.42, 0.52, 0.62):
                q = _bez(b0, b1, b2, tt)
                dq = _n(_bez(b0, b1, b2, tt + 0.01) - q)
                r = 0.5 * s + (_tip(0.13 * s) - 0.5 * s) * tt
                ears.append(("sub", Torus(q, dq, r + 0.02, 0.06), 0.03))
    info = {"eyes": eyes, "nose": P((0, -2.08, -0.06)), "skull": P((0, 0.6, 0.4)), "muzzle": P((0, -1.5, -0.3))}
    return body, det, ears, info


def _skeleton_factory(orig):
    def skeleton(g):
        S = orig(g)
        S["head_R"] = rot_matrix(-6.0, 0.0, -16.0)  # head turned away to its right, flinching from the bursts
        return S
    return skeleton


def _burst(ops, c, r, n, rng, rf):
    """A firecracker's flash: a small core with spikes flying out in every upward direction."""
    ops.append(("add", Sphere(c, r * 0.45), 0.0))
    for j in range(n):
        a = 2 * math.pi * j / n + rng.uniform(-0.25, 0.25)
        el = math.radians(rng.uniform(-10, 70))
        d = np.array([math.cos(a) * math.cos(el), math.sin(a) * math.cos(el), math.sin(el)])
        ops.append(("add", Cone(c + d * r * 0.3, c + d * r * rng.uniform(0.85, 1.15), config.fdm_pick(0.32, 0.65),
                                  config.fdm_pick(rf(0.12), 0.52)), 0.08))


def _scene_factory(tb):
    def scene(D, kind, seed=0):
        from detailkit.bases import base_dims
        R, H, R_top = base_dims(D)
        rf, rh = config.r_feature, config.r_haft
        rng = np.random.default_rng(seed + 11)
        ops = []
        # ---- string of firecrackers: a cord with crackers on both sides, running up under the raised paw
        path, _ = lion.catmull([(-2.2, -21.6, 0), (0.2, -18.6, 0), (3.2, -16.4, 0), (5.2, -13.4, 0), (4.6, -10.6, 0)], n=60)
        path[:, 2] = H + 0.35
        for i in range(len(path) - 1):
            ops.append(("add", Cone(path[i], path[i + 1], rh(0.3)), 0.1))
        burst_at = (12, 59)  # indices along the path: one halfway, one at the end under the paw
        k = 0
        for i in range(2, len(path) - 2, 3):
            tng = _n(path[i + 1] - path[i - 1])
            side = np.array([-tng[1], tng[0], 0.0]) * (1 if k % 2 else -1)
            k += 1
            ax = _n(side * 0.94 + tng * 0.34)
            if any(abs(i - b) < 3 for b in burst_at):
                continue
            a0 = path[i] + np.array([0, 0, 0.2])
            a1 = a0 + ax * 2.4
            ops.append(("add", Cyl(a0, a1, 0.58, 0.58), 0.12))  # paper tube
            ops.append(("add", Cone(a1, a1 + ax * 0.5, rf(0.24), rf(0.18)), 0.05))  # fuse end
            if not config.FDM:
                for tt in (0.3, 0.7):  # paper bands
                    ops.append(("sub", Torus(a0 + ax * 2.4 * tt, ax, 0.6, 0.05), 0.02))
        # bursts: split crackers and flashes of spikes
        for bi, sc in zip(burst_at, (0.75, 1.0)):
            q = path[min(bi, len(path) - 1)]
            for sgn in (-1, 1):  # the cracker split open into two curled halves
                d = _n(np.array([sgn * 0.8, rng.uniform(-0.4, 0.4), 0.0]))
                ops.append(("add", Cone(q + d * 0.5 + np.array([0, 0, 0.35]), q + d * 1.7 + np.array([0, 0, 0.6]), 0.5, 0.42), 0.12))
            _burst(ops, q + np.array([0, 0, 1.9 * sc]), 2.3 * sc, config.fdm_pick(11, 8), rng, rf)
            ops.append(("add", Cone(q + np.array([0, 0, 0.3]), q + np.array([0, 0, 1.6 * sc]), 0.7 * sc, 0.5 * sc), 0.2))  # flash stem
        # torn paper shreds round the bursts
        for _ in range(9):
            q = path[rng.integers(5, len(path) - 1)] + np.array([rng.uniform(-3.0, 3.0), rng.uniform(-2.5, 2.5), 0])
            ops.append(("add", Box(q + np.array([0, 0, 0.15]), (rng.uniform(0.4, 0.7), rng.uniform(0.3, 0.5), config.fdm_pick(0.22, 0.5)), 0.05,
                                   rot_matrix(rng.uniform(-8, 8), rng.uniform(-8, 8), rng.uniform(0, 180))), 0.05))
        # ---- a red paper lantern lying on its side by the road, ribbed, with caps, a ring and a tassel
        lc = np.array([16.0, -5.0, H + 2.25])
        ax = _n(np.array([0.5, 0.866, 0.0]))
        u, v, w = frame(ax)
        LR = np.stack([u, v, w], 1)
        ops.append(("add", Ellipsoid(lc, (2.45, 2.45, 2.6), LR), 0.0))
        for j in range(10):  # ribs: thin plates through the axis, standing just proud of the paper
            th = math.pi * j / 10
            Rr = LR @ rot_matrix(0, 0, math.degrees(th))
            ops.append(("add", Ellipsoid(lc, (2.56, 0.16, 2.66), Rr), 0.05))
        for e in (-1, 1):  # turned end caps
            ops.append(("add", Cyl(lc + ax * e * 2.2, lc + ax * e * 2.85, 1.35, 1.2), 0.15))
        top = lc + ax * 2.85
        ops.append(("add", Torus(top + ax * 0.55, u, 0.75, config.fdm_pick(rh(0.28), 0.62)), 0.08))  # carrying ring
        bot = lc - ax * 2.85
        tdir = _n(-ax + np.array([0, 0, -0.35]))
        ops.append(("add", Sphere(bot - ax * 0.25, 0.55), 0.1))  # tassel knob
        tend = bot + tdir * 2.6
        tend[2] = max(tend[2], H + 0.45)
        ops.append(("add", Cone(bot - ax * 0.4, tend, 0.48, 0.75), 0.15))  # tassel, splayed on the ground
        if not config.FDM:
            for j in range(6):
                a = 2 * math.pi * j / 6
                o = (u * math.cos(a) + v * math.sin(a)) * 0.55
                ops.append(("sub", Cone(bot - ax * 0.7 + o * 0.6, tend + o, 0.05), 0.02))
        gf = field_from_ops(ops, config.vox(0.09), pad=0.6)
        gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(gf.grid()[2], gf.d.shape)).astype(np.float32)
        Xg, Yg, _ = gf.grid()
        gf.d = np.maximum(gf.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.4)).astype(np.float32)
        b, info = tb(D, "rocky", seed=seed)
        return b + gf.to_manifold(), info
    return scene


def build(seed=1411):
    orig = (lion.head_ops, lion.skeleton, lion.textured_base, dict(lion.META))
    try:
        lion.head_ops = head_ops
        lion.skeleton = _skeleton_factory(orig[1])
        lion.textured_base = _scene_factory(orig[2])
        lion.META.update(META)
        m = lion.build(seed)
    finally:
        lion.head_ops, lion.skeleton, lion.textured_base = orig[:3]
        lion.META.clear()
        lion.META.update(orig[3])
    parts = m.decompose()
    if len(parts) > 1:
        m = max(parts, key=lambda q: q.volume())
    return m


def measure_height(m):
    """Top of the shoulders above the base top (the horns excluded)."""
    return lion.TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/nian.py",
#  "items": [
#   {"id": "detail:nian", "name": "Nian", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 24.0, "preview": "dnd-minis/previews/detail/nian.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["mountain", "urban", "water"],
#     "features": ["fangs", "firecrackers", "flat face", "mane", "prominent incisors", "red lantern", "two horns"],
#     "origin": ["chinese"],
#     "pose": ["stalking, paw raised, flinching from firecrackers"],
#     "race": ["nian"],
#     "role": ["devourer"],
#     "weapons": ["bite", "claws", "horns"]}}
#  ]}
# ///
