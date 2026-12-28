"""Goblin Archer (#52), Small, 25 mm base: a lean, wiry goblin skirmisher at full draw, standing side-on to
the target with its left shoulder leading. The bow arm is extended almost straight from the shoulder with
the elbow rotated down and out; the drawing hand hooks the string with three fingers (index above the
arrow, two below) and anchors under the corner of the mouth, the draw forearm in line with the arrow and
the elbow raised behind the head. The feet are planted across the line of the shot, knees flexed by IK,
the pelvis shifted over the forward (left) foot and the trunk pitched a little into the shot, the head
turned to look down the shaft.

Body and head are the lean goblin of the Goblin (scimitar) (`goblin_scimitar.py`): a sloping-browed face
with deep-set lidded eyes, a long hooked nose, an underbite with uneven fangs, wrinkles and warts; long
swept-back ears with helix, antihelix, concha and notches (the right ear torn); ribs under taut skin with
a costal arch and sternal furrow, clavicles, scapulae and vertebra knobs; stringy deltoids, thin biceps and
triceps, knobbly elbows, forearm tendons and bony wrists; quadriceps, hamstrings, knobbly knees, tibial
crest and lean calves; long-toed feet with knuckles and hooked nails; knuckled three-segment fingers.

Gear: a cloth cowl, its hood thrown back and bunched on the nape, the collar over the shoulders draped in
radial folds with a ragged hem, so the bare head and ears stay free; a belted cloth kilt hanging in folds to mid-thigh with a torn hem and a hide
flap behind; a leather bracer laced on the bow forearm; cloth wraps spiralling round the shins and the
draw forearm. Bow: a self bow with a thick, wrapped riser, flat limbs tapering toward static recurved
tips with horn nocks, bent back at full draw, and a string from both tips to the drawing fingers. A
nocked arrow: straight shaft with a nock swelling, three swept vanes with thread bindings, an iron leaf
head on a socket. Back quiver: a stitched leather tube with a rolled, stiffened mouth behind the right
shoulder, leather grain, strap rings and a stiffening band, a capped bottom, a sling strap over the left shoulder and across the chest, and six fletched
arrows of uneven height. Earth base.

FDM: no pupils, wrinkles, scapha grooves, small ear notches, costal arch, sternal furrow or quiver stitching;
three fingers per hand; vanes, arrowhead, bow limbs and string at least 1.0 mm; the cloth wraps become a
rounded 1 mm cord half sunk into the limb instead of flat strips.

Conventions: millimetres, Z up, the archer aims along -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Goblin Archer", "diam": 25.0, "size": "S", "height": 19.0, "color": (118, 130, 92)}
TAGS = {"category": "monster", "race": "goblin", "creature_type": "humanoid", "role": "archer", "weapons": ["bow"],
        "gear": ["quiver", "arrows", "bracer"], "armor": "none", "features": ["cowl", "pointed ears", "fangs",
        "warts"], "pose": "aiming"}
INFO = {}


def build():
    return rustmodel.build("goblin_archer", INFO)  # dnd-models/src/models/goblin_archer.rs


def measure_height(m):
    """Crown of the head (under the hood; ears excluded) above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/goblin_archer.py",
#  "items": [
#   {"id": "detail:goblin_archer", "name": "Goblin Archer", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 19.0, "preview": "dnd-minis/previews/detail/goblin_archer.jpg", "hp": 7, "armor_class": 15, "challenge": 0.25, "stat_block": "Goblin (SRD 5.1)", "engraved": "HP 7 (Goblin)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["arctic", "caves", "desert", "feywild", "forest", "grassland", "hills", "jungle", "mountain", "ruins", "sewer", "swamp", "underdark", "urban"],
#     "features": ["cowl", "fangs", "pointed ears", "warts"],
#     "gear": ["arrows", "bracer", "quiver"],
#     "origin": ["britannic", "irish", "scottish"],
#     "pose": ["aiming"],
#     "race": ["goblin"],
#     "role": ["archer"],
#     "weapons": ["bow"]}}
#  ]}
# ///
