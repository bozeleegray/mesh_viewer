"""Rustic Town Palisade (#166, set #146). A log palisade in three modular pieces: a gate with two log
towers carrying removable plank walkways with log parapets, a lintel between the towers, a double gate (west
leaf closed, east leaf swung open into the village) and ladders up the inner faces; a straight 2x1 wall segment
with a fire-step behind it; and a 1x1 corner segment with a taller corner post and a corner brace. All logs
are sharpened, vertical, slightly overlapping and tied with horizontal rails on the inner side. Detail pass on the
gate: strap hinges, a horned skull on the lintel, two bracket torches and a drop bar with staples. The three
builders are Rust models (`dnd-models/src/models/rustic_palisade_*.rs`, parts in `kits/palisade.rs`). Each builder
returns {piece_name: Manifold} in assembled position and is registered in buildings.BUILDINGS."""
from detailkit import rustmodel


def palisade_gate():
    return rustmodel.pieces("rustic_palisade_gate")


palisade_gate.open_view = (("walk_w", "walk_e"),)


def palisade_straight():
    return rustmodel.pieces("rustic_palisade_straight")


def palisade_corner():
    return rustmodel.pieces("rustic_palisade_corner")


PALISADE = {
    "rustic_palisade_gate": ("Palisade Gate", (3, 1), palisade_gate),
    "rustic_palisade_straight": ("Palisade Segment (straight)", (2, 1), palisade_straight),
    "rustic_palisade_corner": ("Palisade Segment (corner)", (1, 1), palisade_corner),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/palisade.py",
#  "items": [
#   {"id": "village:rustic_palisade_corner", "name": "Palisade Segment (corner)", "kind": "building", "grid_w": 1, "grid_h": 1, "function": "palisade_corner",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}},
#   {"id": "village:rustic_palisade_gate", "name": "Palisade Gate", "kind": "building", "grid_w": 3, "grid_h": 1, "function": "palisade_gate",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}},
#   {"id": "village:rustic_palisade_straight", "name": "Palisade Segment (straight)", "kind": "building", "grid_w": 2, "grid_h": 1, "function": "palisade_straight",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}}
#  ]}
# ///
