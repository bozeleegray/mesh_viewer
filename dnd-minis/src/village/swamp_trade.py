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

from detailkit import rustmodel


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
