"""Mezzoloth, Medium, 25 mm base: a beetle-shelled, four-armed fiend soldier who fights for whoever pays.

It stands on a slope of black basalt with its trident grounded, both right hands on the haft. The upper left claw is
open to strike; the lower left dangles the purse it was hired with, and coins have already spilled from it.

Head: wide and low under the shell's front edge, with bulging faceted eyes, a forked brow horn, toothed sickle
mandibles, palps and clubbed antennae.
Body: a rimmed pronotum over the shoulders, two grooved wing cases with a seam and flared points, and belly plates.
Limbs: `arthro` podomeres, keeled and spurred; three-fingered claws; two-clawed feet on back-bent legs.
Trident: leaf-bladed centre tine, two barbed side tines, collar, grip binding and a butt spike.

Base (rocky): hexagonal basalt columns, a split lava crust with molten beads, a cloven helmet and the coins.

No SRD stat block, so the base is engraved with the name only. Size (Medium), the trident, the claws and the home
plane (Gehenna) are from the summary at https://www.aidedd.org/monster/mezzoloth; the pose and scene are original.

Conventions: millimetres, Z up, the front faces -Y, x > 0 is its left side.
"""
import numpy as np

from detailkit import rustmodel

META = {"name": "Mezzoloth", "diam": 25.0, "size": "M", "height": 27.0, "color": (158, 162, 142)}
TAGS = {"category": "monster", "race": "mezzoloth", "creature_type": "fiend", "role": "soldier",
        "weapons": ["trident", "claws"], "gear": ["coin purse"], "armor": "none",
        "features": ["four arms", "beetle carapace", "mandibles", "faceted eyes", "antennae", "clawed feet"],
        "pose": "standing with a grounded trident, one claw raised, dangling a purse"}
INFO = {}


def _local(c, R, fn):
    """fn(x, y, z) of the coordinates in the frame R at c."""
    c, R = np.asarray(c, float), np.asarray(R, float)

    def g(X, Y, Z):
        d = X - c[0], Y - c[1], Z - c[2]
        return fn(*(R[0, i] * d[0] + R[1, i] * d[1] + R[2, i] * d[2] for i in range(3)))
    return g


def build():
    return rustmodel.build("mezzoloth", INFO)  # dnd-models/src/models/mezzoloth.rs


def measure_height(m):
    """Top of the skull, without the horns or the trident, above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/mezzoloth.py",
#  "items": [
#   {"id": "detail:mezzoloth", "name": "Mezzoloth", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 27.0, "preview": "dnd-minis/previews/detail/mezzoloth.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "environment": ["abyss", "nine-hells"],
#     "features": ["antennae", "beetle carapace", "clawed feet", "faceted eyes", "four arms", "mandibles"],
#     "gear": ["coin purse"],
#     "pose": ["standing with a grounded trident, one claw raised, dangling a purse"],
#     "race": ["mezzoloth"],
#     "role": ["soldier"],
#     "weapons": ["claws", "trident"]}}
#  ]}
# ///
