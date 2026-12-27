"""Mummy Lord, Medium, 25 mm base: an ancient embalmed king risen from his open anthropoid coffin, the
left claw reaching out to curse, the right fist planting a tall scepter crowned with an upright sun disc
cradled between lyre horns, a striped royal headcloth and the double crown over the rotted, wrapped face.

Body, wraps, loose linen and the rotted mouth on the Mummy's frame (`mummy.wrap_ops`, `mummy.strip_ops`).
Face: a wide torn eye gap with a glaring eye and a tight lower lid, a heavy scowling brow slanting down
to the nose, furrows between the brows, sunken cheeks, a snarling rotted mouth, a plaited royal beard.
Regalia: a striped nemes headcloth with flaring side wings and lappets; the double crown (a jewelled
circlet, the red crown's flat-topped cap with its rear spire and coil, the tall white crown rising out
of it) with a rearing uraeus on the brow; a broad bead collar and a scarab pectoral; gold bands with a
bead line on the upper arms, thighs and shins; a belt with a cartouche clasp over a pleated shendyt
apron with bead tassels; banded wristlets. Long talons on the reaching hand. The scepter: a long staff
with bands, a socket, two lyre horns and a flat sun disc with a raised rim and boss, set upright.

Base (flagstone): the open anthropoid coffin behind (shoulders, head and feet in plan, carved bands on
its sides), its lid shoved off and lying at the right with a carved face, nemes lappets, a beard, a bead
collar and crossed arms, cracked across; a toppled canopic jar with its jackal-head lid; drifted sand.

Engraved HP 97 (SRD 5.1 Mummy Lord).

Conventions: millimetres, Z up, the mummy lord faces -Y, x > 0 is its left side.

FDM (#1246): wider loose strips, thicker nemes wings, lappets, uraeus hood and crown spire, fat collar
beads, a thicker-eared jackal lid and a sealed canopic jar; no headcloth or lappet stripes, apron pleats
or jar grooves.
"""
from detailkit import rustmodel

META = {"name": "Mummy Lord", "diam": 25.0, "size": "M", "height": 30.0, "color": (176, 160, 120)}
TAGS = {"category": "monster", "race": "mummy lord", "creature_type": "undead", "role": "tomb ruler",
        "weapons": ["claws", "scepter", "curse"], "gear": ["scepter", "double crown", "nemes headcloth", "bead collar", "scarab pectoral", "shendyt apron", "gold bands", "sarcophagus", "canopic jar"],
        "armor": "none", "features": ["linen wraps", "glaring eye", "rotted mouth", "crown", "royal beard", "long claws"], "pose": "risen, claw reaching, scepter planted"}
INFO = {}


def build():
    return rustmodel.build("mummy_lord", INFO)  # dnd-models/src/models/mummy_lord.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/mummy_lord.py",
#  "items": [
#   {"id": "detail:mummy_lord", "name": "Mummy Lord", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 30.0, "preview": "dnd-minis/previews/detail/mummy_lord.jpg", "hp": 97, "armor_class": 17, "challenge": 15.0, "stat_block": "Mummy Lord (SRD 5.1)", "engraved": "HP 97",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "damage": ["bludgeoning", "necrotic"],
#     "environment": ["desert", "ruins", "shadowfell", "temple", "tomb"],
#     "features": ["crown", "glaring eye", "linen wraps", "long claws", "rotted mouth", "royal beard"],
#     "gear": ["bead collar", "canopic jar", "double crown", "gold bands", "nemes headcloth", "sarcophagus", "scarab pectoral", "scepter", "shendyt apron"],
#     "immunity": ["bludgeoning", "necrotic", "piercing", "poison", "slashing"],
#     "origin": ["egyptian"],
#     "pose": ["risen, claw reaching, scepter planted"],
#     "race": ["mummy lord"],
#     "role": ["tomb ruler"],
#     "vulnerability": ["fire"],
#     "weapons": ["claws", "curse", "scepter"]}}
#  ]}
# ///
