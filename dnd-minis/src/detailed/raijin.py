"""Raijin, Medium, 25 mm base: the thunder god of Japanese myth, a fierce, demon-like deity who rides the storm clouds
beating a ring of taiko drums to make thunder, and who is said to eat the navels of children (so they cover their
bellies in a storm); the partner of the wind god Fujin. He strides on a billowing storm cloud inside an arc of linked
taiko drums, his right drumstick raised high over his head and the left drawn back to strike, a broad forked
lightning bolt cracking down from the drums to the cloud, a sash knotted at his back where the drum ring is tied on,
his flame-like mane streaming and his face a snarl.

Built directly as one signed-distance field in the 25 mm frame: the same billowing cloud of puffs and curling wisps
as the Fujin; the Fujin's muscular striding body mirrored (left foot forward where Fujin leads with the right), his
scarf streaming the other way and the whole figure turned 12 degrees toward his partner's side, so the two stand as a
facing pair (Fujin on the viewer's left, Raijin on the right, as on the Sotatsu screens); a tiger-skin loincloth; an
arc (halo) of eight flat-faced taiko drums on a linking ring behind him, each a slightly bellied barrel with flat
heads, an embossed mitsudomoe (three-comma swirl) on the front head, a hoop at each rim and a ring of rivets round the
barrel beside each head; a sash knot (knot, two loops, two flowing ends) where the drum strut meets his back; a head
with a wild, flame-like mane of tapering, curling tongues, two horns, bulging eyes under heavy brows, a broad nose
and a fanged snarl; a broad, flat zig-zag lightning bolt with two forks.

Base (rocky): a stormy peak.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Raijin", "diam": 25.0, "size": "M", "height": 20.0, "color": (150, 60, 50)}
TAGS = {"category": "monster", "race": "raijin", "creature_type": "celestial", "role": "thunder god",
        "weapons": ["drumsticks"], "gear": ["taiko drums", "sash"],
        "armor": "none",
        "features": ["ring of drums", "mitsudomoe drum heads", "demon-like god", "forked lightning", "cloud",
                     "flame-like mane", "sash knot", "pairs with fujin"],
        "pose": "striding on a cloud, drumsticks raised, inside a ring of drums, turned toward fujin"}
INFO = {}


def build():
    return rustmodel.build("raijin", INFO)  # dnd-models/src/models/raijin.rs


def measure_height(m):
    """Top of the drum ring above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/raijin.py",
#  "items": [
#   {"id": "detail:raijin", "name": "Raijin", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 20.0, "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "environment": ["mountain", "plane-of-air"],
#     "features": ["cloud", "demon-like god", "flame-like mane", "forked lightning", "mitsudomoe drum heads", "pairs with fujin", "ring of drums", "sash knot"],
#     "gear": ["sash", "taiko drums"],
#     "origin": ["japanese"],
#     "pose": ["striding on a cloud, drumsticks raised, inside a ring of drums, turned toward fujin"],
#     "race": ["raijin"],
#     "role": ["thunder god"],
#     "weapons": ["drumsticks"]}}
#  ]}
# ///
