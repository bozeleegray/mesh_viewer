"""Flying Sword (new monster), Small, 25 mm base: an animated longsword in mid-slash over a wizard's
rune circle, guarding a tower vault. A sword cannot stand by itself, so the magic that moves it is
given form: a spiral ribbon of arcane force rising out of the rune circle and winding up to the
cross-guard.

Sword (`arms.longsword`): an 18 mm fullered blade (fuller on resin) cutting down and forward, its
point low at the front, with a ricasso block, a cross-guard with quillons flaring toward the blade
and knobbed ends, an écusson, a wrapped grip and a wheel pommel set with a cabochon gem in each face;
an inscription down the fuller and engraved grooves round the quillons (resin). A cord sword-knot
loops round the grip below the pommel and ends in a bound tassel with five thick hanging cords.

Magic: two flat ribbons of force spiral up from the centre of the circle, twisting and narrowing as
they wind, embossed with rune glyphs (resin) and shedding motes off their edges, and close round the
guard. The slash trail is a narrower ribbon peeling off the point, sweeping back along the arc it has
just cut and twisting round to rejoin the spiral, so it reads as motion and is held at both ends.

Base (flagstone, a vault floor): a smooth inlaid disc with two engraved rings and twelve raised,
glowing glyphs between them, a raised boss where the ribbons rise, and a blistered scorched ring burnt
round the circle; an empty leather scabbard (chape, locket, bands, centre seam) cast aside with its
belt frog and strap trailing to a buckle; a broken round shield split in two; scattered coins.

Engraved HP 17 (SRD 5.1 Flying Sword).

Conventions: millimetres, Z up, the sword cuts toward -Y, x > 0 is its left side.
"""
from detailkit import rustmodel
from detailkit.bases import base_dims

META = {"name": "Flying Sword", "diam": 25.0, "size": "M", "height": 28.0, "color": (170, 172, 178)}
TAGS = {"category": "monster", "race": "flying sword", "creature_type": "construct", "role": "guardian",
        "weapons": ["longsword"], "gear": ["scabbard", "sword knot", "coins"], "armor": "none",
        "features": ["animated object", "arcane ribbon", "rune circle", "hovering"],
        "pose": "mid-slash"}


def build():
    return rustmodel.build("flying_sword")  # dnd-models/src/models/flying_sword.rs


def measure_height(m):
    """Top of the pommel above the base top."""
    return float(m.bounding_box()[5] - base_dims(META["diam"])[1])


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/flying_sword.py",
#  "items": [
#   {"id": "detail:flying_sword", "name": "Flying Sword", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 28.0, "hp": 17, "armor_class": 17, "challenge": 0.25, "stat_block": "Flying Sword (SRD 5.1)", "engraved": "HP 17",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["construct"],
#     "damage": ["slashing"],
#     "environment": ["laboratory", "ruins"],
#     "features": ["animated object", "arcane ribbon", "hovering", "rune circle"],
#     "gear": ["coins", "scabbard", "sword knot"],
#     "immunity": ["poison", "psychic"],
#     "pose": ["mid-slash"],
#     "race": ["flying sword"],
#     "role": ["guardian"],
#     "weapons": ["longsword"]}}
#  ]}
# ///
