"""Nothic, Medium, 25 mm base: an aberration of the Underdark, once a scholar, warped by a secret that was never
meant to be read. One huge lidded eye fills its face. It crouches over a grimoire left open on a broken stone
plinth, its left claws spread on the page, and has just looked up: the right hand is raised, talons open.

Head: a bulbous skull hung low in front of the hunched shoulders; the eye in heavy wrinkled lids, with a raised
iris ring, radial iris grooves (resin) and a sunken pupil; under it a wide lipless mouth of crooked fangs.
Body: starved ribs, a hollow belly, a spine of knobs, and a crest of curved quills from the brow down the back.
Limbs: overlong stringy arms with the ghoul's knuckled hands (`ghoul._hand`), and bent legs on the balls of
long three-toed feet. Warty hide.

Base (flagstone): the plinth and the open book with written lines, a rolled scroll, a candle stub in its wax on a
closed book, and broken stones.

No SRD stat block, so the base is engraved with the name only. Size (Medium) and habitat are from the stat block
summary at https://www.aidedd.org/monster/nothic; the pose and the scene are original.

Conventions: millimetres, Z up, the front faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Nothic", "diam": 25.0, "size": "M", "height": 24.0, "color": (122, 116, 142)}
TAGS = {"category": "monster", "race": "nothic", "creature_type": "aberration", "role": "lore seeker",
        "weapons": ["claws", "gaze"], "gear": ["grimoire", "scroll", "candle"], "armor": "none",
        "features": ["single huge eye", "quill crest", "fanged mouth", "long arms", "gaunt", "warty hide"],
        "pose": "crouched over an open grimoire, one clawed hand raised"}
INFO = {}


def build():
    return rustmodel.build("nothic", INFO)  # dnd-models/src/models/nothic.rs


def measure_height(m):
    """Top of the skull, without the quills, above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/nothic.py",
#  "items": [
#   {"id": "detail:nothic", "name": "Nothic", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 24.0, "preview": "dnd-minis/previews/detail/nothic.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "environment": ["caves", "underdark"],
#     "features": ["fanged mouth", "gaunt", "long arms", "quill crest", "single huge eye", "warty hide"],
#     "gear": ["candle", "grimoire", "scroll"],
#     "pose": ["crouched over an open grimoire, one clawed hand raised"],
#     "race": ["nothic"],
#     "role": ["lore seeker"],
#     "weapons": ["claws", "gaze"]}}
#  ]}
# ///
