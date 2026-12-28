"""Taotie, Large, 50 mm base: the glutton of Chinese myth, whose mask is cast on bronze ritual vessels: raised
eyes, curled horns, a central flange and no lower jaw. The Lüshi Chunqiu says the taotie on the Zhou bronzes
has a head but no body: it was devouring a man, and before it could swallow him the harm reached its own body.
Here the mask has come alive at that moment, dragging itself over a temple floor on two clawed forelegs with
the man half down its throat and its own neck ending in a torn stump.

Detail pass (modelled from scratch; it was a ball with a face on the front):
- Head: one swept form (`Bronze`) from the brow to the stump, cast all over in raised square thunder-pattern
  spirals that follow the form, twice as large on the narrow neck. Hooked flanges run from the nose over the crown and
  down the nape; bulging ringed eyes with drilled pupils under brows that end in volutes; volute horns with
  raised rings; leaf ears; a mane of hooked locks; an upper lip that curls out into scrolls over fangs.
- Forelegs: the claws that flank the mask on the bronzes, scaled, one flat on the floor, one on a cauldron.
- Stump: a ragged edge of torn hide, a hollow throat, and the last vertebrae trailing out of it.
- Base (flagstone): the man in a crossed-collar robe clawing at the floor, a tripod ding on its side with the
  meat and bones spilled out of it, his dagger-axe, a stone altar with a wine beaker, and a fallen bell.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Taotie", "diam": 50.0, "size": "L", "height": 20.0, "color": (122, 132, 104)}
TAGS = {"category": "monster", "race": "taotie", "creature_type": "aberration", "role": "devourer",
        "weapons": ["bite", "claws", "horns"], "gear": ["ding", "wine beaker", "bell", "dagger-axe"], "armor": "none",
        "features": ["bodiless head", "no lower jaw", "raised eyes", "volute horns", "thunder pattern", "bronze",
                     "central flange", "fangs", "torn neck", "half-swallowed victim"],
        "pose": "dragging itself forward on two forelegs, swallowing a man"}
INFO = {}


def build():
    return rustmodel.build("taotie", INFO)  # dnd-models/src/models/taotie.rs


def measure_height(m):
    """Crown of the head above the base top (flanges and horns excluded)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/taotie.py",
#  "items": [
#   {"id": "detail:taotie", "name": "Taotie", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 20.0, "preview": "dnd-minis/previews/detail/taotie.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "environment": ["temple"],
#     "features": ["bodiless head", "bronze", "central flange", "fangs", "half-swallowed victim", "no lower jaw", "raised eyes", "thunder pattern", "torn neck", "volute horns"],
#     "gear": ["bell", "dagger-axe", "ding", "wine beaker"],
#     "origin": ["chinese"],
#     "pose": ["dragging itself forward on two forelegs, swallowing a man"],
#     "race": ["taotie"],
#     "role": ["devourer"],
#     "weapons": ["bite", "claws", "horns"]}}
#  ]}
# ///
