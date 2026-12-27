"""Hitotsume-kozo, Small, 25 mm base: the one-eyed boy of Japanese folklore, a harmless yokai in the shape
of a small shaven-headed temple boy who appears on dark roads and in empty rooms, startles people with his
single great eye and a lick of his long tongue, and runs off. He stands on tall wooden geta on the
flagstones of a temple yard, both hands up beside his head to spook the viewer, the wide sleeves of his
short kimono hanging from his forearms, his tongue lolling down over his chin. The temple broom he was
meant to be sweeping with lies on the ground beside a scatter of maple leaves.

Built directly as one signed-distance field in the 25 mm frame: geta with two teeth and thongs, bare
shins and feet, a short kimono (Dress) hanging straight, its left front panel overlapping the right with a
visible edge, crossed lapels and an obi tied in a bow at the back; the sleeves slide back from the raised
arms, so bare forearms come out of their open, hemmed mouths, and the sleeve pouches hang as cloth bags with
soft folds; small hands with fingers; a big bald head with a forelock tuft and one huge eye that fills the
upper face (a wide socket, an iris dome with a raised ring, a deep pupil and heavy lids), brows, a button
nose, small ears, an open mouth and one smooth, broad tongue curling over the chin.

Base (flagstone): a temple yard, with the dropped broom (a bound fan of twigs) and fallen maple leaves.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Hitotsume-kozo", "diam": 25.0, "size": "S", "height": 16.0, "color": (196, 170, 150)}
TAGS = {"category": "monster", "race": "hitotsume-kozo", "creature_type": "fey", "role": "trickster",
        "weapons": [], "gear": ["geta", "kimono", "temple broom"], "armor": "none",
        "features": ["single eye", "long tongue", "shaven head", "child"],
        "pose": "standing on geta, hands up to spook, tongue out"}
INFO = {}


def build():
    return rustmodel.build("hitotsume_kozo", INFO)  # dnd-models/src/models/hitotsume_kozo.rs


def measure_height(m):
    """Top of the raised hands or the head, whichever is higher, above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hitotsume_kozo.py",
#  "items": [
#   {"id": "detail:hitotsume_kozo", "name": "Hitotsume-kozo", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 16.0, "preview": "dnd-minis/previews/detail/hitotsume_kozo.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["temple"],
#     "features": ["child", "long tongue", "shaven head", "single eye"],
#     "gear": ["geta", "kimono", "temple broom"],
#     "origin": ["japanese"],
#     "pose": ["standing on geta, hands up to spook, tongue out"],
#     "race": ["hitotsume-kozo"],
#     "role": ["trickster"]}}
#  ]}
# ///
