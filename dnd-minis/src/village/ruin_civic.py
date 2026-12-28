"""Fallen City and Sewers (#211), batch 2: Broken Keep (#212, 3x3), Sunken Library (#213, 3x2) and Drained
Bathhouse (#214, 3x2). Shared parts: kits::ruin, kits::ruin_props (dnd-models).

`ruin_broken_keep` - two prints:
    base   - what is left of the citadel: a round corner tower stump at the back left with a guardroom under
             its broken fighting floor; the back curtain, 26 mm deep, with a wall walk on top (a 25 mm base fits)
             over a vaulted gallery that the collapse has cut open at the right; the left curtain, broken down
             toward the front; a stone stair up to the walk; the hall floor with a cracked throne dais, column
             stumps, tattered banners and a camp; the well of the dungeon stair in the floor.
    debris - the heap of stones and beams that hides the dungeon stair; it lifts off.

`ruin_sunken_library` - one print: the whole building stands 6 degrees out of level in the ground that
             swallowed it, with level slabs for two Medium figures. Bookcases fallen against each other,
             book heaps, a vaulted reading alcove with a chained chest, one whole vault rib, two broken ones
             and a fallen piece on the floor; earth banked against the walls.

`ruin_bathhouse` - one print: an empty pool with steps and a mosaic (two fish round a star, in a ring of
             waves), scummy water left in one corner, a colonnade broken to stumps but for one whole arch,
             floor-heating pillars where the floor has fallen in, a cracked basin, benches and clothes niches.

Frame: front = -Y, z up. Units mm."""
from detailkit import rustmodel


def broken_keep():
    return rustmodel.pieces("ruin_broken_keep")


broken_keep.open_view = ((), ("debris",))


def sunken_library():
    return rustmodel.pieces("ruin_sunken_library")


sunken_library.open_view = ((),)


def bathhouse():
    return rustmodel.pieces("ruin_bathhouse")


bathhouse.open_view = ((),)


RUIN_CIVIC = {
    "ruin_broken_keep": ("Broken Keep", (3, 3), broken_keep),
    "ruin_sunken_library": ("Sunken Library", (3, 2), sunken_library),
    "ruin_bathhouse": ("Drained Bathhouse", (3, 2), bathhouse),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/ruin_civic.py",
#  "items": [
#   {"id": "village:ruin_bathhouse", "name": "Drained Bathhouse", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "bathhouse",
#    "tags": {
#     "environment": ["ruins", "sewer"],
#     "set": ["ruins"]}},
#   {"id": "village:ruin_broken_keep", "name": "Broken Keep", "kind": "building", "grid_w": 3, "grid_h": 3, "function": "broken_keep",
#    "tags": {
#     "environment": ["ruins", "sewer"],
#     "set": ["ruins"]}},
#   {"id": "village:ruin_sunken_library", "name": "Sunken Library", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "sunken_library",
#    "tags": {
#     "environment": ["ruins", "sewer"],
#     "set": ["ruins"]}}
#  ]}
# ///
