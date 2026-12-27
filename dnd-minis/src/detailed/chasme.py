"""Chasme, Large, 50 mm base: a fly demon of the Abyss come down off a broken parapet onto a sentry its drone has
put to sleep.

It clings head down: hind feet hooked over the wall, front feet on the paving either side of the sleeper, the horned
proboscis poised over his chest and two small barbed arms reaching for him.

Head: bulging faceted eyes in a gaunt, half-human face with a heavy brow; a ridged, horn-like proboscis where the nose
should be; a slack, needle-toothed mouth under it; short antennae.
Body: a bristled, humped thorax, a bare ribbed breast and a bloated abdomen of lapped plates curling over the wall.
Wings: two, raised and swept back, with a thick leading vein, raised veins on both faces and a tattered trailing edge.
Limbs: four long `arthro` legs with spurs and hooked double claws; two short arms ending in hooks.

Base (flagstone): a breached wall of coursed blocks, fallen stones, the sentry on his back in mail and a tabard with
his spear beside him, and his lantern tipped over.

No SRD stat block, so the base is engraved with the name only. Size (Large), the proboscis, the wall climbing and the
drone are from the summary at https://www.aidedd.org/monster/chasme; the pose and scene are original.

Conventions: millimetres, Z up, the front faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Chasme", "diam": 50.0, "size": "L", "height": 25.0, "color": (138, 128, 104)}
TAGS = {"category": "monster", "race": "chasme", "creature_type": "fiend", "role": "flyer",
        "weapons": ["proboscis", "claws"], "gear": ["none"], "armor": "none",
        "features": ["wings", "horned proboscis", "faceted eyes", "bloated abdomen", "four legs", "hooked arms",
                     "sleeping sentry", "broken wall"],
        "pose": "climbing head down off a broken wall over a sleeping sentry"}
INFO = {}


def build():
    return rustmodel.build("chasme", INFO)  # dnd-models/src/models/chasme.rs


def measure_height(m):
    """Top of the humped back, without bristles or wings, above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/chasme.py",
#  "items": [
#   {"id": "detail:chasme", "name": "Chasme", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 25.0, "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "environment": ["abyss"],
#     "features": ["bloated abdomen", "broken wall", "faceted eyes", "four legs", "hooked arms", "horned proboscis", "sleeping sentry", "wings"],
#     "pose": ["climbing head down off a broken wall over a sleeping sentry"],
#     "race": ["chasme"],
#     "role": ["flyer"],
#     "weapons": ["claws", "proboscis"]}}
#  ]}
# ///
