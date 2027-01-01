"""Jungle Temple City (#120), batch 3: Thatched Pole House (#127), Clan Longhouse (#128), Canopy Shelter (#129).

The pole-and-thatch register of the set, built on the kit's palm_thatch, pole_daub_wall and rring helpers and on the
stilt kit (piles with locating pins, plank platforms with sockets). Roofs locate on a wall-top kerb and keep
narrowing at 45 degrees above it, so they print upright without supports. Units mm, Z up, front = -Y."""
from detailkit import rustmodel
from village.jungle_kit import hull, rring


def _slab(cx, cy, ax, ay, d, z0, z1):
    return hull(rring(cx, cy, ax, ay, d, z0) + rring(cx, cy, ax, ay, d, z1))


def pole_house():
    """Thatched Pole House (#127), 2x2. Pieces: base (plate, platform, walls, hearth, hammocks), roof.

    Detail pass (#2770): ants carry off a sleeping anteater, its young one rides along."""
    return rustmodel.pieces("jungle_thatch_house")


pole_house.open_view = (("roof",),)


def longhouse():
    """Clan Longhouse (#128), 3x2. Pieces: base (plate, piles, ladders), house (plank platform, walls, four family
    bays with hearths, front gallery), roof (with carved, upswept ridge ends)."""
    return rustmodel.pieces("jungle_long_house")


longhouse.open_view = (("roof",), ("roof", "house"))


def canopy_shelter():
    """Canopy Shelter (#129), 1x1. Pieces: tree (plate, buttressed trunk, knee braces, rung ladder, lianas, orchids),
    deck (plank platform, corner posts, rails, bedding), roof (square leaf thatch)."""
    return rustmodel.pieces("jungle_tree_shelter")


canopy_shelter.open_view = (("roof",), ("roof", "deck"))

JUNGLE_HOMES = {
    "jungle_thatch_house": ("Thatched Pole House", (2, 2), pole_house),
    "jungle_long_house": ("Clan Longhouse", (3, 2), longhouse),
    "jungle_tree_shelter": ("Canopy Shelter", (1, 1), canopy_shelter),
}

# /// mesh_viewer
# {"path": "dnd-minis/src/village/jungle_homes.py",
#  "items": [
#   {"id": "village:jungle_long_house", "name": "Clan Longhouse", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "longhouse",
#    "tags": {
#     "environment": ["jungle", "urban"],
#     "set": ["jungle"]}},
#   {"id": "village:jungle_thatch_house", "name": "Thatched Pole House", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "pole_house",
#    "tags": {
#     "environment": ["jungle", "urban"],
#     "set": ["jungle"]}},
#   {"id": "village:jungle_tree_shelter", "name": "Canopy Shelter", "kind": "building", "grid_w": 1, "grid_h": 1, "function": "canopy_shelter",
#    "tags": {
#     "environment": ["jungle", "urban"],
#     "set": ["jungle"]}}
#  ]}
# ///
