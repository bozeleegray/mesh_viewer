"""Feywild Court (#1582), batch 6: defense, on the set kits `kits::fey` and `kits::fey_thorn` in dnd-models/. Wall, corner and gate have
the same end posts, 26 mm high, with a dog-bone socket in their tops; one clip joins two of them. Summer side = -Y, winter side = +Y.

  fey_thorn_gate          Thorn Gate (#1598, 3x1): a pointed arch 37.5 mm high of wound briars with the face of the riddler above it; two
                          leaves on pegs that swing inward; one clip.
  fey_thorn_wall          Thorn Wall (#1599, 2x1), straight module: woven briars with roses and rime, a knight caught in the middle;
                          one clip.
  fey_thorn_wall_corner   Corner (1x1), joints at +X and +Y, summer side on -X and -Y.

Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def thorn_gate():
    """Thorn Gate (#1598), 3x1. Pieces: gate, leaf_left, leaf_right, clip."""
    return rustmodel.pieces("fey_thorn_gate")


thorn_gate.open_view = (("leaf_left", "leaf_right"),)


def thorn_wall():
    """Thorn Wall (#1599), 2x1. Pieces: wall, clip."""
    return rustmodel.pieces("fey_thorn_wall")


def thorn_wall_corner():
    """Corner of the Thorn Wall (#1599), 1x1. Piece: wall."""
    return rustmodel.pieces("fey_thorn_wall_corner")


FEY_DEFENSE = {
    "fey_thorn_gate": ("Thorn Gate", (3, 1), thorn_gate),
    "fey_thorn_wall": ("Thorn Wall: Straight", (2, 1), thorn_wall),
    "fey_thorn_wall_corner": ("Thorn Wall: Corner", (1, 1), thorn_wall_corner),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/fey_defense.py",
#  "items": [
#   {"id": "village:fey_thorn_gate", "name": "Thorn Gate", "kind": "building", "grid_w": 3, "grid_h": 1, "function": "thorn_gate",
#    "tags": {
#     "environment": ["feywild"],
#     "set": ["feywild"]}},
#   {"id": "village:fey_thorn_wall", "name": "Thorn Wall: Straight", "kind": "building", "grid_w": 2, "grid_h": 1, "function": "thorn_wall",
#    "tags": {
#     "environment": ["feywild"],
#     "set": ["feywild"]}},
#   {"id": "village:fey_thorn_wall_corner", "name": "Thorn Wall: Corner", "kind": "building", "grid_w": 1, "grid_h": 1, "function": "thorn_wall_corner",
#    "tags": {
#     "environment": ["feywild"],
#     "set": ["feywild"]}}
#  ]}
# ///
