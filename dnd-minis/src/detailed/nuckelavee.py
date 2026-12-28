"""Nuckelavee, Large, 50 mm base: the skinless sea-demon of Orkney folklore, horse and rider grown into one body. It
comes up out of the breakers in a rage because someone is burning kelp on its beach, and reaches for the fire.

Detail pass: a flayed body built muscle by muscle in place of the stock horse and human kits.
- Muscles: each one is its own bundle (`Muscle`), a flattened spindle along a spline whose fibres run from tendon to
  tendon, laid over a bony core; ribs, spine, hip bones and tendons stand free between them, and veins are projected
  onto the finished surface (`_vein`).
- Horse: neck thrust forward, jaws wide, one huge eye in the forehead, a foreleg raised, fins on the legs.
- Rider: no legs; its flanks run down into the horse's shoulders in strands. Arms long enough to reach the ground, and
  an oversized skull-like head that lolls on a thin neck, jaw hanging.
- Kelp: straps that hang by their own weight over the body (`_drape`) for the mane, and a tail trailing in the surf.

Base: a shingle beach, one height field (`_Shore`), with a breaking wave behind, a kelp-burner's stone kiln alight in
front of the reaching hand, the burner's dropped rake, and wrack.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Nuckelavee", "diam": 50.0, "size": "L", "height": 41.0, "color": (150, 80, 76)}
TAGS = {"category": "monster", "race": "nuckelavee", "creature_type": "fiend", "role": "brute",
        "weapons": ["claws", "bite"], "gear": [], "armor": "none",
        "features": ["skinless", "one eye", "fused rider", "long arms", "kelp mane", "fins", "breaking wave", "kelp kiln"],
        "pose": "stalking out of the surf, reaching down"}
INFO = {}


def build():
    return rustmodel.build("nuckelavee", INFO)  # dnd-models/src/models/nuckelavee.rs


def measure_height(m):
    """Top of the rider's head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/nuckelavee.py",
#  "items": [
#   {"id": "detail:nuckelavee", "name": "Nuckelavee", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 41.0, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "environment": ["coast", "water"],
#     "features": ["breaking wave", "fins", "fused rider", "kelp kiln", "kelp mane", "long arms", "one eye", "skinless"],
#     "origin": ["scottish"],
#     "pose": ["stalking out of the surf, reaching down"],
#     "race": ["nuckelavee"],
#     "region": ["orkney"],
#     "role": ["brute"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
