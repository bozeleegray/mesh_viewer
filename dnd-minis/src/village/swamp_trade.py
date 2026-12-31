"""Swamp Stilt Village (#293): Swamp Trading Post (#304, `swamp_trading_post`, 3x2).

A wattle trading hut on twelve braced log piles. The plank platform (separate print, seated on the pile-top
pins) carries the hut at the back and an open trading deck at the front: a wide serving hatch in the hut's
front wall has a sloped counter laden with goods (jars, sacks, a fish basket, a bale of pelts and a pair of
scales) under a reed shutter propped open at 45 degrees, and a sign post at the deck corner hangs a carved
sign over the water. Inside: shelves of jars along the back wall, crates and sacks. The reed-thatch roof
lifts off. On the right a floating log jetty is the boat landing, with a mooring post, a moored punt and a
ladder up to the deck.

Detail pass (#2783): a crocodile in a bowler hat has come by punt and offers the trader a wooden leg with a price tag. It
is his own: he stands on the jetty on the leg he has left, leans on a crutch and holds out a coin. The rest of its stock,
an odd boot, stands in the bow. Units mm, Z up, front = -Y."""
from manifold3d import Manifold

from detailkit import rustmodel
from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.vkit import D, U, box, cyl_y


def hanging_sign(x0, x1, y, z_bot, z_top):
    """Plank sign board in the XZ plane at y with a raised border and, on both faces, a carved coin and fish."""
    th = fdm_pick(1.2, 1.4)
    board = box(x0, x1, y - th / 2, y + th / 2, z_bot, z_top)
    pr = fdm_min(0.4, 0.6)
    xm, zm = (x0 + x1) / 2, (z_bot + z_top) / 2
    adds = []
    for s in (-1, 1):
        yf = y + s * th / 2
        y0, y1 = sorted((yf - s * 0.1, yf + s * pr))
        rw = fdm_pick(0.8, 1.2)
        rim = box(x0, x1, y0, y1, z_bot, z_top) - box(x0 + rw, x1 - rw, y0 - 1, y1 + 1, z_bot + rw, z_top - rw)
        coin = cyl_y(xm - 1.9, zm, 1.3, y0, y1, config.seg(24))
        fish = Manifold.batch_hull([box(xm + 0.6, xm + 0.61, y0, y1, zm - 0.3, zm + 0.3),
                                    box(xm + 1.8, xm + 2.6, y0, y1, zm - 0.9, zm + 0.9)])
        tail = Manifold.batch_hull([box(xm + 2.5, xm + 2.6, y0, y1, zm - 0.3, zm + 0.3),
                                    box(xm + 3.4, xm + 3.6, y0, y1, zm - 1.0, zm + 1.0)])
        adds += [rim, coin, fish, tail]
    if not config.FDM:  # plank seam across the board (on both faces, inside the border)
        adds = [D(U(adds), [box(x0 - 1, x1 + 1, y - 3, y + 3, zm + 2.0 - 0.17, zm + 2.0 + 0.17)])]
    return U([board] + adds)


def trading_post():
    """Swamp Trading Post (3x2). Pieces: base, post, roof."""
    return rustmodel.pieces("swamp_trading_post")


trading_post.open_view = (("roof",),)

TRADE = {
    "swamp_trading_post": ("Swamp Trading Post", (3, 2), trading_post),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/swamp_trade.py",
#  "items": [
#   {"id": "village:swamp_trading_post", "name": "Swamp Trading Post", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "trading_post",
#    "tags": {
#     "environment": ["swamp"],
#     "set": ["swamp"]}}
#  ]}
# ///
