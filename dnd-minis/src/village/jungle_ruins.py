"""Jungle Temple City (#120), batch 7: Colossal Stone Head (#140).

Units mm, Z up, front = -Y."""
import math

import numpy as np

from detailkit import config
from detailkit.config import fdm_pick
from village.jungle_kit import (Surface, bowl, broadleaf, fern, hull, jar, jungle_plate, leaf, litter, root, step_fret, stone_head, sun_disk, vine)
from village.ud_kit import PH, ball, polar
from village.vkit import D, U, box, cyl_y


def _crack(pts, y0, y1, g):
    """Cutter: a jagged crack through face-local points (u, z) from y0 to y1."""
    return U([hull([(u + e, y, z) for u, z in (a, b) for e in (-g / 2, g / 2) for y in (y0, y1)]) for a, b in zip(pts[:-1], pts[1:])])


def stone_colossus(seed=140):
    """Colossal Stone Head (#140), 1x1, one piece of solid scenery: a carved head with a headdress, tilted back and
    sunk to the jaw in a soil mound, cracked, mossy and overgrown, offering bowls in front of the chin."""
    rng = np.random.default_rng(seed)
    H = 12.65
    s = 7.2
    fy = -0.84 * s
    head = stone_head(0, 0, 0, s, 0)
    # headdress: a sun medallion on the forehead band, a crest of three stepped plumes, hooks along the band's sides
    hd = [sun_disk(0, 1.72 * s, 1.6, fy - 0.35 * s, fy + 0.6, 12)]
    for u, h in ((-3.2, 3.4), (0.0, 4.4), (3.2, 3.4)):
        hd.append(hull([(u + e * w, y, z) for e, w in ((-1, 1.3), (1, 1.3)) for y in (-1.4, 1.4) for z in (2.0 * s, 2.0 * s + h)] + [(u, 0.0, 2.0 * s + h + 1.4)]))
    g = fdm_pick(0.45, 0.6)
    cuts = [_crack([(-1.6, 1.35 * s), (-2.4, 1.1 * s), (-1.9, 0.9 * s), (-3.0, 0.62 * s)], fy - 3, fy + 0.6, g),
            _crack([(2.0, 1.62 * s), (2.8, 1.78 * s), (2.3, 1.9 * s)], -2 * s, fy - 0.15 * s + 0.6, g)]
    head = D(U([head] + hd), cuts)
    # tilt back and to one side, sink to the jaw
    head = head.rotate((-9, 0, 0)).rotate((0, 7, 0)).rotate((0, 0, -8)).translate((0.0, 1.6, PH - 1.2))
    plate = jungle_plate(1, 1, seed)
    mound = ball(0.0, 1.6, PH - 1.2, 11.6, (1.0, 0.95, 0.24), 48) ^ box(-H, H, -H, H, 0, 50)        # soil heaped round the buried jaw
    m = U([plate, mound, head])
    sf = Surface(m)
    ov = []
    # offering bowls and a jar in front of the chin
    for x, y in ((-3.6, -9.4), (2.4, -10.2)):
        h = sf.down([(x, y)])[0]
        ov.append(bowl(x, y, h[0][2] - 0.2, 1.6, 1.4))
    h = sf.down([(6.0, -8.6)])[0]
    ov.append(jar(6.0, -8.6, h[0][2] - 0.2, 1.5, 3.8))
    # moss cushions on the upper surfaces, creepers over the head, roots and plants round it
    for _ in range(8):                                                # moss cushions sunk into the crown
        x, y = rng.uniform(-6, 6), rng.uniform(0, 7)
        hit = sf.down([(x, y)])[0]
        if hit and hit[0][2] > PH + 12.0 and hit[1][2] > 0.6:
            ov.append(ball(*(hit[0] - 0.5 * hit[1]), rng.uniform(1.2, 1.8), (1.3, 1.1, 0.7), 14))
    ov += [vine(sf, [(-7.5, PH + 1.0), (-6.0, PH + 7.0), (-4.0, PH + 13.0), (-1.0, PH + 17.0), (2.0, PH + 18.6)], rng, 90),
           vine(sf, [(6.0, PH + 1.0), (4.6, PH + 7.0), (5.6, PH + 12.0)], rng, -90),
           root(sf, [(-10.6, 9.6), (-7.0, 7.4), (-4.4, 4.6)], None, 1.4, 0.75)]
    ov += [fern(-10.0, -9.6, PH + 0.1, 3.4, rng), fern(9.8, 9.6, PH + 0.1, 3.2, rng)]
    if not config.FDM:
        ov += [broadleaf(10.0, -9.8, PH + 0.1, 3.0, rng, 5), broadleaf(-10.0, 10.0, PH + 0.1, 3.0, rng, 5)]
    ov.append(litter(sf, [(-12, 12, -12, -8), (-12, -9, -8, 12), (9, 12, -8, 12)], 10, rng))
    return {"head": U([m] + ov) ^ box(-H, H, -H, H, 0, 200)}


JUNGLE_RUINS = {"jungle_stone_head": ("Colossal Stone Head", (1, 1), stone_colossus)}
