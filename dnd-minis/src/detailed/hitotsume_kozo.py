"""Hitotsume-kozo, Small, 25 mm base: the one-eyed boy of Japanese folklore, a harmless yokai in the shape
of a small shaven-headed temple boy who appears on dark roads and in empty rooms, startles people with his
single great eye and a lick of his long tongue, and runs off. He stands on tall wooden geta on the
flagstones of a temple yard, both hands up beside his head to spook the viewer, the wide sleeves of his
short kimono hanging from his forearms, his tongue lolling down over his chin. The temple broom he was
meant to be sweeping with lies on the ground beside a scatter of maple leaves.

Built directly as one signed-distance field in the 25 mm frame: geta with two teeth and thongs, bare
shins and feet, a short kimono (Dress) hanging straight, its left front panel overlapping the right with a
visible edge, crossed lapels and an obi tied in a bow at the back; the sleeves slide back from the raised
arms, so bare forearms come out of their open, hemmed mouths, and the sleeve pouches hang as cloth bags with
soft folds; small hands with fingers; a big bald head with a forelock tuft and one huge eye that fills the
upper face (a wide socket, an iris dome with a raised ring, a deep pupil and heavy lids), brows, a button
nose, small ears, an open mouth and one smooth, broad tongue curling over the chin.

Base (flagstone): a temple yard, with the dropped broom (a bound fan of twigs) and fallen maple leaves.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.chochin_obake import _frames as _sframes, sweep
from detailed.faerie_dragon import _FlatEllipse
from detailed.folk import Dress, Torus
from detailed.ittan_momen import _CappedCone
from detailed.undead import Tube, spline

META = {"name": "Hitotsume-kozo", "diam": 25.0, "size": "S", "height": 16.0, "color": (196, 170, 150)}
TAGS = {"category": "monster", "race": "hitotsume-kozo", "creature_type": "fey", "role": "trickster",
        "weapons": [], "gear": ["geta", "kimono", "temple broom"], "armor": "none",
        "features": ["single eye", "long tongue", "shaven head", "child"],
        "pose": "standing on geta, hands up to spook, tongue out"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=7351):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    fp = config.fdm_pick
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 19.0), config.vox(0.07))
    nz = Noise3(0.5, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.15
    # ---- geta (tall wooden clogs with two teeth) and bare feet
    for sx in (-1, 1):
        gc = np.array([sx * 1.25, -0.3, G])
        Rg = rot_matrix(0, 0, -sx * 8)
        f.add(Box(gc + np.array([0, 0, 1.15]), np.array([0.8, 1.75, fp(0.32, 0.48)]), 0.12, Rg), k=0.05)  # platform
        for ty in (-1.0, 0.9):
            f.add(Box(gc + Rg @ np.array([0, ty, 0.5]), np.array([0.74, fp(0.32, 0.47), 0.48]), 0.08, Rg), k=0.04)  # teeth
        ft = gc + np.array([0, -0.1, 1.62])
        f.add(Ellipsoid(ft + Rg @ np.array([0, -0.2, 0]), (0.55, 1.2, 0.3), Rg), k=0.15)  # foot
        for i, x in enumerate((-0.35, -0.1, 0.12, 0.32)):
            f.add(Sphere(ft + Rg @ np.array([x * sx, -1.25 + 0.06 * i, -0.05]), rf(0.26)), k=0.08)  # toes
        f.add(Tube(spline([ft + Rg @ np.array([-0.55, 0.2, -0.2]), ft + Rg @ np.array([0, -0.55, 0.32]),
                           ft + Rg @ np.array([0.55, 0.2, -0.2])], 3), [rf(0.26)] * 7), k=0.06)  # thong
        f.add(Cone(ft + np.array([0, 0.25, 0.1]), np.array([sx * 1.15, 0.0, G + 4.4]), 0.48, 0.6), k=0.3)  # shin
    # ---- short kimono hanging straight, with the left front panel overlapping the right; obi with a bow at the back
    dk = dict(flare=0.05, folds=(0.06, 9), hem_amp=0.06, bead=fp(0.32, 0.45), seed=seed)
    f.add(Dress((0.0, 0.0), 2.0, 1.65, G + 8.0, G + 3.4, **dk), k=0.2)
    over = Dress((0.0, 0.0), 2.14, 1.79, G + 7.0, G + 3.4, **dk)
    x_edge = lambda Z: -0.3 + 0.08 * (Z - (G + 3.4))  # noqa: E731  the overlap edge, slanting slightly
    f.add(Func(lambda X, Y, Z: np.maximum(np.maximum(over(X, Y, Z), x_edge(Z) - X), Y - 0.3), *over.bbox()), k=0.03)
    f.add(Ellipsoid(np.array([0, 0.05, G + 8.9]), (2.15, 1.65, 1.9)), k=0.6)  # chest
    f.add(Ellipsoid(np.array([0, 0.0, G + 7.4]), (2.25, 1.85, 0.65)), k=0.15)  # obi
    for sx in (-1, 1):
        f.add(Ellipsoid(np.array([sx * 0.9, 1.95, G + 7.5]), (0.95, 0.45, 0.6), rot_matrix(0, sx * 20, 0)), k=0.12)  # bow loop
        f.add(Box(np.array([sx * 0.45, 1.85, G + 6.4]), np.array([0.35, 0.18, 0.75]), 0.12, rot_matrix(0, -sx * 12, 0)), k=0.1)  # tail
    f.add(Sphere(np.array([0, 1.85, G + 7.5]), 0.45), k=0.08)  # knot
    for sx in (-1, 1):  # crossed lapels: the left side over the right
        a = np.array([sx * 1.35, -0.75, G + 10.4])
        b = np.array([-sx * 0.55, -1.55, G + 7.9])
        f.add(Tube(spline([a, (a + b) / 2 + np.array([0, -0.38, 0]), b], 3), [0.3] * 7), k=0.15)
    # ---- arms raised beside the head: the sleeves slide back, bare forearms come out of their open mouths
    tips = []
    for sx in (-1, 1):
        sh = np.array([sx * 2.0, 0.1, G + 9.8])
        el = np.array([sx * 3.35, -0.25, G + 9.1])
        wr = np.array([sx * 3.45, -1.0, G + 12.0])
        dfa = _n(wr - el)
        f.add(Tube([sh, el], [0.85, 0.82]), k=0.4)  # upper arm in its sleeve
        f.add(_CappedCone(el + dfa * 0.15, dfa, fp(0.95, 1.05), fp(1.27, 1.2), 0.4, 0.1), k=0.15)  # flaring sleeve mouth
        f.add(Torus(el + dfa * 0.55, dfa, fp(1.15, 1.05), fp(0.16, 0.25)), k=0.05)  # rolled hem of the opening
        if not config.FDM:
            f.sub(_CappedCone(el + dfa * 0.55, dfa, 0.6, 0.66, 0.55, 0.05), k=0.04)  # the open mouth of the sleeve
        f.add(Cone(el - dfa * 0.1, wr, fp(0.42, 0.52), fp(0.34, 0.5)), k=0.05)  # bare forearm
        # the hanging sleeve pouch (tamoto): a cloth bag falling from under the elbow, with a fold or two
        pc = el + np.array([sx * 0.15, 0.3, -1.35])
        Rp = rot_matrix(4, -sx * 8, sx * 10)
        f.add(Displace(Box(pc, np.array([fp(0.55, 0.62), 1.0, 1.35]), 0.42, Rp), lambda X, Y, Z: 0.04 * nz(X, Y, Z), 0.05), k=0.3)
        for fo, (dz0, dz1, dy) in enumerate(((0.9, -0.9, -0.45), (0.6, -1.1, 0.25))):  # soft folds down its outer face
            a = pc + Rp @ np.array([sx * fp(0.5, 0.56), dy - 0.15, dz0])
            b = pc + Rp @ np.array([sx * fp(0.5, 0.56), dy + 0.2, dz1])
            f.add(Cone(a, b, fp(0.16, 0.26), fp(0.12, 0.24)), k=0.12)
        hand = wr + np.array([0, -0.15, 0.7])
        f.add(Ellipsoid(hand, fp((0.5, 0.32, 0.58), (0.55, 0.5, 0.62)), rot_matrix(0, sx * 10, 0)), k=0.15)  # palm, facing forward
        for j, a in enumerate((-36, -12, 10, 32)):  # spread fingers
            r = math.radians(a * sx)
            d = np.array([math.sin(r), -0.12, math.cos(r)])
            f.add(Cone(hand + d * 0.35, hand + d * (1.0 - 0.06 * abs(j - 1.5)), rf(0.19), rf(0.17)), k=0.05)
        d = _n(np.array([-sx * 0.9, -0.2, 0.3]))
        f.add(Cone(hand + d * 0.25, hand + d * 0.8, rf(0.2), rf(0.18)), k=0.05)  # thumb
        tips.append(hand[2] + 1.0)
    # ---- big shaven head with a forelock tuft; one huge eye; brows, button nose, open mouth, tongue, ears
    hc = np.array([0.0, -0.35, G + 13.4])
    f.add(Cone(np.array([0, 0, G + 10.0]), hc + np.array([0, 0.2, -1.6]), 0.8, 0.85), k=0.3)  # neck
    f.add(Ellipsoid(hc, (2.4, 2.25, 2.5)), k=0.3)  # cranium
    f.add(Ellipsoid(hc + np.array([0, -0.55, -1.05]), (1.75, 1.6, 1.35)), k=0.6)  # round child's cheeks and jaw
    f.add(Ellipsoid(hc + np.array([0, -0.62, 2.28]), (0.72, 0.52, 0.32), rot_matrix(-25, 0, 0)), k=0.15)  # tuft root
    for j, x in enumerate((-0.5, -0.2, 0.12, 0.42)):  # forelock tuft, strands curling forward
        a = hc + np.array([x, -0.7 - 0.05 * j, 2.35])
        tip = hc + np.array([x * 1.35 + 0.08 * (j % 2), -1.45 + 0.1 * (j % 2), 2.62 - 0.08 * j])
        f.add(Tube(spline([a, (a + tip) / 2 + np.array([0, 0, 0.18]), tip], 3), [fp(0.32, 0.5)] * 4 + [fp(0.28, 0.47)] * 3), k=0.08)
    HEAD_TOP = float(max(hc[2] + 2.75, max(tips)) - H)
    ec = hc + np.array([0.0, -2.0, 0.55])
    f.sub(Ellipsoid(ec + np.array([0, -0.1, 0]), (1.7, 0.85, 1.35)), k=0.15)  # wide socket
    f.add(Sphere(ec + np.array([0, 0.75, 0]), 1.45), k=0.05)  # eyeball
    f.add(Sphere(ec + np.array([0.0, 0.05, -0.05]), 0.82), k=0.03)  # iris, a low dome on the eyeball
    f.add(Torus(ec + np.array([0, -0.5, -0.05]), (0, -1.0, 0), 0.74, fp(0.1, 0.17)), k=0.03)  # iris ring
    f.sub(Sphere(ec + np.array([0.0, fp(-1.08, -1.2), -0.05]), 0.38), k=0.03)  # pupil
    f.add(Ellipsoid(ec + np.array([0, -0.15, 1.25]), (fp(1.8, 1.65), fp(0.6, 0.7), fp(0.4, 0.56)), rot_matrix(-12, 0, 0)), k=0.12)  # upper lid
    f.add(Ellipsoid(ec + np.array([0, -0.05, -1.22]), (fp(1.5, 1.4), fp(0.52, 0.62), fp(0.34, 0.5))), k=0.12)  # lower lid
    for sx in (-1, 1):
        f.add(Ellipsoid(hc + np.array([sx * 0.85, -1.0, 2.25]), (0.72, fp(0.34, 0.48), fp(0.32, 0.48)), rot_matrix(-55, -sx * 12, -sx * 16)), k=0.15)  # brow
        f.add(Ellipsoid(hc + np.array([sx * 2.35, 0.1, -0.2]), (0.3, 0.45, 0.62)), k=0.15)  # ear
    f.add(Sphere(hc + np.array([0, -2.2, -1.12]), 0.27), k=0.1)  # button nose
    mc = hc + np.array([0, -1.95, -1.65])
    f.sub(Ellipsoid(mc, (0.62, 0.5, 0.36)), k=0.08)  # open mouth
    # one smooth, broad tongue lolling over the lower lip and chin, its rounded tip curling forward
    T = spline([hc + np.array([0, -1.75, -1.62]), hc + np.array([0, -2.3, -1.75]), hc + np.array([0.03, -2.5, -2.1]),
                hc + np.array([0.06, -2.48, -2.5]), hc + np.array([0.09, -2.72, -2.85]), hc + np.array([0.12, -3.05, -2.82])], 4)
    nT = len(T)
    S, N = _sframes(T, np.array([1.0, 0, 0]))
    if N[0][2] < 0:
        N = [-v for v in N]
    W = [float(np.interp(i / (nT - 1), [0, 0.25, 0.7, 1.0], [0.52, 0.62, 0.6, 0.5])) for i in range(nT)]
    TT = [fp(0.31, 0.5)] * nT
    for pr in sweep(T, S, N, W, TT):
        f.add(pr, k=0.08)
    tgE = _n(T[-1] - T[-2])
    f.add(Ellipsoid(T[-1], (W[-1], W[-1] * 0.8, TT[-1]), np.column_stack([S[-1], tgE, N[-1]])), k=0.1)  # rounded tip
    if not config.FDM:
        f.sub(Tube([T[i] + N[i] * (TT[i] + 0.05) for i in range(2, nT - 3)], [0.12] * (nT - 5)), k=0.04)  # central groove
    # ---- the temple broom: a long handle and a bound fan of fine twigs, and fallen maple leaves
    bh = np.array([-6.8, 2.4, G + 0.45])
    bd = _n(np.array([0.55, -0.85, 0.0]))
    side = _n(np.cross(bd, np.array([0, 0, 1.0])))
    f.add(Cone(bh, bh + bd * 7.6, fp(0.42, 0.52), fp(0.42, 0.52)), k=0.15)  # handle
    bb = bh + bd * 7.6
    f.add(Cone(bb - bd * 0.3, bb + bd * 0.9, 0.46, 0.62), k=0.1)  # bundled neck of the head
    for o in (0.05, 0.6):
        f.add(Torus(bb + bd * o, bd, 0.5 + 0.12 * o, fp(0.14, 0.22)), k=0.04)  # bindings
    nt = fp(17, 8)
    for j in range(nt):  # twigs splaying into a fan, lying on the stones
        u = -1.0 + 2.0 * j / (nt - 1) + rng.uniform(-0.04, 0.04)
        ang = math.radians(28 * u)
        dr = math.cos(ang) * bd + math.sin(ang) * side
        L = rng.uniform(2.4, 3.2)
        a = bb + bd * 0.7 + side * u * 0.35 + np.array([0, 0, 0.05])
        tip = a + dr * L
        tip[2] = G + 0.05
        mid = (a + tip) / 2 + side * rng.uniform(-0.12, 0.12) + np.array([0, 0, 0.04])
        f.add(Tube(spline([a, mid, tip], 3), [fp(0.3, 0.54)] * 3 + [fp(0.28, 0.52)] * 2 + [fp(0.27, 0.5)] * 2), k=0.06)
        if not config.FDM and j % 4 == 1:  # a side twiglet
            b0 = a + dr * L * 0.55
            f.add(Cone(b0, b0 + _n(dr + side * (0.6 if u < 0 else -0.6)) * 0.7 + np.array([0, 0, -0.05]), 0.26, 0.24), k=0.04)
    for (x, y) in ((4.6, -5.4), (6.2, -2.8), (-3.2, -6.4), (5.2, 4.6), (-1.8, 6.6), (2.6, -6.8)):
        c = np.array([x, y, G + 0.12])
        ang = rng.uniform(0, 2 * math.pi)
        for lobe in range(5):  # five-lobed maple leaf, pointed lobes, lying on the flagstones
            a = ang + (lobe - 2) * 0.62
            uu = np.array([math.cos(a), math.sin(a), 0])
            ln = 0.72 if lobe in (1, 2, 3) else 0.55
            f.add(_FlatEllipse(c + uu * ln * 0.85, uu, np.array([-uu[1], uu[0], 0]), np.array([0, 0, 1.0]), ln, fp(0.3, 0.46),
                               fp(0.32, 0.5)), k=0.08)
        sd = np.array([-math.cos(ang), -math.sin(ang), 0])
        f.add(Cone(c, c + sd * 0.75 + np.array([0, 0, -0.05]), rf(0.15)), k=0.05)  # stem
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
    base, _ = textured_base(META["diam"], "flagstone", seed=seed)
    return base + m


def measure_height(m):
    """Top of the raised hands or the head, whichever is higher, above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hitotsume_kozo.py",
#  "items": [
#   {"id": "detail:hitotsume_kozo", "name": "Hitotsume-kozo", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 16.0, "preview": "dnd-minis/previews/detail/hitotsume_kozo.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["temple"],
#     "features": ["child", "long tongue", "shaven head", "single eye"],
#     "gear": ["geta", "kimono", "temple broom"],
#     "origin": ["japanese"],
#     "pose": ["standing on geta, hands up to spook, tongue out"],
#     "race": ["hitotsume-kozo"],
#     "role": ["trickster"]}}
#  ]}
# ///
