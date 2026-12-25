"""Giant Wasp (new monster), Medium, 25 mm base: a dog-sized wasp landed on a boulder, wings raised
in a V over its back, the abdomen curled down with the sting out, antennae swept forward.

Body: a head with large kidney-shaped compound eyes (faceted on resin), three ocelli on the crown,
toothed mandibles and two elbowed antennae; a domed thorax; a thin waist (petiole); a heavy
pointed abdomen of six overlapping banded segments, each band a raised rim (the stripes), curled
down at the tip to a sting.

Wings: two pairs raised in a V, each a thin leaf-shaped membrane (0.8 mm, 1.2 mm FDM) with a
thickened leading edge, a dark stigma spot and raised veins branching toward the tip; the hind
wing smaller and tucked beneath.

Legs: six, each coxa, femur, tibia with a spur and a three-segment tarsus ending in a pair of
hooked claws, gripping the boulder.

Base (rocky): the boulder, a broken paper-nest fragment of hexagonal cells, pebbles.

Realism pass: held lower on shorter, properly jointed legs (coxa, trochanter, flattened femur, tibia
with paired spurs and a five-segment tarsus, arthro.py podomeres with narrow articulations instead of
balls and straight sticks), the feet placed on the boulder by solving each leg to the rock surface.
A segmented mesosoma (pronotal collar, mesoscutum with notauli, scutellum behind a suture, metanotum,
propodeum, tegulae over the wing bases) in place of one ball. The gaster is six tergites telescoped
one into the next, each tucked under the rim of the one in front, instead of stacked rings of beads.
Head: kidney-shaped eyes with the emargination notch, a clypeus plate, broad toothed mandibles, and
elbowed antennae (a long scape, then an eleven-segment flagellum). Wings: a proper forewing outline
(narrow base, broad middle, rounded tip) with a thinner costa, the stigma and closed venation cells
(marginal, submarginal, discal) on both faces; a simpler hind wing.

Detail pass (#57, Personal#652): a lower crouch on shorter legs with thicker, flattened femori and
a heavier trochanter; broader hind wings tucked under the forewings with a raised hamuli line (a row of
hook beads on resin) along their leading edge, both pairs turned a little back so they read broad in
profile; larger three-toothed mandibles; antennae thickening to blunt knobs; a furrow behind the pronotal
collar and a fine pile texture over the mesothorax (resin); gaster tergites with a recessed dark band
and a raised pale band each, the gaster curled harder under, and a paired sheath cupping the sting.
Base: a smaller boulder, a torn-down nest chunk (two layered combs of open cells on a pedicel, half
wrapped in a curved scrap of striped envelope), and a dead beetle on its back with legs curled up.

Engraved HP 13 (SRD 5.1 Giant Wasp).

Conventions: millimetres, Z up, the wasp faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Func, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.arthro import Podomere, bead_chain, curve, jointed_ops
from detailed.canine import _n
from detailed.giant_spider import _limb_points

META = {"name": "Giant Wasp", "diam": 25.0, "size": "M", "height": 24.0, "color": (176, 150, 92)}
TAGS = {"category": "monster", "race": "giant wasp", "creature_type": "beast", "role": "flyer",
        "weapons": ["sting"], "gear": ["nest fragment"], "armor": "none",
        "features": ["wings", "compound eyes", "antennae", "mandibles", "sting", "banded abdomen", "six legs"],
        "pose": "perched, wings raised"}
ROCK = ((0.6, 0.4), (8.4, 7.8, 3.8))  # centre (x, y) on the base top, radii


def rock_z(x, y, H):
    (cx, cy), (rx, ry, rz) = ROCK
    q = 1 - ((x - cx) / rx) ** 2 - ((y - cy) / ry) ** 2
    return H + rz * math.sqrt(max(q, 0.0))


def _frame(ax, up=(0, 0, 1.0)):
    ax = _n(ax)
    u = np.asarray(up, float)
    if abs(ax @ _n(u)) > 0.95:
        u = np.array([0, 1.0, 0])
    x = _n(np.cross(u, ax))
    return np.stack([x, np.cross(ax, x), ax], 1)


def _leg_points(hip, sx, yaw, yaw_step, lens, elevs, H, tar_rel=35.0):
    """Leg joints with the foot on the boulder: the ground height is re-solved at the foot (twice)."""
    g = H + 1.0
    for _ in range(3):
        pts = _limb_points(hip, sx, yaw, yaw_step, lens, elevs, g, tar_rel=tar_rel)
        ft = pts[-1]
        g = rock_z(ft[0], ft[1], H) + 0.35
    return pts


def _wing_pt(root, ax, wdir, wd, t, v):
    """Point on a wing: t along the costa (0 root, 1 tip), v across (0 leading edge, 1 trailing edge)."""
    return root + ax * t + wdir * v * _wing_w(wd, t)


def _wing_w(wd, t):
    t = min(max(t, 0.0), 1.0)
    return wd * 1.65 * math.sin(math.pi * min(t * 1.01, 1.0)) ** 0.5 * (1.0 - 0.4 * t) * min(1.0, 0.45 + 2.5 * t)


FORE_VEINS = [  # (t, v) polylines: radius to the stigma, marginal cell, submarginal cells, media, cubitus, anal
    [(0.03, 0.1), (0.32, 0.1), (0.6, 0.07)],
    [(0.68, 0.06), (0.88, 0.13), (0.8, 0.24), (0.63, 0.2)],
    [(0.3, 0.13), (0.45, 0.16), (0.63, 0.2)],
    [(0.45, 0.16), (0.5, 0.36)], [(0.63, 0.2), (0.66, 0.39)], [(0.72, 0.22), (0.75, 0.42)],
    [(0.05, 0.28), (0.3, 0.31), (0.5, 0.36), (0.66, 0.39), (0.75, 0.42), (0.93, 0.6)],
    [(0.05, 0.42), (0.38, 0.55), (0.72, 0.8)],
    [(0.5, 0.36), (0.55, 0.62)],
    [(0.05, 0.58), (0.3, 0.86)],
]
HIND_VEINS = [[(0.03, 0.1), (0.5, 0.08)], [(0.05, 0.3), (0.45, 0.33), (0.85, 0.5)], [(0.45, 0.33), (0.5, 0.65)],
              [(0.08, 0.5), (0.5, 0.75)]]


def _pile(prim, seed):
    """Fine short pile on the thorax (resin): a high-frequency, low-amplitude ripple of the surface."""
    if config.FDM:
        return prim
    n1, n2 = Noise3(0.16, seed), Noise3(0.09, seed + 7)
    return Displace(prim, lambda X, Y, Z: 0.035 * n1(X, Y, Z) + 0.025 * n2(X, Y, Z), 0.07)


def _banded(a, b, ra, rm, rb, tm):
    """A gaster tergite whose stripe reads in relief: a recessed band across its front half (the dark
    stripe) and a raised band behind it (the pale one) before the rim tucks over the next tergite."""
    tg = Podomere(a, b, ra, rm + 0.08, rb, tm, up=(0, 0, 1.0), flat=0.9, neck=0.9, rim=1.05)
    if config.FDM:
        dip, bump = 0.1, 0.04
    else:
        dip, bump = 0.16, 0.06
    r_mid = 0.5 * (ra + rm)
    tg.ts = np.array([0.0, 0.12, 0.3, 0.42, 0.54, 0.7, 0.82, 0.92, 1.0])
    tg.rs = np.array([ra * 0.9, ra, r_mid, r_mid - dip, rm - dip * 0.5, rm + bump, rm + bump * 0.8,
                      0.5 * (rm + rb), rb * 1.05])
    if config.FDM:
        tg.rs = np.maximum(tg.rs, 0.5 / tg.flat)
    return tg


def build(seed=13):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.08, 0.085))
    rh, rf = config.r_haft, config.r_feature
    zb = H + 6.9
    ops = []
    # ---- head: a broad hornet head, face turned down and forward
    hc = np.array([0.0, -6.5, zb + 0.5])
    Rh = rot_matrix(22, 0, 0)
    ops.append(("add", Ellipsoid(hc, (1.85, 1.2, 1.65), Rh), 0.0))
    ops.append(("add", Ellipsoid(hc + (0, 0.55, 0.35), (1.6, 0.8, 1.3), Rh), 0.4))  # vertex / gena behind the eyes
    ops.append(("add", Ellipsoid(hc + (0, -0.95, -0.75), (0.95, 0.42, 0.75), Rh), 0.25))  # clypeus plate
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid(hc + np.array([sx * 1.28, -0.05, 0.2]), (0.62, 0.95, 1.4), rot_matrix(18, sx * 12, sx * 8)), 0.12))  # eye
    # neck, pronotum collar, mesoscutum, scutellum, metanotum, propodeum
    ops += [("add", Cone(hc + (0, 0.9, -0.2), (0, -4.8, zb + 0.1), 0.6), 0.2),
            ("add", Ellipsoid((0, -4.75, zb + 0.1), (1.85, 0.85, 1.55)), 0.35),  # pronotum
            ("add", _pile(Ellipsoid((0, -3.35, zb + 0.15), (1.9, 1.7, 1.8)), seed), 0.45),  # mesothorax
            ("add", _pile(Ellipsoid((0, -3.5, zb + 1.05), (1.55, 1.45, 0.95)), seed + 1), 0.35),  # mesoscutum dome
            ("add", Ellipsoid((0, -1.95, zb + 1.25), (1.05, 0.55, 0.5)), 0.2),  # scutellum
            ("add", Ellipsoid((0, -1.4, zb + 0.95), (0.9, 0.35, 0.4)), 0.15),  # metanotum
            ("add", Ellipsoid((0, -1.25, zb - 0.05), (1.55, 1.05, 1.45)), 0.35)]  # propodeum
    # petiole, then the gaster: six tergites telescoped one into the next, each tucked under the
    # rim of the one in front, the gaster curling down to the sting
    ops.append(("add", Podomere((0, -0.45, zb - 0.35), (0, 0.85, zb - 0.6), 0.5, 0.55, 0.62, 0.5, neck=1.0, rim=1.0), 0.15))
    gp = curve((0, 0.6, zb - 0.6), (0, 7.0, zb - 0.2), (0, 7.0, zb - 4.6), 60)
    cum = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(gp, axis=0), axis=1))])

    def at(s):
        i = int(np.clip(np.searchsorted(cum, s), 1, len(gp) - 1))
        f = (s - cum[i - 1]) / (cum[i] - cum[i - 1] + 1e-9)
        return gp[i - 1] + (gp[i] - gp[i - 1]) * f
    gprof = [(0.6, 1.55, 1.8, 0.75, 1.5), (1.55, 2.1, 2.05, 0.45, 1.75), (1.85, 2.1, 1.95, 0.45, 1.65),
             (1.7, 1.85, 1.6, 0.45, 1.5), (1.4, 1.45, 1.1, 0.4, 1.3), (0.95, 0.9, 0.55, 0.4, 1.1)]
    s0 = 0.0
    tergites = []
    for ra, rm, rb, tm, L in gprof:
        a, b = at(s0), at(s0 + L)
        tg = _banded(a, b, ra, rm, rb, tm)
        ops.append(("add", tg, 0.06))
        tergites.append((a, b, rb))
        s0 += L - 0.3
    tip = tergites[-1][1]
    dg = _n(tergites[-1][1] - tergites[-1][0])
    sting = (tip - dg * 0.2, tip + dg * 0.75 + np.array([0, -0.15, 0]), tip + dg * 1.2 + np.array([0, -0.65, 0.1]))
    # ---- legs: coxa, trochanter, femur, tibia and a five-segment tarsus, standing on the boulder
    legs = []
    for sx in (1, -1):
        for j, (yh, yaw, ys, s) in enumerate(((-4.4, -55, 10, 0.92), (-3.3, 8, 6, 1.0), (-2.2, 52, -4, 1.18))):
            if sx > 0:
                pts = _leg_points((0.85, yh, zb - 1.2), 1, yaw, ys, [0.75, 0.5, 2.05 * s, 2.35 * s, 2.3 * s],
                                  [-55, -15, 38], H)
            else:
                pts = [p * np.array([-1.0, 1, 1]) for p in legs[j][0]]
            tar = [pts[-2] + (pts[-1] - pts[-2]) * t for t in (0.0, 0.36, 0.56, 0.72, 0.86, 1.0)]  # tarsomeres
            chain = pts[:-1] + tar[1:]
            prof = [(0.66, 0.72, 0.6, 0.5), (0.55, 0.62, 0.55, 0.5), (0.56, 0.78, 0.54, 0.38), (0.48, 0.55, 0.62, 0.75),
                    (0.45, 0.46, 0.45, 0.5), (0.45, 0.45, 0.45, 0.5), (0.45, 0.45, 0.45, 0.5), (0.45, 0.45, 0.45, 0.5),
                    (0.45, 0.46, 0.47, 0.5)]
            jointed_ops(ops, chain, prof, flat=[1.0, 1.0, 0.72, 0.88] + [1.0] * 5, k_base=0.2, membrane=0.85)
            legs.append((pts, sx))
    # ---- grid anchors for the wings (inside the wing roots / tips)
    wings = []
    for sx in (-1, 1):
        for fore, root, tip_w, wd in ((True, (sx * 1.35, -3.55, zb + 1.6), (sx * 6.6, 3.6, zb + 6.6), 1.35),
                                      (False, (sx * 1.25, -2.75, zb + 1.3), (sx * 5.9, 2.7, zb + 4.9), 1.4)):
            root, tip_w = np.array(root), np.array(tip_w)
            wings.append((fore, root, tip_w, wd, sx))
            ops.append(("add", Sphere(tip_w - _n(tip_w - root) * 0.8, 0.2), 0.0))
        ops.append(("add", Ellipsoid((sx * 1.55, -3.75, zb + 1.35), (0.45, 0.6, 0.32)), 0.15))  # tegula over the wing base
    f = field_from_ops(ops, h, pad=1.6)
    # ---- wings: constant-thickness membranes (exact distance to a dense sampling of each wing's
    # mid-plane, minus half the thickness), a costal vein, a stigma and closed venation cells
    from scipy.spatial import cKDTree
    t2 = config.fdm_pick(0.4, 0.6)
    S = []
    frames = []
    for fore, root, tip_w, wd, sx in wings:
        ax = tip_w - root
        L = np.linalg.norm(ax)
        width_dir = _n(np.cross(ax, (0, 0, 1.0)) * (-sx))
        if width_dir[1] < 0:
            width_dir = -width_dir
        # turn the membrane a little toward the back so it reads broad in profile, not edge-on
        width_dir = width_dir + np.array([0, 0.55, -0.25])
        width_dir = _n(width_dir - _n(ax) * (width_dir @ _n(ax)))
        nrm = _n(np.cross(ax, width_dir))
        frames.append((ax, L, width_dir, nrm))
        for t in np.linspace(0.0, 1.0, int(L / 0.07)):
            wdt = _wing_w(wd, t)
            for v in np.linspace(-0.08, 1.0, max(2, int(wdt / 0.07))):
                S.append(root + ax * t + width_dir * v * wdt)
    S = np.asarray(S)
    tree = cKDTree(S)
    lo, hi = S.min(0) - 1.0, S.max(0) + 1.0
    i0 = np.maximum(((lo - f.lo) / f.h).astype(int), 0)
    i1 = np.minimum(((hi - f.lo) / f.h).astype(int) + 1, np.array(f.d.shape))
    sub = f.d[i0[0]:i1[0], i0[1]:i1[1], i0[2]:i1[2]]
    g = np.stack(np.meshgrid(*[f.lo[k] + f.h * np.arange(i0[k], i1[k]) for k in range(3)], indexing="ij"), -1).reshape(-1, 3)
    dist, _ = tree.query(g, distance_upper_bound=2.0, workers=-1)
    dist[~np.isfinite(dist)] = 2.0
    sub[...] = np.minimum(sub, (dist - t2).reshape(sub.shape)).astype(np.float32)
    for (fore, root, tip_w, wd, sx), (ax, L, width_dir, nrm) in zip(wings, frames):
        f.add(Cone(root, root + ax * (0.62 if fore else 0.55), rh(0.42), rh(0.3)), k=0.12)  # costa
        if not fore:  # hamuli: the row of hooks on the hind wing's leading edge that couples it to the forewing
            f.add(Cone(_wing_pt(root, ax, width_dir, wd, 0.5, 0.0), _wing_pt(root, ax, width_dir, wd, 0.78, 0.0),
                       rh(0.34), rh(0.3)), k=0.06)
            if not config.FDM:
                for t in np.linspace(0.52, 0.76, 6):
                    q = _wing_pt(root, ax, width_dir, wd, t, 0.0)
                    f.add(Sphere(q + nrm * 0.2 - width_dir * 0.05, 0.3), k=0.05)
        if fore:
            f.add(Ellipsoid(_wing_pt(root, ax, width_dir, wd, 0.64, 0.06), (0.4, t2 + 0.12, 0.75),
                            np.stack([width_dir, nrm, _n(ax)], 1)), k=0.1)  # stigma
        if not config.FDM:
            for line in (FORE_VEINS if fore else HIND_VEINS):
                P = [_wing_pt(root, ax, width_dir, wd, t, v) for t, v in line]
                for p0, p1 in zip(P[:-1], P[1:]):
                    for sg in (-1, 1):
                        f.add(Cone(p0 + nrm * sg * t2 * 0.85, p1 + nrm * sg * t2 * 0.85, 0.12), k=0.04)
    # ---- head details: ocelli, eye notches and facets, mandibles, elbowed antennae
    for q in ((0, -6.15, zb + 2.15), (-0.42, -5.85, zb + 2.0), (0.42, -5.85, zb + 2.0)):
        f.add(Sphere(q, 0.2), k=0.03)
    for sx in (-1, 1):
        ec = hc + np.array([sx * 1.28, -0.05, 0.2])
        f.sub(Sphere(ec + np.array([-sx * 0.55, -0.75, 0.25]), 0.42), k=0.12)  # emargination: the kidney notch
        # mandibles: broad toothed blades closing across the front of the clypeus
        m0 = hc + np.array([sx * 0.85, -1.0, -1.25])
        m1 = m0 + np.array([-sx * 0.55, -0.8, -0.5])
        m2 = m1 + np.array([-sx * 0.75, -0.2, -0.05])
        f.add(Podomere(m0, m1, 0.5, 0.62, 0.5, 0.5, up=(0, 1.0, 0.4), flat=0.6, neck=1.0, rim=1.0), k=0.1)
        f.add(Cone(m1, m2, rh(0.45), rf(0.16)), k=0.05)
        for t in (0.3, 0.6, 0.9):
            q = m0 + (m1 - m0) * t
            f.add(Cone(q, q + np.array([-sx * 0.2, -0.3, -0.3]), rf(0.18), rf(0.1)), k=0.02)  # teeth
        a0 = hc + np.array([sx * 0.42, -1.0, 0.45])
        a1 = a0 + np.array([sx * 0.25, -0.55, 1.6])  # scape up the face
        fl = curve(a1, a1 + np.array([sx * 1.1, -1.4, 0.8]), a1 + np.array([sx * 2.0, -3.4, -0.5]), 11)
        f.add(Podomere(a0, a1, 0.36, 0.42, 0.4, 0.6, neck=1.0), k=0.08)
        f.add(Sphere(a1, rh(0.36)), k=0.05)  # pedicel at the elbow
        f.add(bead_chain(fl, [0.36] * 4 + [0.38] * 4 + [0.41, 0.44, 0.46]), k=0.04)  # flagellum
        f.add(Sphere(fl[-1], rh(0.47)), k=0.05)  # blunt knob at the tip
        if not config.FDM:
            for i in range(30):  # facets: tiny dimples on the eye
                th, ph = (i % 6) * 0.38 - 0.95, (i // 6) * 0.4 - 0.9
                dv = _n(np.array([sx * math.cos(ph) * math.cos(th), math.sin(th) * 0.6 - 0.3, math.sin(ph)]))
                p = f.surface_point(ec, dv, t_max=2.5)
                if p is not None:
                    f.sub(Sphere(p + dv * 0.08, 0.12), k=0.02)
    if not config.FDM:
        f.sub(Cone((-1.0, -2.35, zb + 1.85), (1.0, -2.35, zb + 1.85), 0.12), k=0.06)  # scutoscutellar suture
        for sx in (-1, 1):  # the collar's hind edge: a furrow round the front of the mesothorax
            f.sub(Cone((sx * 1.7, -4.35, zb - 0.6), (sx * 0.9, -4.3, zb + 1.2), 0.13), k=0.06)
        f.sub(Cone((-0.9, -4.3, zb + 1.2), (0.9, -4.3, zb + 1.2), 0.13), k=0.06)
        for sx in (-1, 1):
            f.sub(Cone((sx * 0.55, -4.6, zb + 1.75), (sx * 0.45, -2.8, zb + 2.0), 0.1), k=0.05)  # notauli
    # ---- sting, tibial spurs, tarsal claws
    f.add(Cone(sting[0], sting[1], rh(0.32), rh(0.27)), k=0.08)
    sd_ = _n(np.cross(dg, (1.0, 0, 0)))
    for sx in (-1, 1):  # sting sheath: a pair of valves cupping the shaft's base
        f.add(Ellipsoid(tip + dg * 0.25 + np.array([sx * 0.3, 0, 0]), (0.3, 0.32, 0.62), np.stack([(1.0, 0, 0), sd_, dg], 1)), k=0.08)
    f.add(Cone(sting[1], sting[2], rh(0.27), rf(0.12)), k=0.04)
    for pts, sx in legs:
        kn, an, ft = pts[3], pts[4], pts[5]
        dt = _n(an - kn)
        for cs in (-1, 1):
            sd = _n(np.cross(dt, (0, 0, 1.0))) * cs
            f.add(Cone(an - dt * 0.1, an + _n(dt + sd * 0.5) * 0.6, rf(0.16), rf(0.1)), k=0.03)  # tibial spurs
            df = _n(ft - an)
            f.add(Cone(ft, ft + _n(df + np.array([0, 0, -0.8]) + _n(np.cross(df, (0, 0, 1.0))) * cs * 0.6) * 0.5,
                       rh(0.25), rf(0.12)), k=0.03)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    # ---- boulder, broken nest, dead beetle, pebbles
    gops = []
    (cx, cy), rad = ROCK
    crag = lambda n: (lambda X, Y, Z: 0.4 * n(X, Y, Z) - 0.2 * np.abs(n(X * 1.8, Y * 1.8, Z * 1.8)))
    gops.append(("add", Displace(Ellipsoid((cx, cy, H - 0.2), rad), crag(Noise3(2.0, seed)), 0.5), 0.0))
    # a chunk of torn-down paper nest at the front left: two layered combs of open cells, joined by
    # a paper pedicel, half wrapped in a curved scrap of the striped envelope
    nc = np.array([-6.6, -7.4, H])
    Rn = rot_matrix(8, -6, 25)
    for k, (dz, rr) in enumerate(((0.75, (2.5, 2.0, 0.7)), (2.15, (2.05, 1.65, 0.6)))):
        cc = nc + Rn @ np.array([0.15 * k, -0.1 * k, dz])
        gops.append(("add", Ellipsoid(cc, rr, Rn), 0.1))
        if not config.FDM:
            for i in range(-2, 3):
                for j in range(-2, 3):
                    u = np.array([i * 1.0 + (0.5 if j % 2 else 0), j * 0.87, 0.0])
                    if (u[0] / (rr[0] - 0.55)) ** 2 + (u[1] / (rr[1] - 0.5)) ** 2 > 1:
                        continue
                    q = cc + Rn @ (u + np.array([0, 0, rr[2] * 0.85]))
                    gops.append(("sub", Cone(q + Rn @ np.array([0, 0, 0.3]), q - Rn @ np.array([0, 0, 0.35]), 0.2), 0.02))
    gops.append(("add", Cone(nc + Rn @ np.array([0, 0, 1.2]), nc + Rn @ np.array([0.1, -0.1, 1.7]), 0.45), 0.15))  # pedicel
    env_c = nc + Rn @ np.array([0.6, 1.2, 1.3])
    shell = Ellipsoid(env_c, (3.0, 2.4, 2.1), Rn)
    hollow = Ellipsoid(env_c, (1.95, 1.35, 1.05), Rn)
    cut = Box(env_c + Rn @ np.array([0, -1.6, 0]), (3.5, 2.0, 3.0), 0.0, Rn)
    tw = np.linalg.inv(Rn)

    def envelope(X, Y, Z, shell=shell, hollow=hollow, cut=cut):
        d = np.maximum(np.maximum(shell(X, Y, Z), -hollow(X, Y, Z)), -cut(X, Y, Z))
        if not config.FDM:  # scalloped growth lines of chewed wood pulp, round the envelope
            lz = tw[2, 0] * (X - env_c[0]) + tw[2, 1] * (Y - env_c[1]) + tw[2, 2] * (Z - env_c[2])
            d = d + 0.04 * np.cos(lz * 2 * math.pi / 0.6)
        return d
    lo, hi = shell.bbox()
    gops.append(("add", Func(envelope, lo - 0.1, hi + 0.1), 0.12))
    # a dead beetle on its back at the rear right, legs folded up
    bc = np.array([7.2, 6.4, H + 0.75])
    Rb = rot_matrix(0, 0, -35)
    gops.append(("add", Ellipsoid(bc, (1.35, 2.0, 0.85), Rb), 0.1))  # elytra, upside down
    gops.append(("add", Ellipsoid(bc + Rb @ np.array([0, 0.1, 0.55]), (1.0, 1.6, 0.4), Rb), 0.2))  # belly plates
    gops.append(("add", Ellipsoid(bc + Rb @ np.array([0, -2.0, 0.15]), (0.85, 0.6, 0.55), Rb), 0.1))  # pronotum
    gops.append(("add", Ellipsoid(bc + Rb @ np.array([0, -2.65, 0.1]), (0.5, 0.42, 0.42), Rb), 0.08))  # head
    for i, yy in enumerate((-1.2, -0.3, 0.6)):
        for sx in (-1, 1):  # legs folded up over the belly, as a dead beetle's curl
            k0 = bc + Rb @ np.array([sx * 0.55, yy, 0.75])
            k1 = k0 + Rb @ np.array([sx * 0.55, 0.2 * (i - 1), 0.7])
            k2 = k1 + Rb @ np.array([-sx * 0.55, 0.35, 0.2])
            gops.append(("add", Cone(k0, k1, rh(0.26), rh(0.24)), 0.05))
            gops.append(("add", Cone(k1, k2, rh(0.24), rh(0.22)), 0.04))
    if not config.FDM:
        gops.append(("sub", Cone(bc + Rb @ np.array([0, -1.5, -0.85]), bc + Rb @ np.array([0, 1.9, -0.6]), 0.1), 0.04))
    for (x, y, r) in [(-9.2, 4.6, 0.7), (-5.6, 9.4, 0.5), (9.6, -3.0, 0.6)]:
        gops.append(("add", Ellipsoid((x, y, H), (r, r * 0.85, r * 0.6), rot_matrix(0, 0, x * 13)), 0.2))
    gf = field_from_ops(gops, config.vox(0.09), pad=0.6)
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(gf.grid()[2], gf.d.shape)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + gf.to_manifold() + m_body


def measure_height(m):
    """Top of the raised wings above the base top."""
    return float(m.bounding_box()[5] - base_dims(META["diam"])[1])


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/giant_wasp.py",
#  "items": [
#   {"id": "detail:giant_wasp", "name": "Giant Wasp", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 24.0, "preview": "dnd-minis/previews/detail/giant_wasp.jpg", "hp": 13, "armor_class": 12, "challenge": 0.5, "stat_block": "Giant Wasp (SRD 5.1)", "engraved": "HP 13",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["forest", "grassland", "hills", "jungle", "urban"],
#     "features": ["antennae", "banded abdomen", "compound eyes", "mandibles", "six legs", "sting", "wings"],
#     "gear": ["nest fragment"],
#     "pose": ["perched, wings raised"],
#     "race": ["giant wasp"],
#     "role": ["flyer"],
#     "weapons": ["sting"]}}
#  ]}
# ///
