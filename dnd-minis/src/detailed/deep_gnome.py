"""Deep Gnome (Svirfneblin), Small, 25 mm base: a wiry, bald gnome of the deep earth creeping across a
crystal-studded cavern floor, a war pick held low and ready in the right hand and a glittering raw
crystal balanced on the left palm, its big ears pricked and its great nose lifted as it sniffs the air.

Body on the human kit with the Dwarf proportions (`dwarf.DWARF`), built small (scale 0.82), wiry, leaning
into a sneaking crouch. Head: bald and furrowed, with the dwarven face (`dwarf.dwarf_face_ops`), an
extra-large hooked nose, long hollowed pointed ears and a short tufted chin beard.

Clothing is laid out in a field of its own, without arms or head (`garment_field`), so the belt and laces
follow the waist and never the pick hand: a sleeveless leather jerkin with a laced front and a scalloped hem
over the thighs, and a wide buckled belt with a pouch. Rolled shirt sleeves, laced leather
bracers, knee patches and cuffed boots. On its back a prospector's pack: flap, buckle strap, rolled
blanket and a few crystals sticking out of the top.

War pick: a leather-wrapped haft with a pommel, a long tapering curved spike and a hammer back.
Crystals are hexagonal prisms with pointed tips (`elemental.HexCrystal`).

Base (rocky): a cavern floor with a split geode lined with crystals, clusters of crystal prisms, a
stalagmite, cave mushrooms and chips of ore.

Engraved HP 16 (SRD 5.1 Gnome, Deep (Svirfneblin)).

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Deep Gnome", "diam": 25.0, "size": "S", "height": 16.0, "color": (128, 124, 118)}
TAGS = {"category": "monster", "race": "deep gnome", "creature_type": "humanoid", "role": "scout",
        "weapons": ["war pick"], "gear": ["crystal", "belt", "backpack", "pouch"], "armor": "leather",
        "features": ["bald", "large nose", "large ears", "gray skin", "crystals"], "pose": "sneaking crouch, sniffing"}
INFO = {}


def build():
    return rustmodel.build("deep_gnome", INFO)  # dnd-models/src/models/deep_gnome.rs


def measure_height(m):
    """Top of the head above the base top (ears excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/deep_gnome.py",
#  "items": [
#   {"id": "detail:deep_gnome", "name": "Deep Gnome", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 16.0, "hp": 16, "armor_class": 15, "challenge": 0.5, "stat_block": "Deep Gnome (Svirfneblin) (SRD 5.1)", "engraved": "HP 16",
#    "tags": {
#     "armor": ["leather"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["caves", "underdark"],
#     "features": ["bald", "crystals", "gray skin", "large ears", "large nose"],
#     "gear": ["backpack", "belt", "crystal", "pouch"],
#     "origin": ["germanic"],
#     "pose": ["sneaking crouch, sniffing"],
#     "race": ["deep gnome"],
#     "role": ["scout"],
#     "weapons": ["war pick"]}}
#  ]}
# ///
