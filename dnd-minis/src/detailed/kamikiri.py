"""Kamikiri, Small, 25 mm base: the hair-cutter of Japanese folklore. It slips into a house at night and shears off a
sleeper's hair, who notices nothing until morning. The old picture scrolls draw it with a long beak and scissors for hands.

Second detail pass, sculpted from scratch:
- Pose: hunched astride a sleeping woman, one clawed foot on the tatami and one on her quilt. The right shears close on
  a tress it has drawn up from her head; the left shears are thrown up, wide open.
- Head: long hooked beak, parted, with a cut lock hanging from it, bulging eyes under heavy lids, nostril slits, and a
  shock of stiff hair streaming back over the neck.
- Body: gaunt, with ribs, a knobbed spine, hollow belly, spurred elbows and a ragged loincloth; tufted plumage on the
  upper arms and thighs; scaled bird legs with long hooked toes.
- Shears: each hand is two curved blades with bevelled edges, crossing at a rivet and rooted in a horny wrist.
- Base: tatami with a cloth border; futon, flowered quilt and wooden box pillow; the sleeper's hair, one side of it
  already cropped; a paper lantern (andon), a bronze mirror on its stand, a comb and clipped locks.
The tress joins the right shears to the sleeper's head. In FDM the blades and toes are thicker, the locks and tufts thicker and
fewer, the weave coarser, and the nostrils, the lash lines and the pattern on the mirror's back are left out.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
from detailkit import rustmodel

META = {"name": "Kamikiri", "diam": 25.0, "size": "S", "height": 17.5, "color": (134, 124, 142)}
TAGS = {"category": "monster", "race": "kamikiri", "creature_type": "monstrosity", "role": "thief",
        "weapons": ["scissor-blade hands"], "gear": ["loincloth"], "armor": "none",
        "features": ["bird beak", "scissor hands", "thin body", "cuts hair", "clawed bird feet", "plumage", "sleeping victim",
                     "paper lantern", "bronze mirror"],
        "pose": "hunched astride a sleeper, one pair of shears closing on her hair, the other raised open"}
INFO = {}


def build():
    return rustmodel.build("kamikiri", INFO)  # dnd-models/src/models/kamikiri.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/kamikiri.py",
#  "items": [
#   {"id": "detail:kamikiri", "name": "Kamikiri", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 17.5, "preview": "dnd-minis/previews/detail/kamikiri.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["urban"],
#     "features": ["bird beak", "bronze mirror", "clawed bird feet", "cuts hair", "paper lantern", "plumage", "scissor hands", "sleeping victim", "thin body"],
#     "gear": ["loincloth"],
#     "origin": ["japanese"],
#     "pose": ["hunched astride a sleeper, one pair of shears closing on her hair, the other raised open"],
#     "race": ["kamikiri"],
#     "role": ["thief"],
#     "weapons": ["scissor-blade hands"]}}
#  ]}
# ///
