"""Okubi, Medium, 25 mm base: the great head of Japanese folklore, an enormous woman's face, many metres
across, that looms out of the rain clouds above temples and shrines at night, grinning with blackened teeth
(ohaguro) and her hair wild. On the base a small shrine gate (torii) stands on a stone path; behind and above
it the huge face rises out of a bank of billowing cloud, hair streaming up into the cloud, looking down at the
gate with a wide, black-toothed smile.

Built directly as one signed-distance field in the 25 mm frame: a torii (two pillars with base stones, the
curved top lintel kasagi with upturned ends, the tie beam nuki, a plaque), a stone path; a cloud bank of
clustered lobes rising from the back of the base; a huge face set into it (broad forehead, shaved eyebrows
with painted brow spots, narrow eyes with heavy lids, a small nose, full cheeks, a wide smiling mouth with a
row of blackened teeth), hair locks rising off the crown and sides into the cloud.

Base (flagstone): a shrine path.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.undead import Tube, spline

META = {"name": "Okubi", "diam": 25.0, "size": "M", "height": 22.0, "color": (210, 200, 190)}
TAGS = {"category": "monster", "race": "okubi", "creature_type": "fey", "role": "omen",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["giant face", "blackened teeth", "clouds", "wild hair"],
        "pose": "looming out of clouds behind a shrine gate"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=7272):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 23.5), config.vox(0.1))
    nz = Noise3(1.2, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    # ---- the torii at the front on its stone path
    ty = -5.5
    for sx in (-1, 1):
        x = sx * 3.6
        f.add(Box(np.array([x, ty, G + 0.35]), np.array([0.9, 0.9, 0.4]), 0.15), k=0.1)  # base stone
        f.add(Cone(np.array([x, ty, G + 0.6]), np.array([x * 0.96, ty, G + 9.2]), 0.58, 0.5), k=0.1)  # pillar
    f.add(Box(np.array([0, ty, G + 7.6]), np.array([4.6, config.fdm_pick(0.35, 0.5), config.fdm_pick(0.38, 0.5)]), 0.08), k=0.05)  # tie beam (nuki)
    kas = spline([np.array([-5.8, ty, G + 10.2]), np.array([-3.0, ty, G + 9.55]), np.array([0, ty, G + 9.45]),
                  np.array([3.0, ty, G + 9.55]), np.array([5.8, ty, G + 10.2])], 4)
    f.add(Tube(kas, [config.fdm_pick(0.55, 0.68)] * len(kas)), k=config.fdm_pick(0.1, 0.45))  # curved top lintel (kasagi)
    f.add(Box(np.array([0, ty, G + 9.25]), np.array([4.9, 0.42, config.fdm_pick(0.25, 0.45)]), 0.06), k=0.1)  # under-lintel
    f.add(Box(np.array([0, ty, G + 8.45]), np.array([config.fdm_pick(0.25, 0.45), 0.3, 0.5]), 0.05), k=0.05)  # strut
    f.add(Box(np.array([0, ty - 0.2, G + 8.5]), np.array([0.7, config.fdm_pick(0.18, 0.45), 0.85]), 0.08), k=0.05)  # plaque
    # shimenawa: a thick twisted rope sagging between the pillars under the tie beam, with zigzag paper streamers
    rope = [np.array([x, ty - 0.45, G + 6.9 - 0.55 * (1 - (x / 3.2) ** 2)]) for x in np.linspace(-3.2, 3.2, 17)]
    rr_ = config.fdm_pick(0.3, 0.66)
    for ph in ((0.0, math.pi) if not config.FDM else (0.0,)):  # FDM: one thick rope
        tw = 0.22 if not config.FDM else 0.0
        pts = [q + np.array([0, tw * math.cos(ph + i * 1.1), tw * math.sin(ph + i * 1.1)]) for i, q in enumerate(rope)]
        f.add(Tube(pts, [rr_] * len(pts)), k=0.08)
    st = config.fdm_pick(0.3, 0.45)
    for xi in (-1.8, 0.0, 1.8):  # shide: paper streamers folded in zigzags
        q = rope[int((xi + 3.2) / 6.4 * 16)] + np.array([0, -0.25, -0.35])
        if config.FDM:  # FDM: a single folded strip
            f.add(Box(q + np.array([0.2, 0, -0.75]), np.array([0.5, 0.55, 0.8]), 0.08), k=0.05)
            continue
        for k_ in range(3):
            d = 1 if k_ % 2 == 0 else -1
            a0 = q + np.array([0.0 if d > 0 else 0.45, 0, -0.55 * k_])
            f.add(Box(a0 + np.array([0.22 * d, 0, -0.28]), np.array([0.32, st, 0.3]), 0.04), k=0.04)
    for sx in (-1, 1):  # stone lanterns either side of the path
        lt = np.array([sx * 6.2, -8.0, G])
        f.add(Box(lt + np.array([0, 0, config.fdm_pick(0.3, 0.45)]), np.array([0.9, 0.9, config.fdm_pick(0.3, 0.45)]), 0.12), k=0.1)
        f.add(Cone(lt + np.array([0, 0, 0.5]), lt + np.array([0, 0, 2.4]), config.fdm_pick(0.42, 0.55), config.fdm_pick(0.38, 0.52)), k=0.12)
        f.add(Box(lt + np.array([0, 0, 2.55]), np.array([0.8, 0.8, config.fdm_pick(0.18, 0.3)]), 0.08), k=0.08)
        f.add(Box(lt + np.array([0, 0, 3.25]), np.array([0.6, 0.6, 0.55]), 0.08), k=0.08)  # fire box
        f.add(Cone(lt + np.array([0, 0, 3.7]), lt + np.array([0, 0, 4.5]), 1.15, 0.3), k=0.08)  # cap
        f.add(Cone(lt + np.array([0, 0, 3.55]), lt + np.array([0, 0, 3.85]), 1.15, 1.15), k=0.05)  # its thick eave
        f.add(Sphere(lt + np.array([0, 0, 4.6]), 0.32), k=0.08)
    for j in range(4):  # stone path through the gate
        f.add(Box(np.array([rng.uniform(-0.3, 0.3), ty + 2.2 - 2.3 * j, G + 0.15]), np.array([1.5, 0.9, config.fdm_pick(0.3, 0.45)]), 0.2, rot_matrix(0, 0, rng.uniform(-8, 8))), k=0.1)
    # ---- the cloud bank rising behind
    cl = lambda X, Y, Z: 0.1 * nz(X, Y, Z)  # noqa: E731  smooth, billowing
    lobes = []
    for tier, (z, ring_r, n, r0) in enumerate(((2.6, 7.0, 7, 2.6), (6.4, 7.3, 7, 2.4), (10.6, 7.0, 6, 2.3), (14.6, 6.2, 5, 2.2), (18.0, 4.2, 4, 2.2))):
        for j in range(n):  # tiers of billows round the back and sides of the face
            a = math.radians(-20 + 220 * j / max(n - 1, 1) + 12 * tier)
            x, y = ring_r * math.cos(a), 4.0 + 1.6 * math.sin(a)
            r = r0 * rng.uniform(0.85, 1.1)
            lobes.append((x, y, z + rng.uniform(-0.5, 0.5), r))
            lobes.append((x * 0.8, y + 0.8, z + r * 0.75, r * 0.6))  # a smaller billow riding on top
    lobes += [(0.0, 6.4, 19.2, 3.0), (-2.6, 6.6, 4.0, 2.8), (2.6, 6.6, 4.0, 2.8), (0.0, 6.8, 10.0, 3.0), (0.0, 6.8, 14.5, 3.0)]
    for (x, y, z, r) in lobes:
        if math.hypot(x, y) + r > R_top - 0.2:
            sc_ = (R_top - 0.2 - r) / max(math.hypot(x, y), 1e-6)
            x, y = x * sc_, y * sc_
        f.add(Displace(Sphere(np.array([x, y, G + min(z, 20.2)]), r), cl, 0.12), k=0.9)
    for j, (x, z, sx) in enumerate(((-8.0, 5.0, -1), (8.0, 8.0, 1), (-7.5, 13.0, -1), (7.0, 16.5, 1), (-4.5, 19.0, -1))):  # wisps curling off the edges
        root = np.array([x, 4.2, G + z])
        pts = [root + np.array([sx * (0.6 + 1.4 * t), -1.2 * t, 1.2 * math.sin(t * 3.0)]) for t in np.linspace(0, 1, 6)]
        pts.append(pts[-1] + np.array([-sx * 0.6, -0.3, -0.7]))  # the curl
        Q = spline(pts, 2)
        rr_ = [max(0.9 * (1 - i / len(Q)), config.fdm_pick(0.32, 0.5)) for i in range(len(Q))]
        q_ok = [q for q in Q if math.hypot(q[0], q[1]) < R_top - 0.6]
        if len(q_ok) > 2:
            f.add(Tube(q_ok, rr_[:len(q_ok)]), k=0.3)
    # ---- the huge face in the cloud
    fc = np.array([0.0, 2.6, G + 12.4])  # raised, so the smile reads above the lintel
    f.add(Ellipsoid(fc + np.array([0, 0, 0.9]), (5.0, 3.6, 5.4)), k=0.8)  # brow and cheeks
    f.add(Ellipsoid(fc + np.array([0, -0.3, -2.4]), (3.4, 3.1, 4.0)), k=1.4)  # tapering to a narrower chin
    F = lambda x, z, dy=0.0: np.array([fc[0] + x, fc[1] - 3.6 * math.sqrt(max(1 - (x / 5.2) ** 2 - (z / 6.4) ** 2, 0.02)) + dy, fc[2] + z])
    for sx in (-1, 1):
        f.add(Ellipsoid(F(sx * 1.9, 2.75, 0.15), (0.7, config.fdm_pick(0.35, 0.5), 0.5)), k=0.2)  # painted brow spot (shaved brows)
        e = F(sx * 1.9, 0.9, 0.25)
        f.sub(Ellipsoid(e, (1.25, 0.5, 0.42), rot_matrix(0, sx * -8, 0)), k=0.15)  # narrow eye
        f.add(Ellipsoid(e + np.array([0, 0.28, 0]), (1.05, 0.4, 0.32), rot_matrix(0, sx * -8, 0)), k=0.04)  # eyeball
        f.add(Sphere(e + np.array([-sx * 0.2, -0.05, -0.05]), 0.32), k=0.02)  # iris looking down
        f.add(Ellipsoid(e + np.array([0, -0.1, 0.42]), (1.4, 0.4, 0.33), rot_matrix(0, sx * -8, 0)), k=0.1)  # heavy lid
        f.add(Ellipsoid(F(sx * 2.7, -1.4, 0.3), (1.4, 0.8, 1.3)), k=0.6)  # full cheek
    f.add(Cone(F(0, 0.6, 0.0), F(0, -1.0, -0.6), 0.45, 0.7), k=0.3)  # small nose
    # hair: a heavy mass over the crown with a centre parting and a curved hairline, falling over the ears
    f.add(Ellipsoid(fc + np.array([0, 0.9, 4.0]), (5.3, 3.4, 3.0)), k=0.6)
    f.sub(Tube([fc + np.array([0, -1.6 + 1.2 * t, 6.4 + 0.6 * t]) for t in np.linspace(0, 1, 4)], [rf(0.3)] * 4), k=0.1)  # parting
    for sx in (-1, 1):
        f.add(Ellipsoid(fc + np.array([sx * 4.9, 0.6, -0.2]), (0.6, 1.0, 1.3)), k=0.3)  # ear
        lock = [fc + np.array([sx * (3.6 + 0.6 * t), -0.4 + 1.2 * t, 3.6 - 4.6 * t]) for t in np.linspace(0, 1, 6)]
        f.add(Tube(lock, [1.0, 1.05, 1.0, 0.9, 0.75, 0.6]), k=0.4)  # hair falling over the ear
    mc = F(0, -3.1 - config.fdm_pick(0, 0.2), 0.35)
    mouth = [mc + np.array([x, 0.12 * (x / 2.6) ** 2 * 3, 0.7 * (x / 2.6) ** 2]) for x in (-2.6, -1.3, 0.0, 1.3, 2.6)]
    f.sub(Tube(mouth, [r + config.fdm_pick(0, 0.15) for r in (0.35, 0.6, 0.7, 0.6, 0.35)]), k=0.08)  # a wide, leering smile
    for x in (np.linspace(-1.75, 1.75, 8) if not config.FDM else ()):  # row of blackened teeth (resin)
        f.add(Box(mc + np.array([x, 0.25, 0.14 + 0.7 * (x / 2.6) ** 2]), np.array([0.27, 0.25, config.fdm_pick(0.34, 0.45)]), 0.05), k=0.04)  # (touching, so no slivers between them)
    f.add(Ellipsoid(mc + np.array([0, -0.2, -0.75 - config.fdm_pick(0, 0.1)]), (1.6, 0.5, config.fdm_pick(0.32, 0.5))), k=0.15)  # lower lip
    HEAD_TOP = float(G + 22.0 - H)
    # long, wild strands of hair streaming off the head and merging into the cloud
    for j in range(9):
        a = math.radians(15 + 150 * j / 8)
        p0 = fc + np.array([4.6 * math.cos(a), 1.2, 4.0 + 2.4 * math.sin(a)])
        pts = [p0]
        for t in np.linspace(0.25, 1.0, 4):
            pts.append(p0 + np.array([3.2 * t * math.cos(a) + 0.6 * math.sin(t * 7 + j), 1.6 * t, 2.6 * t * math.sin(a) + 0.8 * math.cos(t * 6 + j)]))
        pts = [np.array([q[0], q[1], min(q[2], G + 21.0)]) for q in pts]
        f.add(Tube(spline(pts, 3), [max(0.65 - 0.035 * i, config.fdm_pick(0.34, 0.5)) for i in range(13)]), k=0.2)
    # ---- clip to the base
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    f.d = np.maximum(f.d, np.broadcast_to(Zg, f.d.shape) - (G + 22.8)).astype(np.float32)  # flat top so nothing pokes out of the field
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
    """Top of the cloud bank above the base top."""
    return HEAD_TOP
