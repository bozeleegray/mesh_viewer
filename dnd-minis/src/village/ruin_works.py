"""Fallen City and Sewers (#211), batch 4: public works. Broken Aqueduct (#219), Collapsed Bridge (#220) Ruined City
Wall (#222) and Breached City Gate (#221). Shared parts: kits::ruin (dnd-models).

Every module is one square (25.4 mm) deep, runs along X and butts on the next one at the grid line. The outer courses
are dressed ashlar over a rubble core; where a module is broken, `broken` takes the facings and the core back course by
course by different amounts, so the core shows behind a stepped edge.

Wall joint (city wall and bridge; WALK_Z, WALL_B, JOINT_Y): the walk is 38 mm up, the wall body runs from y = -11.2 to
11.2 with the parapet on the outer side (-Y), and each end has one half dog-bone socket (vkit_join defaults) in the walk
at y = 1. The clip is `ruin_wall_segments_clip`. The bridge deck has the same height and joint, so a bridge continues a wall walk.
Aqueduct joint: two half sockets per end in the channel kerbs at y = +-RIM_Y, with the sewer clip (kits::ruin::SEWER_CLIP).

`ruin_aqueduct`                - 3x1: two arches 30 mm wide and 38 mm high under a water channel; and one clip.
                                 An ogre bathes in the channel, a goblin cooks with the water downstream.
`ruin_aqueduct_broken`         - 3x1: one arch stands; the second is a springer over its own rubble, and the channel spills.
`ruin_collapsed_bridge`        - 3x1: two abutments with the broken ends of an arch, one square apart, over a stream with the
                                 fallen stones; `planks` lifts off.
`ruin_wall_segments`           - 2x1 straight run; and one clip.
`ruin_wall_segments_corner`    - 1x1 corner, joints at +X and +Y, parapet on -X and -Y.
`ruin_wall_segments_breach`    - 2x1 run breached down to a rubble saddle with a level standing spot.
`ruin_city_gate`               - 3x2 gatehouse: the wall and its joints lie in the back row of squares (y = 12.7), the towers
                                 in the front row. One tower stands, the other is a rubble ramp to the walk.

A 25 mm base is as wide as a square, so it stands on the aqueduct with its rim on both kerbs, over the channel (on `ruin_aqueduct`
only between the club and the bucket), and on a walk or deck it stands against the parapet and overhangs the open side by
up to 7 mm.

Frame: front = -Y (the outer side of a wall), z up. Units mm."""
from detailkit import rustmodel


def wall_straight():
    return rustmodel.pieces("ruin_wall_segments")


def wall_corner():
    """Outer corner of the wall: the front run turns to the left run; joints at +X and +Y."""
    return rustmodel.pieces("ruin_wall_segments_corner")


def wall_breach():
    return rustmodel.pieces("ruin_wall_segments_breach")


def aqueduct():
    return rustmodel.pieces("ruin_aqueduct")


def aqueduct_broken():
    return rustmodel.pieces("ruin_aqueduct_broken")


def bridge():
    return rustmodel.pieces("ruin_collapsed_bridge")


def city_gate():
    return rustmodel.pieces("ruin_city_gate")


wall_straight.open_view = ((),)
wall_corner.open_view = ((),)
wall_breach.open_view = ((),)
aqueduct.open_view = ((),)
aqueduct_broken.open_view = ((),)
bridge.open_view = ((), ("planks",))
city_gate.open_view = ((),)


RUIN_WORKS = {
    "ruin_aqueduct": ("Broken Aqueduct: Whole Segment", (3, 1), aqueduct),
    "ruin_aqueduct_broken": ("Broken Aqueduct: Broken Segment", (3, 1), aqueduct_broken),
    "ruin_city_gate": ("Breached City Gate", (3, 2), city_gate),
    "ruin_collapsed_bridge": ("Collapsed Bridge", (3, 1), bridge),
    "ruin_wall_segments": ("Ruined City Wall: Straight", (2, 1), wall_straight),
    "ruin_wall_segments_corner": ("Ruined City Wall: Corner", (1, 1), wall_corner),
    "ruin_wall_segments_breach": ("Ruined City Wall: Breach", (2, 1), wall_breach),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/ruin_works.py",
#  "items": [
#   {"id": "village:ruin_aqueduct", "name": "Broken Aqueduct: Whole Segment", "kind": "building", "grid_w": 3, "grid_h": 1, "function": "aqueduct",
#    "tags": {
#     "environment": ["ruins", "sewer"],
#     "set": ["ruins"]}},
#   {"id": "village:ruin_aqueduct_broken", "name": "Broken Aqueduct: Broken Segment", "kind": "building", "grid_w": 3, "grid_h": 1, "function": "aqueduct_broken",
#    "tags": {
#     "environment": ["ruins", "sewer"],
#     "set": ["ruins"]}},
#   {"id": "village:ruin_city_gate", "name": "Breached City Gate", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "city_gate",
#    "tags": {
#     "environment": ["ruins", "sewer"],
#     "set": ["ruins"]}},
#   {"id": "village:ruin_collapsed_bridge", "name": "Collapsed Bridge", "kind": "building", "grid_w": 3, "grid_h": 1, "function": "bridge",
#    "tags": {
#     "environment": ["ruins", "sewer"],
#     "set": ["ruins"]}},
#   {"id": "village:ruin_wall_segments", "name": "Ruined City Wall: Straight", "kind": "building", "grid_w": 2, "grid_h": 1, "function": "wall_straight",
#    "tags": {
#     "environment": ["ruins", "sewer"],
#     "set": ["ruins"]}},
#   {"id": "village:ruin_wall_segments_breach", "name": "Ruined City Wall: Breach", "kind": "building", "grid_w": 2, "grid_h": 1, "function": "wall_breach",
#    "tags": {
#     "environment": ["ruins", "sewer"],
#     "set": ["ruins"]}},
#   {"id": "village:ruin_wall_segments_corner", "name": "Ruined City Wall: Corner", "kind": "building", "grid_w": 1, "grid_h": 1, "function": "wall_corner",
#    "tags": {
#     "environment": ["ruins", "sewer"],
#     "set": ["ruins"]}}
#  ]}
# ///
