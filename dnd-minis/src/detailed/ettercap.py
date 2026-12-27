"""Ettercap, Medium, 25 mm base: a hunched spider-thing in humanoid shape crouched beside its web in a
dark forest, spindly arms raised with hooked claws, its fanged mandibles spread wide, a fat bulbous
abdomen sagging behind, a victim cocooned in silk hanging from the web strands.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`), thin and hunched, with a narrow
waist into a fat abdomen: transverse bands, a dorsal folium of chevrons (resin) and shaggy hair (`bodyfur.LockFur`),
three jointed spinnerets at its tip. Limbs: spindly with knobbly joints, stiff hair lying along the forearms and
shins (resin), long hooked claws (`ghoul._hand`), splayed three-clawed feet. Head: a bulbous dome with eight eyes in
a spider's layout, two separate chelicerae (basal segments with tooth rows, curved fangs) and palps. Chitin: a
cellular plate displacement over the torso and head (`_plates`).

Base (earth): an orb web (frame threads, radii at even angles, a capture spiral, guy lines) strung between two
broken stumps with bark furrows, splintered tops and roots; a victim hanging from the hub in a cocoon with its
shape under crossing silk wraps; a bone.

Engraved HP 44 (SRD 5.1 Ettercap).

Conventions: millimetres, Z up, the ettercap faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Ettercap", "diam": 25.0, "size": "M", "height": 25.0, "color": (96, 90, 70)}
TAGS = {"category": "monster", "race": "ettercap", "creature_type": "monstrosity", "role": "ambusher",
        "weapons": ["claws", "bite", "web"], "gear": ["web", "cocoon"], "armor": "none",
        "features": ["mandibles", "eight eyes", "spider abdomen", "spines", "webs"], "pose": "crouched, claws raised"}
INFO = {}


def build():
    return rustmodel.build("ettercap", INFO)  # dnd-models/src/models/ettercap.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ettercap.py",
#  "items": [
#   {"id": "detail:ettercap", "name": "Ettercap", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/ettercap.jpg", "hp": 44, "armor_class": 13, "challenge": 2.0, "stat_block": "Ettercap (SRD 5.1)", "engraved": "HP 44",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing", "poison", "slashing"],
#     "environment": ["forest", "jungle", "swamp"],
#     "features": ["eight eyes", "mandibles", "spider abdomen", "spines", "webs"],
#     "gear": ["cocoon", "web"],
#     "pose": ["crouched, claws raised"],
#     "race": ["ettercap"],
#     "role": ["ambusher"],
#     "weapons": ["bite", "claws", "web"]}}
#  ]}
# ///
