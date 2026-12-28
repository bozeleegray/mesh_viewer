"""Magistrate (#1689), Medium NPC, 25 mm base: an elderly judge risen from the bench to pass sentence, the gavel swung high,
her left hand flat on the open law book. The accused sits on a stack of statutes with the evidence still in its paws: a
mouse, up for the theft of the cheese that lies before the court as an exhibit.

Soft square cap with a silk knot, white hair drawn back to a coiled knot, lined face with the brows drawn down. Full robe
open over a buttoned dress, fur down both edges and round the collar, two white bands at the throat, chain of office with a
medallion. Base: tiled floor, the boarded platform of the bench, a paneled lectern with a carved pair of scales, standing
scales gone down on the side with the coins, two rolled writs, one of them sealed, and the gnawed wedge of cheese.

NPC of the Courthouse (`village:capital_courthouse`); the SRD has no magistrate, so the base carries the Noble stand-in
(HP 9).
"""
from detailkit import rustmodel

META = {"name": "Magistrate", "diam": 25.0, "size": "M", "height": 25.0, "color": (120, 60, 62)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "magistrate", "armor": "none",
        "weapons": [], "gear": ["gavel", "law book", "sealed writ", "chain of office", "scales", "lectern", "scroll"],
        "features": ["flat cap", "robe", "fur collar", "hair in a knot", "wrinkles", "mouse", "cheese"],
        "pose": "gavel raised to pass sentence, the other hand on the open law book"}


def build():
    return rustmodel.build("magistrate")  # dnd-models/src/models/magistrate.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/magistrate.py",
#  "items": [
#   {"id": "detail:magistrate", "name": "Magistrate", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "hp": 9, "armor_class": 15, "challenge": 0.125, "stat_block": "Noble (SRD 5.1)", "engraved": "HP 9 (Noble)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["urban"],
#     "features": ["cheese", "flat cap", "fur collar", "hair in a knot", "mouse", "robe", "wrinkles"],
#     "gear": ["chain of office", "gavel", "law book", "lectern", "scales", "scroll", "sealed writ"],
#     "pose": ["gavel raised to pass sentence, the other hand on the open law book"],
#     "race": ["human"],
#     "role": ["magistrate"]}}
#  ]}
# ///
