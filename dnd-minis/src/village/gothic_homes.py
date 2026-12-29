"""Haunted Gothic Town (#141), batch 1: Crooked House (#142), Shuttered Row Houses (#143), Undertaker's Shop (#144).
Shared parts of the set: kits::gothic (dnd-models).

`gothic_crooked_house` - 2x2 squares, four prints:
    ground - plate with wet cobbles, bare tree and iron railing; stone ground floor with an open 30 mm doorway, cold hearth,
             cobwebbed table and solid stair.
    first  - half-timbered bedroom, 3 mm out over the street and leaning; stairwell, ladder.
    second - study, 2.5 mm farther out, leaning more.
    roof   - sagging slates with gaps, crooked chimney; lifts off.
`gothic_row_houses` - 3x1 squares, four prints:
    base   - plate, three stone ground floors; the shut doors bear a painted cross, a notice under boards, a struck-out ring.
    upper  - the three upper floors; the middle one has its roof fallen in behind a crow-stepped gable.
    roof_a, roof_c - half-timbered gable at the left, plank gable with a hoist beam at the right; lift off.
`gothic_undertaker` - 2x2 squares, three prints:
    base     - workshop with a begun, an open and a finished coffin, embalming table with jars, coffin-shaped sign,
               headstones; the hearse in a bay at the right.
    roof     - sagging slates, crooked chimney; lifts off first.
    roof_bay - lean-to over the hearse; lifts off after the roof.

Frame: front = -Y, z up. Units mm."""
from detailkit import rustmodel


def crooked_house():
    return rustmodel.pieces("gothic_crooked_house")


def row_houses():
    return rustmodel.pieces("gothic_row_houses")


def undertaker():
    return rustmodel.pieces("gothic_undertaker")


crooked_house.open_view = (("roof",), ("roof", "second"), ("roof", "second", "first"))
row_houses.open_view = (("roof_a", "roof_c"), ("roof_a", "roof_c", "upper"))
undertaker.open_view = (("roof", "roof_bay"),)


GOTHIC_HOMES = {
    "gothic_crooked_house": ("Crooked House", (2, 2), crooked_house),
    "gothic_row_houses": ("Shuttered Row Houses", (3, 1), row_houses),
    "gothic_undertaker": ("Undertaker's Shop", (2, 2), undertaker),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/gothic_homes.py",
#  "items": [
#   {"id": "village:gothic_crooked_house", "name": "Crooked House", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "crooked_house",
#    "tags": {
#     "environment": ["shadowfell", "tomb"],
#     "set": ["gothic"]}},
#   {"id": "village:gothic_row_houses", "name": "Shuttered Row Houses", "kind": "building", "grid_w": 3, "grid_h": 1, "function": "row_houses",
#    "tags": {
#     "environment": ["shadowfell", "tomb"],
#     "set": ["gothic"]}},
#   {"id": "village:gothic_undertaker", "name": "Undertaker's Shop", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "undertaker",
#    "tags": {
#     "environment": ["shadowfell", "tomb"],
#     "set": ["gothic"]}}
#  ]}
# ///
