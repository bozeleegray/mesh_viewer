"""Hide Scraper (#1790), Medium NPC, 25 mm base: she kneels at a stretched hide and pushes the half-moon knife over it with
both hands. In the hood on her back the baby sleeps against her head, one mitten closed round her braid.

- Pose: kneeling on the snow, sitting on her heels, bent over the work, both fists on the handle of the knife, her eyes on
  its edge.
- Clothes: woman's parka with a wide hood that carries the baby, a long tail over her heels edged with fur, a belt, a yoke
  with stitches; fur boots. Hair parted in the middle, two braids, a headband with beads.
- Base: snow; the hide laced with sinew into a frame of poles that slopes to the front, pegged at the corners, scraped
  smooth behind the knife and rough ahead of it; a bone needle case with a needle, a hank of sinew thread.

Townsfolk NPC of the Hide Tent (`village:arctic_hide_tent`); the SRD has no hide scraper, so the base carries the
Commoner stand-in (HP 4).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is her left side.
"""
from detailkit import rustmodel

META = {"name": "Hide Scraper", "diam": 25.0, "size": "M", "height": 15.7, "color": (164, 140, 112)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "hide scraper", "armor": "none",
        "weapons": [], "gear": ["half-moon knife", "stretched hide", "needle case", "sinew thread", "parka", "fur boots"],
        "features": ["sleeping baby in the hood", "braids", "beaded headband", "kneeling", "laced frame", "fur trim"],
        "pose": "kneeling over a stretched hide and scraping it while the baby sleeps on her back"}
INFO = {}


def build():
    return rustmodel.build("hide_scraper", INFO)  # dnd-models/src/models/hide_scraper.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hide_scraper.py",
#  "items": [
#   {"id": "detail:hide_scraper", "name": "Hide Scraper", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 15.7, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["arctic"],
#     "features": ["beaded headband", "braids", "fur trim", "kneeling", "laced frame", "sleeping baby in the hood"],
#     "gear": ["fur boots", "half-moon knife", "needle case", "parka", "sinew thread", "stretched hide"],
#     "pose": ["kneeling over a stretched hide and scraping it while the baby sleeps on her back"],
#     "race": ["human"],
#     "role": ["hide scraper"]}}
#  ]}
# ///
