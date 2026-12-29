"""Coastal Fishing Village (#251): Wooden Dock (#257), Boathouse (#258) and Shipwright's Slipway (#259).
Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
The dock deck is level with the Stone Quay.
The models and their shared parts are in Rust (`dnd-models/`). Units mm, Z up, front = -Y."""
from detailkit import rustmodel


# ------------------------------------------------------------------ Wooden Dock (#257)
def coast_dock():
    """Modular pile dock, 3x1 in three one-square modules, each a base print (water plate, four log
    piles with locating pins, stone footings, X braces, mooring posts) and a removable plank deck
    seated on the pins: a straight (exits west and east), a T junction (exits west, east and north)
    and a corner (exits west and south). The deck top stands at the Stone Quay deck height, so the
    modules join the quay as well as each other. The straight has a pole ladder down to the water;
    coiled rope, crates, a barrel and a lobster pot stand on the decks. On each deck the shellfish
    fight back: a crab holds a pelican's bill shut (straight), a lobster stands on its own pot with
    its claws raised (T), a crab has a cat by the tail (corner). Pieces: straight, straight_deck,
    t_junction, t_deck, corner, corner_deck."""
    return rustmodel.pieces("coast_dock")


def coast_boathouse():
    """Boathouse over the water, 3x2. A clapboard boathouse on a rubble-stone plinth stands on the
    harbor water with a shingle bank behind it. The water runs into the house through a wide
    opening in the front wall whose two plank doors stand open flat against the wall; a rowing boat
    with its oars lies in the water slot between two plank walkways on low piles, with a back
    walkway across the end. On the walls: two pairs of oars and a boat hook on pegs, a coiled rope,
    a lifebuoy and a hung net with cork floats; tie beams carry a block and tackle over the slot.
    Lobster pots, a barrel and a crate stand on the walkways. A back door opens onto the shingle
    bank. Pieces: boathouse and a removable 45-degree tarred-shingle gable roof."""
    return rustmodel.pieces("coast_boathouse")


coast_boathouse.open_view = (("roof",),)
coast_boathouse.open_el = 70.0


def coast_shipwright():
    """Shipwright's slipway, 4x2. A timber slipway on a gravel yard runs east into the harbor: a
    level bed of sleepers and two ways, then an inclined ramp whose foot lies under the water at the
    slip end. On the slip a hull is in frame on keel blocks: keel, raked sternpost, curved stem, ten
    frames tied by ribbands, the lower strakes planked, and shores propping it from the yard. A
    scaffold with a plank stage and ladder stands along its north side. In the north-west corner a
    lean-to steam box shed (firebox, boiler, chimney, steam box on trestles); in the south-west a
    stack of seasoning planks, a log pile and a saw horse with a log. A rowing boat is moored in the
    water off the yard. One piece (solid scenery): slipway."""
    return rustmodel.pieces("coast_shipwright")


COAST_YARD = {
    "coast_dock": ("Wooden Dock", (3, 1), coast_dock),
    "coast_boathouse": ("Boathouse", (3, 2), coast_boathouse),
    "coast_shipwright": ("Shipwright's Slipway", (4, 2), coast_shipwright),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/coast_yard.py",
#  "items": [
#   {"id": "village:coast_boathouse", "name": "Boathouse", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "coast_boathouse",
#    "tags": {
#     "environment": ["coast"],
#     "set": ["coastal"]}},
#   {"id": "village:coast_dock", "name": "Wooden Dock", "kind": "building", "grid_w": 3, "grid_h": 1, "function": "coast_dock",
#    "tags": {
#     "environment": ["coast"],
#     "set": ["coastal"]}},
#   {"id": "village:coast_shipwright", "name": "Shipwright's Slipway", "kind": "building", "grid_w": 4, "grid_h": 2, "function": "coast_shipwright",
#    "tags": {
#     "environment": ["coast"],
#     "set": ["coastal"]}}
#  ]}
# ///
