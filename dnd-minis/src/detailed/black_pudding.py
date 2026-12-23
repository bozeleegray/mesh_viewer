"""Black Pudding, Large, 50 mm base: a great heaving mound of black, corrosive slime oozing across a
dungeon floor, pseudopods reaching out, the bones and gear of its last victims sinking into it: a
skull, ribs and a sword half-dissolved in the mass, a dented helm and a shield rim slumping into its
flank. A smaller pudding is budding off one side, still joined by a sagging neck of slime.

Body: the Green Ooze's slumping, lobed mound with its pseudopods, drips, blisters, burst craters and
sunken bones (`ooze.build`), built in the 25 mm frame and scaled x1.85 onto the 50 mm base. The base is
swapped out for the build. Added here: the budding second blob and its neck, a dented helm sinking into
the top of the mass, a round shield slumping half-melted into its flank, and corrosion pits eaten into
the flagstones around the edge of the puddle.

Base (flagstone): the dungeon floor.

Engraved HP 85 (SRD 5.1 Black Pudding).

Conventions: millimetres, Z up, x > 0 is its left side.
"""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
import detailed.ooze as oz

SCALE = 1.85
META = {"name": "Black Pudding", "diam": 50.0, "size": "L", "height": 32.0, "color": (46, 44, 48)}
TAGS = {"category": "monster", "race": "black pudding", "creature_type": "ooze", "role": "lurker",
        "weapons": ["pseudopod", "acid"], "gear": ["dissolved helm", "shield", "sword", "bones"], "armor": "none",
        "features": ["corrosive slime", "pseudopods", "sunken bones", "budding blob"], "pose": "oozing, pseudopods reaching"}
TOP = None


def build(seed=1627):
    global TOP
    rng = np.random.default_rng(seed)
    R25, H25, _ = base_dims(25.0)
    old = oz.textured_base
    oz.textured_base = lambda D, style, seed=0: (Manifold(), None)
    try:
        body = oz.build(seed=5)
    finally:
        oz.textured_base = old
    R50, H50, R_top = base_dims(META["diam"])
    body = body.scale((SCALE, SCALE, SCALE)).translate((0.0, 0.0, H50 - SCALE * H25))
    TOP = float(oz.SLIME_TOP * SCALE) if oz.SLIME_TOP is not None else None
    H = H50
    # ---- additions in the 50 mm frame
    wob = Noise3(1.4, seed)
    slime = lambda X, Y, Z: 0.35 * wob(X, Y, Z)  # noqa: E731
    gops = []
    bc = np.array([-15.0, 11.0, H + 0.4])  # budding second blob and its sagging neck of slime
    gops.append(("add", Displace(Ellipsoid(bc + np.array([0, 0, 3.0]), (6.0, 5.6, 4.6)), slime, 0.4), 0.0))
    gops.append(("add", Displace(Ellipsoid(bc + np.array([0, 0, 0.4]), (6.2, 5.8, 1.2)), slime, 0.4), 1.2))
    gops.append(("add", Displace(Cone(bc + np.array([2.6, -2.0, 2.2]), np.array([-7.0, 5.0, H + 4.5]), 3.2, 3.6), slime, 0.4), 1.4))
    for j in range(5):  # blisters on the bud
        a = 2 * math.pi * j / 5
        gops.append(("add", Sphere(bc + np.array([3.2 * math.cos(a), 3.0 * math.sin(a), 3.4]), 0.9), 0.5))
    for x, y, a in ((-16.5, -12.0, 0), (17.5, -9.0, 40), (14.0, 15.0, 70), (-2.0, -21.0, 15)):  # acid-eaten pits
        gops.append(("sub", Ellipsoid((x, y, H + 0.25), (1.8, 1.3, 0.5), rot_matrix(0, 0, a)), 0.3))
    extra = field_from_ops(gops, config.vox(0.13), pad=1.0)
    # helm sinking into the top of the mass, and a shield slumping into the flank
    hops = []
    hc = np.array([3.5, 0.5, H + TOP - 3.0])
    hops.append(("add", Ellipsoid(hc, (3.0, 3.2, 2.6)), 0.0))  # dented helm dome
    hops.append(("sub", Ellipsoid(hc + np.array([1.6, -1.2, 2.0]), (1.4, 1.2, 0.9)), 0.3))  # dent
    hops.append(("add", Torus(hc + np.array([0, 0, -0.9]), np.array([0.15, 0.1, 1.0]), 3.2, 0.55), 0.2))  # brim
    hops.append(("add", Box(hc + np.array([0, -3.0, -0.2]), np.array([0.5, 0.5, 1.6]), 0.2), 0.2))  # nasal
    sc = np.array([-12.0, -6.0, H + 7.0])
    hops.append(("add", Ellipsoid(sc, (4.4, 0.9, 4.4), rot_matrix(18, 0, 60)), 0.2))  # shield, slumping
    hops.append(("add", Sphere(sc + rot_matrix(18, 0, 60) @ np.array([0, -0.9, 0]), 1.3), 0.2))  # boss
    gear = field_from_ops(hops, config.vox(0.11), pad=1.0)
    gm = gear.to_manifold()
    em = extra.to_manifold()
    fig = body + gm + em
    parts = fig.decompose()
    if len(parts) > 1:
        fig = max(parts, key=lambda q: q.volume())
    base, _ = textured_base(META["diam"], "flagstone", seed=seed)
    return base + fig


def measure_height(m):
    """Height of the slime mound above the base top (sword hilt excluded)."""
    return TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), TOP, time.time() - t)
