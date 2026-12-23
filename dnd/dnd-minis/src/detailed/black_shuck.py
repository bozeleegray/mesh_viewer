"""Black Shuck, Large, 50 mm base: the great spectral black dog of East Anglian folklore that haunts
churchyards and lonely lanes, an omen of death. A huge, shaggy, gaunt hound stands braced among
tilted gravestones with its head low and jaws parted, staring out with huge glowing "saucer" eyes,
wreathed in curls of graveyard mist.

Built from the Death Dog (`death_dog.py`: the starved, mangy wolf-kit hound with ribs, spine knobs,
hackles, scars, a collar, a bare tail and bones) reduced to a single head on a centred neck, with big
domed glowing eyes added to the head (`death_dog.head_ops` wrapped). It is built in the 25 mm frame and
scaled x1.85 onto the 50 mm base, as for the Cerberus. Additions in the 50 mm frame: two leaning
round-topped gravestones with carved crosses and lettering, a toppled stone urn, and curling mist
wisps round its legs.

Base (rocky): the swapped-in 50 mm ground.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
import detailed.death_dog as dd
from detailed.folk import Torus
from detailed.undead import Tube

SCALE = 1.85
META = {"name": "Black Shuck", "diam": 50.0, "size": "L", "height": 26.0, "color": (40, 40, 44)}
TAGS = {"category": "monster", "race": "black shuck", "creature_type": "fiend", "role": "omen",
        "weapons": ["bite", "claws"], "gear": [], "armor": "none",
        "features": ["glowing eyes", "shaggy", "gaunt", "mist", "gravestones"],
        "pose": "braced, head low, staring"}
HEAD_TOP = None


def build(seed=1577):
    global HEAD_TOP
    old_sk, old_tb, old_ho = dd.skeleton, dd.textured_base, dd.head_ops

    def skeleton1(H):
        S = old_sk(H)
        g = S["g"]
        S["heads"] = [{"c": np.array([0.2, -7.6, g + 12.6]), "R": rot_matrix(4.0, 0.0, 6.0), "jaw": 22.0}]
        return S

    def head_glow(c, R, **kw):
        body, det, info = old_ho(c, R, **kw)
        for e, d in info["eyes"]:
            det.append(("add", Sphere(np.asarray(e) + np.asarray(d) * 0.12, config.r_feature(0.36)), 0.04))  # saucer eye
            det.append(("add", Torus(np.asarray(e) + np.asarray(d) * 0.1, d, 0.38, config.r_feature(0.1)), 0.02))  # rim
        return body, det, info

    dd.skeleton = skeleton1
    dd.head_ops = head_glow
    dd.textured_base = lambda D, style, seed=0: (Manifold(), None)
    try:
        body = dd.build()
    finally:
        dd.skeleton, dd.textured_base, dd.head_ops = old_sk, old_tb, old_ho
    _, H25, _ = base_dims(25.0)
    R, H, R_top = base_dims(META["diam"])
    body = body.scale((SCALE, SCALE, SCALE)).translate((0.0, 0.0, H - SCALE * H25))
    HEAD_TOP = float(dd.HEAD_TOP * SCALE) if dd.HEAD_TOP is not None else None
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 14.0), config.vox(0.103))
    # leaning gravestones
    for (x, y, yaw, tilt, hgt) in ((-14.0, 9.0, 20, -10, 10.0), (13.0, 11.0, -25, 8, 8.0)):
        M = rot_matrix(tilt, 0, yaw)
        b = np.array([x, y, H - 0.4])
        f.add(Box(b + M @ np.array([0, 0, hgt / 2]), np.array([2.6, 0.7, hgt / 2]), 0.2, M), k=0.1)
        f.add(Ellipsoid(b + M @ np.array([0, 0, hgt]), (2.6, 0.7, 1.4), M), k=0.2)  # round top
        fr = b + M @ np.array([0, -0.7, hgt * 0.75])
        f.sub(Box(fr, np.array([0.25, 0.2, 1.2]), 0.05, M), k=0.03)  # carved cross
        f.sub(Box(fr + M @ np.array([0, 0, 0.4]), np.array([0.8, 0.2, 0.25]), 0.05, M), k=0.03)
        for zz in (0.45, 0.35, 0.25):  # lettering
            f.sub(Box(b + M @ np.array([0, -0.7, hgt * zz]), np.array([1.6, 0.18, 0.18]), 0.04, M), k=0.02)
    # toppled stone urn
    uc = np.array([16.0, -8.0, H + 1.4])
    M = rot_matrix(0, 80, 30)
    f.add(Ellipsoid(uc, (1.4, 1.4, 1.8), M), k=0.1)
    f.add(Torus(uc + M @ np.array([0, 0, 1.6]), M @ np.array([0, 0, 1.0]), 1.0, 0.35), k=0.08)
    f.add(Cone(uc - M @ np.array([0, 0, 1.6]), uc - M @ np.array([0, 0, 2.6]), 0.6, 1.0), k=0.1)
    # mist wisps curling round the legs and over the ground
    nz = Noise3(0.6, seed + 4)
    rng = np.random.default_rng(seed)
    for (cx, cy, r0) in ((0.0, -6.5, 6.0), (0.0, 9.0, 6.4), (-8.0, 0.0, 3.0), (8.0, 2.0, 3.0)):
        pts = []
        a0 = rng.uniform(0, 2 * math.pi)
        for t in np.linspace(0, 1, 9):
            a = a0 + t * 1.8 * math.pi
            r = r0 * (0.6 + 0.4 * t)
            pts.append(np.array([cx + math.cos(a) * r, cy + math.sin(a) * r * 0.6, H + 0.6 + 2.6 * math.sin(t * math.pi)]))
        for i, q in enumerate(pts):  # low, flattened puffs of ground mist
            rr = 1.9 - 0.12 * i
            f.add(Displace(Ellipsoid(np.array([q[0], q[1], H + 0.3 + 0.35 * math.sin(i)]), (rr, rr * 0.9, 0.75)),
                           lambda X, Y, Z: 0.18 * nz(X, Y, Z), 0.22), k=0.8)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.4)).astype(np.float32)
    extra = f.to_manifold()
    base, _ = textured_base(META["diam"], "rocky", seed=seed)
    return base + extra + body


def measure_height(m):
    """Crown of the head above the base top (ears excluded)."""
    return HEAD_TOP
