"""Butcher (new NPC, #1686), Medium, 25 mm base: a half-orc butcher in mid-chop, and a terrier with its paws on her block.

She has the joint pinned with her left hand, the cleaver back over her right shoulder, her weight going onto the front foot.
Her eyes are on the cut and not on the dog.

- Clothes: a linen shirt with the sleeves rolled above the elbow (`Body`, elliptical rows swept up a leaning center line,
  with drape folds and a laced collar), a leather apron split up the front and buckled behind, a wool skirt, boots, a
  kerchief knotted at the nape with a braid coming out under it.
- Belt: a knife roll with three handles, a sharpening steel on a ring.
- Base: worn cobbles; the chopping block with old cuts, the joint, two chops and the cuts already made; a post with an
  iron hook and a hanging ham; a pail of bones; the dog.

Townsfolk NPC; the SRD has no butcher, so the base carries the Commoner stand-in (HP 4).

Conventions: millimeters, Z up, she faces -Y, x > 0 is her left side. V(x, y, z) takes z above the base top.
"""
from detailkit import rustmodel

META = {"name": "Butcher", "diam": 25.0, "size": "M", "height": 21.0, "color": (164, 116, 96)}
TAGS = {"category": "npc", "race": "half-orc", "creature_type": "humanoid", "role": "butcher",
        "weapons": ["cleaver"], "gear": ["cleaver", "knife roll", "sharpening steel", "chopping block", "bucket"], "armor": "none",
        "features": ["leather apron", "kerchief", "braid", "tusks", "begging dog", "hanging ham"],
        "pose": "in mid-chop at the block, cleaver raised, a dog begging at her side"}
TOP = None


def build():
    global TOP
    info = {}
    m = rustmodel.build("butcher", info)  # dnd-models/src/models/butcher.rs
    TOP = info["height"]
    return m


def measure_height(m):
    """Top of the kerchief above the base top."""
    return TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/butcher.py",
#  "items": [
#   {"id": "detail:butcher", "name": "Butcher", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 21.0, "preview": "dnd-minis/previews/detail/butcher.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["begging dog", "braid", "hanging ham", "kerchief", "leather apron", "tusks"],
#     "gear": ["bucket", "chopping block", "cleaver", "knife roll", "sharpening steel"],
#     "pose": ["in mid-chop at the block, cleaver raised, a dog begging at her side"],
#     "race": ["half-orc"],
#     "role": ["butcher"],
#     "weapons": ["cleaver"]}}
#  ]}
# ///
