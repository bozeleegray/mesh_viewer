"""Jungle Temple City (#120), batch 2: Ball Court (#124), Ruler's Palace (#125), Trophy Skull Rack (#126).

Built on the set kit (jungle_kit.py). The palace roof locates like the batch 1 pieces: the walls carry a kerb whose
outer face slopes in at 45 degrees, and the roof's corbel vault keeps narrowing at 45 degrees above it, so the roof
centers itself and prints upright without supports. Units mm, Z up, front = -Y."""
from detailkit import rustmodel


# ------------------------------------------------------------------ carved and built details
def ball_court():
    """Ball Court (#124), 3x2, one piece. Alley along X between two bench-and-slope walls; spectator steps at +X.
    The ball was an armadillo: it is stuck in the back ring, one monkey pulls, one pushes, and the spare ball leaves."""
    return rustmodel.pieces("jungle_ball_court")


ball_court.open_view = ((),)                                         # high views down into the alley (markers, steps)
ball_court.open_el = 62.0


def palace():
    """Ruler's Palace (#125), 3x2. Pieces: base (platform, three rooms, throne), roof (vault, frieze, roof comb)."""
    return rustmodel.pieces("jungle_palace")


palace.open_view = (("roof",),)


def skull_rack():
    """Trophy Skull Rack (#126), 2x1, one piece (solid scenery): skull-frieze platform, timber rack, two standards.
    Detail pass (#2446): a tomb robber hides in the place of a skull, his chin on the middle pole, teeth bared like his
    neighbours; one hand is on the pole, the other on his sack. A coati in front holds up the skull he took out and compares
    the two. A king vulture on the top beam looks down at him. Coins lead from the stair to the sack."""
    return rustmodel.pieces("jungle_skull_rack")


JUNGLE_CEREMONIAL = {
    "jungle_ball_court": ("Ball Court", (3, 2), ball_court),
    "jungle_palace": ("Ruler's Palace", (3, 2), palace),
    "jungle_skull_rack": ("Trophy Skull Rack", (2, 1), skull_rack),
}

# /// mesh_viewer
# {"path": "dnd-minis/src/village/jungle_ceremonial.py",
#  "items": [
#   {"id": "village:jungle_ball_court", "name": "Ball Court", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "ball_court",
#    "tags": {
#     "environment": ["jungle", "urban"],
#     "set": ["jungle"]}},
#   {"id": "village:jungle_palace", "name": "Ruler's Palace", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "palace",
#    "tags": {
#     "environment": ["jungle", "urban"],
#     "set": ["jungle"]}},
#   {"id": "village:jungle_skull_rack", "name": "Trophy Skull Rack", "kind": "building", "grid_w": 2, "grid_h": 1, "function": "skull_rack",
#    "tags": {
#     "environment": ["jungle", "urban"],
#     "set": ["jungle"]}}
#  ]}
# ///
