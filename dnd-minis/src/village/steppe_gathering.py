"""Steppe Nomad Camp (#162), batch 6: gathering places, built on the set kit (village/steppe_kit.py).

  steppe_wrestling_ring  Festival Ring (#184, 3x3): a wrestling circle marked by a twisted rope pegged to
                         the grass round a trampled bed (two 25 mm bases fit side by side), with starting
                         lines and a centre ring; behind it a row of three archery targets with a basket of
                         arrows, and the judges' stand under a hipped felt awning; a war drum with beaters,
                         banner stands and a feast table round the edge. Pieces: base, awning.
  steppe_trade_tent      Caravan Trade Tent (#185, 3x2): a long felt tent with rounded ends, its front open
                         under a valance with the felt rolled up; inside, bales, chests, spice sacks, a
                         weighing table with scales, weights and a ledger; in front, a display rug and a
                         banner; at the side two pack-camel frames on trestles, one loaded. Pieces: base, roof.
  steppe_cook_camp       Camp Kitchen (#186, 2x1): a large cauldron on a tripod, a carcass on a spit over a
                         long hearth, a domed bread griddle, a rack of water skins, a chopping log with an
                         axe, firewood and a table of bread. One piece.

Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def wrestling_ring():
    return rustmodel.pieces("steppe_wrestling_ring")


def trade_tent():
    return rustmodel.pieces("steppe_trade_tent")


def cook_camp():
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
#   {"id": "village:steppe_cook_camp", "name": "Camp Kitchen", "kind": "building", "grid_w": 2, "grid_h": 1, "preview": "dnd-minis/previews/village/steppe_cook_camp.jpg", "function": "cook_camp",
#    "tags": {
#     "environment": ["grassland"],
#     "set": ["steppe"]}},
#   {"id": "village:steppe_trade_tent", "name": "Caravan Trade Tent", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/steppe_trade_tent.jpg", "function": "trade_tent",
#    "tags": {
#     "environment": ["grassland"],
#     "set": ["steppe"]}},
#   {"id": "village:steppe_wrestling_ring", "name": "Festival Ring", "kind": "building", "grid_w": 3, "grid_h": 3, "preview": "dnd-minis/previews/village/steppe_wrestling_ring.jpg", "function": "wrestling_ring",
#    "tags": {
#     "environment": ["grassland"],
#     "set": ["steppe"]}}
#  ]}
# ///
