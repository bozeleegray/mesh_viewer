"""Giant Fire Beetle (new monster), Small, 25 mm base: a dog-sized beetle crawling over the floor of
a mine, its three glowing glands (two above the eyes, one on the abdomen), the miners' prize, cut to flat facets like
gems (`Lens`), each in a raised rim with a lower halo ring outside it.

Body: a pair of elytra (wing cases) built as shells of their own, standing off the abdomen, tilted up behind and parted
at the tips so that the abdominal gland shows from above; a raised suture, a bead along each margin and smooth bands
between grooved, punctured striae (resin); a broad pronotum with a raised rim, a median line and two shallow pits; a
head with compound eyes, a separate clypeus and labrum, antennae ending in a club of three plates, and stout toothed
mandibles, the left crossing over the right.

Legs: six, mid-stride: a short stout femur, a flat tibia widening to its tip with spines and spurs, five flared
tarsomeres and a pair of claws.

Base (cobblestone, a mine floor): a rail pair on two sleepers with a cart wheel fallen against it, spilled ore, a pick
head and a miner's helmet with its candle.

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
from scipy.ndimage import map_coordinates

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import FAR, Box, Cone, Ellipsoid, Func, Sphere, field_from_ops, rot_matrix, smin
from detailed.arthro import Podomere, bead_chain, curve, jointed_ops
from detailed.canine import _n
from detailed.giant_spider import _limb_points
from detailed.imp import _Cyl
from detailed.undead import RoundCone, Tube

META = {"name": "Giant Fire Beetle", "diam": 25.0, "size": "M", "height": 8.0, "color": (122, 96, 80)}
TAGS = {"category": "monster", "race": "giant fire beetle", "creature_type": "beast", "role": "vermin",
        "weapons": ["mandibles"], "gear": ["rail", "cart wheel", "ore", "pick head", "helmet", "candle"], "armor": "none",
        "features": ["glowing glands", "elytra", "mandibles", "antennae", "six legs"], "pose": "crawling"}
TOP = None


class Lens(Func):
    """Glowing gland: a dome of radius r cut to flat facets (planes tangent to it at n evenly spread directions),
    so it catches the light like a cut stone."""

    def __init__(self, c, r, n=46, seed=0):
        c = np.asarray(c, float)
        i = np.arange(n) + 0.5
        ph, th = np.arccos(1 - 2 * i / n), math.pi * (1 + 5 ** 0.5) * i + seed
        N = np.stack([np.cos(th) * np.sin(ph), np.sin(th) * np.sin(ph), np.cos(ph)], 1)

        def fn(X, Y, Z):
            d = None
            for nx, ny, nz in N:
                v = (X - c[0]) * nx + (Y - c[1]) * ny + (Z - c[2]) * nz - r
                d = v if d is None else np.maximum(d, v)
            return d
        super().__init__(fn, c - 1.25 * r, c + 1.25 * r)


def _smooth(pts, n=3, closed=False):
    """Iron the voxel steps out of a path read off the surface."""
    P = np.array(pts)
    for _ in range(n):
        if closed:
            P = (np.roll(P, 1, 0) + 2 * P + np.roll(P, -1, 0)) / 4
        else:
            P[1:-1] = (P[:-2] + 2 * P[1:-1] + P[2:]) / 4
    return P


def _band(f, pts, r, k, op="add", closed=False, gap=1.6, offset=0.0):
    """A bead (add) or groove (sub) along pts as one seamless tube, split where the path jumps. r: a radius or
    one per point."""
    if len(pts) < 3:
        return
    P = _smooth(pts, closed=closed)
    if closed:
        P = np.vstack([P, P[:1]])
    rs = list(np.broadcast_to(r, (len(P),))) if np.ndim(r) == 0 else list(r)
    i0 = 0
    for i in range(1, len(P) + 1):
        if i == len(P) or np.linalg.norm(P[i] - P[i - 1]) > gap:
            if i - i0 > 1:
                (f.add if op == "add" else f.sub)(Tube(P[i0:i], rs[i0:i]), k=k)
            i0 = i


def _edge(f, c, a0, a1, n, kx, ky, t_max=8.0):
    """Points on the side wall of a plate: walk out horizontally from c inside it, at angles a0..a1."""
    pts = []
    for a in np.linspace(a0, a1, n):
        p = f.surface_point(c, (kx * math.cos(a), ky * math.sin(a), 0.0), t_max=t_max)
        if p is not None:
            pts.append(p)
    return pts


def _socket(f, g, nrm, r):
    """Raised rim round a gland and a lower halo ring outside it."""
    u = _n(np.cross(nrm, (1.0, 0.2, 0)))
    v = np.cross(nrm, u)
    ts = np.linspace(0, 2 * math.pi, 33)
    ring = lambda rr, dz: [g + nrm * dz + (u * math.cos(t) + v * math.sin(t)) * rr for t in ts]  # noqa: E731
    f.add(Tube(ring(r * 1.02, r * 0.12), [config.fdm_pick(0.27, 0.42)] * 33), k=0.06)
    f.add(Tube(ring(r * 1.02 + config.fdm_pick(0.42, 0.55), -r * 0.12), [config.fdm_pick(0.26, 0.42)] * 33), k=0.15)


def _wheel(gops, c, ax, R, rng):
    """Mine-cart wheel: a flanged iron rim, a hub and five spokes, one of them broken off short."""
    ax = _n(ax)
    u = _n(np.cross(ax, (0.2, 0.1, 1.0)))
    v = np.cross(ax, u)
    c = np.asarray(c, float)
    fp = config.fdm_pick
    ts = np.linspace(0, 2 * math.pi, 41)
    pt = lambda r, t, z=0.0: c + (u * math.cos(t) + v * math.sin(t)) * r + ax * z  # noqa: E731
    gops.append(("add", Tube([pt(R, t) for t in ts], [fp(0.4, 0.52)] * 41), 0.0))
    gops.append(("add", Tube([pt(R + 0.25, t, 0.3) for t in ts], [fp(0.3, 0.5)] * 41), 0.06))  # flange
    gops.append(("add", _Cyl(c, ax, 0.72, fp(0.5, 0.6), 0.15), 0.0))
    if not config.FDM:
        gops.append(("sub", _Cyl(c + ax * 0.6, ax, 0.32, 0.4, 0.05), 0.03))  # axle hole
    for i in range(5):
        t = 2 * math.pi * i / 5 + 0.35
        gops.append(("add", Cone(c, pt(R if i != 1 else R * 0.62, t), fp(0.32, 0.5)), 0.08))


def _miners_helmet(gops, c, yaw):
    """Leather miner's helmet dropped on its brim, a candle stuck to its front."""
    R = rot_matrix(-9, 7, yaw)
    P = lambda q: np.asarray(c, float) + R @ np.asarray(q, float)  # noqa: E731
    fp = config.fdm_pick
    gops.append(("add", Ellipsoid(P((0, 0, 0.1)), (1.45, 1.65, 1.95), R), 0.0))
    gops.append(("add", _Cyl(P((0, 0, 0)), R @ np.array([0, 0, 1.0]), 2.15, fp(0.3, 0.45), 0.15), 0.12))  # brim
    gops.append(("add", Tube([P((0, 1.75 * math.cos(t), 0.1 + 2.02 * math.sin(t))) for t in np.linspace(0.2, math.pi - 0.2, 15)],
                             [fp(0.3, 0.5)] * 15), 0.12))  # crown seam
    gops.append(("add", Cone(P((0, -1.55, 0.9)), P((0, -1.75, 2.7)), fp(0.42, 0.55)), 0.08))  # candle
    gops.append(("add", Ellipsoid(P((0, -1.5, 0.95)), (0.75, 0.6, 0.45), R), 0.15))  # the clay that holds it


def build(seed=4):
    global TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.07, 0.08))
    rh, rf, fp = config.r_haft, config.r_feature, config.fdm_pick
    z0 = H + 2.9
    ec, eL = 1.7, 5.4  # elytra centre (y) and half length
    ops = [("add", Ellipsoid((0, 2.6, z0 - 0.35), (3.2, 6.1, 1.65)), 0.0),  # abdomen, reaching out behind the elytra
           ("add", Ellipsoid((0, -3.85, z0 + 0.35), (3.65, 1.45, 1.75)), 0.3),  # pronotum, broad behind
           ("add", Ellipsoid((0, -4.9, z0 + 0.15), (2.85, 1.3, 1.55)), 0.6),  # narrowing to the front
           ("add", Ellipsoid((0, -6.7, z0 - 0.3), (2.35, 1.5, 1.25)), 0.4),  # head, sunk into the pronotum
           ("add", Box((0, -8.0, z0 - 0.35), (1.25, 0.55, 0.42), 0.3, rot_matrix(18, 0, 0)), 0.18),  # clypeus
           ("add", Box((0, -8.6, z0 - 0.6), (0.9, 0.42, 0.32), 0.25, rot_matrix(26, 0, 0)), 0.06)]  # labrum
    for sx in (-1, 1):
        ops.append(("add", Cone((sx * 3.25, -3.35, z0 + 0.25), (sx * 3.75, -2.6, z0 + 0.15), 0.55, rf(0.2)), 0.25))  # pronotal hind angle
    # ---- legs mid-stride (alternating tripods): trochanter, a short stout femur, a flat tibia widening to its
    # tip, and five tarsomeres each flared over the next
    legs = []
    for sx in (1, -1):
        for j, (yh, yaw, ys, ph) in enumerate(((-4.4, -46, -6, 1), (-2.2, 6, 6, -1), (0.0, 46, 8, 1))):
            st = 9 * ph * sx
            pts = _limb_points((1.7, yh, z0 - 1.05), 1, yaw + st, ys, [0.6, 2.1 + 0.15 * j, 2.2 + 0.2 * j, 2.2 + 0.1 * j],
                               [-15, 20], H + 0.42, tar_rel=48.0)
            if sx < 0:
                pts = [p * np.array([-1.0, 1, 1]) for p in pts]
            tar = [pts[-2] + (pts[-1] - pts[-2]) * t for t in (0.0, 0.26, 0.46, 0.64, 0.8, 1.0)]
            chain = pts[:-1] + tar[1:]
            prof = [(0.7, 0.75, 0.68, 0.5), (0.7, 1.12, 0.72, 0.45), (0.5, 0.68, 0.98, 0.8)] \
                + [(0.44, 0.5, 0.62, 0.55), (0.42, 0.48, 0.6, 0.55), (0.42, 0.47, 0.57, 0.55), (0.42, 0.46, 0.55, 0.55), (0.42, 0.45, 0.48, 0.5)]
            jointed_ops(ops, chain, prof, flat=[1.0, 0.66, 0.5, 0.8, 0.8, 0.8, 0.8, 1.0], k_base=0.2, membrane=0.8)
            legs.append((pts, sx))
    f = field_from_ops(ops, h, pad=1.8)
    # ---- elytra: a pair of wing cases of their own, standing off the abdomen, tilted up behind and parted at
    # the tips over the gland
    cases = []
    for sx in (-1, 1):
        R = rot_matrix(5.5, 0, -sx * 5.0)
        cases.append(Ellipsoid((sx * 1.05, ec, z0 + 0.5), (3.15, eL, 2.35), R))
    under = Ellipsoid((0, ec + 1.2, z0 - 1.75), (6.0, eL + 3.5, 1.35))  # hollows their underside clear of the body
    ef = field_from_ops([("add", cases[0], 0.0), ("add", cases[1], 0.12)]
                        + [("add", Ellipsoid((sx * 2.7, -2.0, z0 + 1.1), (0.95, 1.3, 0.6)), 0.8) for sx in (-1, 1)]  # humeral calli
                        + [("sub", under, 0.25),
                           ("sub", RoundCone((0, ec + 2.6, z0 + 3.4), (0, ec + eL + 1.4, z0 + 1.6), 0.25, 1.75), 0.2)], h, pad=1.0)
    top_of = lambda x, y: ef.surface_point((x, y, z0 + 0.1), (0, 0, 1), t_max=5.0)  # noqa: E731
    sut = [p for p in (top_of(0.0, t) for t in np.linspace(ec - eL + 0.9, ec + 2.7, 30)) if p is not None]
    _band(ef, sut, fp(0.3, 0.45), 0.15)  # raised suture
    for sx in (-1, 1):  # bead along each parted tip
        tipb = [p for p in (top_of(sx * (0.35 + 0.30 * (t - ec - 2.4)), t) for t in np.linspace(ec + 2.7, ec + eL - 0.3, 14)) if p is not None]
        _band(ef, tipb, fp(0.28, 0.45), 0.12)
    margin = _edge(ef, np.array([0, ec, z0 + 0.05]), -math.pi * 0.36, math.pi * 0.40, 40, 1.0, 1.4)
    for sx in (-1, 1):
        _band(ef, [p * np.array([sx, 1, 1]) for p in margin], fp(0.36, 0.5), 0.2)  # rolled margin, one bead a side
    p = top_of(0, -2.65)
    if p is not None:
        ef.add(Cone(p + (0, -0.45, -0.15), p + (0, 0.7, -0.15), 0.65, rf(0.2)), k=0.12)  # scutellum
    if not config.FDM:  # striae: grooves set with punctures, the intervals between them left as smooth bands
        for sx in (-1, 1):
            for row in (0.85, 1.65, 2.45, 3.2):
                line = [q for q in (top_of(sx * (row * (1 - t * t) ** 0.5 + 0.35 * (t + 0.8) * 0.5), ec + t * eL * 0.98)
                                    for t in np.linspace(-0.84, 0.86, 30)) if q is not None]
                _band(ef, line, [0.17] * len(line), 0.16, op="sub", gap=0.9)
                for q in _smooth(line)[2:-2:3] if len(line) > 6 else []:
                    ef.sub(Sphere(q, 0.2), k=0.03)
    f.d = smin(f.d, _resample(ef, f), 0.05).astype(np.float32)
    # ---- pronotum: margin bead, median line, two shallow pits
    rim = _edge(f, np.array([0, -4.3, z0 + 0.25]), math.pi, 2 * math.pi, 34, 1.0, 0.6)
    _band(f, rim, fp(0.27, 0.45), 0.18, gap=1.4)
    if not config.FDM:
        ml = [p for p in (f.surface_point((0, y, z0), (0, 0, 1), t_max=4.0) for y in np.linspace(-5.7, -2.95, 14)) if p is not None]
        _band(f, ml, [0.14] * len(ml), 0.08, op="sub")
    for sx in (-1, 1):
        p = f.surface_point((sx * 1.7, -3.9, z0), (0, 0, 1), t_max=4.0)
        if p is not None:
            f.sub(Sphere(p + np.array([0, 0, 0.25]), 0.55), k=0.12)
    # ---- head: compound eyes, clubbed antennae, crossing mandibles
    hc = np.array([0, -6.7, z0 - 0.3])
    glands = []
    for sx in (-1, 1):
        e = hc + np.array([sx * 2.15, -0.35, -0.05])
        f.add(Ellipsoid(e, (0.62, 0.8, 0.7)), k=0.08)  # compound eye
        if not config.FDM:
            for i in range(12):
                th, ph = (i % 4) * 0.45 - 0.7, (i // 4) * 0.5 - 0.5
                dv = _n(np.array([sx * math.cos(ph) * math.cos(th), math.sin(th), math.sin(ph)]))
                q = f.surface_point(e, dv, t_max=2.0)
                if q is not None:
                    f.sub(Sphere(q + dv * 0.07, 0.11), k=0.02)
        glands.append((hc + np.array([sx * 1.15, 0.15, 1.15]), 1.02, _n((sx * 0.45, -0.35, 1.0))))
        # antenna: eight slim segments, then a club of three broad, flat plates set apart
        a0 = hc + np.array([sx * 1.75, -1.15, 0.0])
        pts = curve(a0, a0 + np.array([sx * 1.3, -0.9, 0.9]), a0 + np.array([sx * 2.1, -1.5, 0.75]), 8)
        f.add(bead_chain(pts, [0.42] + [0.33] * 7), k=0.05)
        dv = _n(pts[-1] - pts[-2] + np.array([sx * 0.25, -0.1, 0.0]))
        q = pts[-1]
        for i, (r, ln) in enumerate(((0.62, 0.55), (0.72, 0.55), (0.6, 0.62))):
            f.add(Podomere(q - dv * 0.08, q + dv * ln, r * 0.62, r, r * 0.95, 0.75, up=(0, 0, 1.0), flat=0.7, neck=0.8, rim=0.85), k=0.02)
            q = q + dv * ln
        # mandible: a stout curved sickle with two inner teeth, the left passing over the right
        m0 = hc + np.array([sx * 1.05, -1.25, -0.6])
        lift = 0.42 * sx
        ctl = (m0, m0 + np.array([sx * 1.0, -1.35, 0.25 * lift]), m0 + np.array([-sx * 1.55, -2.35, lift]))
        pts = curve(*ctl, 14)
        rs = [max(0.66 * (1 - 0.62 * (i / 14) ** 1.4), fp(0.3, 0.5)) for i in range(15)]
        f.add(Tube(pts, rs, exact=True), k=0.1)
        for i, ln in ((6, 0.75), (9, 0.6)):
            inn = _n(np.array([-sx * 1.0, 0.35, 0.0]))
            f.add(Cone(pts[i], pts[i] + inn * (rs[i] + ln * 0.5), rf(0.32), rf(0.12)), k=0.05)
    gab = np.array([0, ec + eL + 0.55, z0 + 0.45])  # abdominal gland, in the gap between the elytra tips
    glands.append((gab, 1.6, _n((0, 0.5, 1.0))))
    f.add(Ellipsoid(gab - (0, 0.3, 0.9), (2.0, 1.6, 1.0)), k=0.5)  # the segment that carries it
    for i, (g, r, nrm) in enumerate(glands):
        _socket(f, g, nrm, r)
        f.add(Lens(g, r, n=30 if r < 1.3 else 44, seed=i), k=0.0)
    # ---- tibial spines along the outer edge, apical spurs, tarsal claws
    for pts, sx in legs:
        kn, an, ft = pts[2], pts[3], pts[4]
        dt = _n(an - kn)
        sd = _n(np.cross(dt, (0, 0, 1.0)))
        if not config.FDM:
            for t in (0.38, 0.62):
                for cs in (-1, 1):
                    q = kn + (an - kn) * t + sd * cs * (0.45 + 0.4 * t)
                    f.add(Cone(q, q + _n(sd * cs + dt * 0.9) * 0.6, rf(0.2), rf(0.1)), k=0.04)
        for cs in (-1, 1):
            q = an + sd * cs * 0.5
            f.add(Cone(q, q + _n(dt + sd * cs * 0.5) * 0.65, fp(0.3, 0.5), rf(0.1)), k=0.04)  # apical spurs
            df = _n((ft - an) * np.array([1, 1, 0.3]))
            f.add(Cone(ft, ft + _n(df + np.array([0, 0, -0.45]) + _n(np.cross(df, (0, 0, 1.0))) * cs * 0.75) * 0.75,
                       rh(0.3), rf(0.12)), k=0.03)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    top = f.surface_point((0.8, ec, z0), (0, 0, 1), t_max=5.0)
    TOP = float(top[2] - H) if top is not None else None
    m_body = f.to_manifold()
    # ---- mine floor: rail and sleepers with a cart wheel fallen against it, spilled ore, pick head, helmet
    T = H + 0.1
    rng = np.random.default_rng(seed)
    gops = []
    for x in (-10.0, -6.4):
        yr = 5.6 if x < -8 else 6.3
        gops.append(("add", Box((x, -0.4, T + 0.5), (fp(0.35, 0.55), yr, 0.5), 0.08), 0.0))  # rails
    for y in (-3.8, 2.6):
        gops.append(("add", Box((-8.2, y, T + 0.25), (2.6, 0.7, 0.3), 0.1), 0.05))  # sleepers
    _wheel(gops, (-6.6, 7.0, T + 1.55), (0.45, -0.35, 1.0), 2.35, rng)
    pc = np.array([8.3, -6.0, T + 0.5])  # pick head
    pd = _n((0.62, 0.78, 0))
    pn = np.array([-pd[1], pd[0], 0])
    gops.append(("add", Tube([pc + pd * x + pn * 0.09 * x * x for x in np.linspace(-2.5, 2.5, 13)],
                             [fp(0.3, 0.5) + 0.22 * (1 - abs(t)) for t in np.linspace(-1, 1, 13)]), 0.0))
    gops.append(("add", _Cyl(pc, np.array([0, 0, 1.0]), 0.75, 0.5, 0.1), 0.15))
    for (x, y, r) in ((6.6, 7.2, 1.05), (8.2, 6.0, 0.85), (5.0, 8.7, 0.8), (7.9, 7.9, 0.7), (6.7, 5.4, 0.6), (9.6, 4.3, 0.65), (3.7, 9.9, 0.55)):  # ore
        gops.append(("add", Lens((x, y, T + 0.45 * r), r, n=11, seed=x), 0.0))
    _miners_helmet(gops, (9.2, 0.6, T + 0.45), 62.0)
    gf = field_from_ops(gops, config.vox(0.08), pad=0.6)
    gx, gy, gz = gf.grid()
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(gz, gf.d.shape)).astype(np.float32)
    base, _ = textured_base(D, "cobblestone", seed=seed)
    return base + gf.to_manifold() + m_body


def _resample(src, dst):
    """Field src read on the grid of dst (FAR outside src's box)."""
    c = [(a - src.lo[i]) / src.h for i, a in enumerate(dst.axes())]
    out = np.full(dst.d.shape, FAR, np.float32)
    ix = [np.nonzero((v >= 0) & (v <= src.n[i] - 1))[0] for i, v in enumerate(c)]
    G = np.meshgrid(*[v[i] for v, i in zip(c, ix)], indexing="ij")
    out[np.ix_(*ix)] = map_coordinates(src.d, G, order=1, mode="nearest")
    return out


def measure_height(m):
    """Top of the elytra above the base top."""
    return TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/giant_fire_beetle.py",
#  "items": [
#   {"id": "detail:giant_fire_beetle", "name": "Giant Fire Beetle", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 8.0, "preview": "dnd-minis/previews/detail/giant_fire_beetle.jpg", "hp": 4, "armor_class": 13, "challenge": 0.0, "stat_block": "Giant Fire Beetle (SRD 5.1)", "engraved": "HP 4",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["slashing"],
#     "environment": ["caves", "underdark"],
#     "features": ["antennae", "elytra", "glowing glands", "mandibles", "six legs"],
#     "gear": ["candle", "cart wheel", "helmet", "ore", "pick head", "rail"],
#     "pose": ["crawling"],
#     "race": ["giant fire beetle"],
#     "role": ["vermin"],
#     "weapons": ["mandibles"]}}
#  ]}
# ///
