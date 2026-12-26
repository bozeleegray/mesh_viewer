"""Ningyo, Medium, 25 mm base: the human fish of Japanese folklore, not a beautiful mermaid but a great
carp-like fish with a human face (sometimes a monkey's mouth and a few teeth), whose flesh grants long life
and whose capture brings storms and misfortune. It lies half-beached on the rocks of a cove, caught in a
fisherman's line, its body arched, tail fin raised, its pale, unsettlingly human face turned toward the
viewer with a wide, toothy mouth; a fishing basket and the net's cork floats lie on the stones.

Built directly as one signed-distance field in the 25 mm frame: a carp-like body (deep belly, tapering tail
stock, overlapping scale rows, lateral line, dorsal, pectoral, pelvic and anal fins with rays, a forked tail
fin), a human face on the front of the head (brow, closed-lipped wide mouth with teeth, nose, eyes with lids,
ears like gill flaps, a few strands of hair), barbels; a coiled net rope and cork floats;
wet cove rocks and a basket.

Base (rocky): a cove.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.faerie_dragon import _FlatEllipse
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Ningyo", "diam": 25.0, "size": "M", "height": 12.0, "color": (190, 170, 150)}
TAGS = {"category": "monster", "race": "ningyo", "creature_type": "monstrosity", "role": "omen",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["carp body", "human face", "scales", "caught by fishermen"],
        "pose": "half-beached on cove rocks, tail raised"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=3636):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 14.0), config.vox(0.07))
    nz = Noise3(0.8, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    # ---- cove rocks
    for (x, y, a, b, c) in ((-3.5, 2.0, 5.0, 3.5, 1.6), (4.0, 1.0, 4.0, 3.2, 1.3), (0.0, 5.0, 6.0, 3.0, 1.2), (-6.0, -4.5, 2.2, 1.8, 0.9)):
        f.add(Displace(Ellipsoid(np.array([x, y, G]), (a, b, c)), lambda X, Y, Z: 0.25 * nz(X, Y, Z), 0.28), k=0.8)
    # ---- the carp-like body along a curved spine, arched, tail raised
    sp = spline([np.array([-1.5, -3.6, G + 2.6]), np.array([-1.0, -0.5, G + 3.3]), np.array([0.5, 2.5, G + 3.4]),
                 np.array([2.2, 4.8, G + 4.6]), np.array([3.6, 6.2, G + 6.6])], 5)
    n = len(sp)
    prof = [2.1 * math.sin(math.pi * min(0.98, 0.12 + i / (n - 1) * 0.86)) ** 0.8 + 0.45 for i in range(n)]
    for i in range(n - 1):  # deep, laterally flattened body as ellipsoid slices
        c = (sp[i] + sp[i + 1]) / 2
        d = _n(sp[i + 1] - sp[i])
        side = _n(np.cross(d, np.array([0, 0, 1.0])))
        up = _n(np.cross(side, d))
        r = 0.5 * (prof[i] + prof[i + 1])
        f.add(Ellipsoid(c, (r * 0.72, np.linalg.norm(sp[i + 1] - sp[i]) * 0.7 + 0.3, r), np.column_stack([side, d, up])), k=0.6)
    fp = config.fdm_pick
    fr = []  # a frame at each spine point: along, side, up
    for i in range(n):
        d = _n(sp[min(i + 1, n - 1)] - sp[max(i - 1, 0)])
        side = _n(np.cross(d, np.array([0, 0, 1.0])))
        fr.append((d, side, _n(np.cross(side, d))))

    def surf(i, ang, sx=1, lift=0.0):  # a point on the body's skin at spine point i, angle ang up from the side
        d, side, up = fr[i]
        r = prof[i]
        q = side * sx * r * 0.72 * math.cos(ang) + up * r * math.sin(ang)
        nrm = _n(side * sx * math.cos(ang) / 0.72 + up * math.sin(ang))
        return sp[i] + q + nrm * lift, nrm
    # overlapping rounded carp scales in offset rows, shrinking toward the tail, each lifting at its trailing edge
    for i in range(2, n - 3):
        sc = 0.45 + 0.55 * prof[i] / max(prof)
        step = 0.42 / sc
        for k_ in range(-4, 5):
            ang = (k_ + 0.5 * (i % 2)) * step * 0.55
            if abs(ang) > 1.25:
                continue
            for sx in (-1, 1):
                p, nrm = surf(i, ang, sx, -0.02)
                d = fr[i][0]
                tng = _n(np.cross(nrm, d))
                tilt = _n(nrm + d * 0.28)  # trailing edge lifted, so each scale overlaps the next
                f.add(Ellipsoid(p - d * 0.12 * sc, (0.72 * sc, 0.6 * sc, fp(0.3, 0.34)), np.column_stack([_n(np.cross(tng, tilt)), tng, tilt])), k=0.08)
    for sx in (-1, 1):  # lateral line
        f.add(Tube([surf(i, 0.0, sx, 0.12)[0] for i in range(2, n - 3)], [fp(0.13, 0.2)] * (n - 5)), k=0.04)

    # fins with raised rays and scalloped trailing edges
    ft_ = fp(0.36, 0.48)

    def fin(root, d, up, L, W, rays=5):
        nn = _n(np.cross(d, up))
        f.add(_FlatEllipse(root + d * L * 0.5, d, up, nn, L * 0.5, W * 0.6, ft_), k=0.15)
        for j in range(rays):
            a_ = (j - (rays - 1) / 2) / max(rays - 1, 1)
            tip = root + d * L * (0.92 - 0.25 * a_ * a_) + up * a_ * W * 1.0
            for sg in ((-1, 1) if not config.FDM else ()):
                f.add(Tube([root + nn * sg * ft_ * 0.8, tip + nn * sg * ft_ * 0.8 - d * 0.2], [fp(0.14, 0.22)] * 2), k=0.04)  # ray
            if j < rays - 1 and not config.FDM:  # scallop between this ray and the next
                a2 = (j + 0.5 - (rays - 1) / 2) / max(rays - 1, 1)
                q = root + d * L * (1.0 - 0.25 * a2 * a2) + up * a2 * W * 1.0 + d * 0.15
                f.sub(Sphere(q, 0.22 * W), k=0.05)
    # a carp's long dorsal fin, running down the back, tallest at the front
    i0, i1 = int(n * 0.3), int(n * 0.78)
    for i in range(i0, i1):
        t = (i - i0) / (i1 - i0)
        h = 2.2 * (1 - 0.65 * t) + 0.3
        d, side, up = fr[i]
        base = sp[i] + up * prof[i] * 0.9
        seg = float(np.linalg.norm(sp[min(i + 1, n - 1)] - sp[i]))
        f.add(_FlatEllipse(base + up * h * 0.45 - d * 0.25 * h, _n(up - d * 0.5), d, side, h * 0.55, seg * 0.75 + 0.25, ft_), k=0.12)
        if i % 2 == 0:
            for sg in (-1, 1):
                f.add(Tube([base + side * sg * ft_ * 0.8, base + _n(up - d * 0.5) * h * 0.95 + side * sg * ft_ * 0.8], [fp(0.14, 0.22)] * 2), k=0.04)  # ray
    for sx in (-1, 1):
        fin(sp[4] + np.array([sx * 1.2, 0, -0.9]), _n(np.array([sx * 1.0, 0.5, -0.6])), np.array([0, 1.0, 0]), 2.2, 0.9, 5)  # pectoral
    fin(sp[n - 6] + np.array([0, 0, -prof[n - 6] * 0.9]), _n(np.array([0, 0.6, -1.0])), np.array([0, 1.0, 0]), 1.6, 0.7, 4)  # anal
    tail_root = sp[-1]
    td = _n(sp[-1] - sp[-3])
    for s_ in (-1, 1):  # forked tail fin raised
        fin(tail_root, _n(td + np.array([0, 0, 0.8 * s_]) + np.array([0, 0, 0.3])), np.array([1.0, 0, 0]), 3.4, 1.3, 6)
    # ---- the human face, enlarged and eerie: sunken cheeks, deep eyes, a wide lipless mouth of monkey-like teeth
    hc = sp[0] + np.array([0, -0.4, 0.15])
    SF = 1.3
    Fp = lambda v: hc + SF * np.asarray(v, float)
    f.add(Ellipsoid(hc, np.array([1.6, 1.4, 1.75]) * SF), k=0.5)
    fy = -1.35
    f.add(Ellipsoid(Fp((0, fy + 0.3, 0.75)), np.array([1.1, 0.32, 0.32]) * SF), k=0.15)  # brow
    for sx in (-1, 1):
        e = Fp((sx * 0.55, fy + 0.3, 0.32))
        f.sub(Ellipsoid(e, np.array([0.4, 0.32, 0.3]) * SF), k=0.06)  # deep socket
        f.add(Sphere(e + np.array([0, 0.15, 0]) * SF, 0.24 * SF), k=0.02)  # small, too-human eye
        f.add(Ellipsoid(e + np.array([0, -0.02, 0.26]) * SF, np.array([0.42, 0.2, 0.15]) * SF), k=0.04)  # heavy lid
        f.sub(Ellipsoid(Fp((sx * 0.85, fy + fp(0.45, 0.3), -0.5)), np.array([0.42, fp(0.3, 0.2), 0.45]) * SF), k=0.15)  # sunken cheek
        f.add(Ellipsoid(Fp((sx * 0.95, fy + 0.4, -0.05)), np.array([0.35, 0.22, 0.22]) * SF), k=0.1)  # sharp cheekbone
        f.add(_FlatEllipse(Fp((sx * 1.45, 0.4, -0.1)), np.array([0, 1.0, 0]), np.array([0, 0, 1.0]), np.array([sx * 1.0, 0, 0]), 0.6 * SF, 0.9 * SF, ft_), k=0.1)  # gill-flap ear
        f.add(Tube(spline([Fp((sx * 0.75, -1.2, -0.85)), Fp((sx * 1.3, -1.4, -1.35)), Fp((sx * 1.45, -1.0, -1.9))], 2), [fp(0.3, 0.5)] * 4 + [max(0.28, rf(0.28))]), k=0.06)  # barbel
    f.add(Cone(Fp((0, fy + 0.2, 0.2)), Fp((0, fy - 0.1, -0.2)), 0.16 * SF, 0.22 * SF), k=0.08)  # small flat nose
    mc = Fp((0, fy + 0.3, -0.72))
    mouth = [mc + np.array([x, 0.06 * abs(x), 0.12 * (x / 1.1) ** 2]) * SF for x in np.linspace(-1.1, 1.1, 7)]
    f.sub(Tube(mouth, [r_ * SF * fp(1.0, 0.85) for r_ in (0.2, 0.28, 0.32, 0.33, 0.32, 0.28, 0.2)]), k=0.03)  # wide lipless mouth
    for row, dz in ((0, 0.16), (1, -0.16)):  # rows of small, square, monkey-like teeth, upper and lower
        if config.FDM:  # each row as one solid bar: single teeth are too small to print
            f.add(Box(mc + np.array([0, 0.18, dz * 1.2]) * SF, np.array([0.75, 0.26, 0.2]) * SF, 0.06), k=0.03)
            continue
        f.add(Box(mc + np.array([0, 0.24, dz * 1.3]) * SF, np.array([0.8, 0.24, 0.24]) * SF, 0.06), k=0.03)  # gum behind them
        for x in np.linspace(-0.7, 0.7, 6 - row):
            f.add(Box(mc + np.array([x, 0.18, dz]) * SF, np.array([0.12, 0.24, 0.16]) * SF, 0.04), k=0.03)
    for j in range(6):  # lank strands of hair on the crown
        p0 = Fp((-0.75 + 0.3 * j, 0.3, 1.6))
        f.add(Tube(spline([p0, p0 + np.array([0.1, 1.0, 0.2]), p0 + np.array([0.2, 2.0, -0.5])], 2), [rf(0.2)] * 5), k=0.05)
    HEAD_TOP = float(max(p[2] for p in sp) + 3.4 - H)
    # ---- a fine fishing net draped over the back half of the body, knotted at every crossing, its edge falling to the rocks
    nr = fp(0.16, 0.24)
    ia, ib = int(n * 0.5), int(n * 0.85)
    for fam in (-1, 1):
        for k_ in range(-6, 7):
            line = []
            for i in range(ia, ib):
                ang = 0.35 * k_ + fam * 0.33 * (i - ia)
                if -0.45 < ang < math.pi + 0.45:
                    q, _ = surf(i, ang if ang < math.pi / 2 else math.pi - ang, 1 if ang < math.pi / 2 else -1, 0.22)
                    line.append(q)
                elif len(line) > 1:
                    f.add(Tube(line, [nr] * len(line)), k=0.03)
                    line = []
            if len(line) > 1:
                f.add(Tube(line, [nr] * len(line)), k=0.03)
    for i in range(ia, ib):
        for k_ in range(-12, 13):
            ang = 0.175 * k_
            if (k_ + (i - ia)) % 2 == 0 and -0.4 < ang < math.pi + 0.4 and (i - ia) % 2 == 0:
                q, _ = surf(i, ang if ang < math.pi / 2 else math.pi - ang, 1 if ang < math.pi / 2 else -1, 0.24)
                f.add(Sphere(q, fp(0.2, 0.28)), k=0.03)  # knot
    # ---- coiled net rope, cork floats, a tide pool with seaweed, and a fisherman's gaff
    rope = [np.array([-6.0 + 1.0 * math.cos(t), -1.0 + 1.0 * math.sin(t), G + 0.35 + 0.12 * t]) for t in np.linspace(0, 4 * math.pi, 40)]
    f.add(Tube(rope, [fp(0.36, 0.5)] * 40), k=0.08)
    for (x, y) in ((-6.8, -2.5), (6.2, 3.4), (-5.4, -6.0), (3.6, 7.6)):
        f.add(Ellipsoid(np.array([x, y, G + 0.5]), (0.7, 0.5, 0.45)), k=0.15)  # cork floats
    pc = np.array([5.4, -4.6])
    f.add(Displace(Ellipsoid(np.array([pc[0], pc[1], G + 0.1]), (3.4, 2.6, 0.9)), lambda X, Y, Z: 0.15 * nz(X, Y, Z), 0.18), k=0.4)  # rock rim of the pool
    f.sub(Ellipsoid(np.array([pc[0], pc[1], G + 0.75]), (2.6, 1.9, 0.55)), k=0.2)  # the hollow
    f.add(Ellipsoid(np.array([pc[0], pc[1], G + 0.25]), (2.6, 1.9, 0.38)), k=0.1)  # still water, below the rim
    for rr in (0.6, 1.2):
        f.add(Torus(np.array([pc[0] - 0.4, pc[1] + 0.2, G + 0.63]), (0, 0, 1.0), rr, fp(0.14, 0.22)), k=0.04)  # ripples
    sw_t = fp(0.3, 0.46)
    for (sx_, sy_, a_) in ((-2.0, 3.5, 20), (2.5, -1.8, -40), (-4.6, -3.5, 70), (4.0, 2.0, 120)):  # seaweed draped over the rocks
        b0 = np.array([sx_, sy_, G + 0.6])
        d = np.array([math.cos(math.radians(a_)), math.sin(math.radians(a_)), 0])
        sd = np.array([-d[1], d[0], 0])
        pts = [b0 + d * (0.7 * k_) + sd * 0.35 * math.sin(1.7 * k_) + np.array([0, 0, 0.2 * math.sin(k_)]) for k_ in range(6)]
        for k_ in range(5):
            u = _n(pts[k_ + 1] - pts[k_])
            if config.FDM:
                f.add(Ellipsoid((pts[k_] + pts[k_ + 1]) / 2, (0.6, 0.5, 0.5), np.column_stack([u, _n(np.cross(np.array([0, 0, 1.0]), u)), np.array([0, 0, 1.0])])), k=0.15)
            else:
                f.add(_FlatEllipse((pts[k_] + pts[k_ + 1]) / 2, u, _n(np.cross(np.array([0, 0, 1.0]), u)), np.array([0, 0, 1.0]), 0.55, 0.42 - 0.04 * k_, sw_t), k=0.1)  # frond
    g0 = np.array([-7.4, 3.6, G + 0.5])
    g1 = np.array([-1.2, 8.6, G + 0.9])
    f.add(Cone(g0, g1, fp(0.3, 0.5), fp(0.3, 0.5)), k=0.06)  # the gaff's pole
    gh = spline([g1, g1 + np.array([0.7, 0.6, 0.2]), g1 + np.array([1.4, 0.3, 0.6]), g1 + np.array([1.2, -0.4, 0.8])], 3)
    f.add(Tube(gh, [fp(0.28, 0.5)] * len(gh)), k=0.05)  # iron hook
    f.add(Cone(gh[-1], gh[-1] + np.array([-0.3, -0.4, 0.1]), fp(0.26, 0.4), rf(0.15)), k=0.03)  # its point
    # ---- clip to the base
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        big = [p for p in parts if p.volume() > 1.0]
        m = big[0]
        for p in big[1:]:
            m = m + p
    base, _ = textured_base(META["diam"], "rocky", seed=seed)
    return base + m


def measure_height(m):
    """Top of the raised tail fin above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ningyo.py",
#  "items": [
#   {"id": "detail:ningyo", "name": "Ningyo", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 12.0, "preview": "dnd-minis/previews/detail/ningyo.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["coast", "water"],
#     "features": ["carp body", "caught by fishermen", "human face", "scales"],
#     "origin": ["japanese"],
#     "pose": ["half-beached on cove rocks, tail raised"],
#     "race": ["ningyo"],
#     "role": ["omen"]}}
#  ]}
# ///
