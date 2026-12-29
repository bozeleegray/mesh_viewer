"""Goblinoid War Camp (#189), batch 3: tents and drill ground of the hobgoblins. Modeled in Rust; the set kits are kits::war
and kits::war_yard (dnd-models).

`war_command_tent`  - Hobgoblin Command Tent (#196, 2x2): square tent of canvas in even pleats on posts with iron bands,
                      a door 20 mm wide with its flaps tied back, guy ropes, pegs in line, banners and shields. Inside a map
                      table with markers, a folding stool, an armor stand, a banner rack, a camp bed, a strongbox and a
                      brazier. Pieces: `base`, and `roof`, a pyramid of canvas with a dagged valance and a pennant.
`war_tent_row`      - Barracks Tent Row (#197, 3x1): three matching ridge tents, numbered by strokes on their roofs, with two
                      beds and a pack on the floor of each, a drainage ditch with planks over it, tent pegs, a row of shields,
                      a stack of weapons and the standard of the company. Pieces: `base`, `tent_left`, `tent_middle` and
                      `tent_right`, which lift off.
`war_training_yard` - Training Yard (#198, 3x2), solid scenery: two archery butts behind a firing line, an obstacle beam over
                      stakes, two pell posts, three straw soldiers, a weapon rack, and the drill-master's platform with a war
                      drum. One piece, `base`.

Frame: front = -Y, z up. Units mm."""
from detailkit import rustmodel


def command_tent():
    return rustmodel.pieces("war_command_tent")


def tent_row():
    return rustmodel.pieces("war_tent_row")


def training_yard():
    return rustmodel.pieces("war_training_yard")


command_tent.open_view = (("roof",),)
tent_row.open_view = (("tent_left", "tent_middle", "tent_right"),)


WAR_DISCIPLINE = {
    "war_command_tent": ("Hobgoblin Command Tent", (2, 2), command_tent),
    "war_tent_row": ("Barracks Tent Row", (3, 1), tent_row),
    "war_training_yard": ("Training Yard", (3, 2), training_yard),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/war_discipline.py",
#  "items": [
#   {"id": "village:war_command_tent", "name": "Hobgoblin Command Tent", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "command_tent",
#    "tags": {
#     "environment": ["hills"],
#     "set": ["warcamp"]}},
#   {"id": "village:war_tent_row", "name": "Barracks Tent Row", "kind": "building", "grid_w": 3, "grid_h": 1, "function": "tent_row",
#    "tags": {
#     "environment": ["hills"],
#     "set": ["warcamp"]}},
#   {"id": "village:war_training_yard", "name": "Training Yard", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "training_yard",
#    "tags": {
#     "environment": ["hills"],
#     "set": ["warcamp"]}}
#  ]}
# ///
