"""Crystal Tender (#1840), Small deep gnome on a 25 mm base, a new NPC: tuning the tallest crystal of the garden.

She holds an ear horn between her left ear and the crystal, the small hammer raised in the other hand for the next tap.
Eyes shut, a small smile, up on the toes of one felt slipper. Long nose, great pointed ears, gray hair combed back into
a knot with a crystal pin. Her apron is twelve polishing cloths in two layers, tucked into a twisted sash with a tuning
fork; across her back hangs a leather roll of five hammers, from the lowest note to the highest. Base: nine crystals on
their rock, gravel raked in rings, a stone stool with folded cloths and a flask of polish, and a blind cave cricket on a
stone. She belongs to the Crystal Garden of the Underdark Cavern City.

Engraved HP 4 (Commoner), the townsfolk stand-in: SRD 5.1 has no crystal tender.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Crystal Tender", "diam": 25.0, "size": "S", "height": 14.5, "color": (128, 122, 150)}
TAGS = {"category": "npc", "race": "deep gnome", "creature_type": "humanoid", "role": "crystal tender", "armor": "none",
        "weapons": ["none"],
        "gear": ["tuning hammer", "ear horn", "polishing cloths", "tuning fork", "tool roll", "flask", "stool"],
        "features": ["pointed ears", "long nose", "closed eyes", "hair knot", "felt slippers", "crystals", "cave cricket",
                     "raked gravel"],
        "pose": "ear horn to the crystal, hammer raised"}


def build():
    return rustmodel.build("crystal_tender")  # dnd-models/src/models/crystal_tender.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/crystal_tender.py",
#  "items": [
#   {"id": "detail:crystal_tender", "name": "Crystal Tender", "kind": "npc", "size": "S", "base_mm": 25.0, "height_mm": 14.5, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["underdark", "urban"],
#     "features": ["cave cricket", "closed eyes", "crystals", "felt slippers", "hair knot", "long nose", "pointed ears", "raked gravel"],
#     "gear": ["ear horn", "flask", "polishing cloths", "stool", "tool roll", "tuning fork", "tuning hammer"],
#     "pose": ["ear horn to the crystal, hammer raised"],
#     "race": ["deep gnome"],
#     "role": ["crystal tender"]}}
#  ]}
# ///
