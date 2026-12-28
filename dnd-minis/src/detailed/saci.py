"""Saci, Small, 25 mm base: the one-legged trickster of Tupi and Guarani (Brazilian, Latin American) folklore, who
rides in dust devils, smokes a pipe, has a hole in each palm and owes his magic to his red cap. He is caught by throwing a sieve
over the whirlwind and corking him up in a bottle.

Second detail pass, sculpted from scratch:
- Pose: the trap has failed. He spins up out of the dust devil on the toes of his one leg, waving the sieve he has burst
  through in his left hand and showing the hole in his right palm.
- Head: laughing, a clay pipe in the corner of the open mouth, raised cheeks, creased eyes; the soft cap has a
  rolled edge and a long tail blown out behind him, and the smoke of the pipe curls away with it.
- Body: lean and wiry, with ribs, navel, shoulder blades and spine; ragged short trousers on a knotted rope, the empty
  right leg tied off and its loose end flying.
- Dust devil: a leaning funnel of overlapping sheets of wind, streamers peeling off its rim, dust rolling at its foot,
  leaves carried round in it.
- Base: a farmyard: a snapped rail fence, a hen running for her life, the bottle with its cork out, a maize cob.
In FDM the fingers, streamers, feathers and rails are thicker, and the weave of the sieve, the streaks in the wind, the
wood grain, the ribs, the hair and the maize kernels are left out.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side. The figure is built with z = 0 at the base top.
"""
from detailkit import rustmodel

META = {"name": "Saci", "diam": 25.0, "size": "S", "height": 26.2, "color": (128, 98, 80)}
TAGS = {"category": "monster", "race": "saci", "creature_type": "fey", "role": "trickster",
        "weapons": [], "gear": ["red cap", "pipe", "short trousers", "sieve"], "armor": "none",
        "features": ["one leg", "red cap", "pipe", "holes in palms", "dust devil", "bottle", "hen", "broken fence"],
        "pose": "spinning up out of a dust devil on one leg, torn sieve in hand, palm raised"}
INFO = {}


def build():
    return rustmodel.build("saci", INFO)  # dnd-models/src/models/saci.rs


def measure_height(m):
    """Crown of the head above the base top (the cap's tail and the raised hand excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/saci.py",
#  "items": [
#   {"id": "detail:saci", "name": "Saci", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 26.2, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["forest", "grassland"],
#     "features": ["bottle", "broken fence", "dust devil", "hen", "holes in palms", "one leg", "pipe", "red cap"],
#     "gear": ["pipe", "red cap", "short trousers", "sieve"],
#     "origin": ["latin american"],
#     "pose": ["spinning up out of a dust devil on one leg, torn sieve in hand, palm raised"],
#     "race": ["saci"],
#     "role": ["trickster"]}}
#  ]}
# ///
