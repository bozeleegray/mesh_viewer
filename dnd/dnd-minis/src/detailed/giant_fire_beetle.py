"""Giant Fire Beetle (new monster), Small, 25 mm base: a dog-sized beetle crawling over the floor of
a mine, its three glowing glands (two above the eyes, one on the abdomen) shown as smooth domed
lenses set in rimmed sockets, the miners' prize.

Body: a domed pair of elytra (wing cases) meeting in a raised suture down the back, each with
rows of punctured striae (resin) and a rolled margin; a broad pronotum shield with a raised rim and
two shallow pits; a head with compound eyes, short clubbed antennae and toothed mandibles. The
glands: two domed lenses on the head above the eyes and one larger lens set into the rear of the
abdomen, peeking from under the elytra tips, each in a raised socket ring.

Legs: six, each coxa, femur, tibia (with a spur row) and a four-segment tarsus ending in a pair of
hooked claws, the beetle mid-stride.

Base (cobblestone, a mine floor): a mine-cart rail segment with two sleepers, a pick head, coal
lumps and a gnawed candle stub.

Realism pass: an elongate ground-beetle build in place of a round dome: the elytra lengthened, with
humeral calli at the shoulders, a scutellum, striae as continuous grooves set with punctures, a
raised suture and a margin bead that follows the actual edge; a trapezoid pronotum, broad behind with
pointed hind angles, a margin bead and a median line; the head sunk into the pronotum with a clypeus
and labrum, faceted eyes, eleven-segment antennae ending in a loose three-segment club and curved
sickle mandibles with an inner tooth; a ventral plate beneath. Legs (arthro.py podomeres, no ball
joints) in an alternating-tripod stride: a broad flattened femur, a tibia widening to its tip with a
spine row and apical spurs, a five-segment tarsus and claws.

Engraved HP 4 (SRD 5.1 Giant Fire Beetle).

Conventions: millimetres, Z up, the beetle faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Sphere, field_from_ops, rot_matrix
from detailed.arthro import Podomere, bead_chain, curve, jointed_ops
from detailed.canine import _n
from detailed.giant_spider import _limb_points
from detailed.imp import _Cyl

META = {"name": "Giant Fire Beetle", "diam": 25.0, "size": "M", "height": 8.0, "color": (122, 96, 80)}
TAGS = {"category": "monster", "race": "giant fire beetle", "creature_type": "beast", "role": "vermin",
        "weapons": ["mandibles"], "gear": ["rail", "pick head", "coal", "candle"], "armor": "none",
        "features": ["glowing glands", "elytra", "mandibles", "antennae", "six legs"], "pose": "crawling"}
TOP = None


def _edge(f, c, a0, a1, n, kx, ky, t_max=8.0):
    """Points on the side wall of a plate: walk out horizontally from c inside it, at angles a0..a1."""
    pts = []
    for a in np.linspace(a0, a1, n):
        p = f.surface_point(c, (kx * math.cos(a), ky * math.sin(a), 0.0), t_max=t_max)
        if p is not None:
            pts.append(p)
    return pts


def _chain(f, pts, r, k, op="add", gap=1.6):
    for p0, p1 in zip(pts[:-1], pts[1:]):
        if np.linalg.norm(p1 - p0) < gap:
            (f.add if op == "add" else f.sub)(Cone(p0, p1, r), k=k)


def build(seed=4):
    global TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.07, 0.08))
    rh, rf = config.r_haft, config.r_feature
    z0 = H + 3.1
    ec, eL = 2.3, 5.7  # elytra centre (y) and half length
    ops = [("add", Ellipsoid((0, ec, z0 + 0.45), (4.0, eL, 2.45)), 0.0),  # elytra: an elongate dome
           ("add", Ellipsoid((0, 2.0, z0 - 0.75), (3.3, 5.0, 1.1)), 0.6),  # ventrites beneath
           ("add", Ellipsoid((0, -3.85, z0 + 0.35), (3.65, 1.45, 1.75)), 0.45),  # pronotum, broad behind
           ("add", Ellipsoid((0, -4.9, z0 + 0.15), (2.85, 1.3, 1.55)), 0.6),  # narrowing to the front
           ("add", Ellipsoid((0, -6.55, z0 - 0.35), (2.1, 1.45, 1.2)), 0.45),  # head, sunk into the pronotum
           ("add", Ellipsoid((0, -7.75, z0 - 0.45), (1.3, 0.55, 0.6)), 0.3)]  # clypeus and labrum
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid((sx * 2.6, -1.7, z0 + 1.2), (0.85, 1.2, 0.55)), 0.9))  # humeral callus
        ops.append(("add", Cone((sx * 3.25, -3.35, z0 + 0.25), (sx * 3.75, -2.6, z0 + 0.15), 0.55, rf(0.2)), 0.25))  # pronotal hind angle
    # ---- legs mid-stride (alternating tripods): trochanter, a broad flattened femur, a tibia widening
    # to its tip, and a five-segment tarsus
    legs = []
    for sx in (1, -1):
        for j, (yh, yaw, ys, ph) in enumerate(((-4.6, -48, -6, 1), (-2.4, 8, 6, -1), (-0.4, 48, 8, 1))):
            if sx > 0:
                st = 9 * ph
                pts = _limb_points((1.6, yh, z0 - 1.35), 1, yaw + st, ys, [0.6, 2.5 + 0.2 * j, 2.5 + 0.25 * j, 2.0 + 0.15 * j],
                                   [-15, 22], H + 0.45, tar_rel=40.0)
            else:  # the other tripod: the left leg's stride mirrored and reversed
                pts = None
            if pts is None:
                st = -9 * ph
                pts = _limb_points((1.6, yh, z0 - 1.35), 1, yaw + st, ys, [0.6, 2.5 + 0.2 * j, 2.5 + 0.25 * j, 2.0 + 0.15 * j],
                                   [-15, 22], H + 0.45, tar_rel=40.0)
                pts = [p * np.array([-1.0, 1, 1]) for p in pts]
            tar = [pts[-2] + (pts[-1] - pts[-2]) * t for t in (0.0, 0.25, 0.43, 0.6, 0.76, 1.0)]  # tarsomeres
            chain = pts[:-1] + tar[1:]
            prof = [(0.62, 0.65, 0.58, 0.5), (0.55, 0.85, 0.6, 0.45), (0.48, 0.56, 0.68, 0.8),
                    (0.5, 0.52, 0.5, 0.6), (0.48, 0.5, 0.48, 0.6), (0.47, 0.49, 0.47, 0.6), (0.46, 0.5, 0.48, 0.6),
                    (0.45, 0.46, 0.45, 0.5)]
            jointed_ops(ops, chain, prof, flat=[1.0, 0.6, 0.7, 0.8, 0.8, 0.8, 0.8, 1.0], k_base=0.2, membrane=0.85)
            legs.append((pts, sx))
    f = field_from_ops(ops, h, pad=1.4)
    # ---- elytra: raised suture, scutellum, rolled epipleural margin, striae as grooves set with punctures
    sut = []
    for t in np.linspace(ec - eL + 0.5, ec + eL - 0.4, 30):
        p = f.surface_point((0, t, z0), (0, 0, 1), t_max=5.0)
        if p is not None:
            sut.append(p)
    _chain(f, sut, config.fdm_pick(0.26, 0.42), 0.12)
    p = f.surface_point((0, -2.55, z0), (0, 0, 1), t_max=5.0)
    if p is not None:
        f.add(Cone(p + (0, -0.45, -0.15), p + (0, 0.7, -0.15), 0.6, rf(0.2)), k=0.15)  # scutellum
    margin = _edge(f, np.array([0, ec, z0 - 0.15]), -math.pi * 0.42, math.pi * 1.42, 44, 1.0, 1.4)
    _chain(f, margin, config.fdm_pick(0.3, 0.45), 0.2)
    if not config.FDM:
        for sx in (-1, 1):
            for row in (0.75, 1.5, 2.25, 3.0):
                line = []
                for t in np.linspace(-0.86, 0.9, 26):
                    o = np.array([sx * row * (1 - t * t) ** 0.5, ec + t * eL * 0.98, z0])
                    q = f.surface_point(o, (0, 0, 1), t_max=5.0)
                    if q is not None:
                        line.append(q)
                _chain(f, line, 0.11, 0.05, op="sub", gap=0.9)  # stria
                for q in line[1:-1:2]:
                    f.sub(Sphere(q, 0.16), k=0.02)  # punctures along it
    # ---- pronotum: margin bead, median line, two shallow pits
    rim = _edge(f, np.array([0, -4.3, z0 + 0.25]), 0, 2 * math.pi, 40, 1.0, 0.6)
    _chain(f, rim + rim[:1], config.fdm_pick(0.24, 0.42), 0.2, gap=1.4)
    if not config.FDM:
        a = f.surface_point((0, -5.6, z0), (0, 0, 1), t_max=4.0)
        b = f.surface_point((0, -2.9, z0), (0, 0, 1), t_max=4.0)
        if a is not None and b is not None:
            f.sub(Cone(a, b, 0.12), k=0.06)
    for sx in (-1, 1):
        p = f.surface_point((sx * 1.6, -4.0, z0), (0, 0, 1), t_max=4.0)
        if p is not None:
            f.sub(Sphere(p + np.array([0, 0, 0.2]), 0.45), k=0.1)
    # ---- head: compound eyes, glands, clubbed antennae, sickle mandibles
    hc = np.array([0, -6.55, z0 - 0.35])
    glands = []
    for sx in (-1, 1):
        e = hc + np.array([sx * 1.85, -0.25, 0.15])
        f.add(Ellipsoid(e, (0.62, 0.78, 0.72)), k=0.1)  # compound eye
        if not config.FDM:
            for i in range(12):
                th, ph = (i % 4) * 0.45 - 0.7, (i // 4) * 0.5 - 0.5
                dv = _n(np.array([sx * math.cos(ph) * math.cos(th), math.sin(th), math.sin(ph)]))
                q = f.surface_point(e, dv, t_max=2.0)
                if q is not None:
                    f.sub(Sphere(q + dv * 0.07, 0.11), k=0.02)
        glands.append((hc + np.array([sx * 1.05, 0.25, 1.2]), 0.72))
        # antenna: eleven segments from in front of the eye, the last three a loose club
        a0 = hc + np.array([sx * 1.45, -1.05, 0.15])
        pts = curve(a0, a0 + np.array([sx * 1.4, -1.2, 0.9]), a0 + np.array([sx * 2.8, -2.1, 0.3]), 11)
        f.add(bead_chain(pts, [0.42, 0.36, 0.34, 0.34, 0.34, 0.35, 0.36, 0.38, 0.5, 0.55, 0.52]), k=0.05)
        # mandible: a curved sickle with an inner tooth
        m0 = hc + np.array([sx * 0.85, -1.35, -0.55])
        m1 = m0 + np.array([sx * 0.35, -1.0, 0.0])
        m2 = m0 + np.array([-sx * 0.55, -1.75, -0.1])
        f.add(Podomere(m0, m0 + (m1 - m0) * 0.6, 0.5, 0.55, 0.45, 0.5, up=(0, 0, 1.0), flat=0.65, neck=1.0, rim=1.0), k=0.1)
        for a_, b_, c_ in [(m0 + (m1 - m0) * 0.5, m1, m2)]:
            pts = curve(a_, b_, c_, 6)
            for i, (p0, p1) in enumerate(zip(pts[:-1], pts[1:])):
                f.add(Cone(p0, p1, rh(0.42 - 0.04 * i) if i < 4 else rf(0.3 - 0.04 * (i - 4)), rf(0.38 - 0.05 * i)), k=0.04)
        q = m0 + (m1 - m0) * 0.75
        f.add(Cone(q, q + np.array([-sx * 0.45, -0.15, 0]), rf(0.2), rf(0.1)), k=0.03)  # inner tooth
    glands.append((np.array([0, ec + eL - 0.2, z0 - 0.75]), 1.0))  # abdominal gland under the elytra tips
    for g, r in glands:
        f.add(Sphere(g, r), k=0.1)  # lens dome
        nrm = _n(g - np.array([0, ec if g[1] > 0 else -6.55, z0 - 0.6]))
        u = _n(np.cross(nrm, (1.0, 0, 0)))
        v = np.cross(nrm, u)
        ring = [g - nrm * 0.35 * r + (u * math.cos(a) + v * math.sin(a)) * r * 1.05 for a in np.linspace(0, 2 * math.pi, 21)]
        for p0, p1 in zip(ring[:-1], ring[1:]):
            f.add(Cone(p0, p1, config.fdm_pick(0.22, 0.4)), k=0.08)  # socket ring
    # ---- tibial spines along the outer edge, apical spurs, tarsal claws
    for pts, sx in legs:
        kn, an, ft = pts[2], pts[3], pts[4]
        dt = _n(an - kn)
        out = np.array([sx * 1.0, 0, 0.3])
        out = _n(out - dt * (out @ dt))
        if not config.FDM:
            for t in (0.3, 0.5, 0.7):
                q = kn + (an - kn) * t + out * 0.45
                f.add(Cone(q, q + _n(out + dt * 0.8) * 0.45, rf(0.13), rf(0.08)), k=0.02)
        for cs in (-1, 1):
            sd = _n(np.cross(dt, (0, 0, 1.0))) * cs
            f.add(Cone(an, an + _n(dt + sd * 0.6) * 0.55, rf(0.16), rf(0.1)), k=0.03)  # apical spurs
            df = _n(ft - an)
            f.add(Cone(ft, ft + _n(df + np.array([0, 0, -0.7]) + _n(np.cross(df, (0, 0, 1.0))) * cs * 0.6) * 0.5,
                       rh(0.25), rf(0.1)), k=0.03)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    top = f.surface_point((0, ec, z0), (0, 0, 1), t_max=5.0)
    TOP = float(top[2] - H) if top is not None else None
    m_body = f.to_manifold()
    # ---- mine floor: rail and sleepers, pick head, coal, candle stub
    T = H + 0.1
    gops = []
    for x in (-10.0, -6.4):
        gops.append(("add", Box((x, 0.0, T + 0.5), (config.fdm_pick(0.35, 0.55), 6.3, 0.5), 0.08), 0.0))  # rails
    for y in (-3.6, 3.6):
        gops.append(("add", Box((-8.2, y, T + 0.25), (2.6, 0.7, 0.3), 0.1), 0.05))  # sleepers
    pc = np.array([5.0, -8.6, T + 0.5])  # pick head
    gops.append(("add", Cone(pc + np.array([-2.4, 0.4, 0]), pc + np.array([2.4, -0.4, 0]), 0.5, config.fdm_pick(0.25, 0.5)), 0.0))
    gops.append(("add", _Cyl(pc, np.array([0, 0, 1.0]), 0.7, 0.45, 0.1), 0.2))
    rng = np.random.default_rng(seed)
    for k in range(5):  # coal lumps
        c = np.array([7.0 + rng.uniform(-1.6, 1.6), 6.8 + rng.uniform(-1.4, 1.4), T + 0.4])
        gops.append(("add", Box(c, (0.6, 0.5, 0.45), 0.1, rot_matrix(rng.uniform(0, 40), rng.uniform(0, 40), rng.uniform(0, 90))), 0.05))
    cc = np.array([2.0, 9.6, T])  # gnawed candle stub
    gops.append(("add", _Cyl(cc + np.array([0, 0, 0.9]), np.array([0, 0, 1.0]), 0.7, 0.9, 0.1), 0.0))
    gops.append(("sub", Sphere(cc + np.array([0.6, -0.4, 1.8]), 0.6), 0.1))
    gf = field_from_ops(gops, config.vox(0.08), pad=0.6)
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(gf.grid()[2], gf.d.shape)).astype(np.float32)
    base, _ = textured_base(D, "cobblestone", seed=seed)
    return base + gf.to_manifold() + m_body


def measure_height(m):
    """Top of the elytra above the base top."""
    return TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), TOP, time.time() - t)
