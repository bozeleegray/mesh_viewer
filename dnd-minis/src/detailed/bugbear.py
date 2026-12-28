"""Bugbear (#61), Medium, 25 mm base: a hulking, shaggy bugbear creeping forward in a hunched sneak,
knees bent and the left foot leading, a spiked morningstar resting on its right shoulder and a crude
plank shield held forward on its long left arm.

Head: a bearish goblinoid. Broad skull under a heavy, bossed brow ridge with frown furrows, small
deep-set eyes with heavy lids, a short broad muzzle ending in a wide, flat nose pad with flared
nostrils, a half-open mouth with lips, mouth-corner creases and small fangs (two upper, two lower
jutting up past the lip). Cupped ears (second realism pass: shorter and round-tipped, bearish rather than
horn-like): a rounded blade with a hollowed bowl, a rolled rim, an inner
fold (antihelix) and tragus, and a tuft of long hairs at each tip; a shaggy ruff of locks sweeps back
from the cheeks.

Fur (realism pass): a directional lock pass drawn as hair. Each region has a lie (flow direction) and
lock size: the surface is shingled into low tiers of locks along the flow, each tier rising to ragged
pointed tips that overlap the roots of the next, split lengthwise by clump grooves, and streaked with fine
strands drawn out along the lie (`StrandFur`), so the coat reads as bundles of hair rather than clay
shingles or wax drips. Short and fine on the face (from the nose back), medium on the body (down and back)
and thighs, long and shaggy on the shoulders, forearms and calves, swept back into a ruff on the cheeks;
a single row of short separate locks, tapering to fine points, lies over the shoulder mantle. Second realism
pass: the lock relief is lowered about a fifth everywhere (the coat read as clay drips) and the mantle's
second row of long locks is dropped.

Limbs: muscled arms (deltoid cap, biceps, triceps, olecranon, a heavy forearm mass tapering to a
flattened wrist). Knuckled hands with three-segment fingers: the right hand wraps the morningstar haft
(thumb over the index finger), the left grips the shield's grip bar behind the boards; hooked claws at
every fingertip. Digitigrade-ish broad feet: raised heel, a long instep down to a broad ball pad, four
knuckled toes with hooked claws biting into the ground. No tail.

Gear: two hide straps crossing on the chest and back with a ring where they cross; a thick buckled belt
(iron frame buckle with prong, the strap end hanging) carrying a hide loincloth front and back that
hangs in vertical folds widening toward a ragged, torn hem. Morningstar: a wrapped wooden haft with an
iron collar and a ball head banded with iron and set with spikes. Shield: rough planks with an
irregular outline, plank seams, back battens and grip bar, an iron boss, nails and three claw gouges,
strapped to the forearm. Earth base.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailed.canine import _n
from detailkit import config
from detailkit import rustmodel
from detailkit.sdf import Func, Noise2, Noise3, frame

META = {"name": "Bugbear", "diam": 25.0, "size": "M", "height": 36.0, "color": (140, 116, 92)}
TAGS = {"category": "monster", "race": "bugbear", "creature_type": "humanoid", "role": "warrior",
        "weapons": ["morningstar"], "gear": ["plank shield", "belt"], "armor": "none", "features": ["fangs",
        "loincloth", "claws", "fur", "hunched", "muscular"], "pose": "creeping"}
INFO = {}


def build():
    return rustmodel.build("bugbear", INFO)  # dnd-models/src/models/bugbear.rs


# used by other Python models


def _perp(d, axis):
    """Unit component of d perpendicular to axis."""
    a = _n(axis)
    d = np.asarray(d, float)
    return _n(d - a * (d @ a))


class LockFur:
    """Directional fur of overlapping locks for canine.fur_pass (duck-types FurRegion).
    caps: capsules where it applies; flow: lie of the fur; width / length: lock size (mm); amp: tier
    step (mm). Along the flow the surface rises in tiers to ragged, pointed lock tips, then drops back
    under the next tier; clump grooves along the flow split each tier into locks."""

    def __init__(self, caps, flow, width, length, amp, seed):
        self.caps, self.W, self.L, self.amp = caps, float(width), float(length), float(amp)
        u, v, w = frame(flow)
        self.U = np.stack([u, v, w])
        self.n_clump = Noise3(1.0, seed, n=96)
        self.n_tier = Noise3(1.0, seed + 31, n=96)
        self.n_zig = Noise3(1.0, seed + 57, n=96)

    def value(self, P):
        q = P @ self.U.T
        a, b, c = q[:, 0], q[:, 1], q[:, 2]
        W, L = self.W, self.L
        nc = np.abs(self.n_clump(a / W, b / W, c / (W * 4.5)))
        groove = np.clip(1.0 - nc / 0.32, 0.0, 1.0)  # V grooves between the locks
        zig = np.abs(self.n_zig(a / (W * 1.3), b / (W * 1.3), c / (L * 5.0)))  # V-shaped lock tips
        off = 0.5 * self.n_tier(a / (W * 3.5), b / (W * 3.5), c / (L * 3.0))
        t = c / L + off + 0.9 * zig
        fr = t - np.floor(t)
        saw = np.where(fr < 0.8, fr / 0.8, (1.0 - fr) / 0.2) ** 1.3  # rises to the lock tip, then tucks under
        return self.amp * (0.7 * (0.5 - saw) + 0.65 * groove * (0.5 + 0.5 * saw) - 0.15)


class StrandFur(LockFur):
    """LockFur with lower tiers and hair strands: fine streaks drawn out along the lie of the fur, so the
    locks read as bundles of hair instead of smooth clay shingles (bugbear realism pass). The streaks are
    elongated noise along the flow, independent of the surface normal; on FDM they would be lost, so only
    the locks remain."""

    def __init__(self, caps, flow, width, length, amp, seed, tier=0.8, strand=0.3):
        super().__init__(caps, flow, width, length, amp, seed)
        self.tier = float(tier)
        self.ws = float(strand)  # strand bundle spacing (mm)
        self.n_str = Noise3(1.0, seed + 77, n=96)
        self.n_str2 = Noise3(1.0, seed + 91, n=96)

    def value(self, P):
        if config.FDM:  # FDM keeps the plain lock pass: the strands would be lost and lower tiers gain nothing
            return super().value(P)
        v = self.tier * super().value(P)
        q = P @ self.U.T
        a, b, c = q[:, 0], q[:, 1], q[:, 2]
        ws = self.ws
        st = self.n_str(a / ws, b / ws, c / (ws * 9.0)) + 0.5 * self.n_str2(a / (ws * 0.6), b / (ws * 0.6), c / (ws * 6.0))
        return v + min(0.06, 0.25 * self.amp + 0.02) * st


class Drape(Func):
    """Hanging hide panel centred on x = x0: its mid-surface runs from y_top at z_top to y_bot at z_bot,
    folded along Y in vertical folds that deepen and widen toward a ragged hem; thickness t."""

    def __init__(self, x0, half_top, half_bot, y_top, y_bot, z_top, z_bot, t, seed, lam=1.7, fold=0.5, phase=0.0):
        self.x0, self.h0, self.h1 = float(x0), float(half_top), float(half_bot)
        self.y0, self.y1, self.z0, self.z1, self.t = float(y_top), float(y_bot), float(z_top), float(z_bot), float(t)
        self.lam, self.fold, self.phase = float(lam), float(fold), float(phase)
        self.rag = Noise2(1.0, seed)
        self.wob = Noise2(1.0, seed + 5)
        m = self.fold + self.t + 0.6
        lo = (self.x0 - self.h1 - 1.0, min(self.y0, self.y1) - m, self.z1 - 1.6)
        hi = (self.x0 + self.h1 + 1.0, max(self.y0, self.y1) + m, self.z0 + 0.6)
        super().__init__(self._d, lo, hi)

    def _ys(self, x, Z):
        """Mid-surface Y at (x, Z), and s (0 at the top, 1 at the hem)."""
        s = np.clip((self.z0 - Z) / (self.z0 - self.z1), 0.0, 1.25)
        lam = self.lam * (0.75 + 0.45 * s)  # folds fan out toward the hem
        ph = 2 * math.pi * x / lam + self.phase + 1.0 * self.wob(x / 1.2, Z / 4.0)  # irregular folds
        amp = self.fold * np.sqrt(s + 0.04) * (0.75 + 0.45 * self.wob(x / 0.9 + 7.0, Z / 2.5 + 3.0))
        return self.y0 + (self.y1 - self.y0) * s + amp * np.sin(ph), s

    def _d(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x = X - self.x0
        ys, s = self._ys(x, Z)
        e = 0.03
        gx = (self._ys(x + e, Z)[0] - self._ys(x - e, Z)[0]) / (2 * e)
        gz = (self._ys(x, Z + e)[0] - self._ys(x, Z - e)[0]) / (2 * e)
        dp = np.abs(Y - ys) / np.sqrt(1.0 + gx ** 2 + gz ** 2) - self.t / 2
        dx = np.abs(x) - (self.h0 + (self.h1 - self.h0) * s)
        hem = self.z1 + 0.8 * self.rag(x / 0.8, 3.0)  # broad ragged tongues
        dz = np.maximum(hem - Z, Z - self.z0)
        rr = 0.3 * self.t
        q0, q1, q2 = dp + rr, dx + rr, dz + rr
        out = np.sqrt(np.maximum(q0, 0) ** 2 + np.maximum(q1, 0) ** 2 + np.maximum(q2, 0) ** 2)
        return out + np.minimum(np.maximum(np.maximum(q0, q1), q2), 0) - rr


def measure_height(m):
    """Crown of the head (ears excluded) above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bugbear.py",
#  "items": [
#   {"id": "detail:bugbear", "name": "Bugbear", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 36.0, "hp": 27, "armor_class": 16, "challenge": 1.0, "stat_block": "Bugbear (SRD 5.1)", "engraved": "HP 27",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["desert", "forest", "grassland", "hills", "jungle", "mountain", "swamp", "underdark"],
#     "features": ["claws", "fangs", "fur", "hunched", "loincloth", "muscular"],
#     "gear": ["belt", "plank shield"],
#     "origin": ["britannic"],
#     "pose": ["creeping"],
#     "race": ["bugbear"],
#     "role": ["warrior"],
#     "weapons": ["morningstar"]}}
#  ]}
# ///
