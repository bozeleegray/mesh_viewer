"""Steam Mephit, Small, 25 mm base: a cook lifted the lid, and the soup had come alive. The mephit boils over out of the
cauldron with one foot on the rim, the lid for a shield and the ladle for a mace, whistling steam out of both ears.

Mephit: jaws wide open on two rows of teeth, eyes starting out of their sockets, turned-up snout, ringed horns (resin),
long ears laid back; lean, blistered body, the left leg still in the water, spines down the back; one wing thrown up,
one down; the tail hangs over the rim and ends in a barb. Steam: rolling clouds from the ears and from the pot behind
it, a curl on top, low steam that creeps over the rim.
Cauldron: hammered iron with a riveted band, ring handles and three feet, bubbles, foam that runs down the sides.

Base (flagstone): the hearth fire, five logs, embers; the lobster that was meant for the pot makes off with its claws
up, past the hat the cook lost.

Engraved HP 21 (SRD 5.1 Steam Mephit).

Conventions: millimetres, Z up, the mephit faces -Y, x > 0 is its left side.
"""
import numpy as np

from detailkit import rustmodel
from detailkit.sdf import Displace, Sphere

META = {"name": "Steam Mephit", "diam": 25.0, "size": "S", "height": 22.7, "color": (196, 200, 206)}
TAGS = {"category": "monster", "race": "mephit", "creature_type": "elemental", "role": "trickster",
        "weapons": ["claws", "steam breath", "ladle"], "gear": ["cauldron", "pot lid", "ladle"], "armor": "none",
        "features": ["wings", "horns", "steam plumes", "open jaw", "claws", "tail", "cauldron", "fire", "lobster",
                     "cook's hat"],
        "pose": "boiling over out of a cauldron, the lid for a shield, a ladle raised to strike"}
INFO = {}


def puffs(ops, pts, r0, r1, noise, k=0.35):
    """Billowing steam: overlapping displaced spheres along a polyline, swelling from r0 to r1."""
    n = len(pts)
    rng = np.random.default_rng(int(abs(np.asarray(pts[0]).sum()) * 100))
    for i, q in enumerate(pts):
        r = r0 + (r1 - r0) * i / max(n - 1, 1)
        q = np.asarray(q, float)
        ops.append(("add", Displace(Sphere(q, r), noise, 0.25), k))
        for _ in range(3):  # cumulus lobes
            d = rng.normal(size=3)
            d = d / np.linalg.norm(d)
            ops.append(("add", Displace(Sphere(q + d * r * 0.75, r * rng.uniform(0.5, 0.7)), noise, 0.25), k * 0.6))


def build():
    return rustmodel.build("steam_mephit", INFO)


def measure_height(m):
    """Top of the head, between the horns, above the base top."""
    return INFO["height"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/steam_mephit.py",
#  "items": [
#   {"id": "detail:steam_mephit", "name": "Steam Mephit", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 22.7, "preview": "dnd-minis/previews/detail/steam_mephit.jpg", "hp": 21, "armor_class": 10, "challenge": 0.25, "stat_block": "Steam Mephit (SRD 5.1)", "engraved": "HP 21",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "damage": ["fire", "slashing"],
#     "environment": ["caves", "forest", "jungle", "plane-of-fire", "plane-of-water", "urban", "water"],
#     "features": ["cauldron", "claws", "cook's hat", "fire", "horns", "lobster", "open jaw", "steam plumes", "tail", "wings"],
#     "gear": ["cauldron", "ladle", "pot lid"],
#     "immunity": ["fire", "poison"],
#     "pose": ["boiling over out of a cauldron, the lid for a shield, a ladle raised to strike"],
#     "race": ["mephit"],
#     "role": ["trickster"],
#     "weapons": ["claws", "ladle", "steam breath"]}}
#  ]}
# ///
