"""Bakunawa, Large, 50 mm base: the moon-eating sea dragon of Philippine (Visayan) mythology, which rises from the
sea to swallow the moon and so causes eclipses. The tales give it a mouth the size of a lake, whiskers, gills and two
pairs of wings, a large one and a smaller one further down the body; villagers beat pots and gongs to make it spit
the moon out.

It has reared out of a heaving sea with the full moon wedged between its jaws, the teeth cracking the crust. The
wings are spread behind the head, three coils arch out of the water behind it, and the tail ends in a fluke. In front of
it two villagers in an outrigger boat (bangka) beat a gong at it.

Built as one signed-distance field in the 50 mm frame:
- `Body`: the neck and the coils are swept along splines and textured in the body's own frame (arc length along the
  spine, angle round it): lapped scale rows, a band of belly plates and a webbed dorsal sail with raked rays.
- `_wing`: jointed arm, finger rays and billowing membrane panels (`membrane.membrane_ops`).
- `_moon`: a sphere with raised-rim craters, low maria and cracks running from the tooth marks.
- `_sea_height`: a continuous swell over the whole base with ripple rings round every place the body breaks the surface.

Base: the sea covers it and rolls down to the rim. Mythological creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. `W` is the mean sea level.
"""
from detailkit import rustmodel

META = {"name": "Bakunawa", "diam": 50.0, "size": "L", "height": 30.0, "color": (40, 70, 80)}
TAGS = {"category": "monster", "race": "bakunawa", "creature_type": "dragon", "role": "devourer",
        "weapons": ["bite"], "gear": [], "armor": "scale",
        "features": ["sea serpent", "moon", "wings", "fins", "horns", "whiskers", "waves", "outrigger boat"],
        "pose": "reared out of the sea with the moon in its jaws"}
INFO = {}


def build():
    return rustmodel.build("bakunawa", INFO)  # dnd-models/src/models/bakunawa.rs


def measure_height(m):
    """Crown of the head above the base top (horns and wings excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bakunawa.py",
#  "items": [
#   {"id": "detail:bakunawa", "name": "Bakunawa", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 30.0, "preview": "dnd-minis/previews/detail/bakunawa.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["scale"],
#     "creature_type": ["dragon"],
#     "environment": ["water"],
#     "features": ["fins", "horns", "moon", "outrigger boat", "sea serpent", "waves", "whiskers", "wings"],
#     "origin": ["philippine"],
#     "pose": ["reared out of the sea with the moon in its jaws"],
#     "race": ["bakunawa"],
#     "role": ["devourer"],
#     "weapons": ["bite"]}}
#  ]}
# ///
