"""Net Mender (#1736), Medium half-elf on a 25 mm base, a new NPC: seated on a crate with the torn net over his knees, its
edge held taut with a bare toe, the needle drawn up high.

A gull on the crate behind him has found the end of his twine and is unwinding the ball. Cropped gray hair, short pointed
ears, thick cabled sweater with a rolled collar, trousers rolled to the calf, a knife stuck in the lid of the crate. Base:
wet sand, the net spread over it with a hole he has not come to yet, its rope with cork floats, a second crate, a starfish,
a scallop. He belongs to the Net Loft of the coastal village.

Engraved HP 4 (Commoner), the townsfolk stand-in: SRD 5.1 has no net mender.

Conventions: millimeters, Z up, he faces -Y, x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Net Mender", "diam": 25.0, "size": "M", "height": 28.8, "color": (124, 136, 146)}
TAGS = {"category": "npc", "race": "half-elf", "creature_type": "humanoid", "role": "net mender", "armor": "none",
        "weapons": ["none"],
        "gear": ["netting needle", "twine", "knife", "fishing net", "crates"],
        "features": ["cropped gray hair", "pointed ears", "thick sweater", "bare feet", "gull",
                     "cork floats", "torn net", "starfish"],
        "pose": "seated on a crate, the needle pulled high"}


def build():
    return rustmodel.build("net_mender")  # dnd-models/src/models/net_mender.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/net_mender.py",
#  "items": [
#   {"id": "detail:net_mender", "name": "Net Mender", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 28.8, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["coast", "urban"],
#     "features": ["bare feet", "cork floats", "cropped gray hair", "gull", "pointed ears", "starfish", "thick sweater", "torn net"],
#     "gear": ["crates", "fishing net", "knife", "netting needle", "twine"],
#     "pose": ["seated on a crate, the needle pulled high"],
#     "race": ["half-elf"],
#     "role": ["net mender"]}}
#  ]}
# ///
