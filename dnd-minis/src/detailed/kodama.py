"""Kodama, Medium, 25 mm base: the tree spirits of Japanese folklore that live in old trees, especially
great cedars; to cut down a tree where a kodama lives brings a curse, and their answering calls are the
echoes heard in mountain forests. Shown as a little group of three pale, soft-bodied spirits with round
heads and hollow eyes and mouths, gathered on the stump of a felled cedar whose roots spread over the
forest floor: one sits on the cut top, swinging its legs over the edge, one stands on a root at the front
with its head tilted (the rattle of a kodama's head is part of the legend), and a small one peeks round
the side of the stump.

Built directly as one signed-distance field in the 25 mm frame: the stump has fluted bark ridges, flared
buttress roots, growth rings and an axe-cut lip on its top; each kodama is a soft pear-shaped body with
stub arms and legs, a large round head and three pits for eyes and mouth. Moss pads, a shelf fungus,
small mushrooms and a sprig of cedar foliage dress the base.

Base (earth): forest floor.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Func, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.faerie_dragon import _FlatEllipse
from detailed.folk import Torus, mushroom_ops
from detailed.undead import Tube, spline

META = {"name": "Kodama", "diam": 25.0, "size": "M", "height": 14.0, "color": (222, 224, 210)}
TAGS = {"category": "monster", "race": "kodama", "creature_type": "fey", "role": "tree spirit",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["group of three", "hollow eyes", "round heads", "cedar stump", "tilted head"],
        "pose": "one sitting on a cedar stump, one standing with head tilted, one peeking"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


FACES = {  # (eye half-width, eye half-height, eye spacing, eye tilt deg), (mouth x, z, half-width, half-height)
    "round": ((0.36, 0.41, 0.58, 0), (0.12, -0.6, 0.3, 0.35)),
    "tall": ((0.3, 0.5, 0.54, 10), (0.05, -0.72, 0.2, 0.26)),
    "wide": ((0.4, 0.36, 0.66, -8), (0.0, -0.62, 0.44, 0.24)),
}


def _kodama(f, foot, s, tilt=0.0, turn=0.0, sit=False, arms=(-20, 20), noise=None, body=(1.0, 1.0),
            head=(1.0, 1.0, 1.0), face="round", ripple=None):
    """One kodama with its feet (or seat) at `foot`, scale s; head tilted `tilt` degrees about the facing
    axis, body turned `turn` degrees about Z. body = (width, height) and head = (x, y, z) scale the
    proportions; face picks the eye and mouth shapes. Returns the top of its head."""
    rf = config.r_feature
    bw, bh = body
    Rz = rot_matrix(0, 0, turn)
    P = lambda v: foot + Rz @ (np.asarray(v, float) * s)  # noqa: E731
    def soft(X, Y, Z):  # soft, faintly rippled translucent skin
        v = 0.05 * s * noise(X, Y, Z)
        if ripple is not None:
            v = v + 0.016 * ripple(X, Y, Z)
        return v
    add = lambda prim, k: f.add(Displace(prim, soft, 0.1) if noise is not None else prim, k=k)  # noqa: E731
    # legs: standing stubs, or bent forward and down over an edge when sitting
    for sx in (-1, 1):
        if sit:
            add(Tube([P((sx * 0.6, 0.0, 0.55)), P((sx * 0.7, -1.0, 0.45)), P((sx * 0.75, -1.35, -0.6))], [0.5 * s, 0.45 * s, 0.42 * s]), 0.25)
            add(Ellipsoid(P((sx * 0.75, -1.5, -0.85)), np.array([0.42, 0.55, 0.32]) * s), 0.2)
        else:
            add(Tube([P((sx * 0.55, 0.0, 0.3)), P((sx * 0.6, 0.0, 1.3))], [0.48 * s, 0.5 * s]), 0.25)
            add(Ellipsoid(P((sx * 0.6, -0.2, 0.3)), np.array([0.45, 0.62, 0.3]) * s), 0.2)
    # soft pear body
    bz = (1.2 if sit else 1.0 + 1.2 * bh)
    add(Ellipsoid(P((0, 0, bz)), np.array([1.15 * bw, 1.0 * bw, 1.3 * bh]) * s), 0.4)
    add(Ellipsoid(P((0, 0, bz + 1.1 * bh)), np.array([0.8 * bw, 0.75 * bw, 0.7 * bh]) * s), 0.4)
    # stub arms
    for sx, a in zip((-1, 1), arms):
        sh = P((sx * 0.85 * bw, 0.0, bz + 0.9 * bh))
        r = math.radians(a)
        hv = np.array([sx * (0.55 * bw + 0.3 * math.cos(r)), -0.3, -1.1 * math.cos(r) + 0.9 * math.sin(r)])
        hand = P(np.array([sx * 0.85 * bw, 0.0, bz + 0.9 * bh]) + hv)
        add(Tube([sh, (sh + hand) / 2 + Rz @ np.array([sx * 0.15, 0, 0.0]) * s, hand], [rf(0.36 * s), rf(0.31 * s), rf(0.29 * s)]), 0.2)
        add(Sphere(hand, rf(0.38 * s)), 0.12)
        hd = _n(Rz @ hv)  # three bulbous fingertips splayed off the end of the arm
        side = _n(np.cross(hd, Rz @ np.array([0, -1.0, 0])) + 1e-6)
        for kf in (-1, 0, 1):
            tip = hand + (hd * 0.38 + side * kf * 0.26) * s
            add(Sphere(tip, rf(0.2 * s)), 0.08)
    # big round head on a short neck, tilted
    nk = P((0, 0, bz + 1.6 * bh))
    Rt = Rz @ rot_matrix(0, tilt, 0)
    ha = np.array([1.65 * head[0], 1.5 * head[1], 1.5 * head[2]])
    hc = nk + Rt @ (np.array([0, 0, ha[2]]) * s)
    add(Cone(nk, hc - Rt @ np.array([0, 0, 0.8]) * s, 0.55 * s, 0.7 * s), 0.3)
    add(Ellipsoid(hc, ha * s, Rt), 0.3)
    # hollow eyes and mouth: three pits, the shapes set by `face`
    fwd = Rt @ np.array([0, -1.0, 0])
    (ew, eh, ex, et), (mx, mz, mw, mh) = FACES[face]
    pits = [((-ex, 0.18), (ew, eh), -et), ((ex, 0.18), (ew, eh), et), ((mx, mz), (mw, mh), 0)]
    for v, (rw, rh_), rot in pits:
        c = hc + Rt @ (np.array([v[0], 0.0, v[1]]) * s) + fwd * (ha[1] * s * math.sqrt(max(1 - (v[0] / ha[0]) ** 2 - (v[1] / ha[2]) ** 2, 0.05)))
        f.sub(Ellipsoid(c, np.array([rw, 0.42, rh_]) * s, Rt @ rot_matrix(0, rot, 0)), k=0.1 * s)
    return hc + Rt @ np.array([0, 0, ha[2] * s])


def build(seed=6203):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 18.0), config.vox(0.07))
    nz = Noise3(0.5, seed)
    soft = Noise3(0.9, seed + 3)
    G = H + 0.2
    # ---- the felled cedar stump
    sc = np.array([1.4, 2.6])
    ST = G + 7.2  # cut top
    strand = Noise3(0.35, seed + 7)
    def bark(X, Y, Z):  # cedar: long vertical stringy strips, the noise stretched 6x along the trunk
        th = np.arctan2(Y - sc[1], X - sc[0])
        w = strand(X * 1.0, Y * 1.0, Z * 0.16)
        rib = np.abs(np.sin(th * 22 + 2.2 * w))
        return 0.16 * (rib ** 0.5) - 0.1 + 0.035 * nz(X * 2, Y * 2, Z * 0.4)
    root_bark = lambda X, Y, Z: 0.08 * nz(X * 1.5, Y * 1.5, Z * 1.5)  # noqa: E731
    trunk = Displace(Cone(np.array([sc[0], sc[1], G - 0.5]), np.array([sc[0], sc[1], ST + 2.0]), 4.5, 3.9), bark, 0.2)
    lo, hi = trunk.bbox()
    f.add(Func(lambda X, Y, Z: np.maximum(trunk(X, Y, Z), Z - ST), lo, hi), k=0.3)  # flat saw cut
    rng = np.random.default_rng(seed)
    roots = []
    for j, a in enumerate((-100, -40, 15, 70, 140, 200, 250)):  # buttress roots
        r = math.radians(a + rng.uniform(-8, 8))
        d = np.array([math.cos(r), math.sin(r), 0])
        L = rng.uniform(4.5, 7.0)
        p0 = np.array([sc[0], sc[1], G + 2.8]) + d * 3.4
        Q = spline([p0, p0 + d * L * 0.4 + np.array([0, 0, -1.9]), p0 + d * L + np.array([0, 0, -2.9])], 4)
        f.add(Displace(Tube(Q, [max(r, config.fdm_pick(0, 0.62)) for r in (1.3, 1.0, 0.85, 0.7, 0.55, 0.45, 0.38, 0.36, 0.34)]), root_bark, 0.1), k=0.8)
        roots.append(Q)
    # cut top: growth rings, an axe-cut lip and a split
    top = np.array([sc[0], sc[1], ST])
    for r in (0.8, 1.6, 2.4, 3.2):
        f.sub(Torus(top + np.array([0, 0, 0.02]), (0, 0, 1.0), r, 0.11), k=0.03)
    # the hinge: a strip of torn fibres left standing along the back of the cut where the tree fell
    hd = _n((1.0, -0.2, 0))
    hcen = top + np.array([-0.6, 2.5, 0.0])
    f.add(Ellipsoid(hcen + np.array([0, 0, 0.15]), (2.6, 0.55, 0.45), rot_matrix(0, 0, math.degrees(math.atan2(hd[1], hd[0])))), k=0.25)
    for j, t in enumerate(np.linspace(-2.3, 2.3, 11)):
        b0 = hcen + hd * t + np.array([0, 0.1 * ((j % 3) - 1), 0.1])
        ht = 0.9 + 1.3 * abs(math.sin(j * 1.7 + 0.4)) * (1 - 0.6 * abs(t) / 2.3)
        tip = b0 + np.array([0.12 * math.sin(j * 2.3), 0.35 + 0.15 * (j % 2), ht])
        f.add(Cone(b0, tip, config.fdm_pick(0.42, 0.6), rf(0.12)), k=0.12)
    f.sub(Cone(top + np.array([2.6, -2.6, 0.2]), top + np.array([0.4, -0.2, 0.2]), 0.16, 0.05), k=0.03)  # check crack
    # stringy bark strips peeling off the trunk near the cut and curling outward
    tt = config.fdm_pick(0.3, 0.5)
    for a, z0, L in ((205, ST - 4.6, 3.6), (250, ST - 3.9, 2.9), (330, ST - 5.0, 3.9), (35, ST - 4.1, 3.2), (115, ST - 4.4, 3.4)):
        r = math.radians(a)
        d = np.array([math.cos(r), math.sin(r), 0])
        rr = 3.9 + (4.5 - 3.9) * (ST + 2.0 - z0) / (ST + 2.5 - G)  # trunk radius at z0
        pts = []
        for t in np.linspace(0, 1, 12):
            out = 0.0 if t < 0.5 else 1.25 * (t - 0.5) ** 1.5  # the upper end lifts away from the trunk
            pts.append(np.array([sc[0], sc[1], z0]) + d * (rr - 0.05 + out) + np.array([0, 0, L * t - 0.45 * out]))
        tg_side = np.cross(d, (0, 0, 1.0))
        for q0, q1 in zip(pts[:-1], pts[1:]):
            tg = _n(q1 - q0)
            nrm = _n(np.cross(tg_side, tg))
            M = np.stack([tg_side, nrm, tg], 1)
            f.add(Ellipsoid((q0 + q1) / 2, (0.7, tt, np.linalg.norm(q1 - q0) * 0.6 + tt), M), k=0.1)
    # ---- three kodama
    seat = top + np.array([-0.6, -2.9, 0.15])
    rip = Noise3(0.6, seed + 11)
    h1 = _kodama(f, seat, 1.05, tilt=8, turn=-10, sit=True, arms=(40, -10), noise=soft, ripple=rip)
    h2 = _kodama(f, np.array([-3.8, -5.2, G + 0.15]), 1.12, tilt=-22, turn=15, arms=(-30, 60), noise=soft,
                 body=(0.82, 1.28), head=(0.9, 0.95, 1.12), face="tall", ripple=rip)  # taller, thinner
    h3 = _kodama(f, np.array([6.4, -1.2, G + 0.15]), 0.78, tilt=18, turn=-35, arms=(10, 50), noise=soft,
                 body=(1.3, 0.88), head=(1.08, 1.02, 0.92), face="wide", ripple=rip)  # chubby
    # a fourth, tiny kodama perched on the front root
    Q = roots[0]
    qi = len(Q) // 3
    perch = Q[qi] + np.array([0, 0, 0.95])
    h4 = _kodama(f, perch, config.fdm_pick(0.55, 0.62), tilt=-12, turn=25, arms=(60, 20), noise=soft,
                 body=(1.1, 0.95), head=(1.0, 1.0, 1.0), face="round", ripple=rip)
    HEAD_TOP = float(max(h1[2], h2[2], h3[2], h4[2]) - H)
    # ---- moss, a shelf fungus, mushrooms and a cedar sprig
    moss = lambda X, Y, Z: config.fdm_pick(0.18, 0.09) * nz(X * 2, Y * 2, Z * 2)  # noqa: E731
    for (x, y, z, a, b, c) in ((sc[0] - 3.8, sc[1] + 1.0, G + 3.0, 1.2, 1.6, 0.6), (sc[0] + 1.5, sc[1] - 3.9, G + 1.5, 1.4, 0.7, 0.9),
                               (-1.0, -1.5, G + 0.1, 1.6, 1.2, 0.35), (4.0, -5.8, G + 0.1, 1.3, 1.0, 0.3)):
        f.add(Displace(Ellipsoid(np.array([x, y, z]), (a, b, max(c, config.fdm_pick(0, 0.6)))), moss, 0.2), k=0.3)
    sf = np.array([sc[0] + 4.1, sc[1] + 1.0, G + 4.6])
    # shelf fungus: two brackets, each a wavy-edged shelf of lobes with stepped concentric growth zones on top
    out = _n(np.array([sf[0] - sc[0], sf[1] - sc[1], 0]))
    for c0, sz in ((sf, 1.0), (sf + np.array([-0.1, 0.4, -1.1]), 0.75)):
        c0 = c0 - out * 0.4
        for layer, (sc_, dz) in enumerate(((1.0, 0.0), (0.72, 0.17), (0.45, 0.32))):
            for la in (-50, -20, 10, 40):
                r = math.atan2(out[1], out[0]) + math.radians(la)
                ld = np.array([math.cos(r), math.sin(r), 0])
                rad = (1.05 + 0.15 * math.sin(la * 0.11)) * sz * sc_
                f.add(Ellipsoid(c0 + ld * rad * 0.9 + np.array([0, 0, dz * sz]), (rad * 0.85, rad * 0.62, config.fdm_pick(0.3, 0.5) * (1 - 0.2 * layer)),
                                rot_matrix(0, 0, math.degrees(r))), k=0.05 if layer else 0.15)
    f.apply_ops(mushroom_ops(np.array([-6.8, 0.6, G]), (0.1, 0, 1.0), s=1.3))
    f.apply_ops(mushroom_ops(np.array([-6.0, 1.6, G]), (-0.2, 0.1, 1.0), s=0.9))
    f.apply_ops(mushroom_ops(np.array([3.0, -7.2, G]), (0, -0.2, 1.0), s=1.0))
    # a fallen cedar sprig: flattened sprays of scale-leaf fronds, branching twice, lying on the ground
    ft = config.fdm_pick(0.3, 0.5)
    def frond(p0, d, L, w, depth):
        n = max(2, int(L / 0.45))
        yaw = math.degrees(math.atan2(d[1], d[0]))
        for i in range(n):  # beads of overlapping scale leaves, alternating a little to each side
            t = (i + 0.5) / n
            side = np.array([-d[1], d[0], 0]) * (0.08 * (-1) ** i)
            ww = max(w * (1 - 0.45 * t), config.fdm_pick(0.3, 0.5))
            f.add(Ellipsoid(p0 + d * L * t + side, (L / n * 1.05, ww, ft), rot_matrix(0, 0, yaw)), k=0.1)
        if depth:
            for t, sgn in ((0.3, 1), (0.5, -1), (0.7, 1)):
                a = math.radians(48 * sgn)
                dd = np.array([d[0] * math.cos(a) - d[1] * math.sin(a), d[0] * math.sin(a) + d[1] * math.cos(a), 0])
                frond(p0 + d * L * t, dd, L * (0.55 - 0.25 * t), w * 0.8, depth - 1)
    frond(np.array([-1.8, -8.2, G + 0.3]), _n((1.0, -0.12, 0)), 4.8, 0.42, 2)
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
    base, _ = textured_base(META["diam"], "earth", seed=seed)
    return base + m


def measure_height(m):
    """Top of the tallest kodama's head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/kodama.py",
#  "items": [
#   {"id": "detail:kodama", "name": "Kodama", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 14.0, "preview": "dnd-minis/previews/detail/kodama.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["forest"],
#     "features": ["cedar stump", "group of three", "hollow eyes", "round heads", "tilted head"],
#     "origin": ["japanese"],
#     "pose": ["one sitting on a cedar stump, one standing with head tilted, one peeking"],
#     "race": ["kodama"],
#     "role": ["tree spirit"]}}
#  ]}
# ///
