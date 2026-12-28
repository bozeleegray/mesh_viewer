"""Gashadokuro, Large, 50 mm base: the "starving skeleton" of Japanese folklore, a giant made from the
gathered bones of those who died unburied. It bursts waist-deep out of a mass grave, leaning over the
viewer: the left hand is planted with its fingers dug into the soil, the right swings down over its head,
and the jaw gapes. The human skulls on the mound are about a third of the width of its own.

Figure (every bone is modelled here, in one field):
- Skull (`_skull`): cranium with pinched temples, brow ridges, slanted sockets, pear-shaped nose opening,
  cheek arches, separate teeth, zigzag sutures, a hole broken in the crown, and a hinged lower jaw.
- Spine: a vertebra every 1.75 mm with a body, a spinous process and transverse processes.
- Ribcage: nine pairs of flattened ribs, five of them meeting the sternum; two ribs are snapped off.
- Shoulders: scapulae with a raised spine, S-curved collarbones.
- Arms (`_arm`) and hands (`_hand`): a separate radius and ulna, wrist bones, and jointed fingers with claws.
- Hip bones breaking through the mound.

Ground (`Ground`, a height function that also seats every prop): plates of soil heaved up and tilted round
the hole, radial cracks, and furrows behind the planted fingers.
Props: human skulls and long bones, a toppled five-ring gravestone (gorinto), wooden grave slats (sotoba),
a samurai helmet, a sword stuck in the ground and broken stones.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Gashadokuro", "diam": 50.0, "size": "L", "height": 38.5, "color": (206, 198, 176)}
TAGS = {"category": "monster", "race": "gashadokuro", "creature_type": "undead", "role": "brute",
        "weapons": ["claws", "bite"], "gear": [], "armor": "none",
        "features": ["giant skeleton", "skull", "ribcage", "bone hands", "emerging from earth"],
        "pose": "rising from the earth, reaching"}
INFO = {}


def build():
    return rustmodel.build("gashadokuro", INFO)  # dnd-models/src/models/gashadokuro.rs


def measure_height(m):
    """Top of the skull above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/gashadokuro.py",
#  "items": [
#   {"id": "detail:gashadokuro", "name": "Gashadokuro", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 38.5, "preview": "dnd-minis/previews/detail/gashadokuro.jpg", "hp_note": "Undead", "engraved": "Undead",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["grassland", "tomb"],
#     "features": ["bone hands", "emerging from earth", "giant skeleton", "ribcage", "skull"],
#     "origin": ["japanese"],
#     "pose": ["rising from the earth, reaching"],
#     "race": ["gashadokuro"],
#     "role": ["brute"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
