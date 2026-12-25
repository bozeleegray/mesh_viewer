"""Azukiarai, Small, 25 mm base: the bean washer of Japanese folklore, a small, hunched old man heard by
rivers at dusk washing azuki beans with a "shoki shoki" sound and singing about whether to wash beans or
catch a man to eat. He squats on the bank of a stream, grinning, a bamboo sieve of beans in both hands dipped
over the water, beans spilling from it onto a flat stone, a bundle of beans in a cloth beside him.

Built directly as one signed-distance field in the 25 mm frame: squatting legs (thighs up, knees high, bare
feet flat with toes), a hunched back under a ragged short kimono with a rope belt, a big bald head with a
fringe of wild hair, bushy brows, big ears, a long nose and a wide toothy grin, thin arms, bony hands round
a woven sieve heaped with beans; a stream channel with ripples, a stepping stone and the bean bundle.

Base (earth): a stream bank.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.folk import Dress, Torus
from detailed.undead import Tube, spline

META = {"name": "Azukiarai", "diam": 25.0, "size": "S", "height": 12.0, "color": (170, 140, 112)}
TAGS = {"category": "monster", "race": "azukiarai", "creature_type": "fey", "role": "trickster",
        "weapons": [], "gear": ["bamboo sieve", "azuki beans"], "armor": "none",
        "features": ["old man", "big grin", "bald head", "squatting"],
        "pose": "squatting on a stream bank washing beans in a sieve"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=4243):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 16.0), config.vox(0.07))
    nz = Noise3(0.5, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.25
    cloth = lambda X, Y, Z: 0.06 * nz(X, Y, Z)
    # ---- the stream: a raised bank behind, a channel in front with ripples, a flat stone
    # bank: a heightfield that slopes down to the stream in front and fades into the base at the rim
    def bank(X, Y, Z):
        rr = np.sqrt(X ** 2 + Y ** 2)
        edge = -2.6 + 0.5 * np.sin(X * 0.45)  # wavy water's edge
        rise = np.clip((Y - edge) / 2.4, 0.0, 1.0)
        rise = rise * rise * (3 - 2 * rise)
        fade = np.clip((R_top - 0.6 - rr) / 2.2, 0.0, 1.0)
        top = G - 0.45 + (1.35 + 0.12 * nz(X * 0.6, Y * 0.6, 0 * Z)) * rise * fade
        return (Z - top) * 0.7
    f.add(Func(bank, np.array([-R_top, -4.0, H - 0.7]), np.array([R_top, R_top, G + 1.3])), k=0.3)
    f.add(Displace(Ellipsoid(np.array([-2.2, -4.6, H - 0.05]), (2.2, 1.7, 0.6)), lambda X, Y, Z: 0.1 * nz(X, Y, Z), 0.12), k=0.3)  # flat stepping stone in the stream
    B = G + 0.9  # bank top
    # ---- squatting legs and bare feet
    pel = np.array([0.0, 1.6, B + 3.2])
    for sx in (-1, 1):
        hip = pel + np.array([sx * 1.0, 0, 0])
        knee = np.array([sx * 1.8, -0.9, B + 4.4])
        ank = np.array([sx * 1.6, 0.1, B + 0.9])
        f.add(Tube([hip, knee], [0.85, 0.58]), k=0.4)  # thigh
        f.add(Sphere(knee, 0.58), k=0.2)  # bony knee
        f.add(Tube([knee, ank], [0.65 + config.fdm_pick(0, 0.1), 0.5 + config.fdm_pick(0, 0.12)]), k=0.3)  # shin
        f.add(Ellipsoid(np.array([sx * 1.7, -0.5, B + 0.45]), (0.65, 1.25, 0.42)), k=0.3)  # foot
        for i, x in enumerate((-0.4, -0.13, 0.13, 0.4)):
            f.add(Sphere(np.array([sx * 1.7 + x, -1.7 + 0.08 * abs(i - 1.5), B + 0.35]), rf(0.26)), k=0.08)  # toes
    # ---- hunched body in a ragged short kimono with a rope belt
    f.add(Displace(Ellipsoid(pel + np.array([0, 0.3, 0.9]), (2.1, 2.0, 1.6)), cloth, 0.07), k=0.6)  # seat and hips
    torso = [pel + np.array([0, 0.5, 1.0]), pel + np.array([0, 0.3, 3.2]), pel + np.array([0, -0.8, 4.8])]
    f.add(Displace(Tube(spline(torso, 3), [2.0, 2.0, 1.95, 1.9, 1.85, 1.75, 1.6]), cloth, 0.07), k=0.6)  # hunched back
    f.add(Displace(Ellipsoid(pel + np.array([0, 1.2, 3.8]), (1.9, 1.2, 1.5)), cloth, 0.07), k=0.8)  # hump
    for j in range(7):  # ragged hem strips hanging round the hips
        a = math.radians(-160 + 50 * j)
        c = pel + np.array([2.1 * math.sin(a), 0.3 + 2.0 * math.cos(a), 0.5])
        f.add(Box(c + np.array([0, 0, -0.35]), np.array([0.45, 0.25, 0.55]), 0.12, rot_matrix(rng.uniform(-10, 10), 0, -math.degrees(a))), k=0.12)
    f.add(Torus(pel + np.array([0, 0.45, 1.9]), _n(np.array([0, 0.15, 1.0])), 2.0, 0.24), k=0.06)  # rope belt
    for sx in (-1, 1):  # crossed collar
        f.add(Tube([pel + np.array([sx * 1.1, -0.3, 5.1]), pel + np.array([-sx * 0.3, -1.5, 3.4])], [0.26, 0.26]), k=0.12)
    for q, nrm, w, h_ in ((pel + np.array([0.9, 2.05, 2.6]), (0.3, 1.0, 0), 0.75, 0.6), (pel + np.array([-1.0, 1.85, 3.9]), (-0.4, 1.0, 0.3), 0.6, 0.55),
                          (pel + np.array([1.85, 0.6, 1.0]), (1.0, 0.2, 0), 0.55, 0.5)):  # sewn-on patches with stitches
        nrm = _n(nrm)
        u = _n(np.cross((0, 0, 1.0), nrm))
        M = np.stack([u, np.cross(nrm, u), nrm], 1)
        f.add(Box(q, np.array([w, h_, config.fdm_pick(0.12, 0.2)]), 0.06, M), k=0.04)
        if not config.FDM:
            for t in np.linspace(-1, 1, 5):
                for sgn in (-1, 1):
                    f.sub(Sphere(q + u * t * w * 0.85 + np.cross(nrm, u) * sgn * h_ * 0.85 + nrm * 0.12, 0.08), k=0.01)
    for j, dz in enumerate((2.35, 2.75)):  # folds of cloth bunched above the belt
        f.add(Torus(pel + np.array([0, 0.4 - 0.05 * j, dz]), _n(np.array([0, 0.2, 1.0])), 2.0 - 0.05 * j, config.fdm_pick(0.17, 0.3)), k=0.15)
    # ---- the head: bald dome, fringe of wild hair, bushy brows, big ears, long nose, toothy grin
    hc = pel + np.array([0, -2.0, 6.4])
    f.add(Cone(pel + np.array([0, -0.9, 4.8]), hc + np.array([0, 0.5, -1.2]), 0.75, 0.8), k=0.3)  # neck
    f.add(Ellipsoid(hc, (2.0, 1.9, 2.05)), k=0.3)
    f.add(Ellipsoid(hc + np.array([0, -0.6, -1.0]), (1.55, 1.3, 1.1)), k=0.5)  # jaw
    HEAD_TOP = float(hc[2] + 2.05 - H)
    hr = config.fdm_pick(0.17, 0.5)
    for j in range(config.fdm_pick(22, 11)):  # thin, wispy white hair round the back and sides
        a = math.radians(-125 + 250 * j / (config.fdm_pick(22, 11) - 1)) + rng.uniform(-0.05, 0.05)
        p0 = hc + np.array([1.8 * math.sin(a), 1.7 * math.cos(a), rng.uniform(-0.1, 0.5)])
        d = _n(np.array([math.sin(a), math.cos(a), 0.0]))
        L = rng.uniform(1.2, 2.0)
        pts = [p0, p0 + d * L * 0.45 + np.array([0, 0, 0.15]), p0 + d * L * 0.8 + np.array([0.2 * rng.uniform(-1, 1), 0, -0.35]),
               p0 + d * L + np.array([0.3 * rng.uniform(-1, 1), 0, -0.9])]
        f.add(Tube(spline(pts, 3), [rf(hr)] * 10), k=0.03)
    fy = hc[1] - 1.85
    for sx in (-1, 1):
        f.add(Ellipsoid(np.array([hc[0] + sx * 0.75, fy + 0.25, hc[2] + 0.75]), (0.75, 0.38, 0.32), rot_matrix(0, sx * 15, 0)), k=0.12)  # bushy brow
        e = np.array([hc[0] + sx * 0.7, fy + 0.35, hc[2] + 0.3])
        f.sub(Ellipsoid(e, (0.42, 0.3, 0.25)), k=0.08)  # squinting eye
        f.add(Ellipsoid(np.array([hc[0] + sx * 0.7, fy + 0.3, hc[2] + 0.12]), (0.42, 0.25, 0.14)), k=0.06)  # lower lid crease
        f.add(Ellipsoid(hc + np.array([sx * 2.0, 0.1, 0.1]), (0.35, 0.8, 1.0), rot_matrix(0, 0, sx * 20)), k=0.15)  # big ears
    f.add(Cone(np.array([hc[0], fy + 0.15, hc[2] + 0.35]), np.array([hc[0], fy - 0.55, hc[2] - 0.45]), 0.3, 0.42), k=0.2)  # long nose
    mc = np.array([hc[0], fy + 0.15, hc[2] - 1.05])
    mouth = [mc + np.array([x, -0.05 * (1 - abs(x) / 1.1) - config.fdm_pick(0, 0.2), 0.35 * (x / 1.1) ** 2]) for x in (-1.1, -0.55, 0.0, 0.55, 1.1)]
    f.sub(Tube(mouth, [r + config.fdm_pick(0, 0.15) for r in (0.2, 0.32, 0.36, 0.32, 0.2)]), k=0.06)  # wide grin
    for x, dz in (((-0.6, 0.0), (-0.2, -0.06), (0.6, 0.05)) if not config.FDM else ((-0.4, 0.0), (0.6, 0.05))):  # crooked teeth, one missing
        f.add(Box(mc + np.array([x, 0.12, 0.08 + dz + 0.2 * (x / 1.1) ** 2]), np.array([config.fdm_pick(0.16, 0.28), 0.18, 0.22]), 0.05), k=0.03)
    for j, dz in enumerate((1.25, 1.6) if not config.FDM else (1.4,)):  # forehead wrinkles
        pts = [hc + np.array([x, -1.9 * math.sqrt(max(1 - (x / 2.0) ** 2 - (dz / 2.05) ** 2, 0.05)) + 0.12, dz + 0.08 * math.cos(x * 2.0)]) for x in np.linspace(-1.1, 1.1, 6)]
        f.add(Tube(pts, [rf(0.15)] * 6), k=0.08)
    if not config.FDM:
        for sx in (-1, 1):  # crow's feet fanning from the eye corners
            c0 = np.array([hc[0] + sx * 1.25, fy + 0.6, hc[2] + 0.3])
            for a in (-25, 0, 25):
                r = math.radians(a)
                f.add(Cone(c0, c0 + np.array([sx * 0.6 * math.cos(r), 0.25, 0.6 * math.sin(r)]), 0.15, 0.12), k=0.04)
        for sx in (-1, 1):  # deep lines from the nose to the mouth corners
            f.add(Tube([np.array([hc[0] + sx * 0.45, fy + 0.15, hc[2] - 0.2]), np.array([hc[0] + sx * 1.05, fy + 0.25, hc[2] - 0.95])], [0.15, 0.15]), k=0.06)
    # ---- thin arms and the sieve of beans held over the water
    sv = np.array([0.0, -3.9, B + 3.5])  # held up, shaken over the stream
    for sx in (-1, 1):
        sh = pel + np.array([sx * 1.75, -0.7, 4.6])
        el = np.array([sx * 2.9, -1.4, B + 4.3])
        wr = sv + np.array([sx * 2.0, 0.1, 0.35])
        f.add(Tube(spline([sh, el, wr], 3), [r + config.fdm_pick(0, 0.1) for r in (0.62, 0.55, 0.5, 0.45, 0.42, 0.4, 0.38)]), k=0.25)
        # short kimono sleeve over the upper arm, folded at the elbow; the right one torn
        sl = [sh + (el - sh) * t for t in np.linspace(0, 0.85, 5)]
        f.add(Displace(Tube(sl, [0.95, 1.0, 1.02, 1.0, 0.95]), cloth, 0.07), k=0.3)
        ad = _n(el - sh)
        for t in ((0.62, 0.78) if not config.FDM else (0.7,)):  # folds bunched toward the elbow
            f.add(Torus(sh + (el - sh) * t, ad, 0.95, config.fdm_pick(0.17, 0.28)), k=0.12)
        if sx < 0 and not config.FDM:  # FDM: no torn strips
            hem = sh + (el - sh) * 0.85
            e1 = _n(np.cross(ad, (0, 0, 1.0)))
            e2 = np.cross(ad, e1)
            for k_ in range(6):  # ragged strips hanging from the torn hem
                a = k_ * math.pi / 3 + 0.3
                q = hem + (e1 * math.cos(a) + e2 * math.sin(a)) * 0.85
                L = rng.uniform(0.6, 1.2)
                f.add(Box(q + np.array([0, 0, -L / 2]) + ad * 0.2, np.array([0.3, config.fdm_pick(0.15, 0.45), L / 2]), 0.08, rot_matrix(0, 0, math.degrees(a))), k=0.08)
        f.add(Ellipsoid(wr + np.array([-sx * 0.1, 0, 0.1]), (0.42, 0.5, 0.38)), k=0.12)  # hand on the rim
        for j in range(3):
            f.add(Cone(wr + np.array([-sx * 0.15, -0.3 + 0.3 * j, 0.1]), wr + np.array([-sx * 0.55, -0.3 + 0.3 * j, -0.35]), rf(0.2), rf(0.18)), k=0.05)  # fingers over the rim
    bowl = Func(lambda X, Y, Z: np.maximum(np.abs(np.sqrt((X - sv[0]) ** 2 + (Y - sv[1]) ** 2 + (Z - (sv[2] + 1.6)) ** 2) - 2.6) - config.fdm_pick(0.4, 0.52),
                                           Z - (sv[2] + 0.4)), sv - np.array([3.0, 3.0, 1.4]), sv + np.array([3.0, 3.0, 0.8]))
    f.add(bowl, k=0.1)  # shallow woven sieve
    f.add(Torus(sv + np.array([0, 0, 0.4]), (0, 0, 1.0), 2.31, config.fdm_pick(0.46, 0.56)), k=0.15)  # bound rim, centred on the wall
    for a in range(0, 360, 30):
        r = math.radians(a)
        if a % 60 == 0:  # woven ribs on the underside of the sieve
            f.add(Tube([sv + np.array([0.3 * math.cos(r), 0.3 * math.sin(r), -1.0 - 0.38]), sv + np.array([1.3 * math.cos(r), 1.3 * math.sin(r), -0.62 - 0.4]), sv + np.array([2.15 * math.cos(r), 2.15 * math.sin(r), 0.05])], [rf(0.2)] * 3), k=0.1)
    if config.FDM:  # a mound under the beans, so the gaps between them stay shallow
        f.add(Ellipsoid(sv + np.array([0, 0, -0.25]), (1.5, 1.5, 0.5)), k=0.2)
    for j in range(config.fdm_pick(38, 22)):  # crisp, uniform small beans heaped in the sieve
        r = 1.5 * math.sqrt((j + 0.5) / config.fdm_pick(38, 22))
        a = j * 2.39996
        z = sv[2] - 0.35 + 0.6 * (1 - r / 1.5)
        f.add(Ellipsoid(np.array([sv[0] + r * math.cos(a), sv[1] + r * math.sin(a), z]), np.array([0.32, 0.23, 0.23]) * config.fdm_pick(1.0, 1.45), rot_matrix(0, 0, math.degrees(a) + 90)), k=config.fdm_pick(0.015, 0.12))
    # water running out of the sieve: a trickle down to the stream (which also carries the sieve) and drips
    bot = sv + np.array([0.4, -2.15, 0.15])  # spilling over the front of the rim
    surf = np.array([0.9, -7.6, H - 0.1])
    f.add(Tube(spline([bot, bot + np.array([0.15, -1.2, -0.6]), (bot + surf) / 2 + np.array([0.2, -0.9, 0.2]), surf], 3), [config.fdm_pick(0.36, 0.5)] * 9 + [0.55]), k=0.1)
    f.add(Ellipsoid(surf, (0.9, 0.8, 0.2)), k=0.2)  # splash ring where it hits
    for dx, dy, L in ((-1.0, 0.4, 0.9), (1.2, 0.5, 0.7), (-0.3, 1.1, 0.6)):  # drips hanging from the weave
        q = sv + np.array([dx, dy, -0.75])
        f.add(Cone(q, q - np.array([0, 0, L]), rf(0.22), rf(0.25)), k=0.05)
        f.add(Sphere(q - np.array([0, 0, L + 0.1]), rf(0.32)), k=0.08)
    for j, (x, y) in enumerate(((-1.2, -4.4), (-2.0, -4.1), (-2.8, -4.9), (-1.6, -5.1), (-3.3, -4.2))):  # spilled beans on the stone
        f.add(Ellipsoid(np.array([x, y, H + 0.6]), np.array([0.38, 0.28, 0.28]) * config.fdm_pick(1.0, 1.4), rot_matrix(0, 0, 40 * j)), k=0.05)
    # ---- a bundle of beans in a knotted cloth on the bank
    bc = np.array([5.0, 2.8, B + 1.1])
    f.add(Displace(Ellipsoid(bc, (1.6, 1.4, 1.2)), cloth, 0.07), k=0.3)
    for sx in (-1, 1):
        f.add(Ellipsoid(bc + np.array([sx * 0.45, 0, 1.25]), (0.5, config.fdm_pick(0.3, 0.48), 0.55), rot_matrix(0, sx * 35, 0)), k=0.12)  # knot ears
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
    # the stream: a channel cut through the front of the base, smooth water in it with flow lines, and reeds
    def channel(X, Y, Z):
        edge = -2.6 + 0.5 * np.sin(X * 0.45)
        rr = np.sqrt(X ** 2 + Y ** 2)
        return np.maximum(np.maximum((Y - edge - 1.6 * (Z - (H - 0.45))) * 0.5, (H - 0.45) - Z), rr - (R_top - 1.7))  # sloped bank face; a 1.7 mm lip left at the rim
    cf = Field((-R_top, -R_top, H - 0.6), (R_top, 0.0, H + 1.0), config.vox(0.09))
    cf.add(Func(channel, np.array([-R_top, -R_top, H - 0.6]), np.array([R_top, 0.0, H + 1.0])))
    base = base - cf.to_manifold()
    wf = Field((-R_top, -R_top, H - 0.8), (R_top, 0.0, H + 6.0), config.vox(0.08))
    wf.add(Func(lambda X, Y, Z: np.maximum(channel(X, Y, Z) - 0.12, Z - (H - 0.2)), np.array([-R_top, -R_top, H - 0.6]), np.array([R_top, 0.0, H])))  # water
    for y0, x0, x1 in ((-5.6, -8.5, -3.2), (-7.2, -4.0, 3.5), (-8.8, 0.5, 6.5), (-6.4, 3.8, 8.2), (-3.9, 2.8, 7.0)):  # flow lines
        pts = [np.array([x, y0 + 0.25 * math.sin(x * 0.8 + y0), H - 0.2]) for x in np.linspace(x0, x1, 9)]
        wf.add(Tube(pts, [rf(config.fdm_pick(0.16, 0.3))] * 9), k=0.05)
    rr_ = config.fdm_pick(0.4, 0.55)
    for cx, cy in ((-7.2, -4.6), (6.6, -4.4)):  # reed clumps standing in the shallows
        for k_ in range(5):
            a = k_ * 1.26 + cx
            b0 = np.array([cx + config.fdm_pick(0.45, 0.95) * math.cos(a), cy + config.fdm_pick(0.45, 0.95) * math.sin(a), H - 0.3])
            ht = 3.0 + 1.6 * ((k_ * 7) % 5) / 4
            tip = b0 + np.array([0.5 * math.cos(a), 0.5 * math.sin(a), ht])
            wf.add(Tube(spline([b0, b0 + (tip - b0) * 0.5 + np.array([0.1 * math.cos(a), 0.1 * math.sin(a), 0]), tip], 3), [rr_ * (1.0 - 0.12 * i / 6) for i in range(7)]), k=0.1)
    wf.d = np.maximum(wf.d, (H - 0.6) - np.broadcast_to(wf.grid()[2], wf.d.shape)).astype(np.float32)
    return base + wf.to_manifold() + m


def measure_height(m):
    """Top of the bald head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/azukiarai.py",
#  "items": [
#   {"id": "detail:azukiarai", "name": "Azukiarai", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 12.0, "preview": "dnd-minis/previews/detail/azukiarai.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["water"],
#     "features": ["bald head", "big grin", "old man", "squatting"],
#     "gear": ["azuki beans", "bamboo sieve"],
#     "origin": ["japanese"],
#     "pose": ["squatting on a stream bank washing beans in a sieve"],
#     "race": ["azukiarai"],
#     "role": ["trickster"]}}
#  ]}
# ///
