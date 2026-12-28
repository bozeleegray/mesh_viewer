"""Fujin, Medium, 25 mm base: the wind god of Japanese myth, a wild, demon-like green deity who carries the winds in a
great bag slung over his shoulders and lets them loose across the world, the partner of the thunder god Raijin
(`raijin`). He lunges forward on a billowing cloud, grinning fiercely, his right fist flung high and his left held
out low, each gripping a tied end of his huge, taut wind bag which arcs behind and over his head; the wind streams
his hair, scarf and tiger-skin loincloth out behind him. He is turned 12 degrees toward the viewer's right, so set
beside Raijin (turned toward the viewer's left) with Fujin on the left the pair face each other.

Built directly as one signed-distance field in the 25 mm frame: a low cloud of smooth, lobed billows ringed by curling
cloud scrolls (spiral coils raised on round backing lobes, as in Japanese painting); a muscular demon body in a
forward lunge (front knee bent over the foot, back leg driving off the toes, torso leaning in); a tiger-skin kilt
with wavy, tapering stripes cut into it and ragged flaps lifting in the wind; a scarf looped behind the neck with
both ends flying (flat ribbons that ripple and twist, with fold ridges along them); the wind bag, a smooth sack
swelling to its middle, gathered into pleats at each end, tied off with a double cord and flaring into a frill of
fluttering cloth past each fist, with a gust curling out of the left mouth; a head with wind-blown hair, two small
horns, a heavy brow, bulging eyes, a broad nose and a fanged grin.

Base (rocky): a stormy peak.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, he faces -Y (before the 12-degree turn), x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Fujin", "diam": 25.0, "size": "M", "height": 20.0, "color": (90, 140, 100)}
TAGS = {"category": "monster", "race": "fujin", "creature_type": "celestial", "role": "wind god",
        "weapons": [], "gear": ["wind bag", "scarf", "tiger-skin loincloth"], "armor": "none",
        "features": ["wind bag", "demon-like god", "cloud", "cloud scrolls", "flying scarf", "tiger stripes",
                     "wind-blown hair"],
        "pose": "lunging forward on a cloud, wind bag arcing overhead, one fist high and one low"}
INFO = {}


def build():
    return rustmodel.build("fujin", INFO)  # dnd-models/src/models/fujin.rs


def measure_height(m):
    """Top of the wind bag above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/fujin.py",
#  "items": [
#   {"id": "detail:fujin", "name": "Fujin", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 20.0, "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "environment": ["mountain", "plane-of-air"],
#     "features": ["cloud", "cloud scrolls", "demon-like god", "flying scarf", "tiger stripes", "wind bag", "wind-blown hair"],
#     "gear": ["scarf", "tiger-skin loincloth", "wind bag"],
#     "origin": ["japanese"],
#     "pose": ["lunging forward on a cloud, wind bag arcing overhead, one fist high and one low"],
#     "race": ["fujin"],
#     "role": ["wind god"]}}
#  ]}
# ///
