"""Underdark Cavern City (#99), batch 3: Cavern Bazaar (#105), Spider-Silk Weaver (#106), Glowcap Tavern (#107).

Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def bazaar():
    """Cavern Bazaar (#105), 3x2. One piece."""
    return rustmodel.pieces("ud_bazaar")


def silk_weaver():
    """Spider-Silk Weaver (#106), 2x2. Pieces: base, roof."""
    return rustmodel.pieces("ud_silk_weaver")


silk_weaver.open_view = (("roof",),)


def tavern():
    """Glowcap Tavern (#107), 3x2. Pieces: base, cap."""
    return rustmodel.pieces("ud_inn")


tavern.open_view = (("cap",),)

UD_MARKET = {
    "ud_bazaar": ("Cavern Bazaar", (3, 2), bazaar),
    "ud_silk_weaver": ("Spider-Silk Weaver", (2, 2), silk_weaver),
    "ud_inn": ("Glowcap Tavern", (3, 2), tavern),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/ud_market.py",
#  "items": [
#   {"id": "village:ud_bazaar", "name": "Cavern Bazaar", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "bazaar",
#    "tags": {
#     "environment": ["caves", "underdark", "urban"],
#     "set": ["underdark"]}},
#   {"id": "village:ud_inn", "name": "Glowcap Tavern", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "tavern",
#    "tags": {
#     "environment": ["underdark", "urban"],
#     "set": ["underdark"]}},
#   {"id": "village:ud_silk_weaver", "name": "Spider-Silk Weaver", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "silk_weaver",
#    "tags": {
#     "environment": ["underdark", "urban"],
#     "set": ["underdark"]}}
#  ]}
# ///
