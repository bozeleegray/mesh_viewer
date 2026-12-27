"""Marilith, Large, 50 mm base: a general of the Abyss, a six-armed demon whose armoured upper body
rises from the coils of a great serpent tail, every hand gripping a curved blade, the arms fanned out in
a whirling guard round it, its horned, crowned head held high.

Body: the serpent tail is coiled on the ground (a tapering tube along a wider spiral of 520 degrees) and
rears into the waist, the hips flaring into it; the torso on the human kit (`human.solve_pose`,
`torso_ops`, `arm_ops`, `head_ops`) scaled to Large, with two extra pairs of arms set below the first,
each solved with `human.two_bone`, all six with deltoid, biceps and forearm masses. Armour: a shaped
cuirass with breast cups, bead filigree, a central keel with a sunburst boss and a rolled lower rim;
a gorget with a lower lame over the collarbones; three riveted faulds over the hips where the scales
begin; pauldrons on the top pair of shoulders; bracers. Head: a stern, regal face (level heavy brows
drawn down at the centre, heavy lids over narrowed eyes, high cheekbones, a straight nose, a mouth set
in a hard line, a pointed chin), swept-back horns, a crown of nine spikes with jewels at their feet,
filigree arcs and a central gem over a lower circlet, long hair streaming back. Weapons: six crisp
scimitars (`_scimitar`: a curved blade with a thick spine bevelled toward the edge and a clipped point,
a crossguard with down-turned quillons, a grip and a pommel) in a whirling fan: one raised overhead
leaning in, one raised leaning out, one cocked back, one thrust at the viewer, one low guard forward,
one cutting down and out. Tail: overlapping scale rows over its back and flanks, belly scutes and a
ridge of fin spines.

Base (rocky): battlefield debris: a shattered shield, a snapped spear and a sword stuck in the ground,
four arrows, a dented helm, a fallen banner with its torn cloth, a skull and bones.

Engraved HP 189 (SRD 5.1 Marilith).

Conventions: millimetres, Z up, the marilith faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Marilith", "diam": 50.0, "size": "L", "height": 50.0, "color": (150, 70, 80)}
TAGS = {"category": "monster", "race": "marilith", "creature_type": "fiend", "role": "general",
        "weapons": ["six scimitars", "tail"], "gear": ["scimitars", "breastplate", "gorget", "faulds", "crown"], "armor": "plate",
        "features": ["six arms", "serpent tail", "horns", "crown"], "pose": "arms fanned in a whirling guard"}
INFO = {}


def build():
    return rustmodel.build("marilith", INFO)  # dnd-models/src/models/marilith.rs


def measure_height(m):
    """Crown of the head above the base top (horns, crown and blades excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/marilith.py",
#  "items": [
#   {"id": "detail:marilith", "name": "Marilith", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "hp": 189, "armor_class": 18, "challenge": 16.0, "stat_block": "Marilith (SRD 5.1)", "engraved": "HP 189",
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["fiend"],
#     "damage": ["bludgeoning", "slashing"],
#     "environment": ["abyss"],
#     "features": ["crown", "horns", "serpent tail", "six arms"],
#     "gear": ["breastplate", "crown", "faulds", "gorget", "scimitars"],
#     "immunity": ["poison"],
#     "pose": ["arms fanned in a whirling guard"],
#     "race": ["marilith"],
#     "resistance": ["bludgeoning", "cold", "fire", "lightning", "piercing", "slashing"],
#     "role": ["general"],
#     "weapons": ["six scimitars", "tail"]}}
#  ]}
# ///
