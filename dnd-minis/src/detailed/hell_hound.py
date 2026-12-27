"""Hell Hound, Medium, 25 mm base: a lean fiendish hound that has caught a kobold with its bone. It stands over the
thief on a ledge of basalt and pours fire down on the shield the kobold holds over its head.

Hound: head low, jaws wide (canines, cheek teeth, lips drawn up in folds), ringed horns, ragged ears laid back, eyes deep
under the brow. Ribs and backbone show; the hide on shoulders and haunches is split like cooling lava. Mane and tail are
tongues of fire. A spiked iron collar, from which the snapped chain hangs down over the ledge.

Fire: a stream of twisted strands that widens to the shield, bursts there, runs to the rim in ridges and curls up.

Kobold: squatting, both hands braced against the back of the shield (boards, battens, iron rim with nails), eyes popping,
mouth wide open, tail wound round to its left; the stolen bone lies in front of it.

Base: columns of basalt of five to seven sides, flush in front and a stepped ledge at the back.

Engraved HP 45 (SRD 5.1 Hell Hound).

Conventions: millimetres, Z up, the hound faces -Y (turned 26 degrees to its right), x > 0 is its left side.
"""
import numpy as np

from detailkit import config, rustmodel
from detailed.canine import _n
from detailed.parts import bezier_tube_ops

META = {"name": "Hell Hound", "diam": 25.0, "size": "M", "height": 18.0, "color": (120, 72, 58)}
TAGS = {"category": "monster", "race": "hell hound", "creature_type": "fiend", "role": "fire-breathing hound",
        "weapons": ["fire breath", "bite"], "gear": ["spiked collar", "broken chain", "shield", "bones"], "armor": "none",
        "features": ["fire breath", "flaming mane", "flame tail", "horns", "open jaws", "claws", "cracked hide",
                     "kobold", "basalt columns"],
        "pose": "standing over a kobold, breathing fire on its shield"}
INFO = {}


def flame_tongue(ops, p0, d0, length, r0, rng, curl=(0, 1.0, 0.3), n=6):
    """For `flameskull.py`. One licking tongue of flame: rises from p0 along d0, bending toward `curl` and tapering to a fine
    tip, with a slight sideways flicker."""
    p0 = np.asarray(p0, float)
    d0 = _n(d0)
    cu = _n(curl)
    side = _n(np.cross(d0, cu)) if np.linalg.norm(np.cross(d0, cu)) > 1e-3 else np.array([1.0, 0, 0])
    wob = rng.uniform(-0.25, 0.25)
    p1 = p0 + d0 * length * 0.55 + side * wob * length
    p2 = p1 + _n(d0 * 0.45 + cu * 0.55) * length * 0.55 - side * wob * length * 0.6
    ops += bezier_tube_ops(p0, p1, p2, r0, config.r_feature(0.16), n=n, k=0.12)


def build():
    return rustmodel.build("hell_hound", INFO)  # dnd-models/src/models/hell_hound.rs


def measure_height(m):
    """Top of the withers above the base top (flames excluded)."""
    return INFO["height"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hell_hound.py",
#  "items": [
#   {"id": "detail:hell_hound", "name": "Hell Hound", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 18.0, "preview": "dnd-minis/previews/detail/hell_hound.jpg", "hp": 45, "armor_class": 15, "challenge": 3.0, "stat_block": "Hell Hound (SRD 5.1)", "engraved": "HP 45",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["fire", "piercing"],
#     "environment": ["astral-plane", "desert", "laboratory", "mountain", "nine-hells", "plane-of-fire", "shadowfell", "underdark"],
#     "features": ["basalt columns", "claws", "cracked hide", "fire breath", "flame tail", "flaming mane", "horns", "kobold", "open jaws"],
#     "gear": ["bones", "broken chain", "shield", "spiked collar"],
#     "immunity": ["fire"],
#     "origin": ["britannic", "norse"],
#     "pose": ["standing over a kobold, breathing fire on its shield"],
#     "race": ["hell hound"],
#     "role": ["fire-breathing hound"],
#     "weapons": ["bite", "fire breath"]}}
#  ]}
# ///
