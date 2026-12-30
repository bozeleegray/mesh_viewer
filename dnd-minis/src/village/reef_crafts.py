"""Sunken Reef Town (#1561), batch 4: crafts and farms, on the kit `kits::reef_growth` in dnd-models/.

  reef_vent_forge  Vent Forge (#1571, 2x2): a smithy at a hot vent with three chimneys, an anvil and a rack of tridents; the plume lifts out;
  reef_pearl_farm  Oyster Beds (#1572, 2x2): racks of oysters on both sides of a path, and a sorting table under whale ribs and a net;
  reef_kelp_farm   Kelp Farm (#1573, 3x2): three rows of kelp on trellises and a store hut; its roof, an overturned boat, lifts off.

Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def vent_forge():
    """Vent Forge (#1571), 2x2. Pieces: forge, plume."""
    return rustmodel.pieces("reef_vent_forge")


vent_forge.open_view = (("plume",),)


def pearl_farm():
    """Oyster Beds (#1572), 2x2. Piece: farm."""
    return rustmodel.pieces("reef_pearl_farm")


pearl_farm.open_view = ((),)


def kelp_farm():
    """Kelp Farm (#1573), 3x2. Pieces: farm, roof."""
    return rustmodel.pieces("reef_kelp_farm")


kelp_farm.open_view = (("roof",),)


REEF_CRAFTS = {
    "reef_vent_forge": ("Vent Forge", (2, 2), vent_forge),
    "reef_pearl_farm": ("Oyster Beds", (2, 2), pearl_farm),
    "reef_kelp_farm": ("Kelp Farm", (3, 2), kelp_farm),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/reef_crafts.py",
#  "items": [
#   {"id": "village:reef_kelp_farm", "name": "Kelp Farm", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "kelp_farm",
#    "tags": {
#     "environment": ["plane-of-water", "water"],
#     "set": ["underwater"]}},
#   {"id": "village:reef_pearl_farm", "name": "Oyster Beds", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "pearl_farm",
#    "tags": {
#     "environment": ["plane-of-water", "water"],
#     "set": ["underwater"]}},
#   {"id": "village:reef_vent_forge", "name": "Vent Forge", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "vent_forge",
#    "tags": {
#     "environment": ["plane-of-water", "water"],
#     "set": ["underwater"]}}
#  ]}
# ///
