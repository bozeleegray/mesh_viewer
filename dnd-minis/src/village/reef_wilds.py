"""Sunken Reef Town (#1561), batch 7: wilds, on the kit `kits::reef_growth` in dnd-models/.

  reef_trench_lair  Trench Lair (#1581, 2x2): a wave of rock over a floor with room for a 50 mm base.

  reef_colossus     Drowned Colossus (#1579, 2x2): the head of a sunken statue, a dwelling behind its open mouth; the upturned hand is
                      a perch. The crown lifts off.

  reef_shipwreck    Sunken Ship (#1580, 3x2): a merchant ship torn open on one side. The hold is a store, the upper deck, which lifts
                      out, a home; a crab is at the helm.

Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def trench_lair():
    """Trench Lair (#1581), 2x2. Piece: lair."""
    return rustmodel.pieces("reef_trench_lair")


def colossus():
    """Drowned Colossus (#1579), 2x2. Pieces: colossus, crown."""
    return rustmodel.pieces("reef_colossus")


def shipwreck():
    """Sunken Ship (#1580), 3x2. Pieces: wreck, deck."""
    return rustmodel.pieces("reef_shipwreck")


trench_lair.open_view = ((),)
colossus.open_view = (("crown",),)
shipwreck.open_view = (("deck",),)


REEF_WILDS = {
    "reef_trench_lair": ("Trench Lair", (2, 2), trench_lair),
    "reef_colossus": ("Drowned Colossus", (2, 2), colossus),
    "reef_shipwreck": ("Sunken Ship", (3, 2), shipwreck),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/reef_wilds.py",
#  "items": [
#   {"id": "village:reef_colossus", "name": "Drowned Colossus", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "colossus",
#    "tags": {
#     "environment": ["plane-of-water", "water"],
#     "set": ["underwater"]}},
#   {"id": "village:reef_shipwreck", "name": "Sunken Ship", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "shipwreck",
#    "tags": {
#     "environment": ["plane-of-water", "water"],
#     "set": ["underwater"]}},
#   {"id": "village:reef_trench_lair", "name": "Trench Lair", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "trench_lair",
#    "tags": {
#     "environment": ["plane-of-water", "water"],
#     "set": ["underwater"]}}
#  ]}
# ///
