"""Barlgura, Large, 50 mm base (#1103): a six-fingered ape demon of the Abyss coming over a fallen tree.

It has just landed from a leap. The left hand is clamped on the trunk, claws through the bark; the right arm is flung
up and back for a blow, all six fingers spread. The head is thrust forward between the shoulders, roaring.

Head: low skull with a crest of hair, a heavy scowling brow over small deep eyes, broad cheek pads, a flat nose with
flared nostrils, wrinkles up the muzzle, and a gaping mouth with two boar-like tusks, fangs, a tooth row and a tongue.
Body: barrel chest with bare pectorals and belly, arms longer than the legs, short bowed legs with grasping feet. Every
hand has five fingers and a thumb, every foot five toes and a thumb-like big toe.
Fur: overlapping locks combed down the back, shoulders, arms, flanks and thighs, longest on the forearms and nape.

Base (earth): the trunk with furrowed bark, a splintered end, a broken branch and claw furrows; an adventurer's
stoved-in kettle hat, a snapped spear, stones and toadstools.

No SRD stat block, so the base is engraved with the name only. Size (Large), type and home plane (Abyss), climbing and
the leap are from the summary at https://www.aidedd.org/monster/barlgura; the pose and scene are original.

FDM: surfaces grow by 0.12 mm, lock tips, claws and teeth are blunter, the claw furrows are wider, the splinters of
the trunk are shorter, and the tendons and pupils are left out.

Conventions: millimetres, Z up, the front faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailed import loft
from detailed.canine import _n
from detailkit import config, rustmodel

META = {"name": "Barlgura", "diam": 50.0, "size": "L", "height": 33.0, "color": (186, 112, 74)}
TAGS = {"category": "monster", "race": "barlgura", "creature_type": "fiend", "role": "brute",
        "weapons": ["claws", "tusks"], "gear": ["kettle hat", "broken spear"], "armor": "none",
        "features": ["shaggy fur", "tusks", "six fingers", "long arms", "claws", "roaring", "fallen tree"],
        "pose": "one hand clamped on a fallen tree, the other arm flung up to strike"}
INFO = {}
UP = np.array([0, 0, 1.0])


def lock(*a, **k):
    """loft.lock with a tip thick enough for the resin limit."""
    q = loft.lock(*a, **k)
    q.r = np.maximum(q.r, config.fdm_pick(0.33, 0.47))
    return q


def _coat(f, snap, rng, a, b, rows, n, flow, L, w, rmax, skip=None, droop=0.5, lift=0.3):
    """Locks over a limb or trunk along a-b. Each root is found by walking out from the axis on the snapshot field."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    ax = _n(b - a)
    e1 = _n(np.cross(ax, [0.31, 0.9, 0.2]))
    e2 = np.cross(ax, e1)
    for i in range(rows):
        for j in range(n):
            t = (i + 0.5 + rng.uniform(-0.28, 0.28)) / rows
            th = 2 * math.pi * (j + 0.5 * (i % 2) + rng.uniform(-0.2, 0.2)) / n
            d = e1 * math.cos(th) + e2 * math.sin(th)
            o = a + (b - a) * t
            if skip is not None and skip(t, d):
                continue
            p = snap.surface_point(o, d, t_max=rmax)
            if p is None:
                continue
            g = np.array([snap.sample([p + v * 0.35])[0] - snap.sample([p - v * 0.35])[0] for v in np.eye(3)])
            nr = _n(g)
            fl = np.asarray(flow, float)
            if nr @ d < 0.35:  # the ray came out through another part of the body
                continue
            tg = _n(fl) - nr * float(_n(fl) @ nr)
            if np.linalg.norm(tg) < 0.5:  # the coat would stand on end here: let it hang instead
                tg = tg - (UP - nr * nr[2]) * 0.8
            tg = _n(tg + 1e-6)
            if snap.sample([p + nr * 1.0 + tg * 1.0])[0] < 0.2:  # no room: the root is in a fold
                continue
            ln = L * rng.uniform(0.8, 1.2)
            bend = _n(tg - UP * droop - nr * 0.12 + rng.normal(0, 0.12, 3))
            f.add(lock(p - nr * 0.3, tg + nr * lift, ln, w * rng.uniform(0.85, 1.15), np.cross(nr, tg), bend, t=0.4, wob=rng.uniform(-0.09, 0.09)), 0.08)


def build():
    return rustmodel.build("barlgura", INFO)  # dnd-models/src/models/barlgura.rs


def measure_height(m):
    """Top of the crest of hair on the head above the base top; the raised hand is higher."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/barlgura.py",
#  "items": [
#   {"id": "detail:barlgura", "name": "Barlgura", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 33.0, "preview": "dnd-minis/previews/detail/barlgura.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "environment": ["abyss"],
#     "features": ["claws", "fallen tree", "long arms", "roaring", "shaggy fur", "six fingers", "tusks"],
#     "gear": ["broken spear", "kettle hat"],
#     "pose": ["one hand clamped on a fallen tree, the other arm flung up to strike"],
#     "race": ["barlgura"],
#     "role": ["brute"],
#     "weapons": ["claws", "tusks"]}}
#  ]}
# ///
