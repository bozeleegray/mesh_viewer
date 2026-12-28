"""Weretiger, Medium, 25 mm base: a lycanthrope in its hybrid form, a powerful tiger-headed hunter
crouched to spring in a jungle ruin, both clawed hands spread low, the tail lashing, the jaws snarling,
the tatters of its human clothes still hanging from the waist.

Body on the human kit (`human.solve_pose`, `torso_ops` minus its round deltoids, `arm_ops`, `leg_ops`): a high
trapezius hump, deltoids drawn down the arms, lats tapering to a lean waist, heavy cat forearms; digitigrade feet with a
raised hock, a long instep and padded clawed toes; a long striped tail. Head: the Lion's snarling cat head
(`lion.head_ops`) scaled up, with swept cheek-ruff tufts, eyes opened into a glare under a furrowed brow and whiskers
lying along the cheeks. Hands: knuckled, clawed (`ghoul._hand`). Fur: `bodyfur` lock fur, longer on the ruff, chest
and forearms. Stripes (resin): a soft-edged displacement band along skeleton polylines (`_stripes`), not cut
primitives. Breeches: an offset of the bare body over the hips and thighs, with a rolled waistband, creases, a tail
hole and a hem torn into tatters; a knotted, frayed sash.

Base (earth): a jungle ruin with a chipped carved block, a fluted column drum, ferns with leaflets and a broken bow.

Engraved HP 120 (SRD 5.1 Weretiger).

Conventions: millimetres, Z up, the weretiger faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Weretiger", "diam": 25.0, "size": "M", "height": 25.0, "color": (196, 132, 64)}
TAGS = {"category": "monster", "race": "weretiger", "creature_type": "humanoid", "role": "hunter",
        "weapons": ["claws", "bite"], "gear": ["torn sash", "breeches", "broken bow"], "armor": "none",
        "features": ["tiger head", "stripes", "tail", "claws", "fangs", "lycanthrope"], "pose": "crouched to spring"}
INFO = {}


def build():
    return rustmodel.build("weretiger", INFO)  # dnd-models/src/models/weretiger.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/weretiger.py",
#  "items": [
#   {"id": "detail:weretiger", "name": "Weretiger", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/weretiger.jpg", "hp": 120, "armor_class": 12, "challenge": 4.0, "stat_block": "Weretiger (SRD 5.1)", "engraved": "HP 120",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["forest", "grassland", "jungle"],
#     "features": ["claws", "fangs", "lycanthrope", "stripes", "tail", "tiger head"],
#     "gear": ["breeches", "broken bow", "torn sash"],
#     "immunity": ["bludgeoning", "piercing", "slashing"],
#     "pose": ["crouched to spring"],
#     "race": ["weretiger"],
#     "role": ["hunter"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
