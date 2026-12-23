"""Hippocampus, Large, 50 mm base: the sea-horse of Greek myth, with the foreparts of a horse and the
long coiling tail of a great fish. It surges up out of a breaking wave with one fore hoof pawing the air
and its head flung up. Its finned crest streams back along the neck, and its scaled tail dives under the
water and arcs out again behind it, ending in a broad forked fluke.

Body on the Horse kit (`horse.horse_ops`, as for the Kelpie), cut away behind the barrel. The hind
quarters are replaced by a fish tail: a thick scaled spline that tapers from the barrel, dives into the
wave and rises again, with a dorsal fin ridge, scale rows and a twin-lobed fluke. A webbed fin crest runs
along the neck in place of a mane, there are fin frills on the forearms and the tail, and fins sweep back
from the cheeks.

Base: a solid sea-swell slab up to the waterline with rolling crests, foam rings where the body and
tail break the surface, splash spurs and a few shells and a starfish on a rock.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere
from detailed.canine import _n
from detailed.faerie_dragon import _FlatEllipse
from detailed.folk import Torus
from detailed.horse import horse_ops
from detailed.undead import Tube, spline

META = {"name": "Hippocampus", "diam": 50.0, "size": "L", "height": 30.0, "color": (70, 120, 130)}
TAGS = {"category": "monster", "race": "hippocampus", "creature_type": "beast", "role": "steed",
        "weapons": ["hooves", "bite"], "gear": [], "armor": "none",
        "features": ["fish tail", "fin crest", "scales", "waves", "fluke"],
        "pose": "surging from a wave, fore hoof raised"}
HEAD_TOP = None


def build(seed=6161):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.11)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    s = 1.15
    y0 = 1.5
    W = H + 3.0  # waterline
    g = H - 3.2
    ops, info = horse_ops(g, raise_fore=1, head_pitch=48.0, neck_up=1.2, s=s, y0=y0)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 34.0), h)
    f.apply_ops(ops)
    X, Y, Zg = f.grid()
    cut_y = y0 + 3.0 * s
    f.d = np.maximum(f.d, np.broadcast_to(Y, f.d.shape) - cut_y).astype(np.float32)  # drop the hind quarters
    # ---- fish tail: from the barrel, diving into the wave and arcing out behind
    ctrl = [(0, cut_y - 2.0, g + 15.0 * s), (0, cut_y + 2.6, g + 13.6 * s), (0.6, cut_y + 5.8, W + 1.0),
            (1.4, cut_y + 8.2, W - 1.6), (1.6, cut_y + 10.6, W + 0.6), (1.0, cut_y + 12.2, W + 5.0),
            (0.4, cut_y + 12.5, W + 9.0)]
    pts = spline([np.array(p, float) for p in ctrl], 60)
    n = len(pts)
    radii = [4.4 * s * (1 - 0.82 * (i / (n - 1)) ** 0.8) + 0.5 for i in range(n)]
    f.add(Tube(pts, radii), k=1.5)
    # scale rows: shallow crescent dimples down the tail flanks
    for i in range(6, n - 6, 3):
        ax = _n(pts[i + 1] - pts[i - 1])
        side = _n(np.cross(ax, (0, 0, 1)))
        up = np.cross(side, ax)
        for a in np.linspace(-1.0, 1.0, 5):
            for sg in (-1, 1):
                d = side * sg * math.cos(a) + up * math.sin(a)
                q = pts[i] + d * radii[i] * 1.02 + ax * ((i // 3) % 2) * 0.4
                if q[2] < W + 0.2:
                    continue
                f.sub(Sphere(q + d * 0.18, rf(0.42)), k=0.08)
    # dorsal fin ridge along the tail top: a row of fin plates
    for i in range(8, n - 10, 4):
        ax = _n(pts[i + 1] - pts[i - 1])
        side = _n(np.cross(ax, (0, 0, 1)))
        up = np.cross(side, ax)
        c = pts[i] + up * (radii[i] + 0.6)
        if c[2] < W:
            continue
        f.add(_FlatEllipse(c, ax, up, side, 1.6, 1.0, config.fdm_pick(0.45, 0.4)), k=0.3)
    # fluke: two lobes spreading from the tail tip
    tip, ax = pts[-1], _n(pts[-1] - pts[-3])
    side = _n(np.cross(ax, (0, -1.0, 0)))
    for sg in (-1, 1):
        lobe_d = _n(ax * 0.6 + side * sg * 1.0)
        c = tip + lobe_d * 2.6
        nrm = _n(np.cross(lobe_d, side))
        f.add(_FlatEllipse(c, lobe_d, _n(np.cross(nrm, lobe_d)), nrm, 3.0, 1.3, config.fdm_pick(0.6, 0.5)), k=0.6)
        for j in range(3):  # fin rays
            f.add(Cone(tip, tip + _n(lobe_d + side * sg * (j - 1) * 0.3) * 4.6, rf(0.3), rf(0.22)), k=0.1)
    # ---- fin crest along the neck instead of a mane, cheek fins
    crest = info["crest"]
    for i in range(len(crest) - 1):
        a, b = crest[i], crest[i + 1]
        ax = _n(b - a)
        up = _n(np.cross(ax, (1.0, 0, 0)))
        if up[2] < 0:
            up = -up
        c = (a + b) / 2 + up * 0.9 + np.array([0, 0.6, 0])
        f.add(_FlatEllipse(c, _n(ax + np.array([0, 0.5, 0])), up, (1.0, 0, 0), 1.6, 1.4, config.fdm_pick(0.45, 0.4)), k=0.35)
        f.add(Cone(a, c + up * 1.2 + np.array([0, 0.8, 0]), rf(0.32), rf(0.22)), k=0.1)  # fin spine
    hR, poll = info["head_R"], info["poll"]
    for sx in (-1, 1):
        cf = poll + hR @ np.array([sx * 1.6, -0.8, -1.8])
        f.add(_FlatEllipse(cf, _n(np.array([sx * 0.5, 1.0, 0.3])), (0, 0, 1.0), (1.0, 0, 0), 1.5, 0.9, config.fdm_pick(0.45, 0.4)), k=0.3)
    # forearm fin frills
    for sx in (-1, 1):
        el = np.array([sx * 2.3 * 1.08 * s, y0 - 7.4 * s, g + 11.4 * s])
        f.add(_FlatEllipse(el + np.array([sx * 0.9, 1.2, -1.2]), (0, 0.55, -0.83), (0, 0.83, 0.55), (1.0, 0, 0), 1.8, 1.0,
                           config.fdm_pick(0.45, 0.4)), k=0.35)
    # eyes
    for e in info["eyes"]:
        f.add(Sphere(e + (e - poll) * 0.02, rf(0.45)), k=0.06)
    # hide: faint wet ripple
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.5
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    f.d[band] = (f.d[band] + 0.03 * Noise3(0.5, seed)(Xb, Yb, Zb)).astype(np.float32)
    # ---- sea: solid swell slab to the waterline, crests, foam rings, splash spurs
    wn = Noise3(2.2, seed + 3)
    wn2 = Noise3(0.8, seed + 4)
    wave = lambda X, Y, Z: -0.5 * np.sin(X * 0.45 + Y * 0.18) - 0.35 * wn(X, Y, Z) - 0.1 * wn2(X, Y, Z)  # noqa: E731
    f.add(Displace(Box(np.array([0, 0, (H - 0.6 + W) / 2]), np.array([R_top, R_top, (W - H + 0.6) / 2]), 0.3), wave, 0.9), k=0.3)
    rings = [(np.array([0.0, y0 - 9.0 * s, W + 0.2]), 3.0), (np.array([0.6, cut_y + 5.8, W + 0.2]), 2.8),
             (np.array([1.6, cut_y + 10.6, W + 0.2]), 2.4), (np.array([0.0, y0 + 0.0, W + 0.2]), 5.4)]
    fn = Noise3(0.6, seed + 6)
    for c, r in rings:
        f.add(Displace(Torus(c, (0, 0, 1.0), r, 0.55), lambda X, Y, Z: 0.15 * fn(X, Y, Z), 0.2), k=0.3)  # foam
        for j in range(7):
            a = 2 * math.pi * j / 7 + rng.uniform(0, 0.5)
            b = c + np.array([math.cos(a) * r, math.sin(a) * r, 0])
            tp = b + np.array([math.cos(a) * 1.0, math.sin(a) * 1.0, rng.uniform(1.0, 2.2)])
            f.add(Cone(b, tp, 0.45, rf(0.26)), k=0.2)  # splash spurs
    # a rock with shells and a starfish
    rk = np.array([-13.0, 4.0, W - 0.6])
    f.add(Displace(Ellipsoid(rk, (3.2, 2.6, 2.4)), lambda X, Y, Z: 0.3 * wn(X, Y, Z), 0.4), k=0.4)
    sc = rk + np.array([0.4, -0.6, 2.2])
    for j in range(5):
        a = 2 * math.pi * j / 5
        f.add(Cone(sc, sc + np.array([math.cos(a) * 1.4, math.sin(a) * 1.4, -0.3]), 0.42, rf(0.25)), k=0.15)  # starfish
    for q in (rk + np.array([-1.8, -1.4, 1.4]), rk + np.array([1.9, 0.8, 1.2])):
        f.add(Ellipsoid(q, (0.7, 0.55, 0.4)), k=0.1)  # shells
        for t in (-0.4, 0.0, 0.4):
            f.sub(Cone(q + np.array([t, -0.6, 0.35]), q + np.array([t * 0.3, 0.6, 0.35]), rf(0.1)), k=0.02)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(poll[2] + 1.0 - H)
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m = max(parts, key=lambda q: q.volume())
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + m


def measure_height(m):
    """Top of the poll above the base top."""
    return HEAD_TOP
