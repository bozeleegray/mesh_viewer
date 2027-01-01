"""Panther (new monster), Medium, 25 mm base: a black panther stalking low across a rocky ledge,
shoulder blades jutting above the back line, head carried low and forward in a snarl, the left
forepaw lifted mid-step and the long tail swept round the left side of the base, its tip curling up.

Body: a long, low, muscular cat. A deep chest and heavy shoulders, the shoulder blades standing up
over the back in the stalk, a straight back, a slim loin and powerful rounded haunches. Forelegs on
the Wolf's leg kit (`wolf.foreleg_ops`) with extra forearm muscle, broad round paws (`wolf.paw_ops`
scaled up, pads on the raised paw); hind legs crouched and coiled (thigh, stifle forward, hock back).
A long, thick tail of near-even width, swept along a Catmull-Rom spline.

Head: a short, broad feline skull: a rounded cranium, a short muzzle with full whisker pads and
whisker-root dots (resin), a broad nose leather, forward-facing almond eyes under heavy brows, small
rounded ears laid back for the snarl, the jaw dropped with long upper and lower canines, small
incisors and a tongue, and snarl wrinkles across the nose bridge (resin). Coat: short and sleek,
a fine grain over a faint ripple.

Realism pass: the coat grain now runs along the body, down each leg and along the tail
(`spinefur.spine_hair` with per-leg frames) instead of the world-aligned streaks that drew contour
rings round the haunches, shoulders and tail; the loose belly skin (primordial pouch) hangs under
the loin; the tail tapers from a heavy root to a rounded tip instead of ending in a club.

Base (rocky): a weathered boulder behind the right hind leg, a gnawed bone, grass tufts and pebbles.

Engraved HP 13 (SRD 5.1 Panther).

Conventions: millimetres, Z up, the panther faces -Y, x > 0 is its left side.
"""

from detailkit import rustmodel

META = {"name": "Panther", "diam": 25.0, "size": "M", "height": 12.0, "color": (92, 92, 100)}
TAGS = {"category": "monster", "race": "panther", "creature_type": "beast", "role": "ambusher",
        "weapons": ["bite", "claws"], "gear": ["bone"], "armor": "none",
        "features": ["snarl", "sleek fur", "long tail", "fangs", "whiskers"], "pose": "stalking low, paw raised"}
INFO = {}


def build():
    return rustmodel.build("panther", INFO)  # dnd-models/src/models/panther.rs


def measure_height(m):
    """Top of the shoulder blades above the base top."""
    return INFO["top"]

# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/panther.py",
#  "items": [
#   {"id": "detail:panther", "name": "Panther", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 12.0, "hp": 13, "armor_class": 12, "challenge": 0.25, "stat_block": "Panther (SRD 5.1)", "engraved": "HP 13",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["forest", "grassland", "hills", "jungle"],
#     "features": ["fangs", "long tail", "sleek fur", "snarl", "whiskers"],
#     "gear": ["bone"],
#     "pose": ["stalking low, paw raised"],
#     "race": ["panther"],
#     "role": ["ambusher"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
