"""Nuribotoke, Medium, 25 mm base: the lacquered buddha of Japanese folklore (Sawaki Suushi), a yokai that bursts out
of a family's neglected household Buddhist altar at night: a pot-bellied figure the colour of black lacquer, with a
catfish-like tail, whose eyeballs dangle out of their sockets on long stalks, swinging as it moves. It leans far out
of the open doors of a butsudan altar cabinet, arms spread (its left hand gripping a pillar), eyes dangling to its
belly, a scaled catfish tail spilling out over the stand onto the floor, the altar's offerings knocked askew.

Built directly as one signed-distance field in the 25 mm frame: a butsudan cabinet on a moulded stand, with fielded
lacquer panels on its sides and back, round front pillars with ring mouldings, a carved transom of cloud scrolls and
a flaming jewel over the opening, an arched roof, and two open doors with fielded panels, carved lotus panels and
corner fittings; inside, stepped altar tiers with lipped fronts and, on the top tier, a small seated Buddha on a
lotus pedestal before a mandorla and halo. The nuribotoke: a smooth, pot-bellied black body with a navel and
haunches resting on the stand, leaning far out of the cabinet, short arms spread with stubby fingers, a bald round head
with empty sockets and two eyeballs hanging on long, sagging, swaying optic stalks with veins, a wide grin, and a
tapering catfish tail in overlapping scales with a dorsal and an anal fin, ending in a rayed fin fan; a candle
stand, an incense burner, a rice offering bowl and a bell knocked over.

Base (flagstone): a tatami room.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Nuribotoke", "diam": 25.0, "size": "M", "height": 17.0, "color": (40, 40, 45)}
TAGS = {"category": "monster", "race": "nuribotoke", "creature_type": "undead", "role": "altar yokai",
        "weapons": [], "gear": ["butsudan altar", "lotus pedestal buddha", "offerings"], "armor": "none",
        "features": ["black lacquer body", "pot belly", "dangling eyeballs", "veined optic stalks",
                     "scaled catfish tail", "tail fin fan", "butsudan altar", "gilded carvings"],
        "pose": "leaning far out of a household altar, eyes dangling"}
INFO = {}


def build():
    return rustmodel.build("nuribotoke", INFO)  # dnd-models/src/models/nuribotoke.rs


def measure_height(m):
    """Top of the altar cabinet above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/nuribotoke.py",
#  "items": [
#   {"id": "detail:nuribotoke", "name": "Nuribotoke", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 17.0, "preview": "dnd-minis/previews/detail/nuribotoke.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["urban"],
#     "features": ["black lacquer body", "butsudan altar", "dangling eyeballs", "gilded carvings", "pot belly", "scaled catfish tail", "tail fin fan", "veined optic stalks"],
#     "gear": ["butsudan altar", "lotus pedestal buddha", "offerings"],
#     "origin": ["japanese"],
#     "pose": ["leaning far out of a household altar, eyes dangling"],
#     "race": ["nuribotoke"],
#     "role": ["altar yokai"]}}
#  ]}
# ///
