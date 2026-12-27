"""Lift Operator (#1777), Small NPC, 25 mm base: the cage is coming down too fast and the brake will not bite, so the gnome
hangs from its lever with all he weighs. It is not enough: both feet are off the ground, one braced against the post of
the winch, the other kicking. A marmot has settled on the lever with his lunch and watches. The warning sign in front
shows a gnome falling.

Leather cap with flying ear flaps, goggles, clenched teeth, moustache on end, bib overalls over a shirt with creased
sleeves, hobnailed boots, wrench in a loop at the hip, rag in the back pocket. Base: flagstones, a winch with a spur wheel,
cable drum, brake shoe and guide block, a signal bell on the post, an oil can knocked over.

Townsfolk NPC of the Rope Lift Station (`village:mtn_lift_station`); the SRD has no lift operator, so the base carries the
Commoner stand-in (HP 4).
"""
from detailkit import rustmodel

META = {"name": "Lift Operator", "diam": 25.0, "size": "S", "height": 23.5, "color": (150, 128, 100)}
TAGS = {"category": "npc", "race": "gnome", "creature_type": "humanoid", "role": "lift operator", "armor": "none",
        "weapons": [], "gear": ["brake lever", "geared winch", "signal bell", "wrench", "oil can", "warning sign"],
        "features": ["leather cap with ear flaps", "goggles", "moustache", "bib overalls", "hobnailed boots",
                     "marmot with a sandwich"],
        "pose": "hanging from the brake lever, both feet off the ground"}


def build():
    return rustmodel.build("lift_operator")  # dnd-models/src/models/lift_operator.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/lift_operator.py",
#  "items": [
#   {"id": "detail:lift_operator", "name": "Lift Operator", "kind": "npc", "size": "S", "base_mm": 25.0, "height_mm": 23.5, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["mountain"],
#     "features": ["bib overalls", "goggles", "hobnailed boots", "leather cap with ear flaps", "marmot with a sandwich", "moustache"],
#     "gear": ["brake lever", "geared winch", "oil can", "signal bell", "warning sign", "wrench"],
#     "pose": ["hanging from the brake lever, both feet off the ground"],
#     "race": ["gnome"],
#     "role": ["lift operator"]}}
#  ]}
# ///
