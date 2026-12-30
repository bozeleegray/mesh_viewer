"""Arctic Village (#188): three outlying pieces on snow and ice plates, built on the shared kit
(dnd-models/src/kits/arctic_*.rs).

  arctic_storehouse     Half-Buried Storehouse (#206, 2x2): the tile is a raised block of frozen ground
                        with the store room dug into it. An earth berm with turf courses, stones and
                        snow patches rises from the ground to the eaves round the room; a stake-lined
                        trench cuts through the front of the berm with three steps down to a landing
                        and a 31 mm door under a log lintel with blunt icicles. Inside: a plank floor,
                        corner posts, a plank door leaf standing open, a corbelled shelf with pots,
                        barrels, sacks, hide bundles and a crate. The low sod roof (sod strips,
                        tussocks, eave retaining logs, snow patches and a ridge drift) lifts off a
                        locating lip. Pieces: base, roof.
  arctic_cairn_shrine   Cairn Shrine (#207, 2x2): a snow plate with a ring of seven snow-capped standing
                        stones open to the front, a stacked-stone figure cairn (legs, hip slab, torso,
                        arm slab and head) at the centre back, two small stacked cairns, and a flat
                        offering stone carrying a fish, a pot and a stone lamp. A snowy owl on the arm of
                        the figure looks for three lemmings: one poses as a stone figure on a cairn, one
                        plays dead beside the fish, one hides in the pot. One piece (solid scenery).
  arctic_jetty          Frozen Harbor Jetty (#208, 3x1): an ice plate with cracks, snow patches and heave
                        collars round the piles; a plank jetty on two rows of log piles (cross braced,
                        stringers under the deck) runs to the -X edge and ends at a log crib carrying a
                        plank fishing shack (30.2 mm door with a rolled hide curtain, window, hung fish,
                        a fishing hole through the floor, a stool, a net pile and a basket). A punt lies
                        frozen into the ice in front among ice chunks; a ladder, a bollard and a rope
                        coil on the deck. The snow-covered shingle roof lifts off. Pieces: base, roof.
  arctic_jetty_segment  Jetty Segment (#208, 1x1): a modular jetty extension (ice plate, two pile pairs,
                        braces, stringers and deck). The deck runs to 0.15 mm short of both short edges
                        and the piles stand on the same 12.7 mm pitch offset a quarter square as on
                        arctic_jetty, so segments butt onto the jetty's -X end and onto each other. One piece.

Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def storehouse():
    return rustmodel.pieces("arctic_storehouse")


def cairn_shrine():
    return rustmodel.pieces("arctic_cairn_shrine")


def jetty():
    return rustmodel.pieces("arctic_jetty")


def jetty_segment():
    return rustmodel.pieces("arctic_jetty_segment")


ARCTIC_OUTER = {
    "arctic_storehouse": ("Half-Buried Storehouse", (2, 2), storehouse),
    "arctic_cairn_shrine": ("Cairn Shrine", (2, 2), cairn_shrine),
    "arctic_jetty": ("Frozen Harbor Jetty", (3, 1), jetty),
    "arctic_jetty_segment": ("Jetty Segment", (1, 1), jetty_segment),
}

storehouse.open_view = (("roof",),)
jetty.open_view = (("roof",),)


# /// mesh_viewer
# {"path": "dnd-minis/src/village/arctic_outer.py",
#  "items": [
#   {"id": "village:arctic_cairn_shrine", "name": "Cairn Shrine", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "cairn_shrine",
#    "tags": {
#     "environment": ["arctic", "temple"],
#     "set": ["arctic"]}},
#   {"id": "village:arctic_jetty", "name": "Frozen Harbor Jetty", "kind": "building", "grid_w": 3, "grid_h": 1, "function": "jetty",
#    "tags": {
#     "environment": ["arctic"],
#     "set": ["arctic"]}},
#   {"id": "village:arctic_jetty_segment", "name": "Jetty Segment", "kind": "building", "grid_w": 1, "grid_h": 1, "function": "jetty_segment",
#    "tags": {
#     "environment": ["arctic"],
#     "set": ["arctic"]}},
#   {"id": "village:arctic_storehouse", "name": "Half-Buried Storehouse", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "storehouse",
#    "tags": {
#     "environment": ["arctic"],
#     "set": ["arctic"]}}
#  ]}
# ///
