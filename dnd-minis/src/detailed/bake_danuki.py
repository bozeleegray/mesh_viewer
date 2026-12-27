"""Bake-danuki, Medium, 25 mm base: the jolly shape-shifting raccoon dog of Japanese folklore, a trickster
who sets a leaf on its head to change its form and is pictured as a pot-bellied wanderer with a straw hat,
a sake flask and an unpaid bar ledger. It stands upright on a stepping-stone path, round belly out, a
leaf on its crown, the wide straw hat (kasa) hanging on its back by a cord, a gourd-bellied sake flask
(tokkuri) on a rope in its right hand and the bound ledger (kayoi-cho) tucked under its left arm, its
thick ringed tail curled down behind it to the ground.

Built directly as one signed-distance field in the 25 mm frame: hind feet and short legs, a big round
belly, a chest and narrow shoulders, short arms, a round head with a raccoon-dog mask (raised cheek ruffs,
sunken eye patches), small rounded ears and a short muzzle, a ringed bushy tail, and props (leaf, kasa,
cord, tokkuri with rope, ledger). A soft noise fur texture on the body.

Base (earth): packed earth with two flat stepping stones.

Detail pass (#1698): combed fur strands running down the body in clumps (the noise is now a soft
clumping under them); a ringed raccoon-dog mask with brow tufts, whisker pads, a nose pad and nostrils
(resin); fingered, clawed paws; broad, low tail bands in place of rope-like rings; straw bundles and a bound
rim on the kasa; a cork in the tokkuri; a title slip, page edges (resin) and a stitched spine on the
ledger; moss tufts at the stepping stones' edges.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Bake-danuki", "diam": 25.0, "size": "M", "height": 15.0, "color": (128, 104, 78)}
TAGS = {"category": "monster", "race": "bake-danuki", "creature_type": "fey", "role": "trickster",
        "weapons": [], "gear": ["sake flask", "ledger", "straw hat", "leaf"], "armor": "none",
        "features": ["pot belly", "raccoon-dog mask", "ringed tail", "leaf on head", "shapeshifter"],
        "pose": "standing upright, belly out, flask in hand"}
INFO = {}


def build():
    return rustmodel.build("bake_danuki", INFO)  # dnd-models/src/models/bake_danuki.rs


def measure_height(m):
    """Top of the leaf on the crown above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bake_danuki.py",
#  "items": [
#   {"id": "detail:bake_danuki", "name": "Bake-danuki", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 15.0, "preview": "dnd-minis/previews/detail/bake_danuki.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["urban"],
#     "features": ["leaf on head", "pot belly", "raccoon-dog mask", "ringed tail", "shapeshifter"],
#     "gear": ["leaf", "ledger", "sake flask", "straw hat"],
#     "origin": ["japanese"],
#     "pose": ["standing upright, belly out, flask in hand"],
#     "race": ["bake-danuki"],
#     "role": ["trickster"]}}
#  ]}
# ///
