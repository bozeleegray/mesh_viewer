"""Blue Man of the Minch, Medium, 25 mm base: one of the blue men of the Minch (the storm kelpies) of Scottish
folklore, the blue-skinned, grey-bearded sea men of the strait between Lewis and the Shiant Isles in the Outer
Hebrides, who swim out to passing boats, call up storms and sink them, unless the skipper can answer the two
lines of verse their chief shouts to him with two of his own. Here one heaves up out of a swell to the waist,
seizing the bow of a foundering boat with one hand and calling down the storm with the other.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `head_ops`), broad and muscular, waist-deep
in the sea, leaning out toward the boat on his left.
- Head: a heavy brow over deep-set eyes, a broad nose, high cheekbones and the mouth open to shout his verse;
  long wet hair plastered back over his skull and down his back, a long grey beard hanging in wet, pointed
  clumps over his chest, a drooping moustache.
- Right arm thrown up over his head, the hand open with the fingers spread, a twist of water spiralling up the
  forearm as the storm answers.
- Left hand clamped over the gunwale of a clinker-built boat whose bow rears out of the water beside him,
  stern already under, with strakes, a thwart and a stem post.
- Kelp: ribbons of wrack slung over his left shoulder and across his back.
- The water heaves up round him in a swell, with a ring of foam at his waist.

Base (rocky, under the sea): a choppy sea surface covering the whole base, a breaking wave crest across the
back with a foam lip, the boat's lost oar and a floating herring barrel.

FDM: thicker hull, oar loom, beard and hair clumps, kelp and water twist; no clinker steps on the hull.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Blue Man of the Minch", "diam": 25.0, "size": "M", "height": 23.0, "color": (78, 112, 160)}
TAGS = {"category": "monster", "race": "blue man of the minch", "creature_type": "fey", "role": "storm caller",
        "weapons": ["none"], "gear": ["kelp"], "armor": "none",
        "features": ["blue skin", "grey beard", "long wet hair", "waist-deep in the sea", "sinking boat",
                     "breaking wave", "water spiral", "oar", "barrel"],
        "pose": "rising waist-deep from a swell, one hand on a sinking boat's gunwale, the other raised to call the storm"}
INFO = {}


def build():
    return rustmodel.build("blue_men_of_the_minch", INFO)  # dnd-models/src/models/blue_men_of_the_minch.rs


def measure_height(m):
    """Top of the raised hand above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/blue_men_of_the_minch.py",
#  "items": [
#   {"id": "detail:blue_men_of_the_minch", "name": "Blue Man of the Minch", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 23.0, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["coast", "water"],
#     "features": ["barrel", "blue skin", "breaking wave", "grey beard", "long wet hair", "oar", "sinking boat", "waist-deep in the sea", "water spiral"],
#     "gear": ["kelp"],
#     "origin": ["scottish"],
#     "pose": ["rising waist-deep from a swell, one hand on a sinking boat's gunwale, the other raised to call the storm"],
#     "race": ["blue man of the minch"],
#     "role": ["storm caller"]}}
#  ]}
# ///
