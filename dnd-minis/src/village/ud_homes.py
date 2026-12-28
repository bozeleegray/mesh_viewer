"""Underdark Cavern City (#99), batch 1: Stalagmite House (#100), Fungus Farm (#101), Noble House Spire (#102).

Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def stalagmite_house():
    """Stalagmite House (#100), 2x2. Pieces: ground, upper, cap."""
    return rustmodel.pieces("ud_stalagmite_house")


stalagmite_house.open_view = (("cap",), ("cap", "upper"))


def fungus_farm():
    """Fungus Farm (#101), 3x2. Pieces: base, shed_roof."""
    return rustmodel.pieces("ud_fungus_farm")


fungus_farm.open_view = (("shed_roof",),)


def noble_house():
    """Noble House Spire (#102), 3x3. Pieces: base, great_chamber, great_cap, west_cap, east_cap."""
    return rustmodel.pieces("ud_noble_house")


noble_house.open_view = (("great_cap",), ("great_cap", "great_chamber", "west_cap", "east_cap"))


UD_HOMES = {
    "ud_stalagmite_house": ("Stalagmite House", (2, 2), stalagmite_house),
    "ud_fungus_farm": ("Fungus Farm", (3, 2), fungus_farm),
    "ud_noble_house": ("Noble House Spire", (3, 3), noble_house),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/ud_homes.py",
#  "items": [
#   {"id": "village:ud_fungus_farm", "name": "Fungus Farm", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "fungus_farm",
#    "tags": {
#     "environment": ["underdark", "urban"],
#     "set": ["underdark"],
#     "theme": ["mushroom"]}},
#   {"id": "village:ud_noble_house", "name": "Noble House Spire", "kind": "building", "grid_w": 3, "grid_h": 3, "function": "noble_house",
#    "tags": {
#     "environment": ["underdark", "urban"],
#     "set": ["underdark"]}},
#   {"id": "village:ud_stalagmite_house", "name": "Stalagmite House", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "stalagmite_house",
#    "tags": {
#     "environment": ["underdark", "urban"],
#     "set": ["underdark"]}}
#  ]}
# ///
