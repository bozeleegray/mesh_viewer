"""Steppe Nomad Camp (#162), batch 2: wagons, built on the set kit (village/steppe_kit.py).

  steppe_tent_wagon  Rolling Tent Wagon (#166, 3x2): a felt tent riding on a plank wagon deck with
                     carved side boards, on four large spoked wheels with iron tyres; a drawbar with
                     hounds runs forward to two ox yokes resting on their bows; rear steps climb to a
                     railed porch at the tent door; wheel ruts trail behind. Pieces: base, roof.
  steppe_cart_train  Supply Cart Circle (#167, 3x2): three parked carts in a defensive arc, each with
                     a different load (sacks and a water cask; rolled felts, folded lattice walls and
                     roof poles; a felt-covered load lashed with ropes), shield screens on the outer
                     side, wheels chained and roped together, and two clear firing positions for
                     Medium figures inside the arc. One piece.

Units mm, Z up, front = -Y."""
import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config, rustmodel
from detailkit.config import fdm_pick
from village.vkit import U, rod


def _polyrod(pts, r, seg=8):
    parts = [rod(p, q, r, seg) for p, q in zip(pts[:-1], pts[1:]) if np.linalg.norm(np.subtract(p, q)) > 0.02]
    return U(parts + [Manifold.sphere(r, seg).translate(tuple(p)) for p in pts[1:-1]])


def chain(p0, p1, sag=1.5, s=1.0):
    """Iron chain from p0 to p1 sagging `sag` at the middle: oval links alternately turned 90 degrees
    about the chain, each crossing its neighbours (FDM: links fused round a core rod). s: link size."""
    p0, p1 = np.asarray(p0, float), np.asarray(p1, float)
    wr, lr = s * fdm_pick(0.3, 0.58), s * fdm_pick(0.6, 0.85)
    a = lr * 1.5
    pitch = 2 * a - 0.9 * wr
    L = np.linalg.norm(p1 - p0)
    n = max(2, int(L / pitch))
    path = [p0 + (p1 - p0) * t - np.array([0, 0, sag * 4 * t * (1 - t)]) for t in np.linspace(0, 1, 4 * n + 1)]
    link = Manifold.revolve(CrossSection.circle(wr, 8).translate((lr, 0)), 14).scale((1.5, 1.0, 1.0))
    parts = []
    for i in range(n):
        t = (i + 0.5) / n
        c = p0 + (p1 - p0) * t - np.array([0, 0, sag * 4 * t * (1 - t)])
        d = (p1 - p0) - np.array([0, 0, sag * 4 * (1 - 2 * t)])
        d = d / np.linalg.norm(d)
        side = np.cross(d, (0, 0, 1.0))
        side = side / np.linalg.norm(side)
        up = np.cross(side, d)
        nrm = up if i % 2 else side
        b = np.cross(nrm, d)
        mat = np.column_stack([d, b, nrm, c])
        parts.append(link.transform(mat))
    if config.FDM:
        parts.append(_polyrod([tuple(p) for p in path], wr * 0.9, 8))
    else:
        parts.append(_polyrod([tuple(p) for p in path], wr * (0.6 if s <= 1 else 0.85), 8))
    return U(parts)


# ================================================================== #166 Rolling Tent Wagon
def tent_wagon():
    return rustmodel.pieces("steppe_tent_wagon")


def cart_train():
    return rustmodel.pieces("steppe_cart_train")


STEPPE_WAGONS = {
    "steppe_tent_wagon": ("Rolling Tent Wagon", (3, 2), tent_wagon),
    "steppe_cart_train": ("Supply Cart Circle", (3, 2), cart_train),
}

tent_wagon.open_view = (("roof",),)
tent_wagon.open_el = 72.0
cart_train.open_view = ((),)
cart_train.open_el = 60.0


# /// mesh_viewer
# {"path": "dnd-minis/src/village/steppe_wagons.py",
#  "items": [
#   {"id": "village:steppe_cart_train", "name": "Supply Cart Circle", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/steppe_cart_train.jpg", "function": "cart_train",
#    "tags": {
#     "environment": ["grassland"],
#     "set": ["steppe"]}},
#   {"id": "village:steppe_tent_wagon", "name": "Rolling Tent Wagon", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/steppe_tent_wagon.jpg", "function": "tent_wagon",
#    "tags": {
#     "environment": ["grassland"],
#     "set": ["steppe"]}}
#  ]}
# ///
