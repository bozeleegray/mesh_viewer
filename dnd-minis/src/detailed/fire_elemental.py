"""Fire Elemental (new monster, #661), Large, 50 mm base. A towering figure of living flame: the lower
body is a twisting column of fire that flares out over the ground into a ring of licking flames,
narrows at the waist and swells into a broad chest and shoulders. Flame streaks run up the whole
body in twisting tongues. The head is a skull-like mask of fire with hollow ember eyes, a gaping
mouth and a mane of long flame tongues streaming back and up. The right arm is raised, cradling a
fireball in an open, clawed hand of flame; the left arm swings forward and out, its fingers
trailing off into tongues of fire. Flames peel off the shoulders and the back. Base: cracked,
scorched flagstone with glowing embers. Engraved HP 102 (SRD 5.1 Fire Elemental).

Detail pass: the arms, shoulders and chest are broken up with ridged, upward-stretched flame noise
(faded out over the face) and more flame sheets (round the neck and thickly along the arms), so they
read as licking flame instead of smooth anatomy; the mane has four rows layered in depth and swept
hard back, the nape row running down into the back flames; a large burning patch of embers with
flames licking up off it where the log has caught; noise-cut flecks are dropped from the mesh."""
from detailkit.bases import base_dims
from detailkit import rustmodel

META = {"name": "Fire Elemental", "diam": 50.0, "size": "L", "height": 45.0, "color": (196, 146, 108)}
TAGS = {"category": "monster", "race": "fire elemental", "creature_type": "elemental", "role": "brute",
        "weapons": ["fireball"], "gear": [], "armor": "none",
        "features": ["flame body", "flame hair", "ember eyes", "no legs"], "pose": "casting"}


def build():
    return rustmodel.build("fire_elemental")  # dnd-models/src/models/fire_elemental.rs


def measure_height(m):
    return float(m.bounding_box()[5] - base_dims(META["diam"])[1])


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/fire_elemental.py",
#  "items": [
#   {"id": "detail:fire_elemental", "name": "Fire Elemental", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 45.0, "preview": "dnd-minis/previews/detail/fire_elemental.jpg", "hp": 102, "armor_class": 13, "challenge": 5.0, "stat_block": "Fire Elemental (SRD 5.1)", "engraved": "HP 102",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "damage": ["fire"],
#     "environment": ["laboratory", "plane-of-fire"],
#     "features": ["ember eyes", "flame body", "flame hair", "no legs"],
#     "immunity": ["fire", "poison"],
#     "pose": ["casting"],
#     "race": ["fire elemental"],
#     "resistance": ["bludgeoning", "piercing", "slashing"],
#     "role": ["brute"],
#     "weapons": ["fireball"]}}
#  ]}
# ///
