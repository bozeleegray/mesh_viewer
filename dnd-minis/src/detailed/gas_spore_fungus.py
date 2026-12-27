"""Gas Spore Fungus, Large, 50 mm base: a drifting puffball that passes for a beholder, swollen to bursting. A goblin on
tiptoe on a toadstool, one finger in its ear and its eyes squeezed shut, pushes a spear into it; every false eye stares
at the point. A second goblin knows how this ends and has taken cover under a cooking pot.

Spore: a bag of gas, its crown cracked into plates, the skin dented round the spear and creased toward it, gills drawn
down to the root. The likeness is all fungus: the great eye is a growth with a ribbed iris and a pupil torn open like an
earthstar, its lids are stepped bracket fungi, the mouth is a tear across gills, its corners drawn down. The ten
eyestalks are gilled toadstools; a hole in each cap shows a button turned to the spear, some half shut. Puckered vents,
shelves of bracket fungus and small toadstools on the sides and back; loose tendrils with curled ends.

Support: the bag strains at a single rope of wound mycelium, whose roots run out over the floor and through the ribs of
the last adventurer who took it for a beholder. The spear holds it on the other side.

Base (cavern floor): the skull and one arm of the dead, a young spore on its stalk that watches the spear too, stalagmites,
toadstools, stones.

No SRD stat block, so the base is engraved with the name only. The pose and scene are original.

Conventions: millimetres, Z up, the spore faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel
from detailkit.bases import base_dims

META = {"name": "Gas Spore Fungus", "diam": 50.0, "size": "L", "height": 55.0, "color": (150, 128, 150)}
TAGS = {"category": "monster", "race": "gas spore", "creature_type": "plant", "role": "beholder mimic",
        "weapons": ["tendrils"], "gear": ["spear", "cooking pot"], "armor": "none",
        "features": ["false eye", "gill mouth", "toadstool eyestalks", "gas bag", "mycelium", "young gas spore", "goblins",
                     "skeleton"],
        "pose": "drifting on a rope of mycelium, about to be pricked by a goblin"}


def build():
    return rustmodel.build("gas_spore_fungus")  # dnd-models/src/models/gas_spore_fungus.rs


def measure_height(m):
    """Top of the highest eyestalk above the base top."""
    return float(m.bounding_box()[5] - base_dims(META["diam"])[1])


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/gas_spore_fungus.py",
#  "items": [
#   {"id": "detail:gas_spore_fungus", "name": "Gas Spore Fungus", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 55.0, "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["plant"],
#     "environment": ["caves", "underdark"],
#     "features": ["false eye", "gas bag", "gill mouth", "goblins", "mycelium", "skeleton", "toadstool eyestalks", "young gas spore"],
#     "gear": ["cooking pot", "spear"],
#     "pose": ["drifting on a rope of mycelium, about to be pricked by a goblin"],
#     "race": ["gas spore"],
#     "role": ["beholder mimic"],
#     "theme": ["mushroom"],
#     "weapons": ["tendrils"]}}
#  ]}
# ///
