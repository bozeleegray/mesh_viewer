"""Rustic Town building set (#146). Builders return {piece_name: Manifold} in assembled position,
like the #76 buildings in buildings.py, and are registered in its BUILDINGS table."""
from detailkit import rustmodel


def farmhouse():
    """Longhouse: the family end (half-timber, stone chimney stack, split front door) and the byre
    (clapboard, wide double cart door in the end wall, manure-door slot) under one thatched roof."""
    return rustmodel.pieces("rustic_farmhouse")


def barn():
    """Large plank barn: board-and-batten walls on a stone plinth, double cart doors in the long front
    wall (one leaf open), a hayloft over the east half reached by a ladder, a hayloft door in the east
    gable end with a hoist beam and pulley above it, and a steep shingled roof with a ridge cupola.
    Three pieces: walls, loft floor (drops onto corbels and the summer beam) and roof.
    Detail pass (#2830): the cow has climbed the loft ladder after the hay and has eaten the hen's nest; below, the milkmaid
    milks on, into the pail and into the mouth of the barn cat."""
    return rustmodel.pieces("rustic_barn")


def watermill():
    """Two-storey watermill beside its millrace. Fieldstone ground floor (the gear floor: the wheel
    shaft comes through the wall to a cogged pit wheel driving a lantern wallower on the upright
    shaft; ladder up to a trap; sacks), a half-timber upper floor (the stone floor: one pair of stones
    working under a tun with hopper and horse, a second pair opened up for dressing with the runner
    lying face up beside its bedstone; loading door with a sack hoist above it under the west gable)
    and a steep shingle roof. On the east side a plank millrace trough with a sluice gate carries the
    undershot wheel, a separate print whose axle drops into notched bearing blocks.
    Four pieces: walls, upper, roof, wheel."""
    return rustmodel.pieces("rustic_watermill")


watermill.open_view = (("roof",), ("roof", "upper"))


def granary():
    """Small clapboard grain store raised on four mushroom staddle stones on a packed-earth pad.
    Two oak bearers rest on the stone caps and carry the floor. A ladder climbs to the single door
    in the front wall (leaf swung open). Inside: a planked grain bin heaped with grain and a row of
    tied sacks. Small vents under the eaves. Two pieces: the body (pad, staddles, granary) and the
    removable 50-degree shingle roof, which carries a ridge finial at each end.
    Detail pass (#2785): a giant hamster with full cheeks is stuck in the door, the farmer pulls at its
    paw; the cat sleeps on its rump inside, two mice eat the spilled grain."""
    return rustmodel.pieces("rustic_granary")


def windmill():
    """Tower windmill: a tapered fieldstone tower in two pieces (ground floor with the door, and the
    millstone floor that lifts off it), a boat-shaped cap that turns on the curb with a fantail at
    its back, and four lattice sails on a hub that slides onto the cap's peg. Detail pass: a sack hoist
    (beam under a hood, pulley block, rope and a hauled sack) on the east side of the millstone floor,
    and a carved date stone over the door (resin only)."""
    return rustmodel.pieces("rustic_windmill")


RUSTIC = {
    "rustic_farmhouse": ("Farmhouse", (3, 2), farmhouse),
    "rustic_barn": ("Timber Barn", (3, 3), barn),
    "rustic_watermill": ("Watermill", (3, 2), watermill),
    "rustic_granary": ("Granary", (2, 2), granary),
    "rustic_windmill": ("Windmill", (2, 2), windmill),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/rustic.py",
#  "items": [
#   {"id": "village:rustic_barn", "name": "Timber Barn", "kind": "building", "grid_w": 3, "grid_h": 3, "function": "barn",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}},
#   {"id": "village:rustic_farmhouse", "name": "Farmhouse", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "farmhouse",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}},
#   {"id": "village:rustic_granary", "name": "Granary", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "granary",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}},
#   {"id": "village:rustic_watermill", "name": "Watermill", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "watermill",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}},
#   {"id": "village:rustic_windmill", "name": "Windmill", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "windmill",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}}
#  ]}
# ///
