"""Horn Bowyer (#1848), Medium NPC, 25 mm base: he has stepped through his new horn bow and bends it round the back of his
thigh against its curve. The loop of the string is still two fingers short of the nock.

- Pose: the lower end of the bow lies over his left instep, the bow runs between his legs, behind the right thigh and up
  at his right side; the right hand pulls its upper end forward, the left hand draws the string up; eyes on the nock.
- Clothes: short side-fastened robe with trim and toggles, sash with a knife and a hank of sinew, trousers in tall boots
  with turned-up toes; skullcap of six panels.
- Face: thin mustache, teeth clenched on strands of sinew; the glue brush behind his ear.
- Base: grass, a glue pot with a brush on stones over coals, two ram's horns, strips of horn, two bow limbs clamped with
  cords and wedges on a curved form.

Townsfolk NPC of the Horn-Bow Maker (`village:steppe_bowyer`); the SRD has no bowyer, so the base carries the
Commoner stand-in (HP 4).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Horn Bowyer", "diam": 25.0, "size": "M", "height": 23.1, "color": (150, 104, 70)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "bowyer", "armor": "none",
        "weapons": [], "gear": ["horn bow", "bowstring", "sinew", "glue pot", "knife", "side-fastened robe", "tall boots"],
        "features": ["thin mustache", "skullcap", "sinew between the teeth", "brush behind the ear", "ram's horns", "clamped bow limbs", "coals"],
        "pose": "stepping through a horn bow to string it, his whole body pulling"}
INFO = {}


def build():
    return rustmodel.build("horn_bowyer", INFO)  # dnd-models/src/models/horn_bowyer.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/horn_bowyer.py",
#  "items": [
#   {"id": "detail:horn_bowyer", "name": "Horn Bowyer", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 23.1, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["grassland"],
#     "features": ["brush behind the ear", "clamped bow limbs", "coals", "ram's horns", "sinew between the teeth", "skullcap", "thin mustache"],
#     "gear": ["bowstring", "glue pot", "horn bow", "knife", "side-fastened robe", "sinew", "tall boots"],
#     "pose": ["stepping through a horn bow to string it, his whole body pulling"],
#     "race": ["human"],
#     "role": ["bowyer"]}}
#  ]}
# ///
