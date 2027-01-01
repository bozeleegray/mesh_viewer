"""Okubi, Medium, 25 mm base: the great head of Japanese folklore, an enormous woman's face that looms out of the
rain clouds at night, grinning with blackened teeth (ohaguro), her hair wild. She leans down over a shrine gate no
higher than her chin, and the one traveller on the path has dropped his lantern and thrown up an arm.

Detail pass (modelled from scratch; it was a smooth egg with slits for eyes in a heap of round blobs):
- Face: one sculpted form with cheekbones pushed up by the grin, a bridged nose with wings and nostrils, bulging
  eyes with lids, cut irises and pupils, painted court brows high on the forehead, creases round eyes and mouth.
- Mouth: a wide open crescent with lips, two full rows of separate teeth and the tongue behind them.
- Hair: parted in the middle, every lock following the skull before it breaks loose and curls away in the wind; a
  long curtain down the back carries the head. A comb and two pins are still hanging in it.
- Clouds: scrolled volutes as in woodblock prints, with trailing tails, banked round the hair and under the chin.
- Shrine: a torii with a twisted straw rope and paper streamers, a stone lantern, a wind-bent pine and the traveller
  in a straw cape and hat. They are tiny on purpose, to give the head its size.

Base (flagstone): a shrine path.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""

from detailkit import rustmodel

META = {"name": "Okubi", "diam": 25.0, "size": "M", "height": 30.0, "color": (210, 200, 190)}
TAGS = {"category": "monster", "race": "okubi", "creature_type": "fey", "role": "omen",
        "weapons": ["bite"], "gear": ["comb", "hair pins"], "armor": "none",
        "features": ["giant face", "blackened teeth", "wild hair", "staring eyes", "scrolled clouds", "shrine gate", "stone lantern",
                     "pine", "traveller"],
        "pose": "leaning out of the clouds over a shrine gate, grinning"}
INFO = {}


def build():
    return rustmodel.build("okubi", INFO)  # dnd-models/src/models/okubi.rs


# used by other Python models

def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["head_top"]

# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/okubi.py",
#  "items": [
#   {"id": "detail:okubi", "name": "Okubi", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 30.0, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["temple"],
#     "features": ["blackened teeth", "giant face", "pine", "scrolled clouds", "shrine gate", "staring eyes", "stone lantern", "traveller", "wild hair"],
#     "gear": ["comb", "hair pins"],
#     "origin": ["japanese"],
#     "pose": ["leaning out of the clouds over a shrine gate, grinning"],
#     "race": ["okubi"],
#     "role": ["omen"],
#     "weapons": ["bite"]}}
#  ]}
# ///
