"""Steppe Nomad Camp (#162), batch 6: gathering places, built on the set kit (dnd-models/src/kits/steppe_camp.rs).

  steppe_wrestling_ring  Festival Ring (#184, 3x3): a wrestling circle marked by a twisted rope pegged to
                         the grass round a trampled bed, with starting lines and a centre ring; in it the
                         champion on his back and the hedgehog that has thrown him (one 25 mm base fits
                         in front of them); behind it a row of three archery targets with a basket of
                         arrows, and the judges' stand under a hipped felt awning; a war drum with beaters,
                         banner stands and a feast table round the edge. Pieces: base, awning.
  steppe_trade_tent      Caravan Trade Tent (#185, 3x2): a long felt tent with rounded ends, its front open
                         under a valance with the felt rolled up; inside, bales, chests, spice sacks, a
                         weighing table with scales, weights and a ledger; in front, a display rug and a
                         banner; at the side two pack-camel frames on trestles, one loaded. Pieces: base, roof.
  steppe_cook_camp       Camp Kitchen (#186, 2x1): a large cauldron on a tripod, a carcass on a spit over a
                         long hearth, a domed bread griddle, a rack of water skins, a chopping log with an
                         axe, firewood and a table of bread; marmots raid the bread and the bucket while a third
                         keeps watch. One piece.

Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def wrestling_ring():
    """Festival Ring (3x3). Pieces: base, awning. The champion has lost to a hedgehog, which dances the eagle dance on his
    belly in the victor's belt; its young beat the war drum, sit in the prize cup and cheer at the rope."""
    return rustmodel.pieces("steppe_wrestling_ring")


def trade_tent():
    return rustmodel.pieces("steppe_trade_tent")


def cook_camp():
    """Camp Kitchen (2x1). One piece. The cook has stepped out and the marmots have moved in: one eats on the stack of
    flatbreads, one keeps watch on the firewood and one is head first in the leather bucket."""
    return rustmodel.pieces("steppe_cook_camp")


STEPPE_GATHERING = {
    "steppe_wrestling_ring": ("Festival Ring", (3, 3), wrestling_ring),
    "steppe_trade_tent": ("Caravan Trade Tent", (3, 2), trade_tent),
    "steppe_cook_camp": ("Camp Kitchen", (2, 1), cook_camp),
}

wrestling_ring.open_view = (("awning",),)
trade_tent.open_view = (("roof",),)
cook_camp.open_view = ((),)
wrestling_ring.open_el = trade_tent.open_el = 62.0
cook_camp.open_el = 45.0


# /// mesh_viewer
# {"path": "dnd-minis/src/village/steppe_gathering.py",
#  "items": [
#   {"id": "village:steppe_cook_camp", "name": "Camp Kitchen", "kind": "building", "grid_w": 2, "grid_h": 1, "function": "cook_camp",
#    "tags": {
#     "environment": ["grassland"],
#     "set": ["steppe"]}},
#   {"id": "village:steppe_trade_tent", "name": "Caravan Trade Tent", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "trade_tent",
#    "tags": {
#     "environment": ["grassland"],
#     "set": ["steppe"]}},
#   {"id": "village:steppe_wrestling_ring", "name": "Festival Ring", "kind": "building", "grid_w": 3, "grid_h": 3, "function": "wrestling_ring",
#    "tags": {
#     "environment": ["grassland"],
#     "set": ["steppe"]}}
#  ]}
# ///
