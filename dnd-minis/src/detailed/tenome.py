"""Tenome, Medium, 25 mm base: the hand-eyes of Japanese folklore, the ghost of a blind man robbed and
murdered in a field, who wanders at night looking for his killer. His face has no eyes; instead an eye has
opened in the palm of each hand, and he holds his hands up before him to see. He stalks through a field of
pampas grass, gaunt and stooped in a tattered robe, both palms raised toward the viewer, a blind man's staff
dropped beside him.

Built directly as one signed-distance field in the 25 mm frame: a stooped, gaunt figure in a robe (Dress)
with a rope sash and ragged hem, a long neck and a bald, eyeless head (smooth sockets, a long nose, a
grimacing mouth), bony arms in loose sleeves held up with the palms facing out, long fingers splayed, an
eye with lids in the centre of each palm; bare bony feet; pampas grass clumps with plumes; the dropped
staff.

Base (earth): a night field.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.folk import Dress, Torus
from detailed.undead import Tube, spline

META = {"name": "Tenome", "diam": 25.0, "size": "M", "height": 18.0, "color": (176, 166, 150)}
TAGS = {"category": "monster", "race": "tenome", "creature_type": "undead", "role": "avenger",
        "weapons": [], "gear": ["staff"], "armor": "none",
        "features": ["eyes in the palms", "eyeless face", "gaunt", "tattered robe"],
        "pose": "stalking forward with both palms raised to see"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=6161):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 20.5), config.vox(config.fdm_pick(0.075, 0.085)))
    nz = Noise3(0.6, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.25
    bx, by = 0.0, 0.6
    # ---- bare bony feet under the hem, mid-stride
    for sx, fy in ((-1, -1.2), (1, 0.8)):
        an = np.array([bx + sx * 0.9, by + fy, G + 1.0])
        f.add(Cone(an + np.array([0, 0, 1.8]), an, config.fdm_pick(0.5, 0.58), config.fdm_pick(0.42, 0.52)), k=0.2)  # shin
        f.add(Ellipsoid(np.array([an[0], an[1] - 0.7, G + config.fdm_pick(0.35, 0.45)]), (config.fdm_pick(0.5, 0.6), 1.05, config.fdm_pick(0.35, 0.5))), k=0.2)
        for i, x in enumerate((-0.32, -0.1, 0.12, 0.32)):
            f.add(Cone(np.array([an[0] + x, an[1] - 1.4, G + 0.3]), np.array([an[0] + x * 1.2, an[1] - 1.95, G + 0.25]), rf(0.2), rf(0.18)), k=0.06)
    # ---- stooped robe with a rope sash and ragged hem
    f.add(Dress((bx, by), 1.75, 1.5, G + 9.2, G + 2.2, flare=0.16, folds=(0.2, 11), hem_amp=0.25, bead=config.fdm_pick(0.3, 0.5), ragged=config.fdm_pick(0.2, 0.08), seed=seed), k=0.2)
    chest = np.array([bx, by - 0.8, G + 10.6])
    f.add(Tube(spline([np.array([bx, by, G + 8.6]), np.array([bx, by - 0.4, G + 9.8]), chest], 3), [1.75, 1.7, 1.65, 1.6, 1.55, 1.5, 1.45]), k=0.6)  # stooped torso
    f.add(Ellipsoid(chest + np.array([0, 0.6, 0.4]), (1.8, 1.4, 1.5)), k=0.6)  # hunched shoulders
    f.add(Torus(np.array([bx, by, G + 8.3]), _n(np.array([0, 0.25, 1.0])), 1.75, 0.22), k=0.05)  # rope sash
    def robe_pt(ang, z):  # a point on the robe's surface at polar angle ang (0 = front, -Y) and height z
        rr = 0.16 * (G + 9.2 - z)
        return np.array([bx + (1.75 + rr) * math.sin(ang), by - (1.5 + rr) * math.cos(ang), z]), np.array([math.sin(ang), -math.cos(ang), 0])
    for ang, z, w, h in ((0.55, G + 5.2, 0.7, 0.85), (-0.9, G + 3.6, 0.6, 0.7), (2.6, G + 6.0, 0.75, 0.6)):  # sewn-on patches
        q, nrm = robe_pt(ang, z)
        u = np.array([-nrm[1], nrm[0], 0])
        f.add(Box(q + nrm * 0.05, np.array([w, config.fdm_pick(0.18, 0.28), h]), 0.14, np.stack([u, nrm, np.array([0, 0, 1.0])], 1)), k=0.15)
    for ang in ((-0.35, 1.1, 2.2, -2.0) if not config.FDM else ()):  # tears ripped up from the hem (resin)
        q, nrm = robe_pt(ang, G + 2.6)
        f.sub(Ellipsoid(q + np.array([0, 0, -0.2]), (config.fdm_pick(0.45, 0.6), 0.9, 1.1), rot_matrix(0, 0, math.degrees(ang))), k=0.12)
    st, nrm = robe_pt(-0.5, G + 6.6)  # the bloodstain where he was cut down: a soaked, stiffened patch
    f.add(Displace(Ellipsoid(st, (1.1, 0.22, 1.5), rot_matrix(0, 0, math.degrees(-0.5))), lambda X, Y, Z: 0.08 * nz(X * 2, Y * 2, Z * 2), 0.09), k=0.2)
    for j in range(3):  # drips run down from it
        q, nrm2 = robe_pt(-0.5 + 0.18 * (j - 1), G + 5.3 - 0.4 * j)
        f.add(Ellipsoid(q, (0.32, 0.22, 0.7 + 0.2 * j)), k=0.2)
    f.add(Tube(spline([np.array([bx - 0.6, by - 1.7, G + 8.2]), np.array([bx - 0.7, by - 1.9, G + 7.0]), np.array([bx - 0.5, by - 1.8, G + 6.0])], 3), [rf(0.22)] * 7), k=0.05)  # sash end
    for sx in (-1, 1):
        f.add(Tube([chest + np.array([sx * 0.8, -0.4, 1.0]), chest + np.array([-sx * 0.3, -1.2, -1.2])], [0.22, 0.22]), k=0.1)  # collar
    # ---- long neck, bald eyeless head craned forward
    hc = chest + np.array([0, -1.9, 2.6])
    f.add(Cone(chest + np.array([0, -0.4, 0.9]), hc + np.array([0, 0.5, -1.1]), 0.55, 0.5), k=0.3)
    f.add(Ellipsoid(hc, (1.3, 1.5, 1.65), rot_matrix(-15, 0, 0)), k=0.2)
    f.add(Ellipsoid(hc + np.array([0, -0.5, -0.95]), (0.95, 0.95, 0.75)), k=0.35)  # jaw
    fy = hc[1] - 1.45
    for sx in (-1, 1):
        f.sub(Ellipsoid(np.array([hc[0] + sx * 0.5, fy + 0.15, hc[2] + 0.25]), (0.4, 0.25, 0.3)), k=0.2)  # smooth blind socket
        f.add(Ellipsoid(np.array([hc[0] + sx * 0.75, fy + 0.4, hc[2] - 0.35]), (0.35, 0.3, 0.35)), k=0.12)  # sharp cheekbone
        f.add(Ellipsoid(hc + np.array([sx * 1.3, 0.2, 0.0]), (0.25, 0.5, 0.65)), k=0.15)  # ear
    f.add(Cone(np.array([hc[0], fy + 0.15, hc[2] + 0.2]), np.array([hc[0], fy - 0.4, hc[2] - 0.45]), 0.2, 0.3), k=0.12)  # long nose
    for sx in ((-1, 1) if not config.FDM else ()):
        f.sub(Ellipsoid(hc + np.array([sx * 1.15, -0.55, 0.55]), (0.35, 0.55, 0.55)), k=0.3)  # sunken temple
        f.sub(Ellipsoid(np.array([hc[0] + sx * 0.75, fy + 0.6, hc[2] - 0.85]), (0.3, 0.3, 0.35)), k=0.25)  # hollow cheek
    f.sub(Ellipsoid(np.array([hc[0], fy + config.fdm_pick(0.2, 0.05), hc[2] - 1.05]), (config.fdm_pick(0.4, 0.5), 0.32, 0.5)), k=0.15)  # mouth stretched open in a long moan
    HEAD_TOP = float(hc[2] + 1.65 - H)
    # ---- bony arms in loose sleeves, palms raised toward the viewer, an eye in each
    palm_tops = []
    for sx in (-1, 1):
        sh = chest + np.array([sx * 1.7, 0.3, 0.6])
        el = sh + np.array([sx * 1.4, -1.6, -1.6])
        wr = np.array([bx + sx * 2.9, by - 5.0, G + 11.6])
        f.add(Tube([sh, el], [0.62, 0.48]), k=0.3)  # upper arm
        f.add(Sphere(el, 0.5), k=0.15)  # knobbly elbow
        fd = _n(wr - el)
        fs = _n(np.cross(fd, np.array([0, 1.0, 0])))
        for off, r_ in ((0.17, config.fdm_pick(0.3, 0.5)), (-0.17, config.fdm_pick(0.27, 0.5))):  # radius and ulna, standing out of a wasted forearm
            f.add(Tube([el + fs * off, (el + wr) / 2 + fs * off * 1.3, wr + fs * off], [r_, r_ * 0.9, r_]), k=0.12)
        f.add(Sphere(wr, config.fdm_pick(0.42, 0.5)), k=0.1)  # knobbly wrist
        # loose sleeve hanging from the elbow as ragged cloth
        sl = [sh + (el - sh) * t for t in np.linspace(0.15, 1.05, 5)]
        f.add(Tube(sl, [0.85, 0.9, 0.95, 1.0, 1.05]), k=0.3)
        for k_ in range(5 if not config.FDM else 0):  # ragged strips hanging from the sleeve (resin)
            a = k_ * 2 * math.pi / 5 + 0.4
            q = el + np.array([0.95 * math.cos(a), 0.6 * math.sin(a) + 0.2, -0.2])
            L = rng.uniform(1.0, 1.8)
            f.add(Box(q + np.array([0, 0, -L / 2]), np.array([0.36, config.fdm_pick(0.3, 0.46), L / 2]), 0.1, rot_matrix(rng.uniform(-8, 8), 0, math.degrees(a) + 90)), k=0.1)
        pc = wr + np.array([0, 0.25, 1.15])  # the wrist bent back, the palm turned out to the viewer
        f.add(Ellipsoid(pc + np.array([0, 0.15, 0]), (1.15, 0.55, 1.35), rot_matrix(-12, 0, 0)), k=0.2)  # palm
        for j, a in enumerate((-34, -12, 10, 30)):
            r = math.radians(a * sx)
            d = np.array([math.sin(r), -0.1, math.cos(r)])
            base = pc + d * 1.05
            mid = base + d * 0.75 + np.array([0, -0.15, 0])
            tip = mid + d * 0.6 + np.array([0, -0.25, -0.05])
            f.add(Tube([base, mid, tip], [config.fdm_pick(0.3, 0.48), config.fdm_pick(0.28, 0.46), rf(0.26)]), k=0.05)  # long splayed finger
            f.add(Sphere(mid, 0.33), k=0.04)  # knuckle
            palm_tops.append(tip[2])
        f.add(Tube([pc + np.array([-sx * 0.75, 0, -0.4]), pc + np.array([-sx * 1.45, -0.25, 0.1]), pc + np.array([-sx * 1.8, -0.45, 0.6])], [config.fdm_pick(0.32, 0.5), config.fdm_pick(0.3, 0.48), rf(0.27)]), k=0.05)  # thumb
        e = pc + np.array([0, -0.35, 0.0])  # the eye in the palm: large, staring wide open
        f.sub(Ellipsoid(e, (0.85, 0.3, 0.55)), k=0.05)
        f.add(Sphere(e + np.array([0, 0.3, 0]), 0.6), k=0.03)  # eyeball
        f.add(Ellipsoid(e + np.array([0, -0.18, 0]), (0.36, 0.14, 0.36)), k=0.02)  # iris
        f.sub(Sphere(e + np.array([0, -0.36, 0]), rf(0.18)), k=0.02)  # pupil
        for sz in (1, -1):  # lids drawn back, creased
            f.add(Tube([e + np.array([x, -0.05 - 0.08 * (1 - x * x), sz * (0.55 - 0.3 * x * x)]) for x in np.linspace(-0.9, 0.9, 7)], [rf(0.24)] * 7), k=0.05)
            f.add(Tube([e + np.array([x * 0.9, 0.05, sz * (0.95 - 0.3 * x * x)]) for x in np.linspace(-0.8, 0.8, 5)], [rf(0.17)] * 5), k=0.06)  # crease beyond the lid
    HEAD_TOP = float(max(HEAD_TOP + H, max(palm_tops) + 0.2) - H)
    # ---- pampas grass clumps with plumes, and the dropped staff
    for (cx, cy, n) in ((-6.8, 3.6, config.fdm_pick(7, 5)), (6.6, 4.4, config.fdm_pick(8, 5)), (-7.4, -4.0, config.fdm_pick(5, 4)), (7.0, -5.0, config.fdm_pick(5, 4))):
        c = np.array([cx, cy, G])
        f.add(Ellipsoid(c + np.array([0, 0, 0.2]), (1.2, 1.2, 0.5)), k=0.3)
        for j in range(n):
            a = j * 2 * math.pi / n + rng.uniform(-0.3, 0.3)
            lean = np.array([math.cos(a) * 0.5, math.sin(a) * 0.5, 1.0])
            L = rng.uniform(5.0, 8.0)
            tip = c + _n(lean) * L + np.array([0.6, 0, 0])  # bending in the night wind
            rr_ = math.hypot(tip[0], tip[1])
            if rr_ > R_top - 1.6:  # keep the plume inside the footprint: pull it back toward the centre
                tip = tip * np.array([(R_top - 1.6) / rr_, (R_top - 1.6) / rr_, 1.0]) - np.array([0, 0, 0.5])
            Q = spline([c, c + _n(lean) * L * 0.5, tip], 3)
            f.add(Tube(Q, [config.fdm_pick(r, 0.5) for r in (0.32, 0.31, 0.3, 0.3, 0.3, 0.3, 0.3)]), k=0.06)  # stem / blade
            if j % 2 == 0:
                f.add(Displace(Ellipsoid(tip + np.array([0.3, 0, 0.6]), (0.55, 0.55, 1.4), rot_matrix(0, 20, 0)),
                               lambda X, Y, Z: config.fdm_pick(0.09, 0.05) * nz(X * 3, Y * 3, Z * 0.6), 0.1), k=0.15)  # feathery plume
    pp = np.array([-3.6, -6.4, G + 0.55])  # a dropped coin purse, coins spilled from it
    f.add(Ellipsoid(pp, (0.95, 0.8, 0.65)), k=0.2)
    f.add(Cone(pp + np.array([0.6, -0.4, 0.3]), pp + np.array([1.1, -0.8, 0.45]), 0.42, 0.32), k=0.1)  # gathered neck
    f.add(Torus(pp + np.array([0.75, -0.5, 0.35]), _n(np.array([0.6, -0.4, 0.1])), 0.4, rf(0.14)), k=0.04)  # drawstring
    for (dx, dy) in ((1.9, -1.4), (2.5, -0.9), (2.2, -2.1)):
        f.add(Cone(pp + np.array([dx, dy, -0.42]), pp + np.array([dx, dy, -0.42 + config.fdm_pick(0.6, 0.75)]), 0.5, 0.5), k=0.05)  # coins
    sd0 = np.array([5.2, -1.6, G + 0.2])  # a broken straw sandal
    f.add(Box(sd0, np.array([0.7, 1.6, config.fdm_pick(0.32, 0.45)]), 0.25, rot_matrix(0, 0, 35)), k=0.1)
    f.add(Tube([sd0 + np.array([-0.6, -0.4, 0.2]), sd0 + np.array([0.0, -0.9, 0.6]), sd0 + np.array([0.5, -1.4, 0.25])], [rf(0.2)] * 3), k=0.05)  # its snapped thong
    sc = np.array([2.0, -6.2, G + 0.35])
    sd = _n(np.array([1.0, -0.35, 0.03]))
    f.add(Cone(sc - sd * 5.5, sc + sd * 4.0, config.fdm_pick(0.36, 0.5), config.fdm_pick(0.33, 0.5)), k=0.1)  # staff
    f.add(Torus(sc + sd * 3.6, sd, config.fdm_pick(0.4, 0.55), rf(0.13)), k=0.03)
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
    """Top of the raised fingers or the head, whichever is higher, above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/tenome.py",
#  "items": [
#   {"id": "detail:tenome", "name": "Tenome", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 18.0, "preview": "dnd-minis/previews/detail/tenome.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["grassland"],
#     "features": ["eyeless face", "eyes in the palms", "gaunt", "tattered robe"],
#     "gear": ["staff"],
#     "origin": ["japanese"],
#     "pose": ["stalking forward with both palms raised to see"],
#     "race": ["tenome"],
#     "role": ["avenger"]}}
#  ]}
# ///
