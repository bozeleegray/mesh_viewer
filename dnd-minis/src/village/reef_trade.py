"""Sunken Reef Town (#1561), batch 3: trade, on the kit `kits::reef_growth` in dnd-models/.

  reef_market      Coral Market (#1568, 3x2): four stalls under leaning sea fans on both sides of an aisle, and a net with glass floats.
  reef_air_inn     Air Bell Inn (#1569, 3x2): a dry common room with a bar and an entry pool; the dome of framed panes lifts off.
  reef_apothecary  Sea Witch's Apothecary (#1570, 2x2): a pot-bellied hut grown over with anemones and urchins, with a cauldron over
                   a small vent; the roof of shells lifts off.

Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def market():
    """Coral Market (#1568), 3x2. Piece: market."""
    return rustmodel.pieces("reef_market")


market.open_view = ((),)


def air_inn():
    """Air Bell Inn (#1569), 3x2. Pieces: inn, dome."""
    return rustmodel.pieces("reef_air_inn")


air_inn.open_view = (("dome",),)


def apothecary():
    """Sea Witch's Apothecary (#1570), 2x2. Pieces: shop, roof."""
    return rustmodel.pieces("reef_apothecary")


apothecary.open_view = (("roof",),)


REEF_TRADE = {
    "reef_market": ("Coral Market", (3, 2), market),
    "reef_air_inn": ("Air Bell Inn", (3, 2), air_inn),
    "reef_apothecary": ("Sea Witch's Apothecary", (2, 2), apothecary),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/reef_trade.py",
#  "items": [
#   {"id": "village:reef_air_inn", "name": "Air Bell Inn", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "air_inn",
#    "tags": {
#     "environment": ["plane-of-water", "water"],
#     "set": ["underwater"]}},
#   {"id": "village:reef_apothecary", "name": "Sea Witch's Apothecary", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "apothecary",
#    "tags": {
#     "environment": ["plane-of-water", "water"],
#     "set": ["underwater"]}},
#   {"id": "village:reef_market", "name": "Coral Market", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "market",
#    "tags": {
#     "environment": ["plane-of-water", "water"],
#     "set": ["underwater"]}}
#  ]}
# ///
