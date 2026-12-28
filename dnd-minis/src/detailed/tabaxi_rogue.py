"""Tabaxi Rogue (#33), Medium, 25 mm base: a lithe cat-folk swashbuckler in a fencing lunge, the left foot
forward, the right leg stretched back, the right arm thrusting a curved scimitar and the left hand held
back at the hip with a reversed main-gauche parrying dagger.

Head: a feline skull with a short muzzle (two whisker pads, a philtrum groove, a triangular nose pad with
nostril dimples, a small chin), big almond eyes with lids and slit pupils, a brow ridge, cheek ruffs of
tapered fur tufts, whisker roots, and tall cupped ears with inner fur tufts (a gold hoop in the left
one). A knotted bandana: a cloth cap with its edge across the forehead above the brows, in front of the
ears and under them at the back, holes cut round the ears, and two tails streaming back and resting on
the shoulders. Digitigrade legs (thigh, knee, raised hock, long foot) in loose trousers tucked into
wraps at the hock, with leather foot-wraps, toe pads and claws. A linen shirt open at the neck over
chest fur, a leather vest open at the front with a stitched edge and hanging strap tabs, a wide belt
with a square buckle, a pouch and an empty curved scabbard. Furred forearms and hands with claws, tabby
stripes, and a raised, curling, furred tail. Flagstone base.

Realism pass: muscled arms and legs from the bandit kit (detailed/bandit_kit.py), slimmed for a lithe build
(arms sleeve=0.84, legs trouser=0.82), under the shirt and trousers; the cat head and long feet are unchanged.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Tabaxi Rogue", "diam": 25.0, "size": "M", "height": 32.0, "color": (150, 130, 100)}
TAGS = {"category": "hero", "race": "tabaxi", "creature_type": "humanoid", "role": "rogue",
        "weapons": ["scimitar", "dagger"], "gear": ["belt", "pouch", "scabbard", "earring"], "armor": "leather",
        "features": ["bandana", "whiskers", "fur", "stripes", "claws", "tail", "digitigrade"],
        "pose": "lunging"}
INFO = {}


def build():
    return rustmodel.build("tabaxi_rogue", INFO)  # dnd-models/src/models/tabaxi_rogue.rs


def measure_height(m):
    """Crown of the skull (ears excluded) above the base top."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/tabaxi_rogue.py",
#  "items": [
#   {"id": "detail:tabaxi_rogue", "name": "Tabaxi Rogue", "kind": "hero", "size": "M", "base_mm": 25.0, "height_mm": 32.0, "hp_note": "Player character", "engraved": "Player character",
#    "tags": {
#     "armor": ["leather"],
#     "creature_type": ["humanoid"],
#     "environment": ["any"],
#     "features": ["bandana", "claws", "digitigrade", "fur", "stripes", "tail", "whiskers"],
#     "gear": ["belt", "earring", "pouch", "scabbard"],
#     "pose": ["lunging"],
#     "race": ["tabaxi"],
#     "role": ["rogue"],
#     "weapons": ["dagger", "scimitar"]}}
#  ]}
# ///
