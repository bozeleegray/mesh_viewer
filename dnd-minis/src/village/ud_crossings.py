"""Underdark Cavern City (#99), batch 6: Chasm Web Bridge (#114), Natural Stone Span (#115), Underground Lake Dock (#116).

Both bridges meet the cavern walls and each other: end joints at the wall-walk height WALK with the same dog-bone
sockets as batch 5. Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def web_bridge():
    """Web Bridge (#114), 3x1. Pieces: abutments, deck, clip."""
    return rustmodel.pieces("ud_web_bridge")


web_bridge.open_view = (("deck",),)


def stone_span():
    """Stone Span (#115), 3x1. Pieces: span, clip. Crown 6 mm above the end decks; underside a rough pointed arch.
    Detail pass (#2458): a traffic jam. A giant snail fills the crown and grazes on a toadstool, a goblin with a pack pushes
    it from behind, and a little snail overtakes on the inside. The loose clip lies on the west end deck."""
    return rustmodel.pieces("ud_stone_span")


def lake_dock():
    """Lake Dock (#116), 3x2. One piece."""
    return rustmodel.pieces("ud_lake_dock")


UD_CROSSINGS = {
    "ud_web_bridge": ("Chasm Web Bridge", (3, 1), web_bridge),
    "ud_stone_span": ("Natural Stone Span", (3, 1), stone_span),
    "ud_lake_dock": ("Underground Lake Dock", (3, 2), lake_dock),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/ud_crossings.py",
#  "items": [
#   {"id": "village:ud_lake_dock", "name": "Underground Lake Dock", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "lake_dock",
#    "tags": {
#     "environment": ["underdark", "urban"],
#     "set": ["underdark"]}},
#   {"id": "village:ud_stone_span", "name": "Natural Stone Span", "kind": "building", "grid_w": 3, "grid_h": 1, "function": "stone_span",
#    "tags": {
#     "environment": ["underdark", "urban"],
#     "set": ["underdark"]}},
#   {"id": "village:ud_web_bridge", "name": "Chasm Web Bridge", "kind": "building", "grid_w": 3, "grid_h": 1, "function": "web_bridge",
#    "tags": {
#     "environment": ["underdark", "urban"],
#     "set": ["underdark"]}}
#  ]}
# ///
