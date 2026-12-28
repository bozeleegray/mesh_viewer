"""Katawaguruma, Medium, 25 mm base: the one-wheeled cart of Japanese (Omi) folklore, a burning ox-cart wheel ridden by
a wailing woman, that rolls through the village at night. Whoever peeps out at it finds their child gone.

Second detail pass, sculpted from scratch:
- Pose: the wheel comes down hard on the shutter somebody hid behind and splits it. She rides side-saddle on the nave,
  leaning out over the lane, one foot braced on a spoke, clawing at whoever is looking; the child she has already
  taken is clutched in her other arm.
- Head: a gaunt face with hollow eyes, brows drawn up in grief and a wide open, wailing mouth with teeth; her hair
  streams back across the wheel in twisted locks and runs into the fire.
- Dress: a kimono with doubled collars, a broad obi with a cord, deep folds over the knees, and torn hems and sleeves
  that blow back with the flames.
- Wheel: a gissha wheel with a turned, iron-banded nave, squared spokes, seven felloes with open joints, iron cramps and
  nails, charred cracks along the grain, and the snapped-off stump of its axle behind.
- Fire: tongues that follow the turning rim, small ones at the front, long ones trailing.
- Base: a rutted lane with a burning track, the broken lattice shutter with the mother's poem pasted on it, a temari
  ball and a dropped straw sandal.
In FDM the spokes, strands, fingers and tongues are fewer and thicker, and the finest relief is left out.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side. The figure is built with z = 0 at the base top;
the wheel, the rider and the fire are placed in the wheel's own frame (x along the lane, trailing side positive;
-y out of the wheel's face; origin at the nave).
"""
from detailkit import rustmodel

META = {"name": "Katawaguruma", "diam": 25.0, "size": "M", "height": 23.0, "color": (150, 84, 52)}
TAGS = {"category": "monster", "race": "katawaguruma", "creature_type": "undead", "role": "burning wheel",
        "weapons": [], "gear": ["cartwheel", "swaddled child", "broken shutter", "temari ball", "straw sandal"], "armor": "none",
        "features": ["flaming wheel", "wailing woman", "streaming hair", "kimono", "claws"],
        "pose": "riding side-saddle on the nave of a burning wheel, clawing at the viewer, a stolen child in her arm"}
INFO = {}


def build():
    return rustmodel.build("katawaguruma", INFO)  # dnd-models/src/models/katawaguruma.rs


def measure_height(m):
    """Top of her hair above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/katawaguruma.py",
#  "items": [
#   {"id": "detail:katawaguruma", "name": "Katawaguruma", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 23.0, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["urban"],
#     "features": ["claws", "flaming wheel", "kimono", "streaming hair", "wailing woman"],
#     "gear": ["broken shutter", "cartwheel", "straw sandal", "swaddled child", "temari ball"],
#     "origin": ["japanese"],
#     "pose": ["riding side-saddle on the nave of a burning wheel, clawing at the viewer, a stolen child in her arm"],
#     "race": ["katawaguruma"],
#     "role": ["burning wheel"]}}
#  ]}
# ///
