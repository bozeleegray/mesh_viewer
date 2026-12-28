"""Griffon, Large, 50 mm base: the eagle-headed, eagle-winged lion of Greek and Persian story, screaming from its crag
over a nest it guards. Griffins were said to line their nests with gold and to fight the one-eyed Arimaspians who came
to steal it (Herodotus, Pliny); this thief has left a helmet with a single eye-hole, a pickaxe and a sack behind.

Detail pass: sculpted from scratch (it was the Lion kit with a small head, thin wings and a clawed tail).
- Head: a full-sized eagle's: deep hooked beak wide open on a curled tongue, cere and nostrils, heavy brows, pointed
  griffin ears, crown feathers.
- Fore half: neck hackles and breast feathers laid down the form, feathered thighs, bare scaled shanks, big talons;
  the right foot grips the crag, the left strikes.
- Hind half: lion haunches, hocks and paws under short fur, and a tufted tail.
- Wings: raised, on a muscled arm; slotted primaries, secondaries, three rows of coverts on both faces and small
  feathers rolled over the leading edge.
- Base: ledged crag, a twig nest with two eggs, a hatching chick and gold, and the thief's gear.

`eagle_head_ops`, `talon_ops` and `feather_wing_ops` are the first version's small parts. This figure no longer uses
them; the Vrock, Couatl, Solar, Nalfeshnee, Nidhogg, Mushhushshu and `myth_kit` do.

Engraved HP 59 (SRD 5.1 Griffon).

Conventions: millimetres, Z up, the griffon faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Griffon", "diam": 50.0, "size": "L", "height": 34.0, "color": (186, 146, 98)}
TAGS = {"category": "monster", "race": "griffon", "creature_type": "monstrosity", "role": "flying predator",
        "weapons": ["beak", "talons"], "gear": ["nest", "egg", "gold", "pickaxe", "helmet"], "armor": "none",
        "features": ["feathered wings", "eagle head", "hooked beak", "talons", "tufted tail", "hatchling", "crag"],
        "pose": "screaming on a crag, one talon raised, wings raised"}
INFO = {}


def build():
    return rustmodel.build("griffon", INFO)  # dnd-models/src/models/griffon.rs


def measure_height(m):
    """Top of the crown above the base top (ears and wings excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/griffon.py",
#  "items": [
#   {"id": "detail:griffon", "name": "Griffon", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 34.0, "preview": "dnd-minis/previews/detail/griffon.jpg", "hp": 59, "armor_class": 12, "challenge": 2.0, "stat_block": "Griffon (SRD 5.1)", "engraved": "HP 59",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["arctic", "coast", "desert", "grassland", "hills", "mountain", "plane-of-air"],
#     "features": ["crag", "eagle head", "feathered wings", "hatchling", "hooked beak", "talons", "tufted tail"],
#     "gear": ["egg", "gold", "helmet", "nest", "pickaxe"],
#     "origin": ["greek", "roman"],
#     "pose": ["screaming on a crag, one talon raised, wings raised"],
#     "race": ["griffon"],
#     "role": ["flying predator"],
#     "weapons": ["beak", "talons"]}}
#  ]}
# ///
