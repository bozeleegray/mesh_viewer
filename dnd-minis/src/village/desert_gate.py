"""Desert Oasis Town (#272): City Gate (#285, `desert_city_gate`, 3x1), built on the shared desert kit
(village/desert_kit.py).

A mud-brick gate wall between two battered towers on a 76 x 25.2 mm sand plate. The gate wall is
16 mm deep and carries a 45-degree corbel out to the full 25.2 mm depth, topped by a walkway deck with
a crenellated parapet on the outer (front) side only, so a 25 mm base fits on the deck. Its passage
is a pointed horseshoe arch (16 mm between the jambs, 36 mm clear), framed by a raised alfiz on the
front, with flagstones through the passage. Two wooden gate leaves stand open against the town-side
(back) face. Each tower is 20.4 mm square at the plate, battering to 16.8 mm at 60 mm, with arrow
slits, putlog holes, brick patches and palm-trunk beam ends; its top corbels out at 45 degrees to a
25.2 mm platform with four stepped corner merlons outside a 25.2 mm clear circle.

One piece (solid scenery), printed plate down. Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def desert_city_gate():
    return rustmodel.pieces("desert_city_gate")


DESERT_GATE = {
    "desert_city_gate": ("City Gate", (3, 1), desert_city_gate),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/desert_gate.py",
#  "items": [
#   {"id": "village:desert_city_gate", "name": "City Gate", "kind": "building", "grid_w": 3, "grid_h": 1, "preview": "dnd-minis/previews/village/desert_city_gate.jpg", "function": "desert_city_gate",
#    "tags": {
#     "environment": ["desert"],
#     "set": ["desert"]}}
#  ]}
# ///
