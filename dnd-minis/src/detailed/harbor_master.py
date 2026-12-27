"""Harbor Master (#1734), Medium NPC, 25 mm base: up on a bollard at the edge of the quay, waving a ship off with a
rolled chart and bawling after it. A gull has settled on her bicorne and screams along.

Bicorne worn athwart with a cockade, long naval coat open over breeches and turned-down boots, epaulettes, neckcloth,
hair tied in a queue that streams in the wind. Spyglass clamped under the left arm, tide book on a strap from the sash.
Base: quay stones with water below the edge, the bollard with a mooring line, a coil of rope, a signal flag.

NPC of the Harbor Master's Office (`village:coast_harbormaster`); the SRD has no harbor master, so the base carries the
Noble stand-in (HP 9).
"""
from detailkit import rustmodel

META = {"name": "Harbor Master", "diam": 25.0, "size": "M", "height": 33.5, "color": (92, 112, 142)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "harbor master", "armor": "none",
        "weapons": [], "gear": ["spyglass", "rolled chart", "tide book"],
        "features": ["bicorne with cockade", "long naval coat", "epaulettes", "hair streaming in the wind",
                     "gull on the hat", "bollard with mooring line", "coil of rope", "signal flag", "quay edge"],
        "pose": "standing on a bollard, waving a ship off with a rolled chart"}


def build():
    return rustmodel.build("harbor_master")  # dnd-models/src/models/harbor_master.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/harbor_master.py",
#  "items": [
#   {"id": "detail:harbor_master", "name": "Harbor Master", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 33.5, "preview": "dnd-minis/previews/detail/harbor_master.jpg", "hp": 9, "armor_class": 15, "challenge": 0.125, "stat_block": "Noble (SRD 5.1)", "engraved": "HP 9 (Noble)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["coast", "urban"],
#     "features": ["bicorne with cockade", "bollard with mooring line", "coil of rope", "epaulettes", "gull on the hat", "hair streaming in the wind", "long naval coat", "quay edge", "signal flag"],
#     "gear": ["rolled chart", "spyglass", "tide book"],
#     "pose": ["standing on a bollard, waving a ship off with a rolled chart"],
#     "race": ["human"],
#     "role": ["harbor master"]}}
#  ]}
# ///
