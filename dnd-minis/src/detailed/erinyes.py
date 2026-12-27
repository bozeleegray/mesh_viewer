"""Erinyes, Medium, 25 mm base: a fallen, avenging warrior-devil in plate, striding forward with her
longsword raised high to cut down, a coil of rope in her other hand, great feathered wings spread wide
behind her and long hair streaming back, on a broken stone floor.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `head_ops`), slender.
Armour: a ridged breastplate with a gorget rim and a rolled lower edge set with rivets, riveted layered
pauldrons, couters and vambraces; a belt with a buckle, two overlapping riveted tasset lames over each
hip, and a cloth tabard hanging front and back from the belt with swallow-tail notched hems; cuisses,
poleyns with side fans, shaped greaves (shin ridge, calf swell, flared lower edge) and sabatons of four
lames with a pointed toe over the boots (`human.boot_ops`). Head: a stern face with deeper sockets, high
cheekbones and lips, small backswept horns tapering to points, a circlet with a gem and a small spike,
long hair parted down the middle and streaming back in 13 fine locks. Sword: the arming sword from
`parts.sword_ops` gripped in the raised fist (`human.fist_ops`), with a tapered point and a deeper
fuller on each face. Rope: a coil of five thin loops in the left fist, its trailing end running to a
lasso loop with a slip knot lying open on the floor. Wings: raised high in a dramatic arc on a jointed
arm (shoulder, elbow, wrist), with six primaries fanning from the hand into separate feathers, seven
secondaries along the trailing edge, tertials and a row of coverts, each feather a flat vane of even
thickness.

Base (flagstone): broken flagstones and rubble.

Engraved HP 153 (SRD 5.1 Erinyes).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side.
"""
from detailkit import rustmodel

META = {"name": "Erinyes", "diam": 25.0, "size": "M", "height": 25.0, "color": (110, 100, 120)}
TAGS = {"category": "monster", "race": "erinyes", "creature_type": "fiend", "role": "avenger",
        "weapons": ["longsword", "rope of entanglement"], "gear": ["rope"], "armor": "plate",
        "features": ["feathered wings", "plate armour", "small horns", "long hair"], "pose": "striding, sword raised"}
INFO = {}


def build():
    return rustmodel.build("erinyes", INFO)  # dnd-models/src/models/erinyes.rs


def measure_height(m):
    """Crown of the head above the base top (sword and wings excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/erinyes.py",
#  "items": [
#   {"id": "detail:erinyes", "name": "Erinyes", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "hp": 153, "armor_class": 18, "challenge": 12.0, "stat_block": "Erinyes (SRD 5.1)", "engraved": "HP 153",
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["fiend"],
#     "damage": ["piercing", "poison", "slashing"],
#     "environment": ["nine-hells"],
#     "features": ["feathered wings", "long hair", "plate armour", "small horns"],
#     "gear": ["rope"],
#     "immunity": ["fire", "poison"],
#     "origin": ["greek", "roman"],
#     "pose": ["striding, sword raised"],
#     "race": ["erinyes"],
#     "resistance": ["bludgeoning", "cold", "piercing", "slashing"],
#     "role": ["avenger"],
#     "weapons": ["longsword", "rope of entanglement"]}}
#  ]}
# ///
