"""Fallen City and Sewers (#211), batch 5: Monster's Lair (#224). Shared parts: kits::ruin and kits::ruin_props (dnd-models).

`ruin_monster_lair` - 3x3 squares, two prints:
    base  - vaulted cellar taken over by a large beast: ribs lean in from three walls, the front is torn open 53 mm wide
            and the floor takes a 50 mm base. A nest of bones, rags and treasure, a broken pillar, claw marks on walls,
            pillar and floor, and what the beast has eaten.
    upper - ruined ground floor on three sides of the hole, with stumps of its walls; lies on walls and vaults, lifts off.

Frame: front = -Y, z up. Units mm."""
from detailkit import rustmodel


def monster_lair():
    return rustmodel.pieces("ruin_monster_lair")


monster_lair.open_view = (("upper",),)


RUIN_LAIR = {
    "ruin_monster_lair": ("Monster's Lair", (3, 3), monster_lair),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/ruin_lair.py",
#  "items": [
#   {"id": "village:ruin_monster_lair", "name": "Monster's Lair", "kind": "building", "grid_w": 3, "grid_h": 3, "function": "monster_lair",
#    "tags": {
#     "environment": ["ruins", "sewer"],
#     "set": ["ruins"]}}
#  ]}
# ///
