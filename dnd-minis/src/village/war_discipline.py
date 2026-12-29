"""Goblinoid War Camp (#189), batch 3: tents and drill ground of the soldiers. Modeled in Rust; the set kits are kits::war
and kits::war_yard (dnd-models).

`war_tent_row`      - Barracks Tent Row (#197, 3x1): three matching ridge tents, numbered by strokes on their roofs, with two
                      beds and a pack on the floor of each, a drainage ditch with planks over it, tent pegs, a row of shields,
                      a stack of weapons and the standard of the company. Pieces: `base`, `tent_left`, `tent_middle` and
                      `tent_right`, which lift off.
`war_training_yard` - Training Yard (#198, 3x2), solid scenery: two archery butts behind a firing line, an obstacle beam over
                      stakes, two pell posts, three straw soldiers, a weapon rack, and the drill-master's platform with a war
                      drum. One piece, `base`.

Frame: front = -Y, z up. Units mm."""
from detailkit import rustmodel


def tent_row():
    return rustmodel.pieces("war_tent_row")


def training_yard():
    return rustmodel.pieces("war_training_yard")


tent_row.open_view = (("tent_left", "tent_middle", "tent_right"),)


WAR_DISCIPLINE = {
    "war_tent_row": ("Barracks Tent Row", (3, 1), tent_row),
    "war_training_yard": ("Training Yard", (3, 2), training_yard),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/war_discipline.py",
#  "items": [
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
