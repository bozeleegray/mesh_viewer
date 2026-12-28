"""Rakshasa, Medium, 25 mm base: a fiend with the head of a tiger, dressed as a noble in rich robes,
standing in a palace chamber beside a smoking brazier, the left hand raised in a spellcasting gesture
(its hands are reversed, the palms where the backs should be), the right holding a curved dagger low.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`): tall and proud. Head: the Lion's
cat head (`lion.head_ops`), snarling, with solid rounded ears in place of the Lion's thin ear shells, a
ruff of cheek fur, bold tiger stripes displaced across the brow, cheeks, muzzle and hands (resin), and a
jeweled diadem (band, peaked setting, a large front stone, side stones). Dress: a long coat (sherwani)
falling in pipe folds to the floor with a split front, a row of buttons, a high stand collar ringed with
studs, a wide sash with hanging ends, slippers with upturned toes showing under the hem, sleeve cuffs;
brocade cords and lozenges round the hem and studded cords down the front edges. Hands: open hands set
palm-out on the backs of the wrists (`human.open_hand_ops`), the left showing palm pads and a crease;
the right grips a J-curved khanjar built as a slab outline with a mid-rib, a knobbed crossguard, a
grip and a pommel stone.

Base (flagstone): a brazier on a tripod with flames licking up from its bowl and a column of smoke
curling up from them, and a cushion with piped seams, a centre tuft and corner tassels with flaring
fringes.

Engraved HP 110 (SRD 5.1 Rakshasa).

Conventions: millimetres, Z up, the rakshasa faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Rakshasa", "diam": 25.0, "size": "M", "height": 25.0, "color": (176, 120, 70)}
TAGS = {"category": "monster", "race": "rakshasa", "creature_type": "fiend", "role": "spellcaster",
        "weapons": ["claws", "dagger", "spells"], "gear": ["robes", "diadem", "sash", "brazier", "cushion"],
        "armor": "none", "features": ["tiger head", "reversed hands", "stripes", "fangs"],
        "pose": "spellcasting gesture, dagger low"}
INFO = {}


def build():
    return rustmodel.build("rakshasa", INFO)  # dnd-models/src/models/rakshasa.rs


def measure_height(m):
    """Crown of the head above the base top (raised hand excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/rakshasa.py",
#  "items": [
#   {"id": "detail:rakshasa", "name": "Rakshasa", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "hp": 110, "armor_class": 16, "challenge": 13.0, "stat_block": "Rakshasa (SRD 5.1)", "engraved": "HP 110",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["slashing"],
#     "environment": ["abyss", "desert", "forest", "grassland", "hills", "jungle", "nine-hells", "swamp", "urban"],
#     "features": ["fangs", "reversed hands", "stripes", "tiger head"],
#     "gear": ["brazier", "cushion", "diadem", "robes", "sash"],
#     "immunity": ["bludgeoning", "piercing", "slashing"],
#     "pose": ["spellcasting gesture, dagger low"],
#     "race": ["rakshasa"],
#     "role": ["spellcaster"],
#     "vulnerability": ["piercing"],
#     "weapons": ["claws", "dagger", "spells"]}}
#  ]}
# ///
