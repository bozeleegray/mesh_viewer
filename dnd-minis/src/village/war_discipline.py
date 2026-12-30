"""Goblinoid War Camp (#189), batch 3: tents and drill ground of the hobgoblins. Modeled in Rust; the set kits are kits::war
and kits::war_yard (dnd-models).

`war_command_tent`  - Hobgoblin Command Tent (#196, 2x2): square tent of canvas in even pleats on posts with iron bands,
                      a door 20 mm wide with its flaps tied back, guy ropes, pegs in line, banners and shields. Inside a map
                      table with markers, a folding stool, an armor stand, a banner rack, a camp bed, a strongbox and a
                      brazier. The fortress on the map stands on a tortoise, which walks off with it and a goblin aide.
                      Pieces: `base`, and `roof`, a pyramid of canvas with a dagged valance and a pennant.
`war_tent_row`      - Barracks Tent Row (#197, 3x1): three matching ridge tents, numbered by strokes on their roofs, with two
                      beds and a pack on the floor of each, a drainage ditch with planks over it, tent pegs, a row of shields,
                      a stack of weapons and the standard of the company. A bear sleeps in the third tent with a goblin
                      in its arms; the other goblin sits outside. Pieces: `base`, `tent_left`, `tent_middle` and
                      `tent_right`, which lift off.
`war_training_yard` - Training Yard (#198, 3x2), solid scenery: two archery butts behind a firing line, an obstacle beam over
                      stakes, two pell posts, three straw soldiers, a weapon rack, and the drill-master's platform with a war
                      drum. Two goblin recruits, a hen with three chicks, and a crow. One piece, `base`.

Frame: front = -Y, z up. Units mm."""
from detailkit import rustmodel


def command_tent():
    """Hobgoblin Command Tent (2x2): canvas in even pleats, guy ropes and pegs in line, and inside a map table, an armor stand, a
    banner rack, a camp bed, a strongbox and a brazier. The plan of attack has a flaw: the enemy fortress on the map is on
    the back of a tortoise, which walks off over the edge of the table. A goblin aide has thrown itself on the map, holds on
    to two of the towers and is dragged along. Pieces: base, roof (lifts off)."""
    return rustmodel.pieces("war_command_tent")


def tent_row():
    """Barracks Tent Row (3x1): three matching ridge tents in line, with beds, packs, a drainage ditch, shields, a stack of
    weapons and the standard of the company. A bear has gone to bed in the third tent. It snores on its back with its feet
    out of the door and hugs one of the two goblins who live there, who stretches a hand out for help. The other one sits
    outside on its pack in a nightcap and a blanket. FDM builds have fewer and thicker fingers and toes.
    Pieces: base, tent_left, tent_middle, tent_right (they lift off)."""
    return rustmodel.pieces("war_tent_row")


def training_yard():
    """Training Yard (3x2): archery butts, an obstacle beam over stakes, pells, straw soldiers, a weapon rack and the
    drill-master's platform with a war drum. Training goes badly: a goblin recruit has frozen halfway along the beam and
    hugs it, while a hen walks over its back and her three chicks wait in line behind it. The straw soldier with the shield
    has knocked out a second recruit, which lies there with crosses for eyes, its sword broken and its cooking-pot helmet
    beside it. A crow sits on a butt with an arrow in its beak. FDM builds have fewer and thicker fingers and toes.
    Pieces: base (one print; solid scenery)."""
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
