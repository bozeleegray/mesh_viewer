"""Customs Officer (#1739), Medium NPC, 25 mm base: an officer prying open a crate that is moving.

The crowbar is under the lid, and something inside has already got hold of it. He leans away with his head drawn back and his
teeth bared, the cargo list held well out of reach.

Clothes: a long brass-buttoned coat (`Coat`, an elliptical profile swept up a centre line that leans back) with braided edges,
lapels, epaulettes and turned-back cuffs, a sash knotted at the hip with a short sword through it, stockings and buckled
shoes, a tricorn (a round brim folded up along three chords).

Base: quay slabs with a mooring ring, the crate with its lid prised up, an eye in the gap, one tentacle wound round the
crowbar and another feeling its way out, and a barrel with a wax stamp on its head and belly.

Townsfolk NPC; the SRD has no customs officer, so the base carries the Guard stand-in (HP 11).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side. V(x, y, z) takes z above the base top; B(x, y, z) is the
same measured from where he stands.
"""
from detailkit import rustmodel

META = {"name": "Customs Officer", "diam": 25.0, "size": "M", "height": 28.0, "color": (84, 112, 140)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "customs officer",
        "weapons": ["short sword", "crowbar"], "gear": ["crowbar", "cargo list", "crate", "barrel"], "armor": "none",
        "features": ["tricorn hat", "brass-buttoned coat", "epaulettes", "sash", "moustache", "tentacle", "quay slabs", "mooring ring"],
        "pose": "leaning back from a crate he is prying open, a tentacle round the crowbar"}
INFO = {}


def build():
    return rustmodel.build("customs_officer", INFO)  # dnd-models/src/models/customs_officer.rs


def measure_height(m):
    """Top of the hat's crown above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/customs_officer.py",
#  "items": [
#   {"id": "detail:customs_officer", "name": "Customs Officer", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 28.0, "preview": "dnd-minis/previews/detail/customs_officer.jpg", "hp": 11, "armor_class": 16, "challenge": 0.125, "stat_block": "Guard (SRD 5.1)", "engraved": "HP 11 (Guard)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["coast", "urban"],
#     "features": ["brass-buttoned coat", "epaulettes", "mooring ring", "moustache", "quay slabs", "sash", "tentacle", "tricorn hat"],
#     "gear": ["barrel", "cargo list", "crate", "crowbar"],
#     "pose": ["leaning back from a crate he is prying open, a tentacle round the crowbar"],
#     "race": ["human"],
#     "role": ["customs officer"],
#     "weapons": ["crowbar", "short sword"]}}
#  ]}
# ///
