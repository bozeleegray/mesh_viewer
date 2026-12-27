"""Desert Oasis Town (#272): Nomad Pavilion Tent (#286, `desert_nomad_tent`, 2x2), built on the shared
desert kit (village/desert_kit.py, #466).

A large woven pavilion on a wind-rippled sand plate. Base piece: ten poles (four corners, four along
the long sides, two tall ridge poles), a hanging woven curtain wall down the back and the left side
(vertical folds, a hung rug and a fringe), the front and right side open. Inside: three overlapping
floor rugs, cushions round a low brass-tray table, a stack of folded rugs, a brazier and water jars.
Guy ropes run from pegs on the corner and side poles out to wooden stakes in the sand. Detail pass: a cooking
fire with a tripod and pot, a saddle stand with a camel saddle, a banded chest and a hung water skin.

Cover piece: a hipped tent roof pitched at 45 degrees, a 1.2 mm (1.4 mm FDM) woven shell with
horizontal weave bands, raised seams down the slopes and along the hips and ridge, a scalloped
valance round the eaves and finial knobs at the ridge ends. Two 45-degree bosses under the ridge
take the ridge-pole tips, and the valance drops round the corner poles, so the cover locates on the
base. It prints in its assembled orientation: every underside is the 45-degree shell or a vertical
valance face, so it needs no supports.

Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def desert_nomad_tent():
    return rustmodel.pieces("desert_nomad_tent")


desert_nomad_tent.open_view = (("cover",),)
desert_nomad_tent.open_el = 62.0

DESERT_TENT = {
    "desert_nomad_tent": ("Nomad Pavilion Tent", (2, 2), desert_nomad_tent),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/desert_tent.py",
#  "items": [
#   {"id": "village:desert_nomad_tent", "name": "Nomad Pavilion Tent", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/desert_nomad_tent.jpg", "function": "desert_nomad_tent",
#    "tags": {
#     "environment": ["desert"],
#     "set": ["desert"]}}
#  ]}
# ///
