"""Hobgoblin, Medium, 25 mm base: a disciplined legion soldier holding the line, a curved tower shield
braced forward on the left arm and a longsword levelled past its right edge, point up and out, ready to
thrust over the shield wall.

Pose: a firm stance with the left foot forward, the weight settled on the rear (right) leg in a slight
contrapposto (the right hip raised, the shoulders tilted against it), the torso squared behind the
shield and turned a little to its right so the sword arm is drawn back. The right hand grips the
longsword low at the hip, the blade angled forward and up past the shield. The head is up and level,
glaring over the shield rim.

Body (realism pass, on the bandit realism kit): modelled muscle groups instead of tubes (three-headed
deltoids, biceps, triceps, olecranon, forearm mass to a flat wrist; quadriceps, kneecaps, calves and
slim ankles), trapezius slopes and neck cords; knuckled three-segment fingers wrapped round the sword
grip with the thumb over the index finger; cut leather boots with heel block, tapered toe and welt.

Head: a broad hobgoblin face: a heavy, bossed brow ridge with a glabella notch and frown furrows over
deep-set glaring eyes with heavy angled upper lids, temples, high hard cheekbones over hollow cheeks, a
broad flat nose with a low bridge and flared nostril wings, deep nasolabial folds, a wide scowling mouth
with two separate lips, a strong square jaw with a defined mandible line, and two tusk-like lower
canines rising over the upper lip; pointed, swept-back ears with hollowed bowls and a notch.
Helm: a bowl helm with a narrow all-round brim jutting further over the brow with a rolled edge, a swept
crest plate, a ring of rivets round the bowl, curved cheek plates following the cheek and jaw on hinges
(cut back to clear the eyes) and a neck guard of three flared lames behind.

Armour: a lamellar cuirass of small, tall plates laced in horizontal rows (each row overlapping the one
below, staggered half a plate, a raised lace running along every row), the plate widths following the
body's girth row by row. Below the belt a tasset skirt of eight separate curved lamellar lames, each
hung from the waist in two runs (out over the hip, then down to the hem) fitted to clear the hips and
legs beneath, so the skirt flares from the waist and the lames over the forward thigh swing out further;
a front flap with bound edges, the legion sigil and a weighted hem. Riveted pauldrons with two lames, a
belt with a square buckle and a pouch, laced vambraces, shaped greaves over the shins with a centre
ridge, knee cops and straps behind, and cloth wraps round the calves above the boots.

Shield: a tall, curved rectangular shield (a cylinder segment) with an iron rim wrapping its edge, two
riveted iron bands, plank seams, a domed boss with a knob on a riveted flange and the legion sigil
raised round it (a ring with eight fang-shaped rays); a hacked notch in the upper rim.

Base (rocky, a battlefield): the legion's war standard planted behind the soldier (a pole with an iron
ferrule, binding rings and a leather-wrapped hand grip, a crossbar with capped ends, a spear-head
finial on a socket, a banner hanging in soft vertical folds that deepen toward a swallowtail hem and
belly back in the wind, the sigil raised on it, tassel cords at both ends), a few loose stones and a
spent arrow.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""

from detailkit import rustmodel

META = {"name": "Hobgoblin", "diam": 25.0, "size": "M", "height": 34.0, "color": (150, 120, 100)}
TAGS = {"category": "monster", "race": "hobgoblin", "creature_type": "humanoid", "role": "soldier",
        "weapons": ["longsword"], "gear": ["tower shield", "war banner", "belt", "pouch"], "armor": "mixed",
        "features": ["helm", "tusks", "lamellar", "greaves", "vambraces", "pauldron", "boots"],
        "pose": "wide stance"}
INFO = {}


def build():
    return rustmodel.build("hobgoblin", INFO)  # dnd-models/src/models/hobgoblin.rs


def measure_height(m):
    """Crown of the skull above the base top (the helm crest, sword and standard rise above it)."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hobgoblin.py",
#  "items": [
#   {"id": "detail:hobgoblin", "name": "Hobgoblin", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 34.0, "hp": 11, "armor_class": 18, "challenge": 0.5, "stat_block": "Hobgoblin (SRD 5.1)", "engraved": "HP 11",
#    "tags": {
#     "armor": ["mixed"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["caves", "desert", "forest", "grassland", "hills", "mountain", "underdark"],
#     "features": ["boots", "greaves", "helm", "lamellar", "pauldron", "tusks", "vambraces"],
#     "gear": ["belt", "pouch", "tower shield", "war banner"],
#     "origin": ["britannic", "scottish"],
#     "pose": ["wide stance"],
#     "race": ["hobgoblin"],
#     "role": ["soldier"],
#     "weapons": ["longsword"]}}
#  ]}
# ///
