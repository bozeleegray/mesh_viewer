"""Yamauba, Medium, 25 mm base: the mountain hag of Japanese folklore, an old woman of the deep mountains with
wild, unkempt white hair, a ragged kimono and a mouth that splits wide enough to swallow a child whole. She waits
for lost travellers at her lonely hut and sharpens her knife at night. She stands hunched on a mountain path in
front of a whetstone, a long carving knife in one bony hand and a lantern hanging from a staff in the other, her
great mane of hair streaming down her back, her mouth split in a huge grin.

Built directly as one signed-distance field in the 25 mm frame: a hunched, ragged-hemmed kimono with folds, an
obi sash, wide tattered sleeves, bony forearms and clawed hands; a gaunt face with sunken cheeks, a hooked nose,
glaring eyes, a huge grinning mouth full of teeth, and an enormous mane of tangled white hair falling to her
knees; a carving knife, a gnarled staff with a hanging paper lantern, a whetstone on a stump, and mountain rocks.

Base (rocky): a mountain path.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.folk import Dress, Torus
from detailed.undead import Tube, spline

META = {"name": "Yamauba", "diam": 25.0, "size": "M", "height": 19.0, "color": (190, 185, 170)}
TAGS = {"category": "monster", "race": "yamauba", "creature_type": "fey", "role": "mountain hag",
        "weapons": ["carving knife"], "gear": ["staff", "lantern", "whetstone"], "armor": "none",
        "features": ["wild white hair", "ragged kimono", "splitting grin", "clawed hands"],
        "pose": "hunched on a mountain path, knife raised, lantern on a staff"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=2525):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 20.0), config.vox(0.075))
    nz = Noise3(0.8, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    fp = config.fdm_pick
    # ---- mountain rocks and a stump with a whetstone
    for (x, y, sx_, sy_, sz_) in ((6.5, 5.5, 3.2, 2.6, 3.0), (-7.5, 5.0, 2.6, 2.4, 2.0), (8.0, -4.5, 1.6, 1.4, 1.0)):
        f.add(Displace(Ellipsoid(np.array([x, y, G]), (sx_, sy_, sz_)), lambda X, Y, Z: 0.25 * nz(X * 1.5, Y * 1.5, Z * 1.5), 0.3), k=0.3)
    sc = np.array([5.2, -2.0])
    bark = lambda X, Y, Z: 0.1 * np.abs(np.sin(np.arctan2(Y - sc[1], X - sc[0]) * 9 + 0.6 * nz(X, Y, Z * 0.5))) + 0.04 * nz(X * 3, Y * 3, Z)
    f.add(Displace(Func(lambda X, Y, Z: np.maximum(np.sqrt((X - sc[0]) ** 2 + (Y - sc[1]) ** 2) - 1.5, np.maximum(Z - (G + 2.4), (G - 0.5) - Z)),
               (sc[0] - 2, sc[1] - 2, G - 1), (sc[0] + 2, sc[1] + 2, G + 2.6)), lambda X, Y, Z: -bark(X, Y, Z) * np.clip(G + 2.3 - Z, 0, 1), 0.15), k=0.15)  # stump, with furrowed bark
    for rr in ((0.45, 0.85, 1.2) if not config.FDM else (0.75,)):  # growth rings on its sawn top
        f.add(Torus(np.array([sc[0], sc[1], G + 2.4]), (0, 0, 1.0), rr, fp(0.1, 0.18)), k=0.03)
    for (a_, L) in (((30, 1.1), (75, 0.9), (-20, 1.0), (120, 0.8)) if not config.FDM else ()):  # knife scores across the top
        d = np.array([math.cos(math.radians(a_)), math.sin(math.radians(a_)), 0])
        f.sub(Tube([np.array([sc[0], sc[1], G + 2.45]) - d * L + np.array([0.2, -0.3, 0]), np.array([sc[0], sc[1], G + 2.45]) + d * L + np.array([0.2, -0.3, 0])], [fp(0.12, 0.18)] * 2), k=0.02)
    bk = np.array([7.6, -0.6, G])  # a wooden bucket of water for the whetstone
    cyl = lambda c0, r0, z0, z1: Func(lambda X, Y, Z: np.maximum(np.sqrt((X - c0[0]) ** 2 + (Y - c0[1]) ** 2) - r0, np.maximum(z0 - Z, Z - z1)),
                                      (c0[0] - r0 - 0.5, c0[1] - r0 - 0.5, z0 - 0.5), (c0[0] + r0 + 0.5, c0[1] + r0 + 0.5, z1 + 0.5))  # a flat-ended cylinder
    f.add(cyl(bk, 1.1, G - 0.3, G + 1.8), k=0.05)
    if not config.FDM:
        f.sub(cyl(bk, 0.75, G + 1.55, G + 2.5), k=0.03)  # the water, just below the rim
    for z in ((0.35, 1.45) if not config.FDM else ()):
        f.add(Torus(bk + np.array([0, 0, z]), (0, 0, 1.0), 1.03 + 0.08 * z, fp(0.14, 0.26)), k=fp(0.03, 0.12))  # hoops
    for sx in (-1, 1):
        f.add(Box(bk + np.array([sx * 1.1, 0, 2.15]), np.array([fp(0.28, 0.45), fp(0.3, 0.5), 0.55]), 0.06), k=0.05)  # handle staves
    f.add(Tube([bk + np.array([-1.1, 0, 2.6]), bk + np.array([1.1, 0, 2.6])], [fp(0.22, 0.48)] * 2), k=0.05)  # handle bar
    f.add(Box(np.array([sc[0], sc[1], G + 2.75]), (1.0, fp(0.45, 0.5), fp(0.35, 0.48)), 0.1, rot_matrix(0, 0, 20)), k=0.1)  # whetstone
    # ---- ragged kimono, hunched
    c = np.array([-0.5, 0.2])
    f.add(Dress((c[0], c[1], G), 1.5, 1.3, G + 7.0, G + 0.0, flare=0.22, folds=(0.25, 11), hem_amp=0.35, bead=fp(0.3, 0.48),
                ragged=fp(0.35, 0.15), seed=seed), k=0.2)
    sh = np.array([c[0], c[1] - 0.6, G + 10.0])
    f.add(Ellipsoid(np.array([c[0], c[1] + 0.2, G + 8.2]), (1.7, 1.4, 2.0), rot_matrix(25, 0, 0)), k=0.6)  # hunched torso
    f.add(Ellipsoid(np.array([c[0], c[1] + 0.6, G + 9.6]), (1.8, 1.3, 1.1)), k=0.5)  # hump of the back
    f.add(Torus(np.array([c[0], c[1] + 0.05, G + 6.9]), np.array([0, 0.15, 1.0]), 1.55, 0.45), k=0.2)  # obi
    # ---- head: gaunt face, hooked nose, a huge grin
    hc = np.array([c[0], c[1] - 1.7, G + 11.3])
    f.add(Tube([sh + np.array([0, 0.6, -0.3]), hc + np.array([0, 0.5, -0.6])], [0.85, 0.7]), k=0.3)
    f.add(Ellipsoid(hc, (1.1, 1.15, 1.35)), k=0.3)
    f.add(Ellipsoid(hc + np.array([0, -0.85, 0.5]), (0.85, 0.35, 0.22)), k=0.15)  # brow
    for sx in (-1, 1):
        e = hc + np.array([sx * 0.42, -0.95, 0.3])
        f.sub(Sphere(e, 0.27), k=0.06)
        f.add(Sphere(e + np.array([0, 0.03, 0]), 0.2 if rf(0.2) == 0.2 else 0.23), k=0.02)  # glaring eyes
        f.add(Ellipsoid(hc + np.array([sx * 0.6, -0.75, -0.05]), (0.28, 0.25, 0.3)), k=0.1)  # cheekbones
    f.add(Tube(spline([hc + np.array([0, -1.05, 0.25]), hc + np.array([0, -1.45, -0.05]), hc + np.array([0, -1.3, -0.35])], 2),
               [0.26, 0.28, 0.27, 0.25, rf(0.22)]), k=0.1)  # hooked nose
    grin = []
    for x in np.linspace(-1.05, 1.05, 11):  # a grin split from ear to ear, its corners curling up
        q = 1 - (x / 1.12) ** 2
        grin.append(hc + np.array([x, -1.12 * math.sqrt(max(q, 0.02)) + 0.02, -0.72 + 0.45 * (x / 1.05) ** 4]))
    f.sub(Tube(grin, [0.16, 0.2, 0.24, 0.28, 0.3, 0.3, 0.3, 0.28, 0.24, 0.2, 0.16]), k=0.05)
    f.sub(Ellipsoid(hc + np.array([0, -1.0, -0.72]), (0.7, 0.4, 0.3)), k=0.06)  # the mouth gaping at its middle
    for j in range(9):  # teeth along the split
        x = -0.85 + 0.2125 * j
        q = 1 - (x / 1.12) ** 2
        p0 = hc + np.array([x, -1.12 * math.sqrt(max(q, 0.02)) + 0.2, -0.72 + 0.45 * (x / 1.05) ** 4 + 0.27])
        f.add(Cone(p0, p0 + np.array([0, -0.02, -0.3]), fp(0.14, 0.2), rf(0.1)), k=0.02)
    f.add(Ellipsoid(hc + np.array([0, -0.75, -1.15]), (0.45, 0.35, 0.28)), k=0.15)  # pointed chin
    # ---- enormous tangled mane of white hair streaming down her back, uneven, with loose strands blowing sideways
    matt = lambda X, Y, Z: 0.08 * nz(X * 2.5, Y * 2.5, Z * 2.5)
    for j in range(26):
        a_ = math.radians(-120 + 240 * j / 25)  # around the back of the head
        d = np.array([math.sin(a_), math.cos(a_), 0.0])
        p = hc + d * 0.85 + np.array([0, 0, 0.6 - 0.2 * abs(math.cos(a_))])
        dn = rng.uniform(4.5, 8.5)
        wig = rng.uniform(-0.6, 0.6)
        Q = spline([p, p + d * 1.4 + np.array([wig, 0.4, -1.0]), p + d * 2.0 + np.array([-wig, 0.8, -dn * 0.55]),
                    p + d * 2.2 + np.array([wig * 1.5, 1.0, -dn])], 2)
        r0 = rng.uniform(0.45, 0.8)
        f.add(Displace(Tube(Q, np.linspace(max(r0, fp(0.4, 0.55)), max(fp(0.4, 0.52), r0 * 0.65), len(Q)).tolist()), matt, 0.09), k=0.2)
    for j in range(5):  # loose strands blowing out sideways
        sg = 1 if j % 2 else -1
        p = hc + np.array([sg * 0.9, 0.5, 0.4 - 0.4 * j])
        Q = spline([p, p + np.array([sg * 1.4, 0.6, 0.3]), p + np.array([sg * 2.6, 1.1, -0.2]), p + np.array([sg * 3.4, 1.4, -0.9 - 0.3 * j])], 3)
        f.add(Tube(Q, np.linspace(0.42, fp(0.32, 0.48), len(Q)).tolist()), k=0.15)
    for j in range(7):  # tangled, matted locks on the crown, curling over one another
        a_ = j * 2 * math.pi / 7 + 0.3
        p = hc + np.array([0.55 * math.cos(a_), 0.5 * math.sin(a_) + 0.25, 1.0])
        tw = np.array([-math.sin(a_), math.cos(a_), 0]) * (0.8 if j % 2 else -0.8)
        Q = spline([p, p + np.array([0.6 * math.cos(a_), 0.6 * math.sin(a_), 0.7]) + tw * 0.4, p + np.array([0.4 * math.cos(a_), 0.4 * math.sin(a_), 1.1]) + tw,
                    p + np.array([-0.2 * math.cos(a_), -0.2 * math.sin(a_), 0.6]) + tw * 1.2], 3)
        f.add(Displace(Tube(Q, np.linspace(0.55, 0.4, len(Q)).tolist()), matt, 0.09), k=0.25)
    # ---- arms in tattered sleeves; bony clawed hands
    for sx in (-1, 1):  # arms brought forward, clear of the mane, so knife and staff read
        s0 = sh + np.array([sx * 1.4, 0.0, -0.2])
        if sx > 0:  # her left raises the carving knife high in front of her
            el = s0 + np.array([1.0, -1.6, -0.3])
            hd = el + np.array([-0.2, -1.2, 1.9])
        else:  # her right grips the staff out in front
            el = s0 + np.array([-0.8, -1.5, -1.3])
            hd = el + np.array([-0.4, -1.6, 0.2])
        f.add(Tube([s0, el], [0.7, 0.62]), k=0.3)
        sl = s0 + (el - s0) * 0.6 + np.array([0, 0.2, -0.6])
        f.add(Ellipsoid(sl, (0.6, 0.75, 0.95)), k=0.3)  # short tattered sleeve, hanging from the upper arm
        for t in range(3):
            q = sl + np.array([sx * 0.18 * (t - 1), 0.25 * (t - 1), -0.9])
            f.add(Cone(q + np.array([0, 0, 0.5]), q + np.array([0, 0, -0.5]), 0.38, rf(0.28)), k=0.1)  # its rags
        f.add(Tube([el, hd], [fp(0.36, 0.5), fp(0.32, 0.48)]), k=0.15)  # bony forearm
        f.add(Sphere(el, fp(0.4, 0.52)), k=0.1)  # knobbed elbow
        f.add(Sphere(hd, 0.42), k=0.12)
        for k_ in range(4):  # claws
            dk = _n(np.array([sx * (0.3 - 0.2 * k_), -1.0, -0.6]))
            f.add(Cone(hd + dk * 0.3, hd + dk * 0.95, fp(0.2, 0.32), rf(0.12)), k=0.05)
        if sx > 0:
            kb = hd + np.array([0, 0, 0.2])
            f.add(Tube([kb + np.array([0, 0, -0.4]), kb + np.array([0, 0, 0.7])], [fp(0.32, 0.5)] * 2), k=0.05)  # hilt
            f.add(Func(lambda X, Y, Z, kb=kb: np.maximum(np.maximum(np.abs(Y - kb[1]) - fp(0.3, 0.47), np.abs(X - kb[0] - 0.25 + 0.08 * (Z - kb[2] - 0.7)) - 0.5 + fp(0.1, 0.0) * np.clip(Z - kb[2] - 0.7, 0, 3)),
                                                              np.maximum((kb[2] + 0.7) - Z, Z - (kb[2] + 3.6))),
                       kb - np.array([1, 2, 1]), kb + np.array([1, 2, 4.0])), k=0.05)  # broad carving blade
        else:
            sb = np.array([hd[0] - 0.2, hd[1] - 0.2, G - 0.3])
            st = hd + np.array([0, 0, 4.2])
            f.add(Tube(spline([sb, (sb + st) / 2 + np.array([0.2, 0.1, 0]), st], 2), [fp(r_, 0.52) for r_ in (0.42, 0.4, 0.38, 0.36, 0.36)]), k=0.1)  # staff
            hook = st + np.array([0, -1.2, 0.2])
            f.add(Tube(spline([st, st + np.array([0, -0.7, 0.6]), hook], 2), [fp(r_, 0.5) for r_ in (0.36, 0.34, 0.32, 0.32, 0.32)]), k=0.06)
            ln = hook + np.array([0, 0, -1.9])
            f.add(Tube([hook, ln + np.array([0, 0, 1.0])], [fp(0.3, 0.48)] * 2), k=0.04)  # cord
            f.add(Ellipsoid(ln, (0.75, 0.75, 1.0)), k=0.05)  # paper lantern
            for z in (-0.5, 0.0, 0.5):
                f.add(Torus(ln + np.array([0, 0, z]), (0, 0, 1), 0.68 + (0.05 if z == 0 else 0.0), fp(0.14, 0.24)), k=0.02)
            f.add(Cone(ln + np.array([0, 0, 0.8]), ln + np.array([0, 0, 1.1]), 0.45, 0.4), k=0.04)
    HEAD_TOP = float(hc[2] + 2.2 - H)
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
    """Top of her hair above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/yamauba.py",
#  "items": [
#   {"id": "detail:yamauba", "name": "Yamauba", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 19.0, "preview": "dnd-minis/previews/detail/yamauba.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["mountain"],
#     "features": ["clawed hands", "ragged kimono", "splitting grin", "wild white hair"],
#     "gear": ["lantern", "staff", "whetstone"],
#     "origin": ["japanese"],
#     "pose": ["hunched on a mountain path, knife raised, lantern on a staff"],
#     "race": ["yamauba"],
#     "role": ["mountain hag"],
#     "weapons": ["carving knife"]}}
#  ]}
# ///
