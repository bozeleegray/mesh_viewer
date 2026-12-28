"""Tenjoname, Medium, 25 mm base: the ceiling licker of Japanese folklore (Toriyama Sekien), a tall, gaunt yokai that comes
to cold, empty old houses at night and licks the ceilings, leaving the dark stains found on old boards.

Second detail pass, sculpted from scratch:
- Pose: he has climbed the furniture to get at the wood. On tiptoe on a chest of drawers, the other foot braced flat
  against the corner post, one hand pressed to the beam and the other clawing the air for balance, his back arched
  and his head thrown back.
- Tongue: as broad as his face, grooved and studded, rolling out of the mouth and slapped up the front of the beam, in the
  middle of a wet smear that runs down in drips.
- Body: starved: ribs, spine, hollow belly, knobbed knees and elbows, long fingers and toes. A kilt of shredded strips.
- Head: bulging eyes rolled up at the wood, flared nose, wide lips, big ears, a mane of heavy locks falling behind him.
- Setting: the corner of a deserted house: post, beam and broken ceiling boards on battens, a plank floor with a hole
  rotted in it, a drawer left open with a cloth hanging out, a wrecked paper lamp, a pool of drool, and a rat looking up.
In FDM the fingers, locks and strips are thicker and fewer, and the wood grain, cobweb, tongue studs and the tear in the lamp are left out.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, the viewer is at -Y, x > 0 is to the viewer's right. The figure is built with z = 0 at the
base top and faces F, half-way between the viewer and the post.
"""
from detailkit import rustmodel

META = {"name": "Tenjoname", "diam": 25.0, "size": "M", "height": 22.2, "color": (150, 128, 112)}
TAGS = {"category": "monster", "race": "tenjoname", "creature_type": "fey", "role": "house yokai",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["tall gaunt body", "enormous tongue", "wild hair", "kilt of shredded strips"],
        "pose": "climbed onto a chest of drawers, head thrown back, licking a ceiling beam"}
INFO = {}


def build():
    return rustmodel.build("tenjoname", INFO)  # dnd-models/src/models/tenjoname.rs


def measure_height(m):
    """Crown of the head above the base top (he stands on the chest; the ceiling is higher)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/tenjoname.py",
#  "items": [
#   {"id": "detail:tenjoname", "name": "Tenjoname", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 22.2, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["urban"],
#     "features": ["enormous tongue", "kilt of shredded strips", "tall gaunt body", "wild hair"],
#     "origin": ["japanese"],
#     "pose": ["climbed onto a chest of drawers, head thrown back, licking a ceiling beam"],
#     "race": ["tenjoname"],
#     "role": ["house yokai"]}}
#  ]}
# ///
