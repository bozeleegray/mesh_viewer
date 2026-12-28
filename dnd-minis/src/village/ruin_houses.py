"""Fallen City and Sewers (#2619), batch 1: Ruined Townhouse (#2620), Burned-Out Shop (#2621) and
Shattered Tower (#2622), each 2x2 squares (50.8 x 50.8 mm) on a plate of cracked street paving. Shared
parts: kits::ruin (dnd-models).

`ruin_broken_house` - two prints:
    base   - the ground storey: back and left walls standing (an L), the front and right walls broken
             down in block steps to a few courses, with the doorway gap in front. A flagged floor, a hearth in
             the left wall, a stone stair along the back wall (solid lower flight, a stump, a missing
             tread, corbelled upper treads), a prop under the upper floor, fallen beams, rubble, two
             column stumps with a fallen drum, and a squatter's camp in the front right corner (lean-to
             on two poles, bedroll, crate, campfire with a pot).
    upper  - what is left of the upper floor: ragged boards on joists (a Medium mini fits on them),
             two broken walls (one whole window, two broken open down to their sills) and the chimney breast.

`ruin_burned_shop` - three prints:
    base   - fire-gutted ground storey with a cracked shop front (doorway, wide shop window with nailed-up
             boards, hanging sign with a bottle), one stepped gable, burned shelves with jars, a counter with a
             bite burned out of it, the fallen door, and a cellar hatch with a ring in the floor.
    ash    - the ash heap that covers the hatch; it lifts off.
    roof   - the charred roof frame: wall plates, ties, king posts, broken rafters, purlins and a ridge
             beam with a few surviving slates. It stands on the front and back walls.

`ruin_ruined_tower` - three prints:
    base   - round tower split open toward the front right corner: a rubble slope with a level resting place
             climbs to the raised ground floor; a corbelled spiral stair, chipped but with every tread
             usable, climbs the inner wall. A blocked doorway at the back left.
    upper  - the broken upper floor on joists and the upper wall with arrow loops.
    fallen - the battlemented wall section that fell from the top, lying on the plate.

Frame: front = -Y, z up; everything inside 50.8 x 50.8 mm."""

from detailkit import rustmodel


def broken_house():
    return rustmodel.pieces("ruin_broken_house")


broken_house.open_view = (("upper",),)


def burned_shop():
    return rustmodel.pieces("ruin_burned_shop")


burned_shop.open_view = (("roof",), ("roof", "ash"))


def ruined_tower():
    return rustmodel.pieces("ruin_ruined_tower")


ruined_tower.open_view = (("upper",), ("upper", "fallen"))


RUIN_HOUSES = {
    "ruin_broken_house": ("Ruined Townhouse", (2, 2), broken_house),
    "ruin_burned_shop": ("Burned-Out Shop", (2, 2), burned_shop),
    "ruin_ruined_tower": ("Shattered Tower", (2, 2), ruined_tower),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/ruin_houses.py",
#  "items": [
#   {"id": "village:ruin_broken_house", "name": "Ruined Townhouse", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "broken_house",
#    "tags": {
#     "environment": ["ruins", "sewer"],
#     "set": ["ruins"]}},
#   {"id": "village:ruin_burned_shop", "name": "Burned-Out Shop", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "burned_shop",
#    "tags": {
#     "environment": ["ruins", "sewer"],
#     "set": ["ruins"]}},
#   {"id": "village:ruin_ruined_tower", "name": "Shattered Tower", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "ruined_tower",
#    "tags": {
#     "environment": ["ruins", "sewer"],
#     "set": ["ruins"]}}
#  ]}
# ///
