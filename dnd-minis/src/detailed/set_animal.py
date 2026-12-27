"""Set animal (sha), Medium, 25 mm base: the creature of Egyptian myth that stands for the god Set, a
black, canine-bodied beast with a long, downward-curving snout, tall erect ears with squared tops and
a stiff tail forked at the end. As it is usually shown, it sits at rest, here on a low temple plinth,
forelegs straight, head high on a slender neck.

Detail pass: a living beast rather than a smooth statue.
- Body: a lean sighthound build. Shoulder blades, upper arms and elbows, wrists, ribs, a tucked-up waist, a
  ridge of spine knobs, folded thighs and hocks; a short coat lies along the body, with a hackle mane down the nape.
- Head: turned a little to its left. The snout is one continuous downward curve with nostrils, a lip line and
  cheeks; browed almond eyes with a kohl line. The ears widen from a narrow stem to a squared top and are hollow
  in front (they were a block on a stick).
- Tail: stiff, swelling to a fletched, forked tip like an arrow's.
- Collar: a broad collar of four bead rows that follows the neck and spreads over the shoulders.
- Snake: Set fights the serpent Apep every night; a small snake is pinned under the right forepaw and hangs over
  the edge of the plinth.

Base (flagstone): a plinth with a fluted cavetto cornice and roll moulding, framed panels with raised signs (ankh,
was-sceptre, water, eye) and a chipped corner; a desert sand drift banked against it, over a snapped was-sceptre.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Set animal", "diam": 25.0, "size": "M", "height": 16.0, "color": (92, 86, 80)}
TAGS = {"category": "monster", "race": "set animal", "creature_type": "monstrosity", "role": "sacred beast",
        "weapons": ["bite"], "gear": ["plinth", "broad collar"], "armor": "none",
        "features": ["canine body", "long curved snout", "square-topped ears", "forked tail", "black"], "pose": "seated, snake underpaw"}
INFO = {}


def build():
    return rustmodel.build("set_animal", INFO)  # dnd-models/src/models/set_animal.rs


def measure_height(m):
    """Top of the skull above the base top (ears excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/set_animal.py",
#  "items": [
#   {"id": "detail:set_animal", "name": "Set animal", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 16.0, "preview": "dnd-minis/previews/detail/set_animal.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["desert", "temple"],
#     "features": ["black", "canine body", "forked tail", "long curved snout", "square-topped ears"],
#     "gear": ["broad collar", "plinth"],
#     "origin": ["egyptian"],
#     "pose": ["seated, snake underpaw"],
#     "race": ["set animal"],
#     "role": ["sacred beast"],
#     "weapons": ["bite"]}}
#  ]}
# ///
