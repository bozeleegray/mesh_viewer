"""Magma Mephit, Small, 25 mm base: the glutton among the mephits, in a smithy. It squats on the anvil with a sword
between its teeth, grip in the right hand, and pulls the red-hot blade out like taffy with the left; the steel sags,
drips, and droops over the hand down into the quench bucket.

Body: crust of cooled rock with cracks between the slabs, heavy jaw with two rows of clenched teeth, staring eyes, horns
curved forward, a mane of fire, a full belly, frog legs with the toes over the edge of the anvil, bat wings, a tail with
its tip on fire. Melt drips off the elbows and runs down the anvil.

Base: flagstones, the anvil on a hooped stump, the bucket, a shield with a hole melted through it, the smith's hammer,
and a fire newt that gnaws a horseshoe.

Engraved HP 22 (SRD 5.1 Magma Mephit).

Conventions: millimetres, Z up, the mephit faces -Y, x > 0 is its left side.
"""
import numpy as np

from detailkit import rustmodel
from detailkit.sdf import Noise3

META = {"name": "Magma Mephit", "diam": 25.0, "size": "S", "height": 20.0, "color": (150, 92, 70)}
TAGS = {"category": "monster", "race": "mephit", "creature_type": "elemental", "role": "trickster",
        "weapons": ["claws", "fire breath"], "gear": ["sword", "anvil", "shield"], "armor": "none",
        "features": ["wings", "horns", "cracked crust", "flame crown", "claws", "tail", "dripping magma", "molten sword",
                     "smithy base", "newt"],
        "pose": "squatting"}
INFO = {}


def build():
    return rustmodel.build("magma_mephit", INFO)  # dnd-models/src/models/magma_mephit.rs


def measure_height(m):
    """Top of the mane of fire above the base top."""
    return INFO["height"]


def crust_fn(seed, amp=0.12, crack=0.14, cell=1.1):
    """Displacement for a cracked lava crust: slabby lumps plus fissures along the zero set of a noise field."""
    n1, n2, n3 = Noise3(cell, seed), Noise3(cell * 0.55, seed + 1), Noise3(0.3, seed + 2)

    def fn(X, Y, Z):
        lump = amp * np.clip(n1(X, Y, Z) * 1.6, -1, 1) * 0.5 + 0.02 * n3(X, Y, Z)
        a = np.abs(n2(X, Y, Z))
        fiss = crack * np.clip(1.0 - a / 0.09, 0.0, 1.0)
        return lump + fiss
    return fn


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/magma_mephit.py",
#  "items": [
#   {"id": "detail:magma_mephit", "name": "Magma Mephit", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 20.0, "preview": "dnd-minis/previews/detail/magma_mephit.jpg", "hp": 22, "armor_class": 11, "challenge": 0.5, "stat_block": "Magma Mephit (SRD 5.1)", "engraved": "HP 22",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "damage": ["fire", "slashing"],
#     "environment": ["caves", "mountain", "plane-of-earth", "plane-of-fire", "underdark"],
#     "features": ["claws", "cracked crust", "dripping magma", "flame crown", "horns", "molten sword", "newt", "smithy base", "tail", "wings"],
#     "gear": ["anvil", "shield", "sword"],
#     "immunity": ["fire", "poison"],
#     "pose": ["squatting"],
#     "race": ["mephit"],
#     "role": ["trickster"],
#     "vulnerability": ["cold"],
#     "weapons": ["claws", "fire breath"]}}
#  ]}
# ///
