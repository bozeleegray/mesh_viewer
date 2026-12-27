"""Kiyohime, Large, 50 mm base: the serpent-demon of the Dojoji legend. Spurned by the monk Anchin, the
girl Kiyohime pursued him, swam a river and turned into a great serpent; Anchin hid under the temple bell of
Dojo-ji, and she coiled round the bell and burned him alive inside it with her fury. A great bronze temple bell
lies on the temple flagstones, its hanging dragon-loop on top; the serpent's coils wrap round it three
times, and from the top rises her upper body with a hannya face: horns, a wide fanged mouth, wild hair and a
kimono torn into scales.

Built directly as one signed-distance field in the 50 mm frame: the bell (a flared bronze shell with a
rounded crown, the dragon-head hanging loop, raised bands, a grid of nipple bosses in panels, two striking
pads), the serpent (a thick scaled body spiralling three turns round the bell and trailing off on the
stones, belly plates), the woman (kimono torso with crossed collar and sleeves, clawed hands gripping the
bell's crown, a hannya head with long horns, glaring eyes, a wide jaw with fangs, wild hair),.

Base (flagstone): a temple courtyard.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Kiyohime", "diam": 50.0, "size": "L", "height": 32.0, "color": (110, 130, 100)}
TAGS = {"category": "monster", "race": "kiyohime", "creature_type": "monstrosity", "role": "avenger",
        "weapons": [], "gear": ["temple bell"], "armor": "none",
        "features": ["serpent body", "scales", "hannya face", "horns", "coiled round a bell"],
        "pose": "coiled three times round a temple bell, rearing from its crown"}
INFO = {}


def build():
    return rustmodel.build("kiyohime", INFO)  # dnd-models/src/models/kiyohime.rs


def measure_height(m):
    """Top of the horns above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/kiyohime.py",
#  "items": [
#   {"id": "detail:kiyohime", "name": "Kiyohime", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 32.0, "preview": "dnd-minis/previews/detail/kiyohime.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["temple"],
#     "features": ["coiled round a bell", "hannya face", "horns", "scales", "serpent body"],
#     "gear": ["temple bell"],
#     "origin": ["japanese"],
#     "pose": ["coiled three times round a temple bell, rearing from its crown"],
#     "race": ["kiyohime"],
#     "role": ["avenger"]}}
#  ]}
# ///
