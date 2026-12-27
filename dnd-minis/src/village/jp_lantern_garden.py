"""Japan-Inspired Village (#230): Stone Lantern Garden (#249, `jp_lantern_garden`, 2x2).

A garden scene on one plate: a kidney-shaped pond edged with stones, crossed by a gently arched stone
slab bridge on two stone piers, with lily pads and ripple rings on the water; raked gravel (straight
rake lines with rings raked round the features); a rock group; a line of stepping stones from the
front edge to the bridge; two stone lanterns of different styles (a tall hexagonal pedestal lantern
and a low three-legged lantern with a wide umbrella roof standing over the pond edge); and a
cloud-pruned pine with a leaning, twisting trunk and foliage pads. One piece, solid scenery.
Original design; not a copy of a specific garden."""
from detailkit import rustmodel
from village.vkit import G
from village.vkit_terrain import engrave_key


def jp_lantern_garden():
    pieces = rustmodel.pieces("jp_lantern_garden")
    pieces["garden"] = engrave_key(pieces["garden"], "jp_lantern_garden", 2 * G, 2 * G)
    return pieces


JP_LANTERN_GARDEN = {
    "jp_lantern_garden": ("Stone Lantern Garden", (2, 2), jp_lantern_garden),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/jp_lantern_garden.py",
#  "items": [
#   {"id": "village:jp_lantern_garden", "name": "Stone Lantern Garden", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/jp_lantern_garden.jpg", "function": "jp_lantern_garden",
#    "tags": {
#     "environment": ["urban"],
#     "origin": ["japanese"],
#     "set": ["japanese"]}}
#  ]}
# ///
