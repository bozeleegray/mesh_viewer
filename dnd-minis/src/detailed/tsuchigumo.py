"""Tsuchigumo, Large, 50 mm base: the giant earth-spider yokai of Japanese legend that lairs in mountain
caves. It has a tiger-striped spider's body and long legs, and the face of an oni. When Minamoto no Raiko
cut it open, the skulls of the people it had eaten poured out of its belly. Here it rears its front legs
over the last one who came for it, skulls already rolling out of the cut in its side.

Detail pass (modelled from scratch; it was the Phase Spider's smooth body with a small mask on the front):
- Body and legs: swept forms (`Swept`) in tiers of pointed locks of fur (`fur_tiers`), with smooth tiger
  stripes that run to points down the abdomen and ring the legs; spines on the shanks, paired claws.
- Head: an oni's, large enough to read at arm's length: knotted brow, glaring eyes with six small spider's
  eyes above them, flared nose, roaring mouth with tusks and a tongue, ringed horns, a mane and a beard, and
  a spider's hooked fangs at the corners of the jaw.
- Belly: a long gash with curled lips in its left side; skulls inside it, falling, and heaped on the floor.
- Base: a cave floor under a torn orb web, stalagmites tied to the spinnerets by a thread, a victim
  wrapped in silk with the face pressing through, a samurai's kabuto and his sword stuck in the ground.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math
import numpy as np

from detailkit import config, rustmodel
from detailed.canine import _smoothstep
from detailed.loft import cord as _cord
from detailed.mushhushshu import Swept

META = {"name": "Tsuchigumo", "diam": 50.0, "size": "L", "height": 22.0, "color": (158, 122, 88)}
TAGS = {"category": "monster", "race": "tsuchigumo", "creature_type": "monstrosity", "role": "ambusher",
        "weapons": ["bite", "legs", "tusks"], "gear": ["kabuto", "katana"], "armor": "none",
        "features": ["spider body", "oni face", "horns", "tusks", "mane", "striped legs", "webs", "skulls"],
        "pose": "rearing, front legs raised"}
INFO = {}


def cord(pts, rs):
    """`loft.cord`, never thinner than 1.1 mm on FDM."""
    return _cord(pts, [config.fdm_pick(r, max(r, 0.55)) for r in rs])


def fur_tiers(p, th, n_round, gap):
    """Relief 0..1 of one tier of pointed locks per unit of p, n_round locks to the circumference, points toward
    +p; `gap` (0..1) is the part of the tier left bare between the points and the next roots: the stripe."""
    k = np.floor(p)
    x = p - k
    q = n_round * th / (2 * math.pi) + 0.5 * np.mod(k, 2)
    cell = np.round(q)
    v = q - cell + 0.2 * x * np.sin(cell * 2.7 + k * 1.9)  # locks lean a little to either side
    y = np.abs(v)
    end = (1 - gap) * (1 - 0.4 * np.clip(y / 0.5, 0, 1) ** 1.2) * (0.92 + 0.08 * np.sin(cell * 4.3 + k))
    u = x / np.maximum(end, 0.05)
    strands = config.fdm_pick(0.1, 0.0) * np.cos(v * 6 * math.pi)
    h = (0.12 + 0.88 * np.clip(u, 0, 1)) * (1 - 0.55 * np.clip(y / 0.5, 0, 1.1) ** 1.6 + strands)
    return h * _smoothstep(0.0, config.fdm_pick(0.2, 0.3), 1.08 - u)


class Furred(Swept):
    """Swept form in tiers of fur with smooth stripes between them. tiers(s, th) gives (tier coordinate, gap)."""

    def __init__(self, rows, dorsal, n_round, amp, tiers):
        super().__init__(rows, dorsal)
        self.n_round, self.amp, self.tiers = n_round, amp, tiers
        self.pad = amp

    def __call__(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        P = np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1)
        d, j, th = self.coords(P)
        near = np.abs(d) < 1.2
        j, th = j[near], th[near]
        s = self.s[j] + ((P[near] - self.c[j]) * self.T[j]).sum(1)
        p, gap = self.tiers(s, th)
        d[near] -= self.amp * fur_tiers(p, th, self.n_round, gap)
        return d.reshape(X.shape)


def build():
    return rustmodel.build("tsuchigumo", INFO)  # dnd-models/src/models/tsuchigumo.rs


def measure_height(m):
    """Crown of the head above the base top (horns and legs excluded)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/tsuchigumo.py",
#  "items": [
#   {"id": "detail:tsuchigumo", "name": "Tsuchigumo", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 22.0, "preview": "dnd-minis/previews/detail/tsuchigumo.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["caves", "mountain"],
#     "features": ["horns", "mane", "oni face", "skulls", "spider body", "striped legs", "tusks", "webs"],
#     "gear": ["kabuto", "katana"],
#     "origin": ["japanese"],
#     "pose": ["rearing, front legs raised"],
#     "race": ["tsuchigumo"],
#     "role": ["ambusher"],
#     "weapons": ["bite", "legs", "tusks"]}}
#  ]}
# ///
