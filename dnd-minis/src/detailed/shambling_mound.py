"""Shambling Mound, Large, 50 mm base: a towering heap of rotting vegetation hauling itself out of a
swamp, hunched forward, the right arm (a twisted bundle of vines) raised high with its tendril fingers
splayed to strike, the left arm dragging through the muck, knuckles of root pressed into the mud.

The mound is a lumpy heap of mulch (overlapping ellipsoids under a large-scale noise displacement) with
a forward-slung crown. Over it run dozens of vines that follow its surface (each traced by rays from
the centre and lifted just proud of the skin), sprouting small leaves; curtains of moss and slime hang
in tapering strands from every overhang; bracket fungi stack up one flank and a few small caps grow on
the crown. In place of a face a dark maw gapes under the crown, fringed by root fangs. A sword hilt
and a boot stick out of the mass where the mound has engulfed its last victim.

Arms: bundles of five vines twisted round each other along a curved centreline, with a mossy cuff
where they leave the body; the raised hand splays into six hooked tendrils, the dragging hand sinks its
root knuckles into the mud.

Base (earth): swamp mud with a still pool, reeds and cattails, a lily pad and a half-sunk skull.

Engraved HP 136 (SRD 5.1 Shambling Mound).

Detail pass: slumped lobes, a hunched right shoulder and forked dead branches break the pear
silhouette; vines run down over the lower heap and roots spread from its foot; the maw is kept clear
of hanging moss; the arm vines are separate strands round a thin core, one or two peeling free; the
sword is half buried and the boot thrust further out with a cuff; the pool is sunk inside a raised mud
rim with flat water and drip rings; voxel 0.15 -> 0.18 (the STL was 40 MB).

Conventions: millimetres, Z up, the mound faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Shambling Mound", "diam": 50.0, "size": "L", "height": 34.0, "color": (96, 110, 72)}
TAGS = {"category": "monster", "race": "shambling mound", "creature_type": "plant", "role": "ambusher",
        "weapons": ["slam", "engulf"], "gear": ["engulfed sword", "boot", "skull"], "armor": "none",
        "features": ["vines", "moss", "fungi", "maw", "tendrils", "swamp base"],
        "pose": "hunched forward, right arm raised to strike, left arm dragging"}
INFO = {}


def build():
    return rustmodel.build("shambling_mound", INFO)  # dnd-models/src/models/shambling_mound.rs


def measure_height(m):
    """Top of the heap (crown) above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/shambling_mound.py",
#  "items": [
#   {"id": "detail:shambling_mound", "name": "Shambling Mound", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 34.0, "hp": 136, "armor_class": 15, "challenge": 5.0, "stat_block": "Shambling Mound (SRD 5.1)", "engraved": "HP 136",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["plant"],
#     "damage": ["bludgeoning"],
#     "environment": ["feywild", "forest", "jungle", "swamp"],
#     "features": ["fungi", "maw", "moss", "swamp base", "tendrils", "vines"],
#     "gear": ["boot", "engulfed sword", "skull"],
#     "immunity": ["lightning"],
#     "pose": ["hunched forward, right arm raised to strike, left arm dragging"],
#     "race": ["shambling mound"],
#     "resistance": ["cold", "fire"],
#     "role": ["ambusher"],
#     "weapons": ["engulf", "slam"]}}
#  ]}
# ///
