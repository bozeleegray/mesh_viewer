"""Selkie, Medium, 25 mm base: the seal-woman of Scottish and Irish folklore, who sheds her sealskin to come ashore
as a woman and must go back to the sea if she ever finds it again. She is caught here halfway out of it.

Detail pass (modelled from scratch; she was a column of a shift in a pool with a cap on her head):
- Sealskin: she sits up out of it on a skerry. From the waist down she is still a grey seal, lying along the rock
  with the hind flippers lifted; at the waist the pelt is peeled back in a rolled, sagging collar. The seal's face
  hangs from it, empty-eyed, over the front of the rock, with the limp fore-flippers beside it. The coat is faintly dappled.
- Woman: a wet shift with creased sleeves, a turned head with a modelled face, one hand braced on the rock, the other
  wringing the sea out of a rope of hair; the rest of the hair falls down her back in wet locks.
- Base: a bedded skerry in a swell with foam at its edge, kelp, limpets and a starfish on the rock, and a live
  seal that has put its head up to watch.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side.
"""
from detailkit import rustmodel

META = {"name": "Selkie", "diam": 25.0, "size": "M", "height": 19.0, "color": (120, 130, 136)}
TAGS = {"category": "monster", "race": "selkie", "creature_type": "fey", "role": "shapeshifter",
        "weapons": [], "gear": ["sealskin", "shift"], "armor": "none",
        "features": ["seal tail", "peeled sealskin", "seal face", "flippers", "long hair", "skerry"],
        "pose": "sitting up out of her sealskin on a rock, wringing out her hair"}
INFO = {}


def build():
    return rustmodel.build("selkie", INFO)  # dnd-models/src/models/selkie.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/selkie.py",
#  "items": [
#   {"id": "detail:selkie", "name": "Selkie", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 19.0, "preview": "dnd-minis/previews/detail/selkie.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["coast", "water"],
#     "features": ["flippers", "long hair", "peeled sealskin", "seal face", "seal tail", "skerry"],
#     "gear": ["sealskin", "shift"],
#     "origin": ["irish", "scottish"],
#     "pose": ["sitting up out of her sealskin on a rock, wringing out her hair"],
#     "race": ["selkie"],
#     "role": ["shapeshifter"]}}
#  ]}
# ///
