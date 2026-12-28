"""Swamp Stilt Village (#293): Spiked Palisade Gate (#309). The builder returns {piece_name: Manifold} in
assembled position and is registered in buildings.BUILDINGS.

The gate is three one-square modules. The middle square (base + deck + gate) is the gate on stilts: a
boardwalk deck at the swamp_walks.py height runs through it front to back, WALK_W wide and ending 0.15 mm
short of the tile edges, so boardwalk modules join it in front and behind. The two outer squares are
palisade segments (palisade_w, palisade_e), each on its own water plate: a run of sharpened stakes on the
tile's centre line that stops short of both tile edges, so segments can be repeated end to end on either
side of the gate. Units mm, Z up, front = -Y (outside), inside = +Y."""
from detailkit import rustmodel


def palisade_gate():
    """Spiked Palisade Gate (3x1): a gate on stilts in a sharpened-stake palisade. Middle square: a
    boardwalk deck (separate print, on the pins of four braced log piles) passes between two tall
    lashed gateposts that rise from the water, sharpened, each crowned with an impaled skull; a lintel
    log tied across them carries three more skulls, with knee braces on the inside. The gateposts with
    the lintel are a separate print, set down after the deck: a tenon under each post stands in the
    water plate. On the deck stands
    the double gate of pointed vertical logs with battens and a diagonal brace: the west leaf closed,
    the east leaf swung open into the village. Either side, a palisade segment (separate print, its
    own water plate): a run of sharpened stakes with mud at their feet, two lashed rails and a raking
    prop on the inside, three spikes leaning out over the water in front, and skull warnings impaled
    on stakes, on a spike and hung from the rail. Pieces: base, deck, gate, palisade_w, palisade_e."""
    return rustmodel.pieces("swamp_palisade_gate")


SWAMP_PALISADE = {
    "swamp_palisade_gate": ("Spiked Palisade Gate", (3, 1), palisade_gate),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/swamp_palisade.py",
#  "items": [
#   {"id": "village:swamp_palisade_gate", "name": "Spiked Palisade Gate", "kind": "building", "grid_w": 3, "grid_h": 1, "function": "palisade_gate",
#    "tags": {
#     "environment": ["swamp"],
#     "set": ["swamp"]}}
#  ]}
# ///
