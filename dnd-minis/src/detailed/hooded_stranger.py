"""Hooded Stranger (#44), Medium, 25 mm base: a cloaked traveller leaning on a staff, weight on the left
leg, right ankle crossed in front, the left hand resting on a sword hilt that shows through the opening
of the cloak.

Built on the clothed human kit (`human.py`) and the bandit realism kit (`bandit_kit.py`): muscled arms
and legs under the sleeves and trousers, a naturalistic head and gloved, knuckled hands.

Hood: a cloth hood sitting a cloth thickness off the skull, its brim overhanging the brow and reaching
just past the face, so the face sits recessed in a deep, shadowed opening with a rolled hem; the slack
cloth gathers behind the crown into a soft point lying down the back along a centre seam, and the sides
fall into a cowl over the shoulders, with drape folds running down the sides of the hood and hanging
round the cowl. Face (inside the hood, head pitched only slightly down so it stays legible): a lean,
weathered face with a square, stubbled jaw, hollow cheeks, a thin mouth with a scar through the lip and
a second scar down the right cheek. Shoulder cape under the cowl; cloak: a full-length open shell
hanging from the cape in irregular folds (three fold frequencies) that deepen toward the hem, the front
edges rolled and falling outward with long folds beside them, a stitched hem band and a weathered hem
with frayed V notches; a ring brooch with a pin at the throat; two sewn patches and a darned tear on the
back. Under it: a belted tunic with a short skirt and trousers; on the belt a flap pouch and a dagger in
a tooled sheath tucked slantwise through it; gloves with flared, seamed cuffs; boots with turned-down
cuffs, criss-cross laces up the front and stitched soles. Staff: a gently bowed natural staff with grain
lines, branch scars, a gnarled root head with a broken twig, a leather grip under the hand with a
spiral strap edge, end bindings and a hanging tie, a waterskin lashed below the head and an iron
ferrule. Sword: a cross-guard and leather-wrapped grip under the left hand, the scabbard pressing out
the cloak behind the hip. Cobbled road base with a still puddle between the cobbles, a fallen leaf with
veins and a stalk, and a few loose stones.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailed.canine import _n
from detailed.human import Diff, Skirt, Union
from detailkit import config
from detailkit import rustmodel
from detailkit.sdf import Cone, Ellipsoid

META = {"name": "Hooded Stranger", "diam": 25.0, "size": "M", "height": 31.0, "color": (118, 112, 104)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "stranger",
        "weapons": ["staff", "sword", "dagger"], "gear": ["pouch", "waterskin", "brooch", "gloves"], "armor": "none",
        "features": ["hood", "cloak", "tunic", "boots", "scar", "stubble"], "pose": "leaning"}
INFO = {}


def build():
    return rustmodel.build("hooded_stranger", INFO)  # dnd-models/src/models/hooded_stranger.rs


# used by other figures
V3 = lambda *a: np.array(a, float)

HOOD_OC, HOOD_ORAD = V3(0, -3.25, -0.5), V3(1.42, 1.55, 1.85)  # face opening of the hood (head-local)


def hood_ops(J):
    """Cloth hood a cloth thickness off the skull: a brim reaching just past the face, a soft peak behind
    the crown drooping down the back, sides falling into a cowl over the shoulders, open at the face and
    the throat. Returns (ops, detail ops)."""
    s, R = J["hs"], J["Rh"]
    P = lambda q: J["head"] + R @ (np.asarray(q, float) * s)
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * s, R)
    up_w = V3(0, 0, 1)
    Rc, sc = J["Rc"], J["s"]
    fw = R @ V3(0, -1, 0)
    fw = _n(fw - up_w * (fw @ up_w))
    hc = J["head"]
    outer = Union([E((0, 0.4, 0.12), (2.3, 2.55, 2.38)),  # over the skull, a cloth thickness off it
                   E((0, 2.45, 1.05), (1.05, 0.75, 1.0)),  # slack cloth gathered behind the crown
                   E((0, 2.75, -0.35), (0.8, 0.5, 1.35)),  # its soft point, lying down the back of the hood
                   E((0, -1.3, -0.25), (2.3, 2.1, 2.6)),  # brim, overhanging the brow just past the face
                   E((0, 0.15, -1.35), (2.5, 2.35, 1.55)),  # fuller round the jaw
                   Cone(hc - fw * 0.5 * s + up_w * 0.1 * s, J["neck"] - fw * 0.35 * s - up_w * 1.2 * sc, 2.25 * s, 2.55 * sc),  # sides fall to the shoulders
                   Ellipsoid(J["neck"] + Rc @ (V3(0, 0.3, 0.05) * sc), V3(3.75, 3.0, 1.35) * sc, Rc)],  # cowl on the shoulders
                  k=0.85 * s)
    opening = Union([E(HOOD_OC, HOOD_ORAD), Cone(P((0, -3.1, -1.7)), P((0, -3.6, -4.2)), 1.2 * s, 1.55 * s)], k=0.4 * s)
    ops = [("add", Diff(outer, opening, 0.16 * s), 0.3)]
    det = []
    seam = [P((0, 0.4 + 2.53 * math.sin(t), 0.12 + 2.36 * math.cos(t))) for t in np.linspace(0.15, 0.62, 4)] + \
           [P((0, 2.6, 1.6)), P((0, 3.15, 0.6)), P((0, 3.2, -0.6)), P((0, 2.95, -1.5))]
    for a, b in zip(seam[:-1], seam[1:]):  # centre-back seam over the crown to the peak
        det.append(("add", Cone(a, b, config.r_feature(0.12 * s)), 0.06 * s))
    return ops, det


def hood_hem(f, J):
    """Rolled hem round the face opening: for each angle round the opening axis, scan from the front of
    the brim backward and take the first slice that holds hood material."""
    s, R = J["hs"], J["Rh"]
    P = lambda q: J["head"] + R @ (np.asarray(q, float) * s)
    ys = np.arange(HOOD_OC[1] - HOOD_ORAD[1], HOOD_OC[1] + 0.85, 0.05)
    ts = np.arange(0.6, 2.8, 0.05)
    rim = []
    for a in np.radians(np.arange(-112, 113, 8)):
        d = V3(math.sin(a), 0.0, math.cos(a))
        for y in ys:
            pts = np.array([P(V3(0, y, HOOD_OC[2]) + d * t) for t in ts])
            ins = np.nonzero(f.sample(pts) < 0)[0]
            if len(ins):
                rim.append(P(V3(0, y + 0.12, HOOD_OC[2]) + d * (ts[ins[0]] + 0.08)))
                break
    rr = config.fdm_pick(0.3, 0.6)
    for a, b in zip(rim[:-1], rim[1:]):
        if np.linalg.norm(b - a) < 1.5 * s:
            f.add(Cone(a, b, rr), k=0.12 * s)


class Cloak(Skirt):
    """Open cloak shell (Skirt) with irregular folds: three fold frequencies with their own phases, so
    the folds vary in width and depth round the body instead of an even ripple, deepening toward the
    hem; a slightly ragged hem line."""

    def __call__(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y = X - self.c[0], Y - self.c[1]
        th = np.arctan2(x, -y) - self.yaw
        th = (th + np.pi) % (2 * np.pi) - np.pi
        depth = np.clip(self.zt - Z, 0.0, None)
        amp, nf = self.folds
        frac = np.clip(depth / max(self.zt - self.zb, 1e-6), 0.0, 1.0)
        half_open = self.o0 + (self.o1 - self.o0) * frac
        edge = np.clip(1.0 - (np.abs(th) - half_open) / 0.7, 0.0, 1.0)  # fuller folds where the front edges hang
        env = np.clip(depth / 4.0, 0.0, 1.0) * (0.55 + 0.45 * frac) * (1.0 + 0.6 * edge)
        ripple = (np.sin(nf * th + 0.7) + 0.55 * np.sin((nf - 4) * th + 2.3 + 0.8 * frac) +
                  0.3 * np.sin((nf + 5) * th + 4.1)) * env / 1.3
        r0 = 1.0 / np.sqrt((np.sin(th) / self.rx) ** 2 + (np.cos(th) / self.ry) ** 2)
        rc = r0 + self.flare * depth + amp * ripple + 0.9 * edge ** 2 * np.clip(depth / 5.0, 0.0, 1.0)  # front edges fall outward
        r = np.sqrt(x * x + y * y)
        d_shell = np.abs(r - rc) - 0.5 * self.t
        zb = self.zb + self.hem_amp * (np.sin(5 * th + 1.3) + 0.4 * np.sin(13 * th + 0.4))
        d_z = np.maximum(Z - self.zt, zb - Z)
        d_open = (half_open - np.abs(th)) * rc
        d = np.maximum(np.maximum(d_shell, d_z), d_open)
        rb = 0.62 * self.t
        bead_hem = np.maximum(np.sqrt((r - rc) ** 2 + (Z - zb - 0.3 * self.t) ** 2) - rb, d_open)
        rbo = 0.75 * self.t  # rolled front edges: a fuller bead than the hem
        bead_open = np.maximum(np.sqrt((r - rc + 0.15 * self.t) ** 2 + (d_open + 0.35 * self.t) ** 2) - rbo, d_z)
        return np.minimum(d, np.minimum(bead_hem, bead_open))


def measure_height(m):
    """Crown of the skull above the base top (the hood rises about 1 mm above it)."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hooded_stranger.py",
#  "items": [
#   {"id": "detail:hooded_stranger", "name": "Hooded Stranger", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/hooded_stranger.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "environment": ["urban"],
#     "features": ["boots", "cloak", "hood", "scar", "stubble", "tunic"],
#     "gear": ["brooch", "gloves", "pouch", "waterskin"],
#     "pose": ["leaning"],
#     "race": ["human"],
#     "role": ["stranger"],
#     "weapons": ["dagger", "staff", "sword"]}}
#  ]}
# ///
