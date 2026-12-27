"""Infernal Citadel (#229), batch 2: three towers of the infernal set.

  hell_obelisk           Infernal Obelisk (#236, 1x1): basalt pillar of law on a stepped plinth. Chained figures in high
                         relief on the four faces of the die, claw horns at its corners, four faces of invented marks,
                         glowing cracks down the edges, and a tip that seems to float on a pin hidden among shards.
  hell_summoning_tower   Summoning Tower (#235, 2x2): square devil tower in three prints. Ground floor with a barred
                         binding cell, a library above it, and an open platform with a carved summoning circle between
                         four horned pillars hung with chains. An outside stair climbs three faces to the platform.
  hell_bone_spire        Bone Spire (#233, 2x2): demon tower grown from bone and sinew in four prints. Eight ribs wind up
                         the wall through every storey; a toothed mouth is the door, an eye looks out of the middle
                         level, and cocoons and cages hang from claw arms at the four corners.

The infernal parts shared with the rest of the set come from `hell_kit.py`.

Units mm, Z up, front = -Y. Every piece is centred on its plate.
"""
from detailkit import rustmodel


def obelisk():
    return rustmodel.pieces("hell_obelisk")


def summoning_tower():
    return rustmodel.pieces("hell_summoning_tower")


summoning_tower.open_view = ((), ("platform",), ("platform", "library"))
summoning_tower.open_el = 62.0


def bone_spire():
    return rustmodel.pieces("hell_bone_spire")


bone_spire.open_view = (("crown",), ("crown", "top"), ("crown", "top", "middle"))
bone_spire.open_el = 62.0

HELL_TOWERS = {
    "hell_bone_spire": ("Bone Spire", (2, 2), bone_spire),
    "hell_summoning_tower": ("Summoning Tower", (2, 2), summoning_tower),
    "hell_obelisk": ("Infernal Obelisk", (1, 1), obelisk),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/hell_towers.py",
#  "items": [
#   {"id": "village:hell_bone_spire", "name": "Bone Spire", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/hell_bone_spire.jpg", "function": "bone_spire",
#    "tags": {
#     "environment": ["nine-hells", "urban"],
#     "set": ["infernal"]}},
#   {"id": "village:hell_obelisk", "name": "Infernal Obelisk", "kind": "building", "grid_w": 1, "grid_h": 1, "preview": "dnd-minis/previews/village/hell_obelisk.jpg", "function": "obelisk",
#    "tags": {
#     "environment": ["nine-hells", "urban"],
#     "set": ["infernal"]}},
#   {"id": "village:hell_summoning_tower", "name": "Summoning Tower", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/hell_summoning_tower.jpg", "function": "summoning_tower",
#    "tags": {
#     "environment": ["nine-hells", "urban"],
#     "set": ["infernal"]}}
#  ]}
# ///
