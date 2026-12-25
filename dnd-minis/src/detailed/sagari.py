"""Sagari, Medium, 25 mm base: the hanging horse head of Japanese (Kyushu) folklore, the spirit of a horse that died
by the roadside, which hangs as a bare horse's head from the branches of an enoki tree, neighing and swinging down
at travellers who pass beneath at night, bringing fever to any who see it. A gnarled roadside hackberry leans over a
country path, and from a low branch the horse's head dangles by a tangle of its own mane, mouth open in a scream,
its eyes rolling; a toppled straw sandal and a broken rope halter lie on the path below.

Built directly as one signed-distance field in the 25 mm frame: a twisted enoki trunk with bark ridges, exposed
roots and two spreading limbs with leaf clusters; the horse's head hanging upside-down-ish from a limb on a twisted
rope of mane: a long skull with flared nostrils, a gaping mouth with teeth, a rolling eye, laid-back ears and a
ragged neck stump trailing tendrils of mane; a waraji sandal, a rope halter and a jizo-like roadside stone marker.

Base (earth): a country path.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Sagari", "diam": 25.0, "size": "M", "height": 19.0, "color": (110, 90, 70)}
TAGS = {"category": "monster", "race": "sagari", "creature_type": "undead", "role": "roadside spirit",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["hanging horse head", "enoki tree", "screaming"],
        "pose": "dangling from a tree branch by its mane"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=5353):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    fp = config.fdm_pick
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 20.0), config.vox(0.08))
    nz = Noise3(0.8, seed)
    G = H + 0.2
    # ---- gnarled enoki trunk leaning over the path
    tb = np.array([6.0, 5.5, G - 0.4])
    T = spline([tb, tb + np.array([-0.6, -0.4, 5.0]), tb + np.array([-1.8, -1.2, 10.0]), tb + np.array([-2.4, -1.6, 14.0])], 4)
    f.add(Displace(Tube(T, np.linspace(2.1, 1.3, len(T)).tolist()), lambda X, Y, Z: 0.18 * nz(X * 2.5, Y * 2.5, Z * 0.7), 0.22), k=0.3)
    for a in (-160, -100, -40, 20, 80, 140):  # exposed roots
        r = math.radians(a)
        d = np.array([math.cos(r), math.sin(r), 0])
        b = tb + np.array([0, 0, 1.6]) + d * 1.6
        f.add(Tube(spline([b, b + d * 1.8 + np.array([0, 0, -1.2]), b + d * 3.0 + np.array([0, 0, -1.8])], 2), [0.85, 0.7, 0.55, 0.5, 0.45]), k=0.3)
    # two spreading limbs: the long one reaches out over the path
    top = T[-1]
    L1 = spline([T[-4], T[-4] + np.array([-3.0, -2.5, 1.5]), T[-4] + np.array([-7.0, -5.0, 1.8]), T[-4] + np.array([-9.5, -6.2, 0.8])], 4)
    f.add(Tube(L1, np.linspace(1.1, 0.5, len(L1)).tolist()), k=0.3)
    L2 = spline([top, top + np.array([1.0, 1.2, 2.0]), top + np.array([2.2, 1.4, 3.6])], 3)
    f.add(Tube(L2, np.linspace(1.0, 0.6, len(L2)).tolist()), k=0.3)
    rngc = np.random.default_rng(seed)
    for P in (L1, L2):  # twigs carrying sprays of small enoki leaves
        for p in P[3::3]:
            for k_ in range(2):
                dr = _n(np.array([rngc.normal(0, 0.8), rngc.normal(0, 0.8), 1.0]))
                tw_end = p + dr * rngc.uniform(1.4, 2.0)
                f.add(Tube(spline([p, (p + tw_end) / 2 + np.array([rngc.normal(0, 0.2), rngc.normal(0, 0.2), 0]), tw_end], 2), np.linspace(0.42, fp(0.3, 0.47), 5).tolist()), k=0.1)
                for l_ in range(7):
                    q = tw_end + np.array([rngc.normal(0, 0.45), rngc.normal(0, 0.45), rngc.normal(0.1, 0.3)])
                    f.add(Ellipsoid(q, (fp(0.5, 0.62), fp(0.36, 0.52), fp(0.31, 0.48)), rot_matrix(rngc.uniform(-40, 40), rngc.uniform(-40, 40), rngc.uniform(0, 180))), k=0.12)  # leaves
    # ---- the horse head swinging from the long limb on a tangle of its own mane
    hi = int(len(L1) * 0.62)
    hang = L1[hi]
    dl = _n(L1[hi + 1] - L1[hi - 1])
    u1 = _n(np.cross(dl, (0, 0, 1)))
    u2 = np.cross(dl, u1)
    rl = 1.1 - 0.6 * hi / (len(L1) - 1) + 0.25
    for st in range(3):  # strands wound round the branch
        WQ = [hang + dl * (0.5 * t - 0.6) + (u1 * math.cos(st * 2.1 + t * 2 * math.pi) + u2 * math.sin(st * 2.1 + t * 2 * math.pi)) * rl for t in np.linspace(0, 1.6, 14)]
        f.add(Tube(WQ, [fp(0.3, 0.52)] * len(WQ)), k=0.12)
    S_ = 1.3
    hc = hang + np.array([1.4, -0.5, -6.6])  # caught mid-swing, off to one side
    top_ = hc + np.array([-0.2, 0.6, 2.0])
    for st in range(3):  # the rope: three strands of mane twisted together, angled with the swing
        RQ = []
        for t in np.linspace(0, 1, 14):
            c_ = hang - np.array([0, 0, rl]) + (top_ - hang + np.array([0, 0, rl])) * t + np.array([0.3, 0, 0]) * math.sin(math.pi * t)
            a = st * 2.1 + t * 4 * math.pi
            RQ.append(c_ + np.array([math.cos(a), math.sin(a), 0]) * fp(0.28, 0.0))
        f.add(Tube(RQ, [fp(0.3, 0.62)] * len(RQ)), k=0.08)
        if config.FDM:
            break
    for (o, L_) in (((0.4, 0.2, -1.5), 1.8), ((-0.3, -0.3, -2.6), 1.4), ((0.2, -0.2, -3.8), 1.6)):  # loose strands blowing back
        p0 = hang + np.array(o)
        f.add(Tube(spline([p0, p0 + np.array([-0.6, 0.4, -0.5]), p0 + np.array([-1.0 * L_, 0.5, -0.9])], 2), np.linspace(fp(0.3, 0.47), fp(0.29, 0.46), 5).tolist()), k=0.06)
    # long skull, swung nose-down and rolled with the swing
    ax = _n(np.array([0.45, -0.8, -0.55]))
    up = _n(np.cross(np.cross(ax, np.array([0.25, 0, 1.0])), ax))
    side = _n(np.cross(ax, up))
    rot = np.stack([side, ax, up], 1)
    f.add(Ellipsoid(hc, (1.15 * S_, 1.6 * S_, 1.25 * S_), rot), k=0.3)  # cranium / jowls
    mz = hc + ax * 2.6 * S_
    f.add(Tube([hc + ax * 0.6 * S_, mz], [1.0 * S_, 0.7 * S_]), k=0.5)  # long face
    f.add(Ellipsoid(mz + ax * 0.2 + up * 0.15, (0.8 * S_, 0.6 * S_, 0.6 * S_), rot), k=0.25)  # upper muzzle
    for s_ in (-1, 1):
        f.add(Sphere(mz + ax * 0.65 * S_ + side * s_ * 0.38 * S_ + up * 0.3 * S_, 0.32 * S_), k=0.1)  # flared nostril wings
        f.sub(Ellipsoid(mz + ax * 0.85 * S_ + side * s_ * 0.38 * S_ + up * 0.25 * S_, (0.18 * S_, 0.2 * S_, 0.25 * S_), rot), k=0.03)  # nostrils
        e = hc + side * s_ * 0.95 * S_ + ax * 0.3 * S_ + up * 0.4 * S_
        f.add(Sphere(e, 0.32 * S_), k=0.04)  # rolling eyes
        f.sub(Sphere(e + side * s_ * 0.18 + up * 0.2, fp(0.15, 0.18)), k=0.02)
        f.add(Cone(hc - ax * 0.6 * S_ + side * s_ * 0.6 * S_ + up * 1.0 * S_, hc - ax * 1.8 * S_ + side * s_ * 0.9 * S_ + up * 1.2 * S_, fp(0.45, 0.5), rf(0.2)), k=0.1)  # laid-back ears
        for (a0, a1) in (((0.4, 0.6), (1.4, 0.1)), ((-0.2, 0.2), (1.0, -0.4)), ((1.2, -0.2), (2.0, 0.3))):  # swollen veins
            v0 = hc + ax * a0[0] * S_ + up * a0[1] * S_ + side * s_ * 0.92 * S_
            v1 = hc + ax * a1[0] * S_ + up * a1[1] * S_ + side * s_ * 0.82 * S_
            f.add(Tube(spline([v0, (v0 + v1) / 2 + up * 0.15 + side * s_ * 0.05, v1], 2), [fp(0.22, 0.36)] * 5), k=0.05)
    gape = 0.65  # the lower jaw thrown wide in a scream
    jd = _n(ax * math.cos(gape) - up * math.sin(gape))
    jw0 = hc + ax * 0.8 * S_ - up * 0.75 * S_
    f.sub(Box(mz - up * 0.55 * S_ - ax * 0.1, (0.55 * S_, 1.3 * S_, 0.32 * S_), 0.05, rot), k=0.05)  # gaping mouth
    f.add(Tube([jw0, jw0 + jd * 2.4 * S_], [0.62 * S_, 0.45 * S_]), k=0.2)  # lower jaw, flung open
    f.add(Ellipsoid(jw0 + jd * 2.5 * S_, (0.55 * S_, 0.42 * S_, 0.32 * S_), np.stack([side, jd, np.cross(side, jd)], 1)), k=0.15)  # chin
    for s_ in (-1, 1):  # flared, curled-back lips
        f.add(Tube(spline([mz - up * 0.25 * S_ - ax * 0.6 * S_ + side * s_ * 0.6 * S_, mz - up * 0.3 * S_ + ax * 0.3 * S_ + side * s_ * 0.55 * S_,
                           mz - up * 0.25 * S_ + ax * 0.75 * S_ + side * s_ * 0.2 * S_, mz - up * 0.25 * S_ + ax * 0.8 * S_], 2), [fp(0.29, 0.46)] * 7), k=0.08)
        lb = jw0 + jd * 2.5 * S_ + np.cross(side, jd) * 0.25 * S_
        f.add(Tube(spline([jw0 + jd * 0.8 * S_ + side * s_ * 0.55 * S_ + np.cross(side, jd) * 0.3 * S_, lb + side * s_ * 0.4 * S_, lb], 2), [fp(0.29, 0.46)] * 5), k=0.08)
    for j in range(5):  # teeth
        x = (j - 2) * 0.24 * S_
        f.add(Box(mz - up * 0.32 * S_ + ax * (0.55 * S_) + side * x, (fp(0.13, 0.18), fp(0.16, 0.2), 0.17), 0.03, rot), k=0.01)
        f.add(Box(jw0 + jd * 2.1 * S_ + np.cross(side, jd) * 0.35 * S_ + side * x * 0.8, (fp(0.1, 0.15), fp(0.13, 0.16), 0.15), 0.03, np.stack([side, jd, np.cross(side, jd)], 1)), k=0.01)
    # ragged neck stump trailing tendrils of mane
    nk = hc - ax * 1.3 * S_
    for j in range(7):
        a = j * 2 * math.pi / 7
        d = side * math.cos(a) + up * math.sin(a)
        p = nk + d * 0.8 * S_
        f.add(Tube(spline([p, p - ax * 0.6 + d * 0.3 + np.array([0, 0, -0.4]), p - ax * 0.8 + d * 0.4 + np.array([-0.4, 0, -1.6 - 0.3 * (j % 3)])], 2),
                   [fp(0.42, 0.5), fp(0.4, 0.5), fp(0.36, 0.48), fp(0.32, 0.47), rf(0.28)]), k=0.12)
    for j in range(5):  # forelock and mane hanging off the poll
        p = hc - ax * 0.9 * S_ + up * 1.0 * S_ + side * (j - 2) * 0.35
        f.add(Tube(spline([p, p + up * 0.3 + ax * 0.6, p + ax * 1.2 + np.array([-0.3, 0, -0.8])], 2), [fp(0.36, 0.5), fp(0.34, 0.48), fp(0.32, 0.47), fp(0.3, 0.47), rf(0.28)]), k=0.1)
    HEAD_TOP = float(max(p[2] for p in L2) + 1.4 - H)
    # ---- the path below: a dropped waraji sandal, a broken halter, a fallen paper lantern
    ws = np.array([-3.0, -6.0, G + 0.2])
    Rw = rot_matrix(0, 0, 25)
    f.add(Ellipsoid(ws, (0.95, 1.9, fp(0.38, 0.46)), Rw), k=0.05)  # woven straw sole
    if not config.FDM:
        for t in np.linspace(-1.4, 1.4, 8):
            f.sub(Box(ws + Rw @ np.array([0, t, 0.38]), (0.9, 0.05, 0.06), 0.02, Rw), k=0.01)  # weave
    f.add(Tube(spline([ws + Rw @ np.array([-0.7, -0.6, 0.2]), ws + Rw @ np.array([0, -1.3, 0.55]), ws + Rw @ np.array([0.7, -0.6, 0.2])], 2), [fp(0.29, 0.46)] * 5), k=0.04)  # toe loop
    f.add(Tube(spline([ws + Rw @ np.array([-0.8, 0.6, 0.2]), ws + Rw @ np.array([-1.6, 1.4, 0.15]), ws + Rw @ np.array([-1.1, 2.4, 0.15])], 2), [fp(0.29, 0.46)] * 5), k=0.04)  # loose tie
    hb = np.array([2.6, -7.6, G + 0.3])
    f.add(Torus(hb, (0.15, 0, 1), 1.0, fp(0.3, 0.47)), k=0.04)  # halter noseband
    f.add(Tube(spline([hb + np.array([1.0, 0, 0]), hb + np.array([2.2, 0.9, 0]), hb + np.array([3.4, 0.2, 0]), hb + np.array([4.2, 1.0, 0])], 2), [fp(0.3, 0.47)] * 7), k=0.04)  # snapped lead
    f.add(Box(hb + np.array([-1.0, 0, 0.05]), (0.25, 0.4, fp(0.25, 0.4)), 0.06), k=0.03)  # buckle
    lc = np.array([-6.2, -1.6, G + 0.75])
    ld = _n(np.array([1.0, 0.4, 0.0]))
    f.add(Tube([lc - ld * 1.0, lc + ld * 1.0], [0.75, 0.75]), k=0.08)  # chochin lantern lying on its side
    for t in np.linspace(-0.7, 0.7, 5):
        f.add(Torus(lc + ld * t, ld, 0.76, fp(0.1, 0.22)), k=0.02)  # ribs
    for sg in (-1, 1):
        f.add(Tube([lc + ld * sg * 1.0, lc + ld * sg * 1.25], [0.55, 0.55]), k=0.04)  # caps
    f.add(Torus(lc + ld * 1.45 + np.array([0, 0, 0.2]), np.cross(ld, (0, 0, 1)), 0.4, fp(0.14, 0.3)), k=0.04)  # handle
    sm = np.array([-7.2, 3.5, G])
    f.add(Box(sm + np.array([0, 0, 2.0]), (0.8, 0.6, 2.2), 0.3), k=0.1)  # roadside stone marker
    f.add(Cone(sm + np.array([0, 0, 4.0]), sm + np.array([0, 0, 4.9]), 0.95, 0.35), k=0.1)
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
    """Top of the tree's canopy above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/sagari.py",
#  "items": [
#   {"id": "detail:sagari", "name": "Sagari", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 19.0, "preview": "dnd-minis/previews/detail/sagari.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["grassland"],
#     "features": ["enoki tree", "hanging horse head", "screaming"],
#     "origin": ["japanese"],
#     "pose": ["dangling from a tree branch by its mane"],
#     "race": ["sagari"],
#     "role": ["roadside spirit"]}}
#  ]}
# ///
