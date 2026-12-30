"""Killer Whale (#1093), Huge beast on the 50 mm base of the other Huge figures: the ball act, one size up. A seal balances a ball on its
nose, the whale balances the seal, and three penguins judge.

- Whale: upright out of the water, one form along a bent backbone, turned toward the jury; the tall back fin has two old nicks. The white
  patches (belly with its lobes, chin, the oval behind each eye) stand out a little and the saddle behind the fin is outlined, as a guide
  for painting. Breast fins spread for balance, eyes on the seal, the tip of the tongue in the corner of the mouth.
- Tail: the flukes stand out of the water at the front left and beat time.
- Seal: lies on the snout, front flippers clamped to it, hind flippers in the air, wide eyes on the ball.
- Penguins: on an ice floe, each with its score on a stick. The first cheers (10), the second looks up at the act (9), the third has a
  flipper on its hip and is not amused (3).
- Fee: a bucket of herring on a small floe behind.

Statistics: name, size and hit points (HP 90) from the SRD 5.1 and 5.2 (Wizards of the Coast, CC-BY-4.0). The sculpt is an original
design: no published artwork or miniature was used as a reference. The baseline figure of `catalog.py` has the same key.

Conventions: millimeters, Z up; the scene faces -Y, the whale's belly is turned 50 degrees toward +X.
"""
from detailkit import rustmodel

META = {"name": "Killer Whale", "diam": 50.0, "size": "L", "height": 40.7, "color": (52, 58, 68)}
TAGS = {"category": "monster", "race": "whale", "creature_type": "beast", "role": "predator", "armor": "none",
        "weapons": ["bite"], "gear": ["ball", "score boards", "bucket of herring"],
        "features": ["fins", "flukes", "blowhole", "seal", "penguins", "ice floe"],
        "pose": "upright in the water, balancing a seal that balances a ball"}
INFO = {}


def build():
    return rustmodel.build("killer_whale", INFO)  # dnd-models/src/models/killer_whale.rs


def measure_height(m):
    """End of the whale's snout above the base top (seal and ball excluded)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/killer_whale.py",
#  "items": [
#   {"id": "detail:killer_whale", "name": "Killer Whale", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 40.7, "hp": 90, "armor_class": 12, "challenge": 3.0, "stat_block": "Killer Whale (SRD 5.1)", "engraved": "HP 90",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["coast", "ocean"],
#     "features": ["blowhole", "fins", "flukes", "ice floe", "penguins", "seal"],
#     "gear": ["ball", "bucket of herring", "score boards"],
#     "pose": ["upright in the water, balancing a seal that balances a ball"],
#     "race": ["whale"],
#     "role": ["predator"],
#     "weapons": ["bite"]}}
#  ]}
# ///
