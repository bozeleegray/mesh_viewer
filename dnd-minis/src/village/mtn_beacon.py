"""Mountain Stone Town Beacon Tower (#181, set #167): a squat dry-stone signal-fire tower.
Builder returns {piece_name: Manifold} in assembled position and is registered in buildings.BUILDINGS."""
import math

import numpy as np

from detailkit import config, rustmodel
from detailkit.config import fdm_min, fdm_pick
from village.vkit import U, cyl, rod


def fire_basket(cx, cy, z0, rng):
    """Iron fire basket (cresset): a dished pan, six bars flaring up to a top ring, filled with
    split logs laid crosswise, unlit and ready to fire."""
    rb = fdm_pick(config.r_haft(0.45), 0.65)
    r0, r1, h = 2.4, 3.6, 5.0
    pan = cyl(cx, cy, z0, r0 - 0.6, 1.2, config.seg(40), r2=r0)
    bars = []
    for k in range(6):
        a = math.radians(30 + 60 * k)
        bars.append(rod((cx + r0 * math.cos(a), cy + r0 * math.sin(a), z0 + 0.6),
                        (cx + r1 * math.cos(a), cy + r1 * math.sin(a), z0 + h), rb, 12))
        # curled finial
        bars.append(rod((cx + r1 * math.cos(a), cy + r1 * math.sin(a), z0 + h),
                        (cx + (r1 + 0.9) * math.cos(a), cy + (r1 + 0.9) * math.sin(a), z0 + h + 1.4), rb, 12))
    ring_w = fdm_min(0.7, 1.0)
    rw = fdm_pick(0.4, 0.7)
    ring = cyl(cx, cy, z0 + h - 0.8, r1 + rw, ring_w, config.seg(48)) - cyl(cx, cy, z0 + h - 2, r1 - rw, 4, config.seg(48))
    mid = cyl(cx, cy, z0 + h * 0.45 - 0.35, r0 + (r1 - r0) * 0.45 + rw, ring_w, config.seg(48)) - \
        cyl(cx, cy, z0, r0 + (r1 - r0) * 0.45 - rw, h, config.seg(48))
    logs = []
    lr = 0.75
    for layer in range(4):
        zc = z0 + 1.2 + lr + layer * (2 * lr - 0.25)
        span = r0 + (r1 - r0) * (zc - z0) / h - 0.4
        ang = 90 * (layer % 2) + rng.uniform(-12, 12)
        for off in (-1.0, 1.0):
            d = np.array([math.cos(math.radians(ang)), math.sin(math.radians(ang)), 0])
            n = np.array([-d[1], d[0], 0])
            c = np.array([cx, cy, zc]) + n * off * 1.0
            logs.append(rod(c - d * span, c + d * span, lr * rng.uniform(0.9, 1.0), 16))
    kindling = [rod((cx + rng.uniform(-1, 1), cy + rng.uniform(-1, 1), z0 + h - 0.3),
                    (cx + rng.uniform(-1.5, 1.5), cy + rng.uniform(-1.5, 1.5), z0 + h + 1.8), rb, 10)
                for _ in range(4)]
    return U([pan, ring, mid] + bars + logs + kindling)


def beacon():
    """Square dry-stone signal tower, 1x1. A 19 mm shaft with big corner quoins rises from a rocky
    plate (gravel and low boulders) to a 25 mm square flagstone platform (a 25 mm base stands on it)
    on a corbel table of individual stepped corbel stones. A stout iron pole set in a dry-stone
    corner pier carries a fire basket of crossed logs on a bracket arm, high enough to clear a
    figure. A wooden ladder runs up the front face through a notch in the corbel table; a plank
    store door in the back face; split logs stacked at the foot. Two pieces: the tower, and an
    optional flame (lit variant) that is glued onto the kindling in the basket."""
    return rustmodel.pieces("mtn_beacon")


MTN_BEACON = {
    "mtn_beacon": ("Beacon Tower", (1, 1), beacon),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/mtn_beacon.py",
#  "items": [
#   {"id": "village:mtn_beacon", "name": "Beacon Tower", "kind": "building", "grid_w": 1, "grid_h": 1, "preview": "dnd-minis/previews/village/mtn_beacon.jpg", "function": "beacon",
#    "tags": {
#     "environment": ["mountain"],
#     "set": ["mountain"]}}
#  ]}
# ///
