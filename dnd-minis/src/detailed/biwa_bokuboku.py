"""Biwa-bokuboku, Medium, 25 mm base: the biwa lute spirit of Japanese folklore (Toriyama Sekien), a tsukumogami. An old lute,
put away and forgotten until it woke, walks out of its broken storage box as a blind travelling monk whose head is the lute itself.

Detail pass 2, sculpted from scratch:
- Pose: striding forward and leaning on a long staff, the great fan-shaped plectrum swung up from the stroke it has just struck.
- Head: a full biwa body, flat in front with a raised rim and domed behind, on a finer scale than before: wooden brows over
  heavy-lidded blind eyes, crescent sound holes on the cheeks, strings from the bridge up over the face, a singing mouth under the
  bridge, a wispy beard, frets, and a pegbox bent sharply back with four pegs. Of its four strings one has snapped and curls away.
- Dress: a monk's robe over a longer under-robe, a patched kesa from the left shoulder, a rope sash, hanging sleeves, prayer
  beads on the staff wrist, a straw hat slung on the back; bare legs and feet.
- Base: storeroom floorboards, the burst box with its lid thrown off and the wrapping cloth trailing out, an unrolled
  scroll and an alms bowl with spilled coins.
In FDM the strings are two thick ones, the beads and fingers fewer, and the beard, the coins and the wood grain are left out.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
from detailkit import rustmodel

META = {"name": "Biwa-bokuboku", "diam": 25.0, "size": "M", "height": 26.7, "color": (140, 95, 60)}
TAGS = {"category": "monster", "race": "biwa_bokuboku", "creature_type": "construct", "role": "tsukumogami",
        "weapons": ["staff"], "gear": ["plectrum", "staff", "straw hat", "prayer beads"], "armor": "none",
        "features": ["lute head", "monk's robes", "musician", "blind"],
        "pose": "striding out of its broken storage box on a staff, plectrum swung up from the strings"}
INFO = {}


def build():
    return rustmodel.build("biwa_bokuboku", INFO)  # dnd-models/src/models/biwa_bokuboku.rs


def measure_height(m):
    """Top of the pegbox above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/biwa_bokuboku.py",
#  "items": [
#   {"id": "detail:biwa_bokuboku", "name": "Biwa-bokuboku", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 26.7, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["construct"],
#     "environment": ["temple"],
#     "features": ["blind", "lute head", "monk's robes", "musician"],
#     "gear": ["plectrum", "prayer beads", "staff", "straw hat"],
#     "origin": ["japanese"],
#     "pose": ["striding out of its broken storage box on a staff, plectrum swung up from the strings"],
#     "race": ["biwa_bokuboku"],
#     "role": ["tsukumogami"],
#     "weapons": ["staff"]}}
#  ]}
# ///
