"""Satyr, Medium, 25 mm base: a goat-legged fey reveller caught mid-dance on a forest floor, its left
hoof up on a mossy tree stump, playing a set of panpipes held to its lips in both hands.

Body: a lean, bare human torso (pectorals, collarbones, a shallow abdomen with a navel, deltoids,
shoulder blades) leaning back a little and turned to its left, on goat legs: heavy furred haunches, a
forward knee, a slim shank back to a high hock, a long cannon bone, a fetlock with two dewclaws behind
it, a short pastern and a cloven hoof (two toes with a cleft between them, a coronet band). The fur is
shaggy goat hair in overlapping locks lying downward (`bugbear.StrandFur`), longest over the haunches,
shorter down the shank, with a ragged fringe of hanging tufts round the waist where the hair meets the
skin and feathering over each fetlock. A short goat tail flicks up behind.

Head: tilted back a little into the tune, cheeks full; a human face (brow, straight nose, eyes, lips on
the pipes) under a mop of curls, a pointed goatee, goat ears standing out sideways with hollowed
fronts, and two goat horns rising from the forehead and sweeping up and back, ridged with growth rings
and curving a little outward at the tips. An ivy wreath sits in the curls between the horns.

Gear: panpipes (seven reed tubes stepping down in length, a growth node on each, bound by two cord bands)
held at the lower lip, the hands cupping either end of the row; a leather baldric from the right
shoulder to the left hip carrying a shortsword in its scabbard behind the left hip; a cord belt over the
waist fringe with a wineskin (stoppered neck, a tie) at the right hip.

Base: forest earth; a sawn tree stump (bark ridges, growth rings on the top, two roots running into the
ground, a moss cushion) under the raised hoof, a cluster of three toadstools, a fallen oak leaf, an
acorn and pebbles. Engraved HP 31 (SRD 5.1 Satyr).

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""

from detailkit import rustmodel

META = {"name": "Satyr", "diam": 25.0, "size": "M", "height": 30.0, "color": (150, 120, 96)}
TAGS = {"category": "monster", "race": "satyr", "creature_type": "fey", "role": "reveller",
        "weapons": ["shortsword"], "gear": ["panpipes", "baldric", "scabbard", "wineskin", "ivy wreath",
                                             "tree stump", "toadstools", "acorn"],
        "armor": "none", "features": ["horns", "goat legs", "hooves", "fur", "tail", "goatee", "curly hair",
                                      "pointed ears", "musical instrument"],
        "pose": "dancing, playing panpipes"}
INFO = {}


def build():
    return rustmodel.build("satyr", INFO)  # dnd-models/src/models/satyr.rs


def measure_height(m):
    """Top of the horns or head above the base top."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/satyr.py",
#  "items": [
#   {"id": "detail:satyr", "name": "Satyr", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 30.0, "hp": 31, "armor_class": 14, "challenge": 0.5, "stat_block": "Satyr (SRD 5.1)", "engraved": "HP 31",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "damage": ["bludgeoning", "piercing"],
#     "environment": ["feywild", "forest", "hills", "jungle"],
#     "features": ["curly hair", "fur", "goat legs", "goatee", "hooves", "horns", "musical instrument", "pointed ears", "tail"],
#     "gear": ["acorn", "baldric", "ivy wreath", "panpipes", "scabbard", "toadstools", "tree stump", "wineskin"],
#     "origin": ["greek", "roman"],
#     "pose": ["dancing, playing panpipes"],
#     "race": ["satyr"],
#     "role": ["reveller"],
#     "weapons": ["shortsword"]}}
#  ]}
# ///
