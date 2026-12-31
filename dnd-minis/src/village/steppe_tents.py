"""Steppe Nomad Camp (#162), batch 1: three round felt tents on grass plates, built on the set kit
(dnd-models/src/kits/steppe_camp.rs).

  steppe_felt_tent   Family Felt Tent (#163, 2x2): felt wall with skirt, upper felt layer, stitched
                     panel seams and three rope bands; inner lattice wall; a painted door frame with
                     double leaves opened inward; inside a hearth with a pot on a tripod, two painted
                     beds, two horse-panel chests, a low table, rugs, a saddle and a folded saddle
                     blanket in a ring layout. A goat kid stands on the tip of the tripod, its mother
                     looks down at it from the roof through the crown ring; the grandmother reaches
                     for it with the ladle raised, a child cheers, a cat sleeps on a chest.
                     Pieces: base, roof (domed, open crown ring).
  steppe_small_tent  Herder's Small Tent (#164, 1x1): low felt wall with a rolled door flap, a
                     conical roof with a crown ring; inside a bedroll, a saddle and a pot on the
                     hearth; a bow and a quiver at the door and a tether line on pegs behind.
                     Pieces: base, roof.
  steppe_great_tent  Khan's Great Tent (#165, 3x3): felt wall and door as the family tent; a
                     two-tier roof with a windowed drum and a decorated crown; inside a stepped
                     dais with a throne and two banner standards, four carved posts, two feast
                     tables with cushions, a guard rack with spears and shields, a brazier and a
                     runner rug; a two-wheeled cart and a standard outside. Pieces: base, roof.

Units mm, Z up, front = -Y."""
from detailkit import rustmodel


# ================================================================== #163 Family Felt Tent
def felt_tent():
    return rustmodel.pieces("steppe_felt_tent")


def small_tent():
    return rustmodel.pieces("steppe_small_tent")


def great_tent():
    return rustmodel.pieces("steppe_great_tent")


STEPPE_TENTS = {
    "steppe_felt_tent": ("Family Felt Tent", (2, 2), felt_tent),
    "steppe_small_tent": ("Herder's Small Tent", (1, 1), small_tent),
    "steppe_great_tent": ("Khan's Great Tent", (3, 3), great_tent),
}

felt_tent.open_view = (("roof",),)
small_tent.open_view = (("roof",),)
great_tent.open_view = (("roof",),)
felt_tent.open_el = small_tent.open_el = great_tent.open_el = 72.0


# /// mesh_viewer
# {"path": "dnd-minis/src/village/steppe_tents.py",
#  "items": [
#   {"id": "village:steppe_felt_tent", "name": "Family Felt Tent", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "felt_tent",
#    "tags": {
#     "environment": ["grassland"],
#     "set": ["steppe"]}},
#   {"id": "village:steppe_great_tent", "name": "Khan's Great Tent", "kind": "building", "grid_w": 3, "grid_h": 3, "function": "great_tent",
#    "tags": {
#     "environment": ["grassland"],
#     "set": ["steppe"]}},
#   {"id": "village:steppe_small_tent", "name": "Herder's Small Tent", "kind": "building", "grid_w": 1, "grid_h": 1, "function": "small_tent",
#    "tags": {
#     "environment": ["grassland"],
#     "set": ["steppe"]}}
#  ]}
# ///
