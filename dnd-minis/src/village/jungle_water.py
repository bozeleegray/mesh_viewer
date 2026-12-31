"""Jungle Temple City (#120), batch 5: Sacred Sinkhole (#133), Liana Bridge (#134), River Canoe Landing (#135).

A collapsed limestone sinkhole: a layered rim round a pool, a stair down the inner wall, roots hanging over the edge to
the water and a masonry offering platform. The rock is one SDF mesh; every wall stands on the plate. Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def sacred_pool():
    """Sacred Sinkhole (#133), 3x3, one piece. The god of the pool has come up: a giant axolotl with an offering bowl for a
    hat, that holds out its hand for more. The priest on the landing holds up one very small fish; two young ones look on."""
    return rustmodel.pieces("jungle_sacred_pool")


sacred_pool.open_view = ((),)                                         # high views down to the water
sacred_pool.open_el = 58.0


def rope_bridge():
    """Liana Bridge (#134), 3x1, one piece: a slat deck on twisted liana cables across a ravine between two carved
    abutments, each with a stone guardian head on an anchor post."""
    return rustmodel.pieces("jungle_rope_bridge")


rope_bridge.open_view = ((),)                                         # high views onto the deck and down into the ravine
rope_bridge.open_el = 50.0


def canoe_landing():
    """River Canoe Landing (#135), 3x1, one piece: a river along the left end, a muddy bank rising to the forest floor,
    a pole jetty with a dugout moored beside it, a second dugout hauled out on rollers, fish traps and two nets drying. A capuchin monkey runs a ferry in
    the dugout on dry land: a capybara is its passenger, another queues on the jetty with a mango for the fare, and one pup
    has noticed the canoe that floats."""
    return rustmodel.pieces("jungle_canoe_landing")


canoe_landing.open_view = ((),)
canoe_landing.open_el = 50.0


JUNGLE_WATER = {"jungle_sacred_pool": ("Sacred Sinkhole", (3, 3), sacred_pool),
                "jungle_rope_bridge": ("Liana Bridge", (3, 1), rope_bridge),
                "jungle_canoe_landing": ("River Canoe Landing", (3, 1), canoe_landing)}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/jungle_water.py",
#  "items": [
#   {"id": "village:jungle_canoe_landing", "name": "River Canoe Landing", "kind": "building", "grid_w": 3, "grid_h": 1, "function": "canoe_landing",
#    "tags": {
#     "environment": ["jungle", "urban"],
#     "set": ["jungle"]}},
#   {"id": "village:jungle_rope_bridge", "name": "Liana Bridge", "kind": "building", "grid_w": 3, "grid_h": 1, "function": "rope_bridge",
#    "tags": {
#     "environment": ["jungle", "urban"],
#     "set": ["jungle"]}},
#   {"id": "village:jungle_sacred_pool", "name": "Sacred Sinkhole", "kind": "building", "grid_w": 3, "grid_h": 3, "function": "sacred_pool",
#    "tags": {
#     "environment": ["jungle", "urban"],
#     "set": ["jungle"]}}
#  ]}
# ///
