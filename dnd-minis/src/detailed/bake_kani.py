"""Bake-kani, Medium, 25 mm base: the monster crab of Japanese (Yamanashi) folklore. It haunts a ruined mountain temple in
the guise of a monk and puts a riddle to every priest who stays the night, killing those who cannot answer, until one
names it ("two big feet, eight small, walking sideways, eyes turned to the heavens") and strikes it with his tokko.

Second detail pass, sculpted from scratch:
- Pose: the moment it is found out. It has reared upright on eight splayed legs like a man standing, belly to the
  viewer, the great crusher claw thrown up wide open; the other claw has just snapped the priest's ringed staff.
- Shell: a broad carapace with domed regions, grooves, tubercles and a saw-toothed margin; below, a jointed belly flap,
  plated breast and mouthparts frothing with bubbles. The eyes stand on stalks and look to the heavens.
- Story: the bronze tokko stands in the shell where it struck, with cracks running out from it.
- Disguise: a monk's patchwork kesa still slung over the left shoulder and round the body, its torn end hanging behind.
- Base: the rotten boards of the temple veranda, smashed through to the ground at the front, with an earlier guest's
  skull and prayer beads, the butt of the snapped staff, a fallen candle stand and a broken shoji screen.
In FDM the spines, teeth, beads and staff are thicker and fewer, and the small tubercles, bubbles and grain are left out.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
from detailkit import rustmodel

META = {"name": "Bake-kani", "diam": 25.0, "size": "M", "height": 25.7, "color": (150, 60, 40)}
TAGS = {"category": "monster", "race": "bake_kani", "creature_type": "monstrosity", "role": "riddling monster",
        "weapons": [], "gear": ["kesa", "tokko", "ringed staff", "prayer beads", "candle stand", "shoji frame"], "armor": "none",
        "features": ["giant crab", "carapace", "raised pincers", "serrated chelae", "eye stalks", "frothing mouth",
                     "patchwork monk's kesa", "cracked shell", "broken veranda", "fallen shoji", "skull"],
        "pose": "reared upright, crusher claw raised, snapping a priest's staff"}
INFO = {}


def build():
    return rustmodel.build("bake_kani", INFO)  # dnd-models/src/models/bake_kani.rs


def measure_height(m):
    """Tip of the raised claw above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bake_kani.py",
#  "items": [
#   {"id": "detail:bake_kani", "name": "Bake-kani", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.7, "preview": "dnd-minis/previews/detail/bake_kani.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["mountain", "ruins", "temple"],
#     "features": ["broken veranda", "carapace", "cracked shell", "eye stalks", "fallen shoji", "frothing mouth", "giant crab", "patchwork monk's kesa", "raised pincers", "serrated chelae", "skull"],
#     "gear": ["candle stand", "kesa", "prayer beads", "ringed staff", "shoji frame", "tokko"],
#     "origin": ["japanese"],
#     "pose": ["reared upright, crusher claw raised, snapping a priest's staff"],
#     "race": ["bake_kani"],
#     "role": ["riddling monster"]}}
#  ]}
# ///
