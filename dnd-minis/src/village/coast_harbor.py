"""Coastal Fishing Village (#251): Harbor Master's Office (#254), Lighthouse (#255) and Stone Quay (#256).
Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
The models and their shared parts are in Rust (`dnd-models/`). Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def coast_quay():
    """Modular stone harbor quay, 3x1 in two pieces: a 2-square straight with a flight of steps down to
    the water and a 1-square outer corner. The deck stands 16 mm above the water base on a coursed
    ashlar face with a proud coping, iron bollards on the deck and mooring rings on the face. Every
    piece meets its neighbours at the same deck height and face line, so straights and corners chain
    into any length of quay or a pier head. Here the sea fishes for the land: at the straight a merman
    in a straw hat angles with a full tankard, and a goblin is about to bite; at the corner the last
    one who did has left his boots, and a gull on the bollard wears his cap."""
    return rustmodel.pieces("coast_quay")


def coast_harbormaster():
    """Harbor master's office, 2x2, on a low ashlar hardstanding above a strip of harbor water. Rubble
    walls with a canted stone bay window facing the harbor (three glazed lights under a lead-roofed
    lean-to), a stone-dressed door and small windows. On the hardstanding: a signal mast (separate
    print on a pegged plinth) with a yard and two hoists of signal flags; on the quay face a graduated
    tide board. Inside: floorboards, a desk with a ledger and a lantern, a stool, a chart chest, a
    telescope on a stand in the bay, a chart rack of rolled charts, a framed harbour chart over the desk
    and an oilskin and a sou'wester on pegs by the door. Pieces: office, mast and a removable 45-degree slate roof with a chimney."""
    return rustmodel.pieces("coast_harbormaster")


coast_harbormaster.open_view = (("roof",),)
coast_harbormaster.open_el = 70.0


def coast_lighthouse():
    """Tall stone lighthouse, 2x2: a tapering round tower of whitewashed ashlar on a battered footing
    over a shingle plot with rocks and lobster pots. Ground floor (keeper's arched door with its leaf,
    an east window, flagstones, a corbelled spiral stair, oil casks, the keeper's lantern on a bracket by
    the door, an oar against the wall and an anchor on the shingle) and a watch room that lifts off it
    (three windows, a ladder, table and lamp), topped by a corbelled gallery with a railing.
    The lantern room is a separate print: parapet drum, mullions with diagonal glazing bars, the lens,
    and a conical roof with ventilator ball and vane. Pieces: tower, upper (watch room), gallery (deck
    and railing, lifts off the watch room) and lantern."""
    return rustmodel.pieces("coast_lighthouse")


coast_lighthouse.open_view = (("upper", "gallery", "lantern"), ("gallery", "lantern"))
coast_lighthouse.open_el = 70.0


COAST_HARBOR = {
    "coast_harbormaster": ("Harbor Master's Office", (2, 2), coast_harbormaster),
    "coast_lighthouse": ("Lighthouse", (2, 2), coast_lighthouse),
    "coast_quay": ("Stone Quay", (3, 1), coast_quay),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/coast_harbor.py",
#  "items": [
#   {"id": "village:coast_harbormaster", "name": "Harbor Master's Office", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "coast_harbormaster",
#    "tags": {
#     "environment": ["coast"],
#     "set": ["coastal"]}},
#   {"id": "village:coast_lighthouse", "name": "Lighthouse", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "coast_lighthouse",
#    "tags": {
#     "environment": ["coast"],
#     "set": ["coastal"]}},
#   {"id": "village:coast_quay", "name": "Stone Quay", "kind": "building", "grid_w": 3, "grid_h": 1, "function": "coast_quay",
#    "tags": {
#     "environment": ["coast"],
#     "set": ["coastal"]}}
#  ]}
# ///
