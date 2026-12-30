"""Sunken Reef Town (#1561), batch 3: trade, on the kit `kits::reef_growth` in dnd-models/.

  reef_apothecary  Sea Witch's Apothecary (#1570, 2x2): a pot-bellied hut grown over with anemones and urchins, with a cauldron over a small vent; the roof of
                     shells lifts off.

Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def apothecary():
    """Sea Witch's Apothecary (#1570), 2x2. Pieces: shop, roof."""
    return rustmodel.pieces("reef_apothecary")


apothecary.open_view = (("roof",),)


REEF_TRADE = {
    "reef_apothecary": ("Sea Witch's Apothecary", (2, 2), apothecary),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/reef_trade.py",
#  "items": [
#   {"id": "village:reef_apothecary", "name": "Sea Witch's Apothecary", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "apothecary",
#    "tags": {
#     "environment": ["plane-of-water", "water"],
#     "set": ["underwater"]}}
#  ]}
# ///
