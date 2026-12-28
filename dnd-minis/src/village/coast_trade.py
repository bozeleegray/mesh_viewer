"""Coastal Fishing Village (#251): Chandlery (#264), Customs House (#265) and Ropewalk (#266).
Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
The models and their shared parts are in Rust (`dnd-models/`). Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def coast_chandlery():
    """Ship chandlery, 2x2. A tarred clapboard shop on a rubble plinth, set back on a shingle plot with a
    plank walk to the door. Front: door, a wide shop window, a hanging sign with an anchor emblem on
    both faces, and two bracket lanterns. Outside: two barrels (one with a rope coil on it), a stack of
    rope coils, a crate with a glass float and a lobster pot. Inside: floorboards, a shop counter with a
    lantern and an open ledger, stepped shelving stocked with kegs, coils and boxes behind it, and a
    barrel, a big coil and an anchor on the customer side. Two pieces: shop and a removable 45-degree
    tarred-shingle gable roof with a stone chimney."""
    return rustmodel.pieces("coast_chandlery")


coast_chandlery.open_view = (("roof",),)
coast_chandlery.open_el = 72.0


def coast_customs_house():
    """Customs house, 2x2. An ashlar office raised on a 5 mm plinth above a flagged forecourt, entered
    up two steps through a portico: two Tuscan columns carry an entablature and a pediment with the
    customs seal in the tympanum, before a wide doorway. Barred windows on every face. On the
    forecourt, seized goods: a stack of three crates on the west and a pyramid of three barrels on
    the east. Inside: flagstones, a counter with balance
    scales and a ledger, an iron-bound strongbox, a desk and a stool, and more seized crates. Two
    pieces: house and a removable 40-degree slate gable roof with a stone chimney."""
    return rustmodel.pieces("coast_customs_house")


coast_customs_house.open_view = (("roof",),)
coast_customs_house.open_el = 72.0


def coast_ropewalk():
    """Ropewalk, 4x1. A long, low tarred clapboard shed on a shingle strip, open along its front in four
    wide bays, with a door in each gable end and small windows high in the back wall. At the west end
    a great spinning wheel with a crank drives a whirl head of three hooks by a band; three strands
    run the length of the walk over three stake heads (crossbars with pegs and braced arms) into a
    laying top, and the laid rope runs on to a sledge weighted with stones by the east door. Along the
    back wall: a hackling bench with a pinned hackle block and combed hemp, a tar kettle on a brick
    hearth, and hanks of hemp yarn on two peg rails. Outside:
    a hemp bale and a coil at the west end, two coils and a lobster pot at the east end. Pieces: shed
    and two removable 40-degree tarred-shingle roof sections (west and east)."""
    return rustmodel.pieces("coast_ropewalk")


coast_ropewalk.open_view = (("roof_w", "roof_e"), ("roof_e",))
coast_ropewalk.open_el = 65.0


COAST_TRADE = {
    "coast_chandlery": ("Chandlery", (2, 2), coast_chandlery),
    "coast_customs_house": ("Customs House", (2, 2), coast_customs_house),
    "coast_ropewalk": ("Ropewalk", (4, 1), coast_ropewalk),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/coast_trade.py",
#  "items": [
#   {"id": "village:coast_chandlery", "name": "Chandlery", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/coast_chandlery.jpg", "function": "coast_chandlery",
#    "tags": {
#     "environment": ["coast"],
#     "set": ["coastal"]}},
#   {"id": "village:coast_customs_house", "name": "Customs House", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/coast_customs_house.jpg", "function": "coast_customs_house",
#    "tags": {
#     "environment": ["coast"],
#     "set": ["coastal"]}},
#   {"id": "village:coast_ropewalk", "name": "Ropewalk", "kind": "building", "grid_w": 4, "grid_h": 1, "preview": "dnd-minis/previews/village/coast_ropewalk.jpg", "function": "coast_ropewalk",
#    "tags": {
#     "environment": ["coast"],
#     "set": ["coastal"]}}
#  ]}
# ///
