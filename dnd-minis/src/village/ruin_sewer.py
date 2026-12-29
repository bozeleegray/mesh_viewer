"""Fallen City and Sewers (#211), batch 6: the brick sewer layer. Sewer tiles, straight and corner (#225), junction
tiles, tee, cross and dead end (#226), the Cistern Hall (#227) and the Undercity Black Market (#228). Shared parts: kits::ruin (dnd-models).

All tiles are 2x2 squares (50.8 x 50.8 mm) and share one cross-section: flagged walkways at WALK (8 mm) with a stone
kerb on both sides of an open channel CW (12.6 mm) wide, bed at BED (3 mm), water about 1.8 mm deep. The channel is
centred, so the two walkways are 16.7 mm wide each (33.4 mm together); a 25 mm base stands on one with its middle well
inside the kerb, or straddles the channel. Heights and dog-bone sockets are constants of kits::ruin
(SEWER_WALK, SEWER_BED, SEWER_CLIP); two clips lock each joint. Every side without an exit is a brick wall in ONE bond
(course and brick length divide the tile), so the courses run on from tile to tile. The tops are open and broken.

`ruin_sewer_straight` - tile (exits +X, -X): ribs with vault springers, an iron ladder, a breach; and one clip.
`ruin_sewer_corner`   - tile (exits +X, +Y): a drain pipe and a squatter's camp on the wide outer walkway.
`ruin_sewer_tee`      - tile (exits +X, -X, +Y): iron grate over the branch channel, barred culvert in the wall.
`ruin_sewer_cross`    - tile (four exits): plank crossing, corner piers, one of them fallen, rats.
`ruin_sewer_end`      - tile (exit +X): a pipe outfall pours into the head of the channel; washed-up debris.
`ruin_sewer_cistern`  - 3x3 squares, two prints:
    base   - pool with three pillars and the stump of a fourth, vault springers and two whole arches; raised walkways round it at WALK; two
             openings with the tile cross-section, each centred on a grid line 12.7 mm off the middle, so that a 2x2
             tile butts on it in register with the grid: left side toward the back, right side toward the front.
    sluice - gate boards, threaded stem and hand wheel; stands in the grooves of the sluice frame and lifts out.
`ruin_smugglers_den`  - 3x2 squares, two prints:
    base   - hall with the tile cross-section and sockets on its open left side; the channel is dammed and dry. Two
             stalls, a fence's counter, a hidden door of brickwork ajar in the back wall, two hammocks, lanterns and
             a ladder in the corner shaft.
    street - paved corner of the street above with the manhole; lies on two walls and a pier and lifts off.

Frame: front = -Y, z up. Units mm."""
from detailkit import rustmodel


def straight():
    return rustmodel.pieces("ruin_sewer_straight")


def corner():
    return rustmodel.pieces("ruin_sewer_corner")


def tee():
    return rustmodel.pieces("ruin_sewer_tee")


def cross():
    return rustmodel.pieces("ruin_sewer_cross")


def dead_end():
    return rustmodel.pieces("ruin_sewer_end")


def cistern():
    return rustmodel.pieces("ruin_sewer_cistern")


def smugglers_den():
    return rustmodel.pieces("ruin_smugglers_den")


straight.open_view = ((),)
corner.open_view = ((),)
tee.open_view = ((),)
cross.open_view = ((),)
dead_end.open_view = ((),)
cistern.open_view = ((), ("sluice",))
smugglers_den.open_view = ((), ("street",))


RUIN_SEWER = {
    "ruin_sewer_straight": ("Sewer Tile: Straight", (2, 2), straight),
    "ruin_sewer_corner": ("Sewer Tile: Corner", (2, 2), corner),
    "ruin_sewer_tee": ("Sewer Tile: T-Junction", (2, 2), tee),
    "ruin_sewer_cross": ("Sewer Tile: Cross", (2, 2), cross),
    "ruin_sewer_end": ("Sewer Tile: Dead End", (2, 2), dead_end),
    "ruin_sewer_cistern": ("Sewer Cistern Hall", (3, 3), cistern),
    "ruin_smugglers_den": ("Undercity Black Market", (3, 2), smugglers_den),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/ruin_sewer.py",
#  "items": [
#   {"id": "village:ruin_sewer_cistern", "name": "Sewer Cistern Hall", "kind": "building", "grid_w": 3, "grid_h": 3, "function": "cistern",
#    "tags": {
#     "environment": ["ruins", "sewer"],
#     "set": ["ruins"]}},
#   {"id": "village:ruin_sewer_corner", "name": "Sewer Tile: Corner", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "corner",
#    "tags": {
#     "environment": ["ruins", "sewer"],
#     "set": ["ruins"]}},
#   {"id": "village:ruin_sewer_cross", "name": "Sewer Tile: Cross", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "cross",
#    "tags": {
#     "environment": ["ruins", "sewer"],
#     "set": ["ruins"]}},
#   {"id": "village:ruin_sewer_end", "name": "Sewer Tile: Dead End", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "dead_end",
#    "tags": {
#     "environment": ["ruins", "sewer"],
#     "set": ["ruins"]}},
#   {"id": "village:ruin_sewer_straight", "name": "Sewer Tile: Straight", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "straight",
#    "tags": {
#     "environment": ["ruins", "sewer"],
#     "set": ["ruins"]}},
#   {"id": "village:ruin_sewer_tee", "name": "Sewer Tile: T-Junction", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "tee",
#    "tags": {
#     "environment": ["ruins", "sewer"],
#     "set": ["ruins"]}},
#   {"id": "village:ruin_smugglers_den", "name": "Undercity Black Market", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "smugglers_den",
#    "tags": {
#     "environment": ["ruins", "sewer"],
#     "set": ["ruins"]}}
#  ]}
# ///
