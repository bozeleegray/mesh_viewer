"""Fachan, Medium, 25 mm base: the one-eyed, one-handed, one-legged giant of Scottish Highland folklore (and of
the Irish, as the fachen or fathach). J. F. Campbell's Popular Tales of the West Highlands gives it one hand out of
the middle of its breast, one leg out of its haunch and one eye in the front of its face, with a tuft on the top of
its head so stiff that it would be easier to move a mountain than to bend it. It keeps a lonely glen and hates
every living thing that comes into it. Here it hops on its one leg across the heather, the single arm rising out of
its chest to swing a spiked club over its head, the one eye glaring.

Built directly as one signed-distance field in the 25 mm frame, in the manner of the Ippon-datara: a squat,
hunched, shaggy trunk with a hide kilt; the one thick leg springs from the right haunch, knee bent and heel up for
the hop, on a broad splay-toed foot; the one arm grows from a muscle mound in the middle of the chest, up past the
face, the fist round the haft of an iron-studded club cocked back over the head; a mantle of dark, overlapping
feathers on the shoulders and back with a ragged hem; a bald, lumpy head with the single eye (eyeball, iris ring,
pupil, heavy lids) under one shaggy brow, a broad flat nose, a wide snarling mouth with two lower tusks, and the
stiff upright tuft of feathers on the crown.

Base (rocky): a Highland glen, with heather clumps, two moor stones and a few shed feathers.

FDM: the tuft feathers and the mantle hem are thicker, the shed feathers lie thicker on the ground.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.folk import Dress, Torus
from detailed.ippon_datara import _R, _arm_marks, _n
from detailed.undead import Tube, spline

META = {"name": "Fachan", "diam": 25.0, "size": "M", "height": 17.5, "color": (92, 78, 66)}
TAGS = {"category": "monster", "race": "fachan", "creature_type": "giant", "role": "glen guardian",
        "weapons": ["spiked club"], "gear": ["hide kilt", "feather mantle"], "armor": "none",
        "features": ["one eye", "one arm from the chest", "one leg", "feather tuft", "tusks", "shaggy hide",
                     "heather", "shed feathers"],
        "pose": "hopping on its one leg, club swung back over its head"}
HEAD_TOP = None


def _feather(f, root, d, side, L, w, t, k=0.06):
    """A flat feather from root along d: a shaft with a flattened vane, its broad face along `side`."""
    d = _n(d)
    nrm = _n(np.cross(d, side))
    R = np.column_stack([_n(side), nrm, d])
    f.add(Ellipsoid(root + d * (L * 0.5), (w, t, L * 0.5), R), k=k)


def build(seed=4407):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    rng = np.random.default_rng(seed)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 19.0), config.vox(config.fdm_pick(0.072, 0.085)))
    nz = Noise3(0.7, seed)
    nz2 = Noise3(0.3, seed + 1)
    G = H + 0.2
    # ---- the glen floor: heather clumps, moor stones, shed feathers
    for (x, y, s) in ((-7.2, -4.0, 1.0), (6.8, -5.6, 0.9), (-5.4, 6.6, 1.1), (7.6, 4.2, 0.8), (1.4, -9.0, 0.7)):
        c = np.array([x, y, G - 0.3])
        f.add(Displace(Ellipsoid(c, (1.4 * s, 1.2 * s, 0.7 * s)), lambda X, Y, Z: 0.12 * nz2(X * 2, Y * 2, Z * 2), 0.14), k=0.2)
        for j in range(7):  # woody sprigs with bead-like flower heads
            a = rng.uniform(0, 2 * math.pi)
            r0 = rng.uniform(0.0, 0.8) * s
            p0 = c + np.array([r0 * math.cos(a), r0 * math.sin(a), 0.3 * s])
            tip = p0 + np.array([0.5 * math.cos(a), 0.5 * math.sin(a), rng.uniform(1.0, 1.7) * s])
            f.add(Cone(p0, tip, 0.32, rf(0.2)), k=0.08)
            for q in (0.55, 0.8):
                f.add(Sphere(p0 + (tip - p0) * q, config.fdm_pick(0.24, 0.3)), k=0.05)
    crag = lambda n: (lambda X, Y, Z: 0.5 * n(X, Y, Z) - 0.22 * np.abs(n(X * 1.8, Y * 1.8, Z * 1.8)))  # noqa: E731
    f.add(Displace(Ellipsoid(np.array([-6.8, 2.0, G + 0.2]), (2.0, 1.6, 1.4), rot_matrix(0, 0, 30)), crag(Noise3(1.2, seed + 5)), 0.4), k=0.3)
    f.add(Displace(Ellipsoid(np.array([5.6, 7.4, G]), (1.5, 1.2, 1.0)), crag(Noise3(1.0, seed + 6)), 0.35), k=0.3)
    ft_t = config.fdm_pick(0.3, 0.42)
    for (x, y, a) in ((3.6, -7.0, 30), (-3.2, -8.0, -50), (8.4, -1.0, 100)):  # shed feathers lying flat
        d = np.array([math.cos(math.radians(a)), math.sin(math.radians(a)), 0.0])
        root = np.array([x, y, G - 0.05])
        _feather(f, root, d, np.cross((0, 0, 1), d), 2.2, 0.45, ft_t, k=0.05)
        f.add(Tube([root - d * 0.3, root + d * 2.3], [0.2, rf(0.15)]), k=0.02)  # quill
    # ---- the one leg, from the right haunch, knee bent and heel up for the hop
    hip = np.array([-0.5, 0.6, G + 5.4])
    kn = np.array([-0.4, -1.0, G + 3.1])
    an = np.array([-0.3, 0.3, G + 1.1])
    ball = np.array([-0.3, -0.9, G + 0.45])
    f.add(Tube([hip, kn], [1.8, 1.35]), k=0.35)
    f.add(Tube([kn, an], [1.3, 0.82]), k=0.3)
    f.add(Tube([an, ball], [0.82, 0.66]), k=0.2)
    f.add(Ellipsoid(kn + np.array([0, -0.35, 0.8]), (0.95, 0.65, 1.0)), k=0.3)  # kneecap and thigh
    f.add(Ellipsoid((kn + an) / 2 + np.array([0, 0.5, 0.1]), (1.0, 0.85, 1.1), rot_matrix(-25, 0, 0)), k=0.3)  # calf
    f.add(Ellipsoid(ball + np.array([0, -0.6, -0.1]), (1.3, 1.3, 0.45)), k=0.2)  # broad forefoot
    for j in range(4):  # splayed toes, gripping the turf
        a = math.radians(-50 + 33 * j)
        d = np.array([math.sin(a), -math.cos(a), 0.0])
        p = ball + np.array([0, -0.8, -0.15]) + d * 0.9
        f.add(Tube([p, p + d * 0.75 + np.array([0, 0, -0.15])], [0.34, 0.26]), k=0.08)
        f.add(Cone(p + d * 0.75 + np.array([0, 0, -0.15]), p + d * 1.15 + np.array([0, 0, -0.3]), 0.2, rf(0.1)), k=0.03)  # claw
    f.add(Ellipsoid(an + np.array([0, 0.45, -0.1]), (0.5, 0.45, 0.5)), k=0.15)  # raised heel
    # ---- squat, hunched trunk under a shaggy hide
    tc = np.array([0.0, 0.5, G + 8.2])
    Rb = rot_matrix(18, 0, 0)
    shag = lambda X, Y, Z: 0.1 * nz(X * 1.6, Y * 1.6, Z * 0.6) + 0.05 * nz2(X * 3, Y * 3, Z * 3)  # noqa: E731
    f.add(Displace(Ellipsoid(tc, (2.8, 2.15, 2.7), Rb), shag, 0.16), k=0.7)
    f.add(Displace(Ellipsoid(tc + np.array([0, -0.4, -1.8]), (2.5, 2.0, 1.6)), shag, 0.16), k=0.6)  # pot belly
    f.add(Dress((-0.2, 0.5, G + 4.2), 2.15, 1.9, G + 6.6, G + 4.2, flare=0.16, folds=(0.25, 7), hem_amp=0.35,
                bead=0.3, ragged=0.45, seed=seed), k=0.25)  # hide kilt
    f.add(Tube(spline([np.array([-2.0, 1.2, G + 6.5]), np.array([0, -1.6, G + 6.7]), np.array([2.0, 1.2, G + 6.5])], 4),
               [0.28] * 9), k=0.06)  # thong belt
    f.add(Displace(Ellipsoid(tc + np.array([0, 1.4, 1.9]), (2.1, 1.3, 1.6), Rb), shag, 0.16), k=0.6)  # hunched shoulders
    # ---- the one arm, out of the middle of the breast, up past the face to swing the club
    root = tc + np.array([0, -1.9, 0.7])
    f.add(Ellipsoid(root + np.array([0, 0.1, 0]), (1.35, 0.8, 1.25)), k=0.4)  # muscle mound it grows from
    el = root + np.array([2.0, -0.9, 1.2])
    hd = el + np.array([0.6, 0.4, 2.6])
    f.add(Tube([root, el, hd], [1.0, 0.78, 0.64]), k=0.35)
    ua = el - root
    Ru = _R(ua, (0, 0, 1))
    f.add(Ellipsoid(root + ua * 0.55 + Ru @ np.array([0, 0.3, 0]), (0.75, 0.72, 1.0), Ru), k=0.25)  # biceps
    fa = hd - el
    Rl = _R(fa, (0, -1, 0))
    f.add(Ellipsoid(el + fa * 0.35, (0.72, 0.68, 1.0), Rl), k=0.25)  # forearm
    f.add(Sphere(hd, 0.72), k=0.12)  # fist
    for j in range(4):  # knuckles round the haft
        f.add(Sphere(hd + np.array([-0.25, -0.6, 0.45 - 0.3 * j]), 0.24), k=0.06)
    _arm_marks(f, el, hd, 0.78, 0.64, rng, [(0.35, 200, 0.25, 50)], [(0.6, 80, 0.8)])
    _arm_marks(f, root, el, 1.0, 0.78, rng, [(0.45, 150, 0.3, -35)], [])
    # the spiked club: a knotty tapering cudgel, cocked back over the head, studded with iron spikes
    cb = hd + np.array([-0.2, -0.45, -1.0])
    ct = hd + np.array([1.0, 2.2, 3.4])
    dc = _n(ct - cb)
    f.add(Displace(Tube([cb, hd, (hd + ct) / 2, ct], [config.r_haft(0.42), 0.48, 0.78, 0.95]),
                   lambda X, Y, Z: 0.08 * nz2(X * 2, Y * 2, Z * 2), 0.1), k=0.05)
    f.add(Sphere(ct, 0.95), k=0.3)
    u0 = _n(np.cross(dc, (1, 0, 0)))
    v0 = np.cross(dc, u0)
    for i, t in enumerate((0.55, 0.72, 0.88, 1.0)):
        p = hd + (ct - hd) * t
        r = 0.48 + (0.95 - 0.48) * t
        for j in range(5):
            a = 2 * math.pi * (j / 5 + 0.5 * (i % 2) / 5)
            d = math.cos(a) * u0 + math.sin(a) * v0
            f.add(Cone(p + d * (r - 0.1), p + d * (r + 0.6), 0.3, rf(0.15)), k=0.03)
            f.add(Sphere(p + d * (r - 0.05), 0.2), k=0.03)  # spike collar
    f.add(Cone(ct + dc * 0.7, ct + dc * 1.5, 0.28, rf(0.1)), k=0.03)  # spike in the end
    # ---- mantle of dark feathers over the shoulders and back, ragged at the hem
    for row in range(4):
        z = G + 11.4 - 1.1 * row
        n = 6 + row
        for j in range(n):
            a = math.radians(-20 + 220 * (j + 0.5 * (row % 2)) / n)  # round the back, from shoulder to shoulder
            rr = (1.9 if row == 0 else 2.45) + 0.12 * row
            p = tc + np.array([rr * math.cos(a), rr * math.sin(a), z - tc[2]])
            out = _n(np.array([math.cos(a), math.sin(a), 0.0]))
            down = _n(np.array([0, 0, -1.0]) + out * 0.18)
            L = 1.7 + 0.25 * row + rng.uniform(-0.2, 0.3)
            _feather(f, p, down, np.cross(out, (0, 0, 1)), L, 0.5, config.fdm_pick(0.4, 0.42), k=0.08)
    # ---- the bald, lumpy head with its one eye
    hc = tc + np.array([0, -1.5, 4.1])
    f.add(Tube([tc + np.array([0, -0.2, 2.0]), hc + np.array([0, 0.4, -0.8])], [1.25, 1.05]), k=0.5)  # thick neck
    f.add(Displace(Ellipsoid(hc, (1.55, 1.4, 1.55)), lambda X, Y, Z: 0.06 * nz2(X * 2, Y * 2, Z * 2), 0.08), k=0.3)
    f.add(Ellipsoid(hc + np.array([0, -0.5, -1.05]), (1.35, 1.0, 0.75)), k=0.3)  # wide jaw
    for sx in (-1, 1):
        f.add(Ellipsoid(hc + np.array([1.45 * sx, 0.1, 0.0]), (0.25, 0.45, 0.6)), k=0.15)  # ears
    e = hc + np.array([0, -1.1, 0.25])
    f.sub(Sphere(e + np.array([0, -0.1, 0]), 0.95), k=0.18)  # socket
    f.add(Sphere(e, 0.85), k=0.02)  # eyeball
    f.add(Torus(e + np.array([0, -0.45, 0]), (0, 1, 0), 0.76, 0.15), k=0.05)  # lid rim
    f.add(Ellipsoid(e + np.array([0, -0.4, 0.72]), (0.9, 0.4, 0.24), rot_matrix(-25, 0, 0)), k=0.08)  # glaring upper lid
    f.add(Torus(e + np.array([0, -0.73, 0]), (0, 1, 0), 0.4, 0.08), k=0.03)  # iris ring
    f.sub(Sphere(e + np.array([0, -1.05, 0]), 0.3), k=0.03)  # pupil
    f.add(Displace(Ellipsoid(hc + np.array([0, -1.15, 1.25]), (1.2, 0.45, 0.32), rot_matrix(-10, 0, 0)),
                   lambda X, Y, Z: 0.08 * nz2(X * 4, Y * 4, Z * 4), 0.1), k=0.15)  # one shaggy brow
    f.add(Ellipsoid(hc + np.array([0, -1.45, -0.65]), (0.55, 0.38, 0.3)), k=0.1)  # broad flat nose
    for sx in (-1, 1):
        f.sub(Sphere(hc + np.array([0.24 * sx, -1.68, -0.78]), 0.12), k=0.03)
    mo = hc + np.array([0, -1.35, -1.25])
    f.sub(Ellipsoid(mo, (0.85, 0.35, config.fdm_pick(0.2, 0.26))), k=0.05)  # wide snarl
    for sx in (-1, 1):
        f.add(Cone(mo + np.array([0.52 * sx, -0.05, -0.2]), mo + np.array([0.6 * sx, -0.25, 0.55]), 0.2, rf(0.1)), k=0.03)  # tusks
    # the stiff tuft on the crown: a sheaf of upright feathers that nothing could bend
    crown = hc + np.array([0, 0.1, 1.35])
    tuft_t = config.fdm_pick(0.4, 0.46)
    for j in range(7):
        a = math.radians(-90 + 30 * j)
        lean = np.array([0.42 * math.sin(a), 0.18 * math.cos(a) + 0.12, 1.0])
        p = crown + np.array([0.3 * math.sin(a), 0.25 * math.cos(a), -0.1])
        L = 2.4 - 0.35 * abs(j - 3) / 3 * 2
        _feather(f, p, lean, np.array([math.cos(a), -math.sin(a), 0.0]), L, 0.5, tuft_t, k=0.05)
        f.add(Tube([p, p + _n(lean) * L], [0.2, rf(0.15)]), k=0.03)  # quill rib
    f.add(Sphere(crown + np.array([0, 0, 0.05]), 0.55), k=0.2)  # the tuft's root
    tops = [crown[2] + 2.4, ct[2] + 1.0]
    HEAD_TOP = float(max(tops) - H)
    # ---- FDM growth and clip to the base
    if config.FDM:
        f.d = (f.d - 0.2).astype(np.float32)
    X, Y, Zg = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        big = [p for p in parts if p.volume() > 0.05]  # the heather, stones and shed feathers stand apart until the base joins them
        m = big[0]
        for p in big[1:]:
            m = m + p
    base, _ = textured_base(META["diam"], "rocky", seed=seed)
    return base + m


def measure_height(m):
    """Top of the club or the feather tuft above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    mm = build()
    print(mm.status(), mm.num_tri(), len(mm.decompose()), mm.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/fachan.py",
#  "items": [
#   {"id": "detail:fachan", "name": "Fachan", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 17.5, "preview": "dnd-minis/previews/detail/fachan.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["giant"],
#     "environment": ["hills", "mountain"],
#     "features": ["feather tuft", "heather", "one arm from the chest", "one eye", "one leg", "shaggy hide", "shed feathers", "tusks"],
#     "gear": ["feather mantle", "hide kilt"],
#     "origin": ["irish", "scottish"],
#     "pose": ["hopping on its one leg, club swung back over its head"],
#     "race": ["fachan"],
#     "role": ["glen guardian"],
#     "weapons": ["spiked club"]}}
#  ]}
# ///
