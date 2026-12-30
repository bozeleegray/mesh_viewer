"""Coastal Fishing Village (#251): Sea Shrine (#267), Stilt House (#268) and Harbor Warehouse (#269).
Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
The models and their shared parts are in Rust (`dnd-models/`). Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def coast_sea_shrine():
    """Sea Shrine, 2x2. A rock outcrop rises from the sea with waves breaking against its foot; rock-cut
    steps climb from the water on the west side. On the flat top stands a small whitewashed rubble
    shrine with an arched doorway facing the sea, and in front of it, on a carved plinth, the statue of
    a sea figure (original design: a hooded robed woman with a fish tail, holding a shell bowl).
    Votive offerings lie round the plinth foot and on the altar inside: candles, bowls of coins and
    fish, scallop and whelk shells and a glass float. Pieces: shrine (rock, shrine walls, statue) and
    a removable 45-degree stone-slab gable roof."""
    return rustmodel.pieces("coast_sea_shrine")


coast_sea_shrine.open_view = (("roof",),)
coast_sea_shrine.open_el = 60.0


# ------------------------------------------------------------------ Stilt House (#268)
def coast_stilt_house():
    """Stilt House, 2x2. A clapboard fisher's house on a plank platform carried by six log piles
    standing in the harbor water. The platform runs out in front of the house as a veranda with a pole
    handrail; a ladder drops from the veranda's west end to the water, where a rowing boat lies moored
    to the ladder foot. On the veranda: lobster pots, a rope coil and a barrel; a net with cork floats
    hangs on the house front. Inside: a bed, a table with a stool, a sea chest and a stove. Pieces:
    base (water, piles, braces, ladder, boat), house (platform, veranda and walls; it seats on
    locating pins on the pile tops) and a removable 45-degree tarred-shingle gable roof."""
    return rustmodel.pieces("coast_stilt_house")


coast_stilt_house.open_view = (("roof",),)
coast_stilt_house.open_el = 65.0


# ------------------------------------------------------------------ Harbor Warehouse (#269)
def coast_warehouse():
    """Harbor Warehouse, 2x3. A tall warehouse with its loading gable facing the quay (front): a
    whitewashed rubble ground storey with wide double loading doors, a tarred clapboard upper storey
    with its own loading doors stacked above, and a third loading door in the gable under a hoist beam
    with a block and tackle. Crates and sacks stand on the shingle in front of the doors and fill both
    floors inside. An octopus in a docker's cap sits on the crates in the yard and works with all eight
    arms: a sack, a cask, a tally board and a bottle. Pieces: ground storey, removable upper storey
    (seats on a locating lip) and a removable 45-degree slate gable roof carrying the hoist."""
    return rustmodel.pieces("coast_warehouse")


coast_warehouse.open_view = (("roof", "upper"), ("roof",))
coast_warehouse.open_el = 65.0


COAST_SHORE = {
    "coast_sea_shrine": ("Sea Shrine", (2, 2), coast_sea_shrine),
    "coast_stilt_house": ("Stilt House", (2, 2), coast_stilt_house),
    "coast_warehouse": ("Harbor Warehouse", (2, 3), coast_warehouse),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/coast_shore.py",
#  "items": [
#   {"id": "village:coast_sea_shrine", "name": "Sea Shrine", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "coast_sea_shrine",
#    "tags": {
#     "environment": ["coast", "temple"],
#     "set": ["coastal"]}},
#   {"id": "village:coast_stilt_house", "name": "Stilt House", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "coast_stilt_house",
#    "tags": {
#     "environment": ["coast"],
#     "set": ["coastal"]}},
#   {"id": "village:coast_warehouse", "name": "Harbor Warehouse", "kind": "building", "grid_w": 2, "grid_h": 3, "function": "coast_warehouse",
#    "tags": {
#     "environment": ["coast"],
#     "set": ["coastal"]}}
#  ]}
# ///
