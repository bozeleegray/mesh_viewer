"""Flumph, Small, 25 mm base: a gentle, floating aberration of the Underdark, a pale saucer of flesh some 0.6 m
(2 ft) across that drifts on jets of its own breath. It hovers over a stalagmite, dipped forward to look at
whoever has come, its two eyes held up on stalks and a skirt of tentacles swaying under it.

Body: a thin saucer with a plated, turtle-shell crown and a soft, frilled rim that ripples as it swims. In the
middle of the crown is the puckered mouth it draws breath through; an eyestalk stands on either side. Beneath,
two rings of tentacles hang from the vents and swing with the drift, each tipped with a few little spikes.

Base (rocky): the stalagmite that carries the print, dripstone stubs, glowing-cap mushrooms and stones.

No SRD stat block, so the base is engraved with the name only. Size and hover are from the stat block summary at
https://www.aidedd.org/monster/flumph; the shape (saucer, crown mouth, eyestalks, spiked tentacle tips) follows
the survey of editions at https://www.enworld.org/threads/monster-encyclopedia-flumph.662715/.

Conventions: millimetres, Z up, it looks toward -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, frame, rot_matrix, smax
from detailed.canine import _n
from detailed.folk import Torus
from detailed.otyugh import bezier
from detailed.shrieker import _Local, _toadstool
from detailed.undead import Tube

META = {"name": "Flumph", "diam": 25.0, "size": "S", "height": 21.5, "color": (206, 196, 176)}
TAGS = {"category": "monster", "race": "flumph", "creature_type": "aberration", "role": "wanderer",
        "weapons": ["tentacles"], "gear": [], "armor": "none",
        "features": ["saucer body", "eyestalks", "tentacles", "cave base", "mushrooms"], "pose": "hovering"}
HEAD_TOP = None


def _rim(a):
    """Vertical ripple of the frill at azimuth a."""
    return np.sin(5 * a + 0.4) + 0.45 * np.sin(9 * a + 1.3)


def _saucer(rc):
    """Saucer of radius rc: domed plated crown, flatter belly, thin rippling frill."""
    n_p = 10

    def fn(u, v, w):
        a = np.arctan2(v, u)
        r = np.sqrt(u * u + v * v)
        q = r / rc
        w = w - 0.42 * _rim(a) * np.clip(q, 0, 1.1) ** 5
        R = rc * (1 + 0.035 * np.sin(10 * a + 0.6))
        t = np.clip(1 - (r / R) ** 2, 0, 1)
        crown = 2.6 * t ** 0.85 + 0.5
        belly = 1.2 * t ** 0.85 + 0.45
        # plates: a hub ring, ten wedges, and an outer row offset by half a wedge
        ring = np.minimum(np.abs(r - 2.35), np.abs(r - 4.45))
        s1 = np.abs(np.mod(a * n_p / (2 * math.pi), 1) - 0.5) / n_p * 2 * math.pi * r
        s2 = np.abs(np.mod(a * n_p / (2 * math.pi) + 0.5, 1) - 0.5) / n_p * 2 * math.pi * r
        ray = np.where((r > 2.35) & (r < 4.45), s1, np.where((r >= 4.45) & (r < 6.1), s2, 9.0))
        g = np.minimum(ring, ray)
        fade = np.clip((6.0 - r) / 0.8, 0, 1)
        w_g = config.fdm_pick(0.26, 0.34)
        crown = crown - config.fdm_pick(0.3, 0.32) * np.clip(1 - g / w_g, 0, 1) ** 0.8 * fade
        crown = crown + 0.16 * np.clip((g - w_g) / 0.7, 0, 1) * np.clip((r - 1.9) / 0.6, 0, 1) * fade  # each plate swells
        return smax(np.maximum(w - crown, -w - belly), r - R, 0.45) * 0.75
    return fn


def build(seed=1128):
    global HEAD_TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(0.097)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    c = np.array([0.0, 0.2, H + 13.0])
    M = rot_matrix(17, -5, 0)  # dipped forward and a little to one side
    L = lambda x, y, z: c + M @ np.array([x, y, z], float)  # noqa: E731
    rc = 7.0
    f = Field((-R_b + 0.1, -R_b + 0.1, H - 0.7), (R_b - 0.1, R_b - 0.1, H + 23.0), h)
    # ---- stalagmite: a flowstone pillar rising into the belly
    n1, n2 = Noise3(2.2, seed), Noise3(0.8, seed + 1)
    rock = lambda X, Y, Z: 0.4 * n1(X, Y, Z) + 0.12 * n2(X, Y, Z) + 0.14 * np.sin(3.4 * Z + 2.0 * n1(X, Y, Z))  # noqa: E731
    pil = [np.array([0.7, 1.6, H - 0.3]), np.array([0.5, 1.4, H + 3.0]), np.array([0.1, 0.9, H + 7.5]), c - np.array([0, 0, 1.0])]
    f.apply_ops([("add", Displace(Tube(pil, [3.3, 2.3, 1.5, 1.05]), rock, 0.7), 0.0),
                 ("add", Displace(Cone((4.6, 4.9, H - 0.2), (4.8, 5.0, H + 3.2), 1.6, 0.8), rock, 0.6), 0.4),
                 ("add", Displace(Cone((-3.6, 6.3, H - 0.2), (-3.7, 6.4, H + 2.3), 1.3, 0.7), rock, 0.6), 0.4)])
    # ---- tentacles: an outer and an inner ring, swinging with the drift
    drift = np.array([1.0, 1.6, 0.0])
    tops = []
    n_o, n_i = config.fdm_pick(13, 9), config.fdm_pick(7, 0)
    for n, r0, zl, rt in ((n_o, 4.7, (5.8, 11.5), 0.78), (n_i, 2.9, (4.5, 8.5), 0.62)):
        for j in range(n):
            a = 2 * math.pi * (j + rng.uniform(-0.12, 0.12)) / n + (0.25 if r0 > 4 else 0.6)
            d = M @ np.array([math.cos(a), math.sin(a), 0])
            ta = np.array([-d[1], d[0], 0])
            p0 = L(r0 * math.cos(a), r0 * math.sin(a), -0.7)
            ln = rng.uniform(*zl)
            sw = rng.choice([-1, 1]) * rng.uniform(1.6, 3.4)
            z_end = max(p0[2] - ln, H + 0.55)
            p1 = p0 + d * 1.6 - np.array([0, 0, ln * 0.4]) + ta * sw
            p2 = p0 + d * 0.4 - np.array([0, 0, ln * 0.72]) - ta * sw * 1.2 + drift * 0.6
            p3 = np.array([*(p0 + d * 2.2 + ta * sw * 0.5 + drift)[:2], z_end])
            rr = np.hypot(*p3[:2])
            if rr > R_top - 1.3:
                p3[:2] *= (R_top - 1.3) / rr
            ts = np.linspace(0, 1, 30)
            P = [bezier([p0, p1, p2, p3], t) for t in ts]
            r1 = config.fdm_pick(0.46, 0.55)
            rs = [r1 + (rt - r1) * (1 - t) ** 1.2 + (0 if config.FDM else 0.04 * math.sin(34 * t)) for t in ts]
            tops.append(("add", Tube(P, rs), 0.35))
            tip, w = P[-1], _n(P[-1] - P[-3])
            u, v, _ = frame(w)
            tops.append(("add", Sphere(tip, r1 * 1.3), 0.15))
            for k in range(config.fdm_pick(3, 0)):  # the few spikes on the tip
                th = 2 * math.pi * k / 3 + j
                e = _n(w * (0.35 if k else 1.2) + u * math.cos(th) + v * math.sin(th))
                tops.append(("add", Cone(tip, tip + e * 1.0, 0.54, 0.3), 0.1))
    f.apply_ops(tops)
    # ---- the saucer
    f.add(_Local(c, M, _saucer(rc), 8.6), k=0.35)
    # the crown mouth: rolled lips, puckered with folds
    mt = L(0, 0, 3.0)
    f.add(Torus(mt, M @ np.array([0, 0, 1.0]), 1.12, 0.5), k=0.25)
    f.sub(Ellipsoid(mt + M @ np.array([0, 0, 0.35]), (0.8, 0.8, 1.3), M), k=0.2)
    for j in range(config.fdm_pick(9, 6)):
        a = 2 * math.pi * j / config.fdm_pick(9, 6)
        d = np.array([math.cos(a), math.sin(a), 0])
        f.sub(Cone(mt + M @ (d * 0.6 + [0, 0, 0.5]), mt + M @ (d * 1.75 + [0, 0, 0.3]), config.fdm_pick(0.13, 0.2)), k=0.08)
    # ---- eyestalks, turned to look ahead
    for sx in (-1, 1):
        s0 = L(sx * 3.3, -0.9, 1.6)
        s3 = s0 + np.array([sx * 1.5, -0.9, 5.0 if sx > 0 else 4.3])
        P = [bezier([s0, s0 + np.array([sx * 0.2, 0.7, 2.0]), s3 + np.array([sx * 0.5, 1.0, -1.6]), s3], t) for t in np.linspace(0, 1, 22)]
        f.add(Tube(P, [0.95 - 0.38 * min(1.0, 1.6 * t) + (0 if config.FDM else 0.05 * math.sin(30 * t)) for t in np.linspace(0, 1, 22)]), k=0.4)
        f.add(Torus(s0 + (P[2] - P[0]) * 0.6, _n(P[3] - P[0]), 0.95, 0.35), k=0.25)  # fold where the stalk leaves the shell
        n = _n(np.array([-sx * 0.12, -1.0, -0.12]))
        o = s3 + np.array([0, 0, 0.7])
        r = 1.4
        f.add(Sphere(o, r), k=0.25)
        q = o + n * r - np.array([0, 0, 0.12])
        f.sub(Torus(q - n * 0.12, n, 0.72, 0.12), k=0.05)  # iris
        f.sub(Sphere(q + n * 0.12, 0.42), k=0.06)  # pupil
        hood = _n(np.array([0, 0, 0.92]) - n * 0.5)  # skin drawn over the ball from behind, leaving the eye wide open

        def lid(X, Y, Z, o=o, hood=hood):
            dx, dy, dz = X - o[0], Y - o[1], Z - o[2]
            return smax(np.sqrt(dx * dx + dy * dy + dz * dz) - r - 0.24, 0.3 - (dx * hood[0] + dy * hood[1] + dz * hood[2]), 0.2)
        f.add(Func(lid, o - r - 0.3, o + r + 0.3), k=0.06)
        HEAD_TOP = max(HEAD_TOP or 0.0, float(o[2] + r - H)) if sx > 0 else float(o[2] + r - H)
    # ---- cave floor: mushrooms and stones
    gops = []
    for x, y, hh, r_, lean in ((-7.6, 3.0, 3.4, 1.55, (-0.5, 0.2)), (-8.6, 0.4, 2.2, 1.15, (-0.4, -0.3)), (-6.6, 5.4, 2.0, 1.0, (0.1, 0.5)),
                               (8.4, 2.0, 2.6, 1.25, (0.5, 0.1))):
        gops += _toadstool(x, y, H, hh, r_, lean)
    for x, y, q in ((-4.0, -9.0, 0.7), (5.4, -8.2, 0.8), (9.0, -3.4, 0.6), (7.4, 7.0, 0.7), (-9.2, -4.0, 0.6), (0.6, 10.0, 0.6)):
        gops.append(("add", Ellipsoid((x, y, H + 0.1), (q, q * 0.8, q * 0.7), rot_matrix(0, 0, 40 * x)), 0.12))
    f.apply_ops(gops)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + f.to_manifold()


def measure_height(m):
    """Top of the higher eye above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/flumph.py",
#  "items": [
#   {"id": "detail:flumph", "name": "Flumph", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 21.5, "preview": "dnd-minis/previews/detail/flumph.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "environment": ["caves", "underdark"],
#     "features": ["cave base", "eyestalks", "mushrooms", "saucer body", "tentacles"],
#     "pose": ["hovering"],
#     "race": ["flumph"],
#     "role": ["wanderer"],
#     "weapons": ["tentacles"]}}
#  ]}
# ///
