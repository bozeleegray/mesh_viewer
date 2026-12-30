"""Sunken Reef Town (#1561), batch 7: wilds, on the kit `kits::reef_growth` in dnd-models/.

  reef_trench_lair  Trench Lair (#1581, 2x2): a wave of rock over a floor with room for a 50 mm base.

Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def trench_lair():
    """Trench Lair (#1581), 2x2. Piece: lair."""
    return rustmodel.pieces("reef_trench_lair")


trench_lair.open_view = ((),)


REEF_WILDS = {
    "reef_trench_lair": ("Trench Lair", (2, 2), trench_lair),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/reef_wilds.py",
#  "items": [
#   {"id": "village:reef_trench_lair", "name": "Trench Lair", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "trench_lair",
#    "tags": {
#     "environment": ["plane-of-water", "water"],
#     "set": ["underwater"]}}
#  ]}
# ///
