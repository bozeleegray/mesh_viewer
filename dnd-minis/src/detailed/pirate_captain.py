"""Pirate Captain (#1070), Medium, 25 mm base: a scarred old sea wolf on his own quarterdeck, the left boot up on a
powder keg, the peg leg braced behind, rapier raised in the right fist and a flintlock levelled in the left.

- Head: a two-cornered hat, its flaps turned up fore and aft, with braided edges and a skull over crossed bones on
  the front; an eye patch, a hooked nose, a big moustache and a combed beard ending in three plaits; long hair.
- Clothes: a long coat with a standing collar, lapels, buttons, deep cuffs, a flared skirt and fringed epaulettes, over
  a buttoned waistcoat; a baldric, a wide sash with hanging ends and a belt with a buckle; a second pistol in the sash.
- Legs: breeches; one bucket-topped boot, one turned peg leg set in a leather cup at the knee.
- A parrot on the left shoulder.
- Base: ship's deck (planks with seams, butt joints and nails), the keg, stacked round shot, a coil of rope, spilt coins.

FDM: thicker blade, barrels and lock tips; the finest grooves left out.

Name, size and hit points from SRD 5.2 (CC-BY-4.0); original sculpt.

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Pirate Captain", "diam": 25.0, "size": "M", "height": 31.0, "color": (138, 112, 92)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "pirate captain",
        "weapons": ["rapier", "pistol"], "gear": ["bicorne hat", "long coat", "eye patch", "baldric", "sash", "belt", "powder keg"],
        "armor": "none", "features": ["peg leg", "parrot", "braided beard", "skull and crossbones", "epaulettes", "ship's deck", "round shot"],
        "pose": "left boot on a powder keg, rapier raised, pistol levelled"}
INFO = {}


def build():
    return rustmodel.build("pirate_captain", INFO)  # dnd-models/src/models/pirate_captain.rs


def measure_height(m):
    """Crown of the skull above the base top (the hat rises above it)."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/pirate_captain.py",
#  "items": [
#   {"id": "detail:pirate_captain", "name": "Pirate Captain", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/pirate_captain.jpg", "hp": 84, "armor_class": 17, "challenge": 6.0, "stat_block": "Pirate Captain (SRD 5.2)", "engraved": "HP 84",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["coast", "urban", "water"],
#     "features": ["braided beard", "epaulettes", "parrot", "peg leg", "round shot", "ship's deck", "skull and crossbones"],
#     "gear": ["baldric", "belt", "bicorne hat", "eye patch", "long coat", "powder keg", "sash"],
#     "pose": ["left boot on a powder keg, rapier raised, pistol levelled"],
#     "race": ["human"],
#     "role": ["pirate captain"],
#     "weapons": ["pistol", "rapier"]}}
#  ]}
# ///
