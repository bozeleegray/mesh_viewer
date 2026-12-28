"""Blacksmith (#36), Medium, 25 mm base: a dwarven smith at his anvil, a heavy hammer raised in his right
hand, his left hand holding a pair of tongs whose jaws grip the tang of a blade lying on the anvil face.

Dwarf proportions (stocky: a broad chest and shoulders, a big head, a wide, knee-bent stance). The arms
are kept short and close to the body (the right elbow tucked down and back under the raised hammer, the
left hand low in front), so neither arm is stretched under the dwarf scaling. Head: a broad face (heavy
brow, a big nose, a scowl), bushy brows, hair swept back under a twisted headband; a long beard worked
into two braids with bands, whose ends are tucked behind the apron bib. Body: bare, muscular arms
(deltoids, biceps, forearm muscles, leather wrist bracers), a thick leather apron from the chest to below
the knees with a stitched border, a pocket and burn marks (pits and scorched blisters), a neck strap and
waist ties crossing the bare back; trousers and heavy boots. Hammer: a wrapped haft and a square-faced
head with a cross peen. Tongs: two long reins hinged at a rivet, the jaws gripping the blade's tang.
Blade: a sword blank with a fuller (painted glowing). Anvil: a London-pattern anvil (horn, face, heel
with a hardy hole, waist and feet) standing on the base. Cobblestone base with a few scraps.

Realism pass: the naturalistic head of the bandit kit (open eyes under lids, nasolabial folds, crow's
feet, ears) with dwarven character kept: a broad, fleshy nose with nostril wings, a lower heavy brow, fine
strand-drawn brows knitted into a frown and forehead furrows. The lumpy curls give way to hair combed back
under the twisted headband with strand grooves, gathered at the nape. The beard is a single flowing mass
from the cheeks over the jaw with strand grooves running down it and a combed texture, a drooping
moustache with a parting groove, and two three-strand plaits (interleaved strands instead of stacked
lobes) bound with bands and tucked under the bib. He now wears a short-sleeved linen shirt under the
apron: cloth laid over the chest and back, sleeves ending in rolled cuffs above the bare, muscled forearms,
a collar band at the neck, armhole and yoke seams and drape folds down the back. Rivets fix the neck strap
to the bib. Base: a quench bucket (staves, two iron hoops, water inside) behind him and two horseshoes on
the cobbles. FDM leaves the hair and beard strand grooves, the beard texture, the shirt seams and folds and
the horseshoe nail holes off (they fall below 1 mm) and thickens the plait strands and cuffs.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailed.biped import lerp, tube
from detailed.canine import _n
from detailkit import config
from detailkit import rustmodel

META = {"name": "Blacksmith", "diam": 25.0, "size": "M", "height": 23.0, "color": (120, 112, 104)}
TAGS = {"category": "npc", "race": "dwarf", "creature_type": "humanoid", "role": "blacksmith", "weapons": ["hammer"],
        "gear": ["tongs", "anvil", "apron", "sword blank", "shirt", "bucket", "horseshoes"], "armor": "none",
        "features": ["beard", "braids", "moustache", "boots", "muscular", "headband"], "pose": "hammer raised"}
INFO = {}


def build():
    return rustmodel.build("blacksmith", INFO)  # dnd-models/src/models/blacksmith.rs


# used by other Python models

def plait(f, pts, r, fwd, seed=0):
    """Three-strand plait along a polyline: strands weave side to side and over/under each other."""
    P_ = np.asarray(pts, float)
    seg = np.linalg.norm(np.diff(P_, axis=0), axis=1)
    L = np.r_[0.0, np.cumsum(seg)]
    n = max(8, int(L[-1] / 0.18))
    period = config.fdm_pick(2.4, 3.8)
    rs = config.fdm_pick(0.34, 0.5)
    for k3 in range(3):
        strand = []
        for u in np.linspace(0, L[-1], n):
            i = min(np.searchsorted(L, u, side="right") - 1, len(seg) - 1)
            t = (u - L[i]) / max(seg[i], 1e-6)
            c = lerp(P_[i], P_[i + 1], t)
            d = _n(P_[i + 1] - P_[i])
            side_ = _n(np.cross(d, fwd))
            out = np.cross(side_, d)
            th = 2 * math.pi * u / period + 2 * math.pi * k3 / 3
            taper = 1.0 - 0.25 * u / L[-1]
            amp = config.fdm_pick(0.55, 0.62)
            strand.append(c + side_ * math.sin(th) * r * amp * taper + out * math.sin(2 * th) * r * 0.22)
        tube(f, strand, rs * np.linspace(1.0, 0.85, len(strand)), k=0.06)


def measure_height(m):
    """Crown of the skull above the base top."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/blacksmith.py",
#  "items": [
#   {"id": "detail:blacksmith", "name": "Blacksmith", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 23.0, "preview": "dnd-minis/previews/detail/blacksmith.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["beard", "boots", "braids", "headband", "moustache", "muscular"],
#     "gear": ["anvil", "apron", "bucket", "horseshoes", "shirt", "sword blank", "tongs"],
#     "pose": ["hammer raised"],
#     "race": ["dwarf"],
#     "role": ["blacksmith"],
#     "weapons": ["hammer"]}}
#  ]}
# ///
