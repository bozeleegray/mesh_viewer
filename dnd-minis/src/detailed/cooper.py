"""Cooper (#1711), Medium NPC, 25 mm base: a dwarf cooper about to drive a hoop down a half-raised barrel, hammer up,
the driver set on the hoop. The cat that was asleep in the barrel has just found out.

Sleeveless shirt, thick apron with crossed straps, forked beard bound with rings, croze in the belt. Base: barrel with
splayed staves, fire basket, waiting staves, spare hoops, curls of shaved wood.

Townsfolk NPC of the Cooper's Shop (`village:rustic_cooper`); the SRD has no cooper, so the base carries the Commoner
stand-in (HP 4).
"""
from detailkit import rustmodel

META = {"name": "Cooper", "diam": 25.0, "size": "M", "height": 17.6, "color": (150, 122, 92)}
TAGS = {"category": "npc", "race": "dwarf", "creature_type": "humanoid", "role": "cooper", "armor": "none",
        "weapons": ["hammer"], "gear": ["hoop driver", "croze", "barrel", "fire basket", "iron hoops", "staves"],
        "features": ["forked beard", "apron", "bare arms", "cat in the barrel"],
        "pose": "hammer raised to drive a hoop down a half-raised barrel"}


def build():
    return rustmodel.build("cooper")  # dnd-models/src/models/cooper.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/cooper.py",
#  "items": [
#   {"id": "detail:cooper", "name": "Cooper", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 17.6, "preview": "dnd-minis/previews/detail/cooper.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["apron", "bare arms", "cat in the barrel", "forked beard"],
#     "gear": ["barrel", "croze", "fire basket", "hoop driver", "iron hoops", "staves"],
#     "pose": ["hammer raised to drive a hoop down a half-raised barrel"],
#     "race": ["dwarf"],
#     "role": ["cooper"],
#     "weapons": ["hammer"]}}
#  ]}
# ///
