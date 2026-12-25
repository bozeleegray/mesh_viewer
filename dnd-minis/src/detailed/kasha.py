"""Kasha, Large, 50 mm base: the fire cart of Japanese folklore, a great cat-like demon wreathed in flame
that comes down in a storm at funerals to snatch the corpses of the wicked from their coffins. It crouches
on top of a wooden barrel coffin (hayaoke) whose lid it has knocked askew, claws hooked over the hoops, back
arched, fangs bared and its tail raised and burning, flames streaming off its back and legs. The funeral
procession's dropped lantern and a hand bell lie on the path.

Built directly as one signed-distance field in the 50 mm frame: the coffin tub (staves with grooves, two
bamboo hoops, the lid tipped off its rim); a big cat crouched over it (a deep chest, arched back, haunches,
four legs with paws and hooked claws, a broad head with tufted ears, slit-pupilled eyes, a snarling muzzle
with fangs and whiskers, a ruff of fur), a raised tail ending in a burning tuft, and flame tongues along the
spine, the shoulders and the legs; a toppled funeral lantern and a bell on the path.

Base (cobblestone): a funeral path.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Func, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.faerie_dragon import _FlatEllipse
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Kasha", "diam": 50.0, "size": "L", "height": 30.0, "color": (120, 80, 60)}
TAGS = {"category": "monster", "race": "kasha", "creature_type": "fiend", "role": "corpse thief",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["fire cat", "flames", "fangs", "coffin", "burning tail"],
        "pose": "crouched snarling on a barrel coffin, wreathed in flame"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _flame(f, root, out, back, length, r0, rng, rf):
    a, b = _n(out), _n(back)
    side = _n(np.cross(a, np.array([0, 1.0, 0])) + np.array([1e-6, 0, 0]))
    ph = rng.uniform(0, 6)
    pts = [root] + [root + a * length * t * (1 - 0.3 * t) + b * length * 0.7 * t * t + side * math.sin(ph + 3 * t) * 0.2 * length * t
                    for t in (0.35, 0.7, 1.0)]
    Q = spline(pts, 5)
    n = len(Q)
    f.add(Tube(Q, [max(rf(0.3), r0 * (1 - i / (n - 1)) ** 0.9) for i in range(n)]), k=0.3)


def _sheet_flame(f, root, out, back, length, w0, rng, k=0.25, wav=0.07):
    """A broad, wavy sheet of fire from root: a chain of flattened ellipsoids, thin across `back` x `out`,
    swelling above the root and tapering to a licking point."""
    a, b = _n(out), _n(back)
    side = _n(np.cross(a, b) + 1e-6)
    th = config.fdm_pick(0.34, 0.52)
    ph = rng.uniform(0, 6)
    pts = [root + a * length * t * (1 - 0.25 * t) + b * length * 0.6 * t * t + side * math.sin(ph + 6 * t) * wav * length * t
           for t in np.linspace(0, 1, 14)]
    for i in range(len(pts) - 1):
        t = i / (len(pts) - 2)
        tg = _n(pts[i + 1] - pts[i])
        wd = _n(np.cross(side, tg) + 1e-6)  # width lies in the plane of out and back
        nn = np.cross(tg, wd)
        w = max(th, w0 * (1 - t) ** 0.5 * (0.8 + 0.2 * math.sin(math.pi * min(1.0, t * 1.6))))
        seg = float(np.linalg.norm(pts[i + 1] - pts[i]))
        f.add(Ellipsoid((pts[i] + pts[i + 1]) / 2, (w, th, seg * 0.75 + th), np.stack([wd, nn, tg], 1)), k=k if i == 0 else 0.2)
    return pts[-1]


def build(seed=4949):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 37.0), config.vox(0.12))
    nz = Noise3(0.8, seed)
    fine = Noise3(0.3, seed + 1)
    rng = np.random.default_rng(seed)
    G = H + 0.3
    streak = Noise3(0.5, seed + 2)
    def furf(X, Y, Z):  # fur streaked back along the body, with tabby stripes across it
        stripes = 0.13 * np.clip(np.sin(Y * 1.15 + 0.9 * nz(X * 0.5, Y * 0.5, Z * 0.5)) * 2.0, -1.0, 1.0)
        return 0.1 * streak(X * 1.6, Y * 0.3, Z * 1.6) + 0.04 * fine(X, Y, Z) + stripes
    # ---- barrel coffin
    tc = np.array([1.0, 2.5, G])
    TH = 10.5
    CR = 7.8  # coffin radius at the foot (a seated-burial tub, broad enough for the cat to crouch on)
    def cyl(c, z0, z1, r0, r1):
        def fn(X, Y, Z):
            t = np.clip((Z - z0) / (z1 - z0), 0, 1)
            return np.maximum(np.sqrt((X - c[0]) ** 2 + (Y - c[1]) ** 2) - (r0 + (r1 - r0) * t), np.maximum(z0 - Z, Z - z1))
        r = max(r0, r1) + 0.3
        return Func(fn, np.array([c[0] - r, c[1] - r, z0 - 0.3]), np.array([c[0] + r, c[1] + r, z1 + 0.3]))
    f.add(cyl(tc, tc[2] - 0.4, tc[2] + TH, CR, CR + 0.4), k=0.2)
    NS = config.fdm_pick(34, 22)
    for j in range(NS):  # stave grooves
        a = j * 2 * math.pi / NS
        d = np.array([math.cos(a), math.sin(a), 0])
        f.sub(Cone(tc + d * (CR + 0.1) + np.array([0, 0, 0.5]), tc + d * (CR + 0.5) + np.array([0, 0, TH - 0.4]), config.fdm_pick(0.3, 0.45)), k=0.03)
    for z in (2.0, TH - 2.0):
        f.add(Torus(tc + np.array([0, 0, z]), (0, 0, 1.0), CR + 0.15 + 0.04 * z, 0.5), k=0.1)  # bamboo hoops
        for j in range(12):  # the hoops' plaited bumps
            a = j * 2 * math.pi / 12
            f.add(Sphere(tc + np.array([math.cos(a) * (CR + 0.6 + 0.04 * z), math.sin(a) * (CR + 0.6 + 0.04 * z), z]), 0.36), k=0.05)
    f.sub(cyl(tc, tc[2] + TH - 0.9, tc[2] + TH + 1.0, CR - config.fdm_pick(0.6, 0.9), CR - config.fdm_pick(0.6, 0.9)), k=0.1)  # open top
    lid_c = tc + np.array([CR + 2.2, -3.5, 4.2])
    lid_n = _n(np.array([1.0, -0.35, 0.45]))  # leaning against the tub's side
    lu = _n(np.cross(lid_n, np.array([0, 1.0, 0])))
    lv = _n(np.cross(lid_n, lu))
    f.add(_FlatEllipse(lid_c, lu, lv, lid_n, 5.2, 5.2, 0.5), k=0.2)  # lid knocked off, leaning on the tub
    f.add(Box(lid_c + lid_n * 0.6, np.array([0.7, 3.5, 0.4]), 0.15, np.column_stack([lu, lv, lid_n])), k=0.1)  # lid batten
    TT = tc[2] + TH
    # inside: the shroud over the dead, draped in folds, and a withered hand reaching up to grip the rim
    for j in range(7):
        a = j * 2 * math.pi / 7 + 0.3
        f.add(Ellipsoid(tc + np.array([math.cos(a) * 3.5, math.sin(a) * 3.5, TH - 0.85]), (3.2, 0.9, 0.45), rot_matrix(0, 0, math.degrees(a) + 90)), k=0.4)  # shroud folds
    hb = tc + np.array([-CR + 1.6, -2.6, TH - 0.9])
    wr = tc + np.array([-CR + 0.75, -3.2, TH + 0.9])
    f.add(Tube([hb, wr], [rf(0.55), rf(0.45)]), k=0.15)  # bony forearm rising from the shroud
    for jx in range(4):  # fingers hooked over the rim
        c0 = wr + np.array([-0.15, -0.45 + 0.3 * jx, 0.25])
        f.add(Tube(spline([c0, c0 + np.array([-0.55, 0, 0.3]), c0 + np.array([-1.0, 0, -0.35])], 2), [rf(0.26)] * 5), k=0.05)
    # ---- the cat crouched over the coffin
    ch = tc + np.array([0, -2.6, TH + 6.0])  # chest
    hp = tc + np.array([0, 3.0, TH + 5.4])  # haunches
    f.add(Displace(Ellipsoid(ch, (4.2, 4.0, 4.4)), furf, 0.25), k=1.0)
    f.add(Displace(Ellipsoid(hp, (4.4, 4.2, 3.6)), furf, 0.25), k=1.2)
    f.add(Displace(Tube(spline([ch + np.array([0, 0, 1.4]), (ch + hp) / 2 + np.array([0, 0, 3.8]), hp + np.array([0, 0, 1.4])], 4),
                        [3.6, 3.6, 3.5, 3.4, 3.4, 3.4, 3.5, 3.6, 3.6]), furf, 0.25), k=1.2)  # arched back
    paws = []
    for sx in (-1, 1):  # forelegs over the front rim, claws hooked over the hoop
        sh = ch + np.array([sx * 2.8, -0.6, -0.8])
        el = sh + np.array([sx * 1.0, -2.2, -2.8])
        pw = tc + np.array([sx * 2.8, -CR - 0.5, TH - 1.3])
        f.add(Displace(Tube(spline([sh, el, pw], 3), [2.0, 1.8, 1.6, 1.4, 1.3, 1.25, 1.2]), furf, 0.2), k=0.6)
        f.add(Ellipsoid(pw + np.array([0, -0.3, 0.2]), (1.5, 1.3, 1.0)), k=0.3)
        for j in (-1, 0, 1, 2):
            c0 = pw + np.array([j * 0.6 - 0.3, -1.0, -0.2])
            f.add(Tube(spline([c0, c0 + np.array([0, -0.5, -0.6]), c0 + np.array([0, 0.0, -1.3])], 2), [0.42, 0.38, 0.33, 0.3, rf(0.3)]), k=0.08)  # hooked claws
        paws.append(pw)
        hk = hp + np.array([sx * 3.4, 0.6, -1.0])
        kn = hk + np.array([sx * 0.8, -2.6, -1.0])
        hpw = tc + np.array([sx * 4.4, 2.5, TH + 0.4])
        f.add(Displace(Tube(spline([hk, kn, hpw], 3), [2.2, 2.0, 1.7, 1.5, 1.4, 1.3, 1.3]), furf, 0.2), k=0.6)  # hind leg
        f.add(Ellipsoid(hpw + np.array([0, -0.8, -0.2]), (1.4, 1.8, 0.8)), k=0.3)  # hind paw on the rim
    # head: broad, tufted ears, slit eyes, snarling muzzle with fangs
    hc = ch + np.array([0, -4.2, 2.8])
    Rh = rot_matrix(-8, 0, 0)
    f.add(Displace(Ellipsoid(hc, (3.3, 3.0, 2.8), Rh), furf, 0.2), k=0.8)
    f.add(Ellipsoid(hc + np.array([0, -2.6, -0.9]), (2.0, 1.6, 1.5)), k=0.6)  # muzzle
    f.add(Ellipsoid(hc + np.array([0, -4.0, -0.4]), (0.65, 0.4, 0.45)), k=0.2)  # nose
    for sx in (-1, 1):
        ear = [hc + np.array([sx * 1.8, 0.3, 2.0]), hc + np.array([sx * 2.6, 0.6, 4.4])]
        f.add(Cone(ear[0], ear[1], 1.3, 0.3), k=0.3)  # ear
        f.add(Cone(ear[1], ear[1] + np.array([sx * 0.3, 0.2, 1.0]), 0.35, rf(0.3)), k=0.1)  # tuft
        e = hc + np.array([sx * 1.35, -2.4, 0.65])
        f.sub(Ellipsoid(e, (0.85, 0.5, 0.6), rot_matrix(0, sx * 15, 0)), k=0.1)
        f.add(Ellipsoid(e + np.array([0, 0.25, 0]), (0.75, 0.35, 0.55), rot_matrix(0, sx * 15, 0)), k=0.03)  # eye
        f.sub(Ellipsoid(e + np.array([0, -0.1, 0]), (0.13, 0.3, 0.45)), k=0.02)  # slit pupil
        f.add(Ellipsoid(e + np.array([sx * 0.1, 0.0, 0.7]), (1.0, 0.45, 0.32), rot_matrix(0, -sx * 22, 0)), k=0.15)  # brow
        for j in range(3):  # whiskers
            w0 = hc + np.array([sx * 1.4, -3.4, -0.9 - 0.3 * j])
            wp = [w0, w0 + np.array([sx * 1.4, -0.4, 0.25 - 0.1 * j]), w0 + np.array([sx * 2.6, -0.5, 0.05 - 0.3 * j]), w0 + np.array([sx * 3.4, -0.3, -0.5 - 0.35 * j])]
            Q = spline(wp, 3)
            f.add(Tube(Q, [rf(0.42 - 0.12 * i / (len(Q) - 1)) for i in range(len(Q))]), k=0.05)  # curved, tapering whisker
        f.add(Cone(hc + np.array([sx * 0.7, -3.3, -1.5]), hc + np.array([sx * 0.62, -3.6, -2.9]), 0.38, rf(0.3)), k=0.08)  # fang
    f.sub(Ellipsoid(hc + np.array([0, -3.0, -1.9]), (1.4, 1.0, 0.6)), k=0.1)  # snarling mouth
    for j in range(14):  # ruff of fur round the neck
        a = j * 2 * math.pi / 14
        d = np.array([math.cos(a), 0, math.sin(a)])
        if d[2] < -0.4:
            continue
        p0 = hc + np.array([d[0] * 2.8, 1.2, d[2] * 2.4 - 0.6])
        f.add(Cone(p0, p0 + np.array([d[0] * 1.8, 1.8, d[2] * 1.2 - 0.3]), 0.8, rf(0.32)), k=0.3)
    # raised burning tail
    tl = spline([hp + np.array([0, 3.4, 1.0]), hp + np.array([1.0, 6.5, 5.0]), hp + np.array([-0.5, 6.0, 10.0]), hp + np.array([-2.0, 3.4, 12.5])], 4)
    n = len(tl)
    f.add(Displace(Tube(tl, [1.4 - 0.5 * i / (n - 1) for i in range(n)]), furf, 0.2), k=0.6)
    # ---- flames: off the tail tip, the spine, the shoulders and the legs, streaming back (+Y) and up
    back = np.array([0.1, 1.0, 0.6])
    tops = []
    # a plume of fire from the tail tip: one great teardrop flame with two smaller tongues licking off it
    for out, L, w in ((np.array([0.0, 0.35, 1.0]), 5.6, 2.3), (np.array([-0.75, 0.3, 1.0]), 3.4, 1.3), (np.array([0.75, 0.45, 1.0]), 3.0, 1.2)):
        tip = _sheet_flame(f, tl[-1] - _n(out) * 0.4, out, back * 0.6, L, w, rng, k=0.7)
        tops.append(tip[2])
    for t in np.linspace(0.0, 1.0, 9):  # broad, wavy sheets of fire along the spine, their roots overlapping
        p = ch + (hp - ch) * t + np.array([rng.uniform(-0.5, 0.5), 0, 3.4 + 2.6 * math.sin(math.pi * t)])
        tip = _sheet_flame(f, p, np.array([rng.uniform(-0.3, 0.3), 0.15, 1.0]), back, rng.uniform(3.4, 5.0), 2.6, rng, k=0.6)
        tops.append(tip[2])
    for sx in (-1, 1):
        for p in (ch + np.array([sx * 3.6, 0.2, 1.0]), hp + np.array([sx * 3.8, 0.5, 0.5])):
            _sheet_flame(f, p, np.array([sx * 0.8, 0.2, 1.0]), back, rng.uniform(2.6, 3.6), 1.5, rng, k=0.5)
        pw = paws[0 if sx < 0 else 1]
        for dx in (-0.6, 0.6):  # flames streaming back off the forepaws
            _sheet_flame(f, pw + np.array([dx, 0.4, 0.8]), np.array([sx * 0.3, 0.4, 1.0]), back, rng.uniform(1.8, 2.4), 0.9, rng, k=0.3)
    HEAD_TOP = float(min(max(tops), G + 35.0) - H)
    # ---- funeral lantern and hand bell on the path
    lc = np.array([-10.5, -12.0, G + 1.6])
    la = _n(np.array([1.0, 0.4, 0.1]))
    lp = np.column_stack([la, _n(np.cross(np.array([0, 0, 1.0]), la)), _n(np.cross(la, np.cross(np.array([0, 0, 1.0]), la)))])
    f.add(Ellipsoid(lc, (1.8, 1.5, 1.5), lp), k=0.1)
    for s in (-1.3, -0.65, 0.0, 0.65, 1.3):
        f.add(Torus(lc + la * s, la, 1.5 * math.sqrt(max(1 - (s / 1.8) ** 2, 0.05)), config.fdm_pick(0.16, 0.45)), k=0.04)
    f.add(Cone(lc - la * 2.6, lc + la * 2.6 + np.array([3.5, 1.0, -0.9]), 0.4, 0.4), k=0.1)  # carrying pole
    if not config.FDM:
        f.sub(Displace(Ellipsoid(lc + np.array([0.2, -1.2, 0.6]), (1.0, 0.7, 0.9)), lambda X, Y, Z: 0.2 * nz(X * 3, Y * 3, Z * 3), 0.22), k=0.08)  # torn, burnt side
    # a funeral banner dropped on the road: its broken pole and the long cloth crumpled beside it
    bp0, bp1 = np.array([-14.0, 4.0, G + 0.35]), np.array([-6.5, 13.0, G + 0.35])
    f.add(Cone(bp0, bp1, rf(0.42), rf(0.4)), k=0.08)
    cl_t = config.fdm_pick(0.3, 0.5)
    for i in range(9):
        t = i / 8
        q = bp0 + (bp1 - bp0) * (0.1 + 0.75 * t) + np.array([2.0 + 0.6 * math.sin(i * 1.7), -0.8, 0.1 + 0.25 * abs(math.sin(i * 2.1))])
        yaw = math.degrees(math.atan2(bp1[1] - bp0[1], bp1[0] - bp0[0])) + 10 * math.sin(i)
        f.add(Box(q, np.array([0.75, 1.6, cl_t]), 0.12, rot_matrix(8 * math.sin(i * 2.3), 6 * math.cos(i * 1.3), yaw)), k=0.15)
    bc = np.array([10.5, -12.0, G + 1.0])
    f.add(Cone(bc, bc + np.array([0, 0, 1.8]), 1.3, 0.8), k=0.2)  # bell
    f.add(Torus(bc + np.array([0, 0, 0.1]), (0, 0, 1.0), 1.25, 0.2), k=0.05)
    f.add(Cone(bc + np.array([0, 0, 1.8]), bc + np.array([0, 0, 3.4]), config.fdm_pick(0.35, 0.55), config.fdm_pick(0.3, 0.5)), k=0.1)  # handle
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
    base, _ = textured_base(META["diam"], "cobblestone", seed=seed)
    from detailkit.sdf import field_from_ops
    sc_ = np.array([-8.4, -11.0, H + 0.35])
    sops = [("add", Displace(Ellipsoid(sc_, (3.0, 2.2, 0.45), rot_matrix(0, 0, 25)), lambda X, Y, Z: config.fdm_pick(0.35, 0.12) * nz(X * 2, Y * 2, Z), 0.4), 0.3)]
    base = base - field_from_ops(sops, config.vox(0.1), pad=0.6).to_manifold()  # scorch where the lantern burned
    base = max(base.decompose(), key=lambda p: p.volume())  # drop any cobble sliver the scorch cut loose
    return base + m


def measure_height(m):
    """Top of the highest flame above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/kasha.py",
#  "items": [
#   {"id": "detail:kasha", "name": "Kasha", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 30.0, "preview": "dnd-minis/previews/detail/kasha.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "environment": ["tomb", "urban"],
#     "features": ["burning tail", "coffin", "fangs", "fire cat", "flames"],
#     "origin": ["japanese"],
#     "pose": ["crouched snarling on a barrel coffin, wreathed in flame"],
#     "race": ["kasha"],
#     "role": ["corpse thief"]}}
#  ]}
# ///
