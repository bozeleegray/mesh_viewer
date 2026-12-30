"""Feywild Court (#1582), batch 4: trade, on the set kits `kits::fey` and `kits::fey_trade` in dnd-models/.

  fey_goblin_market     Goblin Market (#1592, 3x2): three crooked stalls with bottled voices, masks and fruit, a cart drawn by a
                        snail, cages, a board that names the prices, lanterns on creepers; the aisle is 25.4 mm wide.
  fey_upside_tavern     Upside-Down Tavern (#1593, 3x2): stands on its roof; chimney at the foot, doorstep and front garden at the top,
                        a second bar on the lift-off ceiling.
  fey_moonbeam_tailor   Moonbeam Tailor (#1594, 2x2): a cocoon wound with silk, spiders on its walls, a silk awning on two needles, a
                        crescent window in the lift-off tip.

Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def goblin_market():
    """Goblin Market (#1592), 3x2. Piece: market."""
    return rustmodel.pieces("fey_goblin_market")


def upside_tavern():
    """Upside-Down Tavern (#1593), 3x2. Pieces: tavern, ceiling, garden."""
    return rustmodel.pieces("fey_upside_tavern")


upside_tavern.open_view = (("ceiling", "garden"),)


def moonbeam_tailor():
    """Moonbeam Tailor (#1594), 2x2. Pieces: shop, tip."""
    return rustmodel.pieces("fey_moonbeam_tailor")


moonbeam_tailor.open_view = (("tip",),)


FEY_TRADE = {
    "fey_goblin_market": ("Goblin Market", (3, 2), goblin_market),
    "fey_upside_tavern": ("Upside-Down Tavern", (3, 2), upside_tavern),
    "fey_moonbeam_tailor": ("Moonbeam Tailor", (2, 2), moonbeam_tailor),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/fey_trade.py",
#  "items": [
#   {"id": "village:fey_goblin_market", "name": "Goblin Market", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "goblin_market",
#    "tags": {
#     "environment": ["feywild"],
#     "set": ["feywild"]}},
#   {"id": "village:fey_moonbeam_tailor", "name": "Moonbeam Tailor", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "moonbeam_tailor",
#    "tags": {
#     "environment": ["feywild"],
#     "set": ["feywild"]}},
#   {"id": "village:fey_upside_tavern", "name": "Upside-Down Tavern", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "upside_tavern",
#    "tags": {
#     "environment": ["feywild"],
#     "set": ["feywild"]}}
#  ]}
# ///
