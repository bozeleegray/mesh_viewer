"""Underdark Cavern City (#99), batch 5: Cavern Gatehouse (#111), Cavern Wall (#112), Watch Spire (#113).

The wall walk of every module lies at WALK; abutting ends carry half dog-bone sockets (vkit_join) that take one
separate clip. Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def cavern_wall():
    """Cavern Wall, straight module (#112), 2x1. Pieces: wall, clip. Walk 21.5 mm wide."""
    return rustmodel.pieces("ud_cavern_wall")


def cavern_corner():
    """Cavern Wall, corner module (#112), 1x1. Pieces: corner, clip. Ends at +X and at the back (+Y)."""
    return rustmodel.pieces("ud_cavern_wall_corner")


def cavern_gate():
    """Cavern Gatehouse (#111), 3x1. Pieces: gate, portcullis, clip."""
    return rustmodel.pieces("ud_cavern_gate")


def watch_stalactite():
    """Watch Spire (#113), 1x1. One piece: a slim spire with an exterior spiral stair to a landing door, a
    square platform with a clear 25 mm circle, corner stalagmites, and a crystal in an iron cradle."""
    return rustmodel.pieces("ud_watch_stalactite")


UD_DEFENSE = {
    "ud_cavern_gate": ("Cavern Gatehouse", (3, 1), cavern_gate),
    "ud_cavern_wall": ("Cavern Wall, straight", (2, 1), cavern_wall),
    "ud_cavern_wall_corner": ("Cavern Wall, corner", (1, 1), cavern_corner),
    "ud_watch_stalactite": ("Watch Spire", (1, 1), watch_stalactite),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/ud_defense.py",
#  "items": [
#   {"id": "village:ud_cavern_gate", "name": "Cavern Gatehouse", "kind": "building", "grid_w": 3, "grid_h": 1, "function": "cavern_gate",
#    "tags": {
#     "environment": ["caves", "underdark", "urban"],
#     "set": ["underdark"]}},
#   {"id": "village:ud_cavern_wall", "name": "Cavern Wall, straight", "kind": "building", "grid_w": 2, "grid_h": 1, "function": "cavern_wall",
#    "tags": {
#     "environment": ["caves", "underdark", "urban"],
#     "set": ["underdark"]}},
#   {"id": "village:ud_cavern_wall_corner", "name": "Cavern Wall, corner", "kind": "building", "grid_w": 1, "grid_h": 1, "function": "cavern_corner",
#    "tags": {
#     "environment": ["caves", "underdark", "urban"],
#     "set": ["underdark"]}},
#   {"id": "village:ud_watch_stalactite", "name": "Watch Spire", "kind": "building", "grid_w": 1, "grid_h": 1, "function": "watch_stalactite",
#    "tags": {
#     "environment": ["underdark", "urban"],
#     "set": ["underdark"]}}
#  ]}
# ///
