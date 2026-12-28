"""Underdark Cavern City (#99), batch 2: Spider Temple (#103) and Sorcerers' Academy (#104).

Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def spider_temple():
    """Spider Temple (#103), 3x3. Pieces: base, roof."""
    return rustmodel.pieces("ud_spider_temple")


spider_temple.open_view = (("roof",),)


def academy():
    """Sorcerers' Academy (#104), 3x2. Pieces: base, roof."""
    return rustmodel.pieces("ud_academy")


academy.open_view = (("roof",),)

UD_TEMPLE = {
    "ud_spider_temple": ("Spider Temple", (3, 3), spider_temple),
    "ud_academy": ("Sorcerers' Academy", (3, 2), academy),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/ud_temple.py",
#  "items": [
#   {"id": "village:ud_academy", "name": "Sorcerers' Academy", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "academy",
#    "tags": {
#     "environment": ["underdark", "urban"],
#     "set": ["underdark"]}},
#   {"id": "village:ud_spider_temple", "name": "Spider Temple", "kind": "building", "grid_w": 3, "grid_h": 3, "function": "spider_temple",
#    "tags": {
#     "environment": ["temple", "underdark", "urban"],
#     "set": ["underdark"]}}
#  ]}
# ///
