"""Smuggler (#1742), Medium human on a 25 mm base, a new NPC: crouched beside his kegs, he shuts the slide of his dark lantern
at a noise from the beach and stares over the head of what made it.

The noise is a hermit crab. It has moved into a silver goblet of his and is leaving with it, one claw holding up a coin. His
left hand is on the bar of the slide, which already covers half the window; the right one is on the knife that hangs from his
belt. Teeth clenched, neckerchief up over the chin, knitted cap with a bobble, collar turned up. The right front of the long
coat has swung open and shows what he sells: a bottle and spoons in the pockets of the lining, a watch on a chain. Purse, sea
boots. Base: wet cave rock with a puddle, the lantern on a keg marked with two crosses, a second keg roped under sailcloth, a
starfish, a boulder with barnacles, dripstone. He belongs to the Smugglers' Cave of the coastal village.

Engraved HP 11 (Bandit), the stand-in named in the issue: the SRD has no smuggler.

Conventions: millimeters, Z up, he faces -Y, x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Smuggler", "diam": 25.0, "size": "M", "height": 27.4, "color": (74, 84, 104)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "smuggler", "armor": "none",
        "weapons": ["knife"],
        "gear": ["dark lantern", "knife", "purse", "kegs", "contraband"],
        "features": ["long coat", "knitted cap", "neckerchief", "hermit crab", "goblet", "starfish"],
        "pose": "crouched, closing a lantern"}


def build():
    return rustmodel.build("smuggler")  # dnd-models/src/models/smuggler.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/smuggler.py",
#  "items": [
#   {"id": "detail:smuggler", "name": "Smuggler", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 27.4, "hp": 11, "armor_class": 12, "challenge": 0.125, "stat_block": "Bandit (SRD 5.1)", "engraved": "HP 11 (Bandit)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["coast", "urban"],
#     "features": ["goblet", "hermit crab", "knitted cap", "long coat", "neckerchief", "starfish"],
#     "gear": ["contraband", "dark lantern", "kegs", "knife", "purse"],
#     "pose": ["crouched, closing a lantern"],
#     "race": ["human"],
#     "role": ["smuggler"],
#     "weapons": ["knife"]}}
#  ]}
# ///
