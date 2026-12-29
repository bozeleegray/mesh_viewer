"""Underdark Cavern City (#99), batch 7: Cave Lizard Stable (#117), Prison Pits (#118), Crystal Garden (#119).
Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def beast_pens():
    """Cave Lizard Stable (#117), 3x2. Pieces: base, roof (a flat-bottomed slab that drops over pins on the walls)."""
    return rustmodel.pieces("ud_beast_pens")


beast_pens.open_view = (("roof",),)


def prison_pits():
    """Prison Pits (#118), 2x2. Pieces: base, grate_left, grate_right. Cavern floor at ZF, cells cut down to PH."""
    return rustmodel.pieces("ud_prison_pits")


prison_pits.open_view = (("grate_left", "grate_right"),)


def crystal_garden():
    """Crystal Garden (#119), 2x2. One piece of solid scenery; the main crystal is about 58 mm tall.
    Detail pass (#2471): a goblin has licked a crystal and its tongue is stuck, a friend pulls it by the waist, and two
    myconid sprouts watch from the bench. A sack of broken crystals and a pick lie on the flagstones."""
    return rustmodel.pieces("ud_crystal_garden")


UD_OUTSKIRTS = {
    "ud_beast_pens": ("Cave Lizard Stable", (3, 2), beast_pens),
    "ud_prison_pits": ("Prison Pits", (2, 2), prison_pits),
    "ud_crystal_garden": ("Crystal Garden", (2, 2), crystal_garden),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/ud_outskirts.py",
#  "items": [
#   {"id": "village:ud_beast_pens", "name": "Cave Lizard Stable", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "beast_pens",
#    "tags": {
#     "environment": ["caves", "underdark", "urban"],
#     "set": ["underdark"]}},
#   {"id": "village:ud_crystal_garden", "name": "Crystal Garden", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "crystal_garden",
#    "tags": {
#     "environment": ["underdark", "urban"],
#     "set": ["underdark"]}},
#   {"id": "village:ud_prison_pits", "name": "Prison Pits", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "prison_pits",
#    "tags": {
#     "environment": ["underdark", "urban"],
#     "set": ["underdark"]}}
#  ]}
# ///
