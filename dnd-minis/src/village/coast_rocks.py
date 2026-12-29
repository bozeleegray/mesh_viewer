"""Coastal Fishing Village (#251): Breakwater Light (#270) and Smugglers' Cave (#271).
Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
The models and their shared parts are in Rust (`dnd-models/`). Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def coast_breakwater():
    """Breakwater with a harbor light, 3x1 in two modular pieces: a 2-square straight segment and a
    1-square round head. The rubble mound stands 12.5 mm above the water base: armour stones in three
    courses on each flank, a capstone path along the crest, swash lines along both toes and round the
    head. The head carries a stone plinth with a small iron light (post, rungs, gallery, glazed lantern,
    conical cap). Both ends of a segment are cut flat on one profile, so segments chain to any length.
    Detail pass (#2479), on the head only: a giant moth has fallen in love with the light and hugs it. The goblin
    keeper tries to lure it off with a hand lantern, a net behind its back; only a little moth has come."""
    return rustmodel.pieces("coast_breakwater")


def coast_smugglers_cave():
    """Hidden sea cave, 2x2. A stratified rock outcrop fills the back of the tile with low rock wings
    running forward on both sides of a small cove; an irregular arched mouth 30 mm clear above the
    water opens into a chamber. Inside, a water channel runs in from the mouth along the west wall to
    a rock ledge 7 mm up, where a hidden plank landing stage on piles (with a mooring post and a
    ladder down to the water) serves a small rowing boat. Contraband stands on the ledge: barrels (one
    with a lantern), stacked crates, a rope coil and a tarpaulin-covered pile. Two sea rocks with swash
    stand in the cove. Pieces: base (water, rock to 38 mm, everything inside) and a removable cliff top
    whose underside groove locates on a lip round the chamber."""
    return rustmodel.pieces("coast_smugglers_cave")


coast_smugglers_cave.open_view = (("cliff",),)
coast_smugglers_cave.open_el = 62.0


COAST_ROCKS = {
    "coast_breakwater": ("Breakwater Light", (3, 1), coast_breakwater),
    "coast_smugglers_cave": ("Smugglers' Cave", (2, 2), coast_smugglers_cave),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/coast_rocks.py",
#  "items": [
#   {"id": "village:coast_breakwater", "name": "Breakwater Light", "kind": "building", "grid_w": 3, "grid_h": 1, "function": "coast_breakwater",
#    "tags": {
#     "environment": ["coast"],
#     "set": ["coastal"]}},
#   {"id": "village:coast_smugglers_cave", "name": "Smugglers' Cave", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "coast_smugglers_cave",
#    "tags": {
#     "environment": ["caves", "coast"],
#     "set": ["coastal"]}}
#  ]}
# ///
