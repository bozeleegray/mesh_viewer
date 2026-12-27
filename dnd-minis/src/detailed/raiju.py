"""Raiju, Medium, 25 mm base: the thunder beast of Japanese folklore, the companion of the thunder god
Raijin, a lithe wolf- or weasel-like animal made of lightning that leaps down with the bolt during storms and
leaves claw marks on the trees it strikes. It crouches snarling on the stump of a tree it has just split,
its fur bristling in spikes, crackling bolts forking off its back and legs, its tail a jagged zigzag of
lightning, the stump scorched and torn open beneath its claws.

Built directly as one signed-distance field in the 25 mm frame: a split, charred stump (two halves leaning
apart, a burnt splintered crown, claw gouges, roots); a lean crouched beast (deep chest, tucked belly,
haunches, four legs with clawed paws gripping the stump, a long wolf-weasel head with pricked ears, a
snarling jaw with fangs) with bristling spike tufts along its back and cheeks, a zigzag lightning tail and
forked bolts crackling off its body; scorched ground with a few smoking embers.

Base (earth): scorched ground.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Raiju", "diam": 25.0, "size": "M", "height": 17.0, "color": (90, 110, 150)}
TAGS = {"category": "monster", "race": "raiju", "creature_type": "elemental", "role": "storm beast",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["lightning body", "zigzag tail", "bristling fur", "split stump"],
        "pose": "crouched snarling on a lightning-split stump"}
INFO = {}


def build():
    return rustmodel.build("raiju", INFO)  # dnd-models/src/models/raiju.rs


def measure_height(m):
    """Top of the lightning tail or the ears, whichever is higher, above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/raiju.py",
#  "items": [
#   {"id": "detail:raiju", "name": "Raiju", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 17.0, "preview": "dnd-minis/previews/detail/raiju.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "environment": ["forest"],
#     "features": ["bristling fur", "lightning body", "split stump", "zigzag tail"],
#     "origin": ["japanese"],
#     "pose": ["crouched snarling on a lightning-split stump"],
#     "race": ["raiju"],
#     "role": ["storm beast"]}}
#  ]}
# ///
