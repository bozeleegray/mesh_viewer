"""Haunted Gothic Town (#141), batch 6: Covered Bridge (#157), Lamplit Street (#158).
Shared parts: kits::gothic, kits::gothic_outskirts (dnd-models).

`gothic_covered_bridge` - 3x2 squares, two prints:
    base - dark stream with rocks and reeds, and somebody drowned in it: in front one hand has closed on the line of an
           angler, whose terrier holds on to the coat tail, behind the bridge the other hand scratches a cat; stone abutments with ramps; planked deck 8 mm up with a
           broken plank; boarded side walls with gaps to look in through; a lantern at each end. The passage is 26 mm
           wide and 30.5 mm high at the least.
    roof - sagging slates with gaps and a patch of boards; lifts off.
`gothic_lamp_street` - 2x1 squares, one piece: half of a street (cobbles, gutter with a sewer grate, curb, footpath) with an
    iron lamp between the two squares, a notice on its post. Two of them back to back make a street two squares wide.
`gothic_lamp_street_corner` - 1x1, one piece: the outside of a bend, a crow on its lamp.
`gothic_lamp_street_inner` - 1x1, one piece: the inside of a bend, with a stone post.
    All edges are level with the cobbles of the set (2.0 mm); only the gutter is lower, at the same place on every tile.

Frame: front = -Y, z up. Units mm."""
from detailkit import rustmodel


def covered_bridge():
    return rustmodel.pieces("gothic_covered_bridge")


def lamp_street():
    return rustmodel.pieces("gothic_lamp_street")


def lamp_street_corner():
    return rustmodel.pieces("gothic_lamp_street_corner")


def lamp_street_inner():
    return rustmodel.pieces("gothic_lamp_street_inner")


covered_bridge.open_view = (("roof",),)


GOTHIC_STREETS = {
    "gothic_covered_bridge": ("Covered Bridge", (3, 2), covered_bridge),
    "gothic_lamp_street": ("Lamplit Street", (2, 1), lamp_street),
    "gothic_lamp_street_corner": ("Lamplit Street: Corner", (1, 1), lamp_street_corner),
    "gothic_lamp_street_inner": ("Lamplit Street: Inner Corner", (1, 1), lamp_street_inner),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/gothic_streets.py",
#  "items": [
#   {"id": "village:gothic_covered_bridge", "name": "Covered Bridge", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "covered_bridge",
#    "tags": {
#     "environment": ["shadowfell", "tomb"],
#     "set": ["gothic"]}},
#   {"id": "village:gothic_lamp_street", "name": "Lamplit Street", "kind": "building", "grid_w": 2, "grid_h": 1, "function": "lamp_street",
#    "tags": {
#     "environment": ["shadowfell", "tomb"],
#     "set": ["gothic"]}},
#   {"id": "village:gothic_lamp_street_corner", "name": "Lamplit Street: Corner", "kind": "building", "grid_w": 1, "grid_h": 1, "function": "lamp_street_corner",
#    "tags": {
#     "environment": ["shadowfell", "tomb"],
#     "set": ["gothic"]}},
#   {"id": "village:gothic_lamp_street_inner", "name": "Lamplit Street: Inner Corner", "kind": "building", "grid_w": 1, "grid_h": 1, "function": "lamp_street_inner",
#    "tags": {
#     "environment": ["shadowfell", "tomb"],
#     "set": ["gothic"]}}
#  ]}
# ///
