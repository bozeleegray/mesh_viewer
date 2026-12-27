"""Hyakume, Medium, 25 mm base: the hundred-eyed yokai of Japanese folklore, a round, fleshy creature covered
in eyes that lives in temple precincts and keeps watch at night; if someone approaches, an eye flies off and
clings to them. It squats under the eaves of a temple gate on its stubby legs, a lump of furred flesh studded
with eyes of every size all staring different ways, one eye floating loose above it on a wisp, a pair of
stubby clawed hands planted on the stone step.

Built directly as one signed-distance field in the 25 mm frame: a squat, lumpy, furred body (noise-displaced
ellipsoids with a fur ripple), about seventy eyes placed over its surface by a Fibonacci spiral (each a
socket, lids, eyeball, iris and pupil, sized and aimed at random), stubby legs and hands with claws; the
loose eye on a smoke wisp; a temple gate pillar on a stone base and a granite step.

Base (flagstone): a temple precinct.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Hyakume", "diam": 25.0, "size": "M", "height": 14.0, "color": (170, 120, 110)}
TAGS = {"category": "monster", "race": "hyakume", "creature_type": "aberration", "role": "watcher",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["hundred eyes", "fleshy furred body", "flying eye"],
        "pose": "squatting by a temple gate pillar, eyes staring every way"}
INFO = {}


def build():
    return rustmodel.build("hyakume", INFO)  # dnd-models/src/models/hyakume.rs


def measure_height(m):
    """Top of the loose eye or the body, whichever is higher, above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hyakume.py",
#  "items": [
#   {"id": "detail:hyakume", "name": "Hyakume", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 14.0, "preview": "dnd-minis/previews/detail/hyakume.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "environment": ["temple"],
#     "features": ["fleshy furred body", "flying eye", "hundred eyes"],
#     "origin": ["japanese"],
#     "pose": ["squatting by a temple gate pillar, eyes staring every way"],
#     "race": ["hyakume"],
#     "role": ["watcher"]}}
#  ]}
# ///
