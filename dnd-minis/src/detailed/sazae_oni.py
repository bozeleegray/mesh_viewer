"""Sazae-oni, Medium, 25 mm base: the turban-shell demon of Japanese folklore, a horned turban snail
(sazae) that has lived thirty years and become a monster; it washes up as a castaway woman to trick
sailors and then shows its true shape. Here it rears out of its spiked shell on a sea rock: a warty, fanged
head with bulging eyes on stalks and small horns, two clawed arms gripping the shell's lip, the shell's
operculum (its round stone door) lying cast aside on the rock with a tangle of seaweed.

Built directly as one signed-distance field in the 25 mm frame: a conical spiral shell of stacked whorls
(tori stepping up and in along a tilted axis) with rows of curved spines on the shoulders and growth ridges,
a flared aperture facing the viewer; a fleshy foot and neck rising from the aperture into a head with a
wide fanged mouth, eye stalks with eyes, small horns and warts; arms with three-clawed hands; the
operculum with its spiral; seaweed fronds.

Base (rocky): a sea rock.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, frame, rot_matrix
from detailed.faerie_dragon import _FlatEllipse
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Sazae-oni", "diam": 25.0, "size": "M", "height": 16.0, "color": (128, 116, 98)}
TAGS = {"category": "monster", "race": "sazae-oni", "creature_type": "monstrosity", "role": "deceiver",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["turban shell", "spines", "eye stalks", "fanged mouth", "clawed arms"],
        "pose": "rearing out of its shell on a sea rock"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=7711):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 19.0), config.vox(0.085))
    nz = Noise3(0.6, seed)
    fine = Noise3(0.25, seed + 1)
    rng = np.random.default_rng(seed)
    G = H + 0.25
    rock = lambda X, Y, Z: 0.3 * nz(X * 0.5, Y * 0.5, Z * 0.5) + 0.03 * nz(X * 3, Y * 3, Z * 3)
    flesh = lambda X, Y, Z: 0.06 * nz(X * 1.5, Y * 1.5, Z * 1.5)
    # ---- sea rock
    f.add(Displace(Ellipsoid(np.array([0.5, 1.0, G + 0.3]), (10.0, 8.5, 2.0)), rock, 0.4), k=0.8)
    RT = G + 1.6  # rock top
    # ---- the shell: stacked whorls along a tilted axis, apex up and back
    base_c = np.array([0.6, 2.4, RT + 2.8])
    ax = _n(np.array([0.15, 0.55, 1.0]))
    u, v, _ = frame(ax)
    nW = 22
    whorls = []
    for i in range(nW):
        t = i / (nW - 1)
        ang = t * 4.4 * math.pi
        
        rr = 4.3 * (1 - t) ** 1.15 + 0.35
        tube = 1.75 * (1 - t) ** 1.1 + 0.3
        c = base_c + ax * (8.6 * t) + (u * math.cos(ang) + v * math.sin(ang)) * rr * 0.18
        whorls.append((c, rr, tube, ang))
        f.add(Torus(c, ax, rr, tube), k=0.18)
    f.add(Ellipsoid(base_c - ax * 0.6, (4.9, 4.9, 2.4), np.column_stack([u, v, ax])), k=0.5)  # body whorl
    for i in range(0, nW - 5, 2):  # growth ridges
        c, rr, tube, ang = whorls[i]
        f.add(Torus(c + ax * 0.25, ax, rr + tube * 0.75, 0.14), k=0.06)
    spines = 0
    for i in range(0, nW - 6, 3):  # rows of curved spines on the whorl shoulders
        c, rr, tube, ang = whorls[i]
        n_sp = max(4, int(9 * (1 - i / nW)))
        for j in range(n_sp):
            a = j * 2 * math.pi / n_sp + i * 0.4
            out = u * math.cos(a) + v * math.sin(a)
            if out @ np.array([0, -1.0, 0]) > 0.75 and i < 6:
                continue  # leave the aperture side clear on the body whorl
            root = c + out * (rr + tube * 0.6) + ax * tube * 0.2
            L = (1.0 + 1.6 * (1 - i / nW)) * rng.uniform(0.85, 1.15)
            tip = root + out * L * 0.75 + ax * L * 0.6
            f.add(Tube(spline([root, root + out * L * 0.5 + ax * L * 0.15, tip], 3), [0.55 * (1 - i / nW) + 0.32, 0.45, 0.4, 0.36, 0.34, rf(0.3), rf(0.29)]), k=0.12)
            spines += 1
    HEAD_TOP = float(whorls[-1][0][2] + 0.6 - H)
    # ---- the aperture facing the viewer, a flared lip
    ap = base_c + np.array([0, -4.0, -0.6])
    f.sub(Ellipsoid(ap + np.array([0, 0.6, 0.4]), (2.8, 2.6, 2.4)), k=0.3)
    f.add(Torus(ap + np.array([0, -0.4, 0.3]), _n(np.array([0, -1.0, 0.15])), 2.7, 0.5), k=0.25)  # flared lip
    # ---- the creature rearing out: foot, neck, head
    nb = ap + np.array([0, 0.6, 0.0])
    hc = ap + np.array([0, -1.9, 4.6])
    f.add(Displace(Tube(spline([nb, ap + np.array([0, -0.9, 1.6]), hc + np.array([0, 0.5, -1.6])], 4),
                        [2.1, 2.0, 1.85, 1.7, 1.6, 1.5, 1.45, 1.4, 1.4]), flesh, 0.1), k=0.6)
    f.add(Displace(Ellipsoid(ap + np.array([0, -1.6, -1.5]), (2.6, 1.8, 0.9)), flesh, 0.1), k=0.6)  # foot spilling onto the rock
    f.add(Displace(Ellipsoid(hc, (2.3, 2.0, 1.9)), flesh, 0.1), k=0.5)
    fy = hc[1] - 2.0
    mc = np.array([hc[0], fy + 0.25, hc[2] - 0.55])
    f.sub(Ellipsoid(mc, (1.6, 0.9, 0.7)), k=0.12)  # wide mouth
    for row, dz in ((1, 0.48), (-1, -0.48)):
        for x in np.linspace(-1.2, 1.2, 6):
            f.add(Cone(mc + np.array([x, 0.25, dz]), mc + np.array([x, 0.15, dz - row * 0.55]), 0.2, rf(0.16)), k=0.03)  # fangs
    f.add(Ellipsoid(mc + np.array([0, -0.15, -0.85]), (1.6, 0.6, 0.4)), k=0.2)  # heavy lower lip
    for sx in (-1, 1):
        st0 = hc + np.array([sx * 0.9, -0.9, 1.4])
        st1 = st0 + np.array([sx * 0.9, -0.6, 1.6])
        f.add(Tube(spline([st0, st0 + np.array([sx * 0.3, -0.3, 0.9]), st1], 3), [0.48, 0.44, 0.42, 0.4, 0.4, 0.42, 0.45]), k=0.2)  # eye stalk
        f.add(Sphere(st1, 0.68), k=0.1)  # bulging eye
        f.sub(Sphere(st1 + _n(np.array([sx * 0.2, -1.0, 0.1])) * 0.68, 0.28), k=0.04)  # pupil pit
        f.add(Cone(hc + np.array([sx * 1.5, 0.4, 1.3]), hc + np.array([sx * 2.0, 0.9, 2.5]), 0.42, rf(0.3)), k=0.12)  # small horn
    for j in range(10):  # warts
        a = rng.uniform(-2.6, 2.6)
        z = rng.uniform(-0.6, 1.2)
        p = hc + np.array([2.2 * math.sin(a) * 0.95, -1.9 * math.cos(a) * 0.95, z])
        if abs(p[0] - mc[0]) < 1.7 and p[1] < hc[1] - 1.0 and z < 0.4:
            continue
        f.add(Sphere(p, rng.uniform(0.22, 0.32)), k=0.08)
    HEAD_TOP = float(max(HEAD_TOP + H, hc[2] + 4.0) - H)
    # ---- arms with three-clawed hands gripping the shell lip
    for sx in (-1, 1):
        sh = hc + np.array([sx * 1.6, 0.4, -1.8])
        hd = ap + np.array([sx * 2.75, -0.5, 0.9])
        el = (sh + hd) / 2 + np.array([sx * 1.3, -0.8, 0.4])
        f.add(Displace(Tube(spline([sh, el, hd], 3), [0.75, 0.7, 0.65, 0.6, 0.58, 0.55, 0.55]), flesh, 0.1), k=0.3)
        f.add(Ellipsoid(hd, (0.6, 0.55, 0.45)), k=0.15)
        for j in (-1, 0, 1):
            d = _n(np.array([sx * 0.3 + 0.3 * j, 0.6, -0.8]))
            f.add(Tube(spline([hd + d * 0.35, hd + d * 0.9, hd + d * 1.3 + np.array([0, 0.25, 0])], 2), [0.3, 0.28, 0.26, 0.25, rf(0.22)]), k=0.06)  # claws
    # ---- the cast-off operculum and seaweed
    oc = np.array([-6.2, -4.4, RT - 0.1])
    on = _n(np.array([0.2, -0.3, 1.0]))
    ou, ov, _ = frame(on)
    f.add(_FlatEllipse(oc, ou, ov, on, 1.9, 1.9, 0.42), k=0.2)
    sp = [oc + on * 0.4 + (ou * math.cos(t) + ov * math.sin(t)) * (0.2 + 0.25 * t) for t in np.linspace(0, 4 * math.pi, 26)]
    f.add(Tube(sp, [0.15] * len(sp)), k=0.04)  # spiral on the operculum
    for j in range(4):
        r0 = np.array([5.5 + 0.8 * j, -4.8 + 0.6 * j, RT - 0.3])
        d = _n(np.array([rng.uniform(-0.5, 0.5), -1.0, 0.25]))
        Q = spline([r0, r0 + d * 1.6 + np.array([0.5, 0, 0.5]), r0 + d * 3.2 + np.array([-0.3, 0, -0.4])], 3)
        for i in range(len(Q) - 1):
            dd = _n(Q[i + 1] - Q[i])
            side = _n(np.cross(dd, np.array([0, 0, 1.0])))
            f.add(_FlatEllipse((Q[i] + Q[i + 1]) / 2, side, dd, _n(np.cross(side, dd)), 0.55, np.linalg.norm(Q[i + 1] - Q[i]) * 0.7 + 0.2, 0.3), k=0.1)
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
    """Top of the shell's apex or the eye stalks, whichever is higher, above the base top."""
    return HEAD_TOP
