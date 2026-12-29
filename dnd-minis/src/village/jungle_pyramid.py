"""Jungle Temple City (#120), batch 1: Step Pyramid (#121), Sun Altar Platform (#122), Star Observatory (#123).

Lift-off joints: the lower piece carries a kerb whose outer face slopes in at 45 degrees; the upper piece has a
matching hollow that keeps narrowing at 45 degrees, so it centers itself and prints upright without supports.
Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def step_pyramid():
    """Step Pyramid (#121), 3x3. Pieces: base (two steps round the burial chamber), upper (two steps), sanctum."""
    return rustmodel.pieces("jungle_step_pyramid")


step_pyramid.open_view = (("sanctum",), ("upper", "sanctum"))


def sun_altar():
    """Sun Altar Platform (#122), 2x2. One piece: two steps, stairs front and back, sun disk altar, four braziers.
    Detail pass (#2452): an eclipse that will take all day. A sloth hugs the sun disk and covers its face, its head turned
    round, smiling. The high priest lies before the altar in terror, his feather crown on the floor. A novice lures the
    sloth with a leafy branch; it chews the end and stays. A toucan helps itself from the offering bowl on the right."""
    return rustmodel.pieces("jungle_sun_altar")


def observatory():
    """Star Observatory (#123), 2x2. Pieces: base (platform, tower, spiral stair), dome."""
    return rustmodel.pieces("jungle_observatory")


observatory.open_view = (("dome",),)


JUNGLE_PYRAMID = {
    "jungle_step_pyramid": ("Step Pyramid", (3, 3), step_pyramid),
    "jungle_sun_altar": ("Sun Altar Platform", (2, 2), sun_altar),
    "jungle_observatory": ("Star Observatory", (2, 2), observatory),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/jungle_pyramid.py",
#  "items": [
#   {"id": "village:jungle_observatory", "name": "Star Observatory", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "observatory",
#    "tags": {
#     "environment": ["jungle", "urban"],
#     "set": ["jungle"]}},
#   {"id": "village:jungle_step_pyramid", "name": "Step Pyramid", "kind": "building", "grid_w": 3, "grid_h": 3, "function": "step_pyramid",
#    "tags": {
#     "environment": ["jungle", "urban"],
#     "set": ["jungle"]}},
#   {"id": "village:jungle_sun_altar", "name": "Sun Altar Platform", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "sun_altar",
#    "tags": {
#     "environment": ["jungle", "urban"],
#     "set": ["jungle"]}}
#  ]}
# ///
