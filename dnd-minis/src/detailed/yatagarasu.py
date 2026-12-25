"""Yatagarasu, Medium, 25 mm base: the three-legged crow of Japanese myth, the sun's messenger sent by the
gods to guide the first emperor through the mountains of Kumano. It perches on a crag, three legs gripping
the rock, wings half-raised, beak open in a cry, against a great sun disc with rays, a sacred rope with paper
streamers tied round the crag below.

Built directly as one signed-distance field in the 25 mm frame: a rocky crag; a crow with a deep breast,
layered feathers on the body (rows of overlapping scale-like feather tips), wings half-raised with primary
feathers fanned as separate blades, a fanned tail, a heavy beak with an open gape, a bright eye, and three
scaly legs with taloned feet on the rock; a sun disc with a rim and alternating rays behind it; a twisted
shimenawa rope with zigzag paper streamers.

Base (rocky): a mountain crag.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.faerie_dragon import _FlatEllipse
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Yatagarasu", "diam": 25.0, "size": "M", "height": 20.0, "color": (40, 40, 50)}
TAGS = {"category": "monster", "race": "yatagarasu", "creature_type": "celestial", "role": "guide",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["three legs", "crow", "sun disc", "sacred rope"],
        "pose": "perched on a crag crying out, wings half-raised before the sun"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=1313):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 21.5), config.vox(0.075))
    nz = Noise3(0.9, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    rock = lambda X, Y, Z: 0.3 * nz(X, Y, Z * 0.7)
    # ---- the crag
    f.add(Displace(Cone(np.array([0, 0.8, G - 0.5]), np.array([0.3, 0.6, G + 6.0]), 5.5, 2.6), rock, 0.35), k=0.8)
    f.add(Displace(Ellipsoid(np.array([-4.5, 2.5, G + 1.0]), (3.0, 2.5, 2.0)), rock, 0.35), k=0.8)
    f.add(Displace(Ellipsoid(np.array([4.0, -2.0, G + 0.8]), (2.4, 2.0, 1.6)), rock, 0.35), k=0.8)
    CT = G + 7.4  # crag top
    fp = config.fdm_pick
    # sacred shimenawa rope round the crag: two strands twisted together, with large zigzag shide streamers
    N = 72
    ts = np.linspace(0, 2 * math.pi, N + 1)
    ctr = [np.array([4.35 * math.cos(t), 0.8 + 3.85 * math.sin(t), G + 3.2 + 0.25 * math.sin(2 * t)]) for t in ts]
    if config.FDM:  # two twisted strands leave a crevice too fine for FDM: one thick rope with twist rings
        f.add(Tube(ctr, [0.62] * len(ctr)), k=0.1)
        for i in range(0, N, 3):
            f.add(Torus(ctr[i], _n(ctr[i + 1] - ctr[i]), 0.6, 0.26), k=0.05)
    for ph in ((0.0, math.pi) if not config.FDM else ()):
        strand = []
        for i, t in enumerate(ts):
            out = _n(np.array([math.cos(t), math.sin(t), 0]))
            w = 7 * t + ph
            strand.append(ctr[i] + out * 0.3 * math.cos(w) + np.array([0, 0, 0.3 * math.sin(w)]))
        f.add(Tube(strand, [0.42] * len(strand)), k=0.08)
    st_t = fp(0.28, 0.46)
    for t in (-2.2, -1.55, -0.9, -0.25):  # zigzag paper streamers on the front
        p = np.array([4.75 * math.cos(t), 0.8 + 4.25 * math.sin(t), G + 2.9])
        out = _n(np.array([math.cos(t), math.sin(t), 0]))
        tan = np.array([-out[1], out[0], 0])
        z = p.copy()
        for k_ in range(4):
            a_, b_ = z, z + np.array([0, 0, -0.62]) + tan * (0.5 if k_ % 2 == 0 else -0.5)
            f.add(Box((a_ + b_) / 2 + out * 0.1, np.array([0.55, st_t, 0.36]), 0.05, np.column_stack([tan, out, np.array([0, 0, 1.0])])), k=0.05)
            z = b_
    # ---- the sun disc behind: concentric rings and a ring of flat flames
    sc = np.array([0, 6.3, CT + 7.0])  # set back clear of the wingtips
    yn = np.array([0, 1.0, 0])
    f.add(_FlatEllipse(sc, np.array([1.0, 0, 0]), np.array([0, 0, 1.0]), yn, 5.2, 5.2, 0.45), k=0.2)
    f.add(Torus(sc + np.array([0, -0.35, 0]), yn, 5.0, 0.38), k=0.08)  # rim
    for (rr, tr_) in ((3.7, fp(0.28, 0.42)), (2.4, fp(0.28, 0.42)), (1.2, fp(0.3, 0.42))):  # concentric rings on the face
        f.add(Torus(sc + np.array([0, -0.45, 0]), yn, rr, tr_), k=0.05)
    f.add(Sphere(sc + np.array([0, -0.2, 0]), 0.75), k=0.1)  # boss
    for j in range(24):  # small flame tongues between the rings
        a_ = j * 2 * math.pi / 24 + 0.13
        d = np.array([math.cos(a_), 0, math.sin(a_)])
        tg = np.array([-math.sin(a_), 0, math.cos(a_)])
        c = sc + d * 3.05 + np.array([0, -0.42, 0])
        f.add(_FlatEllipse(c, _n(d + tg * 0.5), _n(np.cross(yn, _n(d + tg * 0.5))), yn, 0.5, 0.2 if not config.FDM else 0.3, 0.12 if not config.FDM else 0.2), k=0.04)
    zcap = G + 21.0
    fl_t = fp(0.3, 0.46)
    for j in range(16):  # rays as flat, kinked flames
        a_ = j * 2 * math.pi / 16
        d = np.array([math.cos(a_), 0, math.sin(a_)])
        tg = np.array([-math.sin(a_), 0, math.cos(a_)])
        L = 2.4 if j % 2 == 0 else 1.5
        base = sc + d * 4.9
        mid = base + d * L * 0.55 + tg * 0.35
        tip = mid + d * L * 0.5 - tg * 0.25
        if tip[2] > zcap - 0.2:
            continue
        for (p0, p1, w) in ((base, mid, 0.65), (mid, tip, 0.4)):
            u = _n(p1 - p0)
            if config.FDM:
                f.add(Ellipsoid((p0 + p1) / 2, (float(np.linalg.norm(p1 - p0)) * 0.6 + 0.1, w + 0.1, 0.6), np.column_stack([u, _n(np.cross(yn, u)), yn])), k=0.1)
            else:
                f.add(_FlatEllipse((p0 + p1) / 2, u, _n(np.cross(yn, u)), yn, float(np.linalg.norm(p1 - p0)) * 0.6 + 0.1, w, fl_t), k=0.08)
    f.add(Cone(np.array([0, 4.2, CT - 2.6]), sc - np.array([0, 0, 4.8]), 0.8, 0.8), k=0.3)  # post from the crag
    HEAD_TOP = float(min(zcap, sc[2] + 7.2) - H)
    # ---- the crow
    feather = lambda X, Y, Z: 0.03 * nz(X * 4, Y * 4, Z * 4)
    bc = np.array([0, 0.3, CT + 3.2])
    Rb = rot_matrix(-25, 0, 0)
    f.add(Displace(Ellipsoid(bc, (1.9, 2.6, 2.0), Rb), feather, 0.04), k=0.5)  # body
    bb = bc + np.array([0, -1.2, 0.9])
    br = np.array([1.7, 1.4, 1.7])
    f.add(Ellipsoid(bb, br), k=0.6)  # deep breast
    for row in range(5 if not config.FDM else 0):  # smooth overlapping breast feathers, each with a sheen ridge down its middle
        el = math.radians(38 - 17 * row)
        for i in range(-3, 4):
            az = (i + 0.5 * (row % 2)) * 0.36
            q = np.array([math.sin(az) * math.cos(el), -math.cos(az) * math.cos(el), math.sin(el)])
            p = bb + q * br
            n = _n(q / br)
            tv = _n(np.array([0, 0, -1.0]) - np.dot(np.array([0, 0, -1.0]), n) * n)
            tu = np.cross(tv, n)
            Rf = np.column_stack([tu, tv, n])
            f.add(Ellipsoid(p + tv * 0.15 + n * 0.02, (0.5, 0.42, fp(0.15, 0.2)), Rf), k=fp(0.05, 0.12))
            if not config.FDM:
                f.add(Ellipsoid(p + tv * 0.18 + n * 0.12, (0.11, 0.33, 0.08), Rf), k=0.03)
    hc = bc + np.array([0, -1.6, 3.0])
    f.add(Cone(bc + np.array([0, -0.9, 1.6]), hc + np.array([0, 0.4, -0.5]), 1.2, 0.95), k=0.5)  # neck
    f.add(Ellipsoid(hc, (1.1, 1.25, 1.05)), k=0.3)  # head
    f.add(Cone(hc + np.array([0, -0.9, 0.15]), hc + np.array([0, -2.8, -0.15]), 0.55, rf(0.24)), k=0.15)  # upper beak
    f.add(Cone(hc + np.array([0, -0.9, -0.35]), hc + np.array([0, -2.3, -0.95]), 0.4, rf(0.22)), k=0.12)  # lower beak, open in a cry
    f.add(Ellipsoid(hc + np.array([0, -0.9, 0.35]), (0.5, 0.3, 0.2)), k=0.1)  # nasal bristles
    for sx in (-1, 1):
        e = hc + np.array([sx * 0.85, -0.45, 0.3])
        f.add(Sphere(e, 0.3), k=0.03)
        f.sub(Sphere(e + np.array([sx * 0.2, -0.05, 0]), 0.17), k=0.02)
    HEAD_TOP = float(max(HEAD_TOP + H, hc[2] + 1.1) - H)
    wt = fp(0.3, 0.6)
    for sx in (-1, 1):  # wings half-raised: a continuous leading edge, layered coverts, long separated primaries
        sh = bc + np.array([sx * 1.6, -0.3, 1.2])
        el = sh + np.array([sx * 1.8, 0.35, 1.7])
        wr = sh + np.array([sx * 3.5, 0.9, 2.8])
        lead = spline([sh, el, wr], 4)
        f.add(Tube(lead, [max(0.75 - 0.35 * i / (len(lead) - 1), fp(0.3, 0.52)) for i in range(len(lead))]), k=0.35)  # leading edge
        span = _n(wr - sh)
        cd = np.array([0, 0.45, -1.0])
        cd = _n(cd - np.dot(cd, span) * span)  # chord: down and back from the leading edge
        nw = _n(np.cross(span, cd)) * sx
        Lw = float(np.linalg.norm(wr - sh))
        if config.FDM:  # layered plates leave slits too thin for FDM: one solid web with a scalloped trailing edge
            f.add(Ellipsoid((sh + wr) / 2 + cd * 1.7, (Lw / 2 + 0.4, 2.2, 0.62), np.column_stack([span, cd, nw])), k=0.3)
            for i in range(5):
                f.add(Ellipsoid(sh + (wr - sh) * ((i + 0.5) / 5) + cd * 3.4, (0.75, 0.75, wt), np.column_stack([span, cd, nw])), k=0.2)
            nfr = 0
        else:
            f.add(_FlatEllipse((sh + wr) / 2 + cd * 1.1, span, cd, nw, Lw / 2 + 0.3, 1.3, wt), k=0.3)  # wing web under the coverts
        for row, (off, nfe, aa, bb_) in enumerate(((0.55, 6, 0.55, 0.42), (1.35, 5, 0.75, 0.5)) if not config.FDM else ()):  # layered coverts
            for i in range(nfe):
                t = (i + 0.5) / nfe
                p = sh + (wr - sh) * t + cd * off + nw * (0.12 + 0.12 * (1 - row))
                f.add(_FlatEllipse(p, cd, span, nw, aa, bb_, wt), k=0.06)
        ns = fp(5, 0)
        for i in range(ns):  # secondaries hanging from the forearm
            t = (i + 0.5) / ns
            root = sh + (wr - sh) * (0.15 + 0.75 * t) + cd * 1.2
            d = _n(cd + span * 0.15 * t)
            L = 2.3 + 0.2 * i
            f.add(_FlatEllipse(root + d * L * 0.5, d, _n(np.cross(nw, d)), nw, L * 0.5, 0.42, wt), k=0.06)
        for j in range(fp(5, 4)):  # long primaries fanned from the wrist, separated like fingers
            ang = math.radians(10 + fp(17, 22) * j)
            d = _n(span * math.cos(ang) + cd * math.sin(ang))
            L = 4.6 - 0.25 * j
            root = wr - span * 0.2
            side = _n(np.cross(nw, d))
            if config.FDM:  # rounded feather: a flat-cut rim is too thin at its edge for FDM
                f.add(Box(root + d * L * 0.5, np.array([L * 0.5, 0.62, 0.56]), 0.52, np.column_stack([d, side, nw])), k=0.1)
            else:
                f.add(_FlatEllipse(root + d * L * 0.5, d, side, nw, L * 0.5, 0.4, wt), k=0.05)
    for j in range(7):  # fanned tail
        a_ = math.radians(-36 + 12 * j)
        d = np.array([math.sin(a_), math.cos(a_), -0.5])
        root = bc + np.array([0, 2.2, -1.0])
        if config.FDM:
            u_ = _n(d)
            v_ = np.array([math.cos(a_), -math.sin(a_), 0])
            f.add(Ellipsoid(root + u_ * 1.5, (1.7, 0.55, 0.6), np.column_stack([u_, v_, _n(np.cross(u_, v_))])), k=0.15)
        else:
            f.add(_FlatEllipse(root + _n(d) * 1.5, _n(d), np.array([math.cos(a_), -math.sin(a_), 0]), np.array([0, 0.45, 0.9]), 1.7, 0.42, wt), k=0.1)
    # three scaly legs, spread so all three read from the front: the third leg stands forward in the middle
    ax_ = f.axes()

    def rock_top(x, y):  # highest solid point of the crag under (x, y), so every foot stands on the surface
        i = int(np.argmin(np.abs(ax_[0] - x)))
        j = int(np.argmin(np.abs(ax_[1] - y)))
        zs = ax_[2]
        col = f.d[i, j, :]
        ok = np.nonzero((col < 0) & (zs < CT + 1.2))[0]
        return float(zs[ok.max()]) if len(ok) else CT
    for k_, (lx, ly, fx, fy) in enumerate(((-1.0, -0.2, -1.55, 0.1), (1.0, -0.2, 1.55, 0.1), (0.0, -0.9, 0.0, -1.05))):
        hip = bc + np.array([lx * 0.8, ly, -1.5])
        ft = np.array([fx, 0.3 + fy, 0.0])
        ft[2] = max(rock_top(fx, 0.3 + fy - 0.6), rock_top(fx, 0.3 + fy)) + 0.2
        knee = (hip + ft) / 2 + np.array([lx * 0.25, -0.35, 0.1])
        f.add(Tube([hip, knee, ft + np.array([0, 0, 0.3])], [0.48, 0.36, 0.3]), k=0.2)
        for z in np.linspace(0.45, 0.9, 3):
            p = knee + (ft - knee) * z
            f.add(Torus(p, _n(ft - knee), 0.32, 0.1 if rf(0.1) == 0.1 else 0.15), k=0.02)
        for j, a_ in enumerate((-35, 0, 35, 180)):  # three toes forward, one back
            r = math.radians(a_)
            d = np.array([math.sin(r), -math.cos(r), 0])
            tip = ft + d * 1.1 + np.array([0, 0, -0.25])
            f.add(Tube([ft, ft + d * 0.7, tip], [fp(0.26, 0.45), fp(0.24, 0.42), rf(0.18)]), k=0.05)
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
    """Top of the sun disc's rays above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/yatagarasu.py",
#  "items": [
#   {"id": "detail:yatagarasu", "name": "Yatagarasu", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 20.0, "preview": "dnd-minis/previews/detail/yatagarasu.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "environment": ["mountain"],
#     "features": ["crow", "sacred rope", "sun disc", "three legs"],
#     "origin": ["japanese"],
#     "pose": ["perched on a crag crying out, wings half-raised before the sun"],
#     "race": ["yatagarasu"],
#     "role": ["guide"]}}
#  ]}
# ///
