"""Directional lock fur for spline-swept beasts (Brown Bear, Giant Badger, Giant Weasel realism pass).

The spline bodies (`catmull` + `profile` sweeps) used world-axis sine streaks for fur, which drew
contour rings or vertical stripes round the body. These helpers build `bugbear.LockFur` regions for
`canine.fur_pass` that follow the body instead: the spline is cut into short pieces, each with its own
capsule and a flow along the local tangent (towards the tail), tipped down over the flanks; legs get
regions whose flow runs down the limb.

Conventions: millimetres, Z up, the animal faces -Y and the spline runs from the nose to the tail.
"""
import numpy as np

from detailkit import config
from detailed.bugbear import LockFur as _LockFur
from detailed.canine import _n


def LockFur(caps, flow, width, length, amp, seed):
    """bugbear.LockFur, with FDM softening: the 1.0 mm FDM floor would flag the sharp lock tips as thin,
    so on FDM the locks are 30 % wider and 30 % shallower."""
    return _LockFur(caps, flow, width * config.fdm_pick(1.0, 1.3), length, amp * config.fdm_pick(1.0, 0.7), seed)


def spline_regions(pts, u, profile, spans, seed, pieces=4, droop=0.35, pad=0.8):
    """LockFur regions along a swept spline body.

    pts: (N, 3) spline points from the nose (index 0) to the tail; u: their 0..1 parameter;
    profile(u) -> (half width, half height); spans: [(u0, u1, width, length, amp)], each cut into
    `pieces` capsules whose flow follows the spline tangent with a downward `droop`."""
    regs = []
    n = len(pts) - 1
    s = seed
    for u0, u1, W, L, A in spans:
        cuts = np.linspace(u0, u1, pieces + 1)
        for a, b in zip(cuts[:-1], cuts[1:]):
            i0, i1 = int(round(a * n)), int(round(b * n))
            if i1 <= i0:
                continue
            r = max(max(profile(u[i])) for i in (i0, (i0 + i1) // 2, i1)) + pad
            flow = _n(_n(pts[i1] - pts[i0]) + np.array([0.0, 0.0, -droop]))
            regs.append(LockFur([(pts[i0], pts[i1], r)], flow, W, L, A, s))
            s += 1
    return regs


def limb_regions(segments, seed, width, length, amp, pad=0.5):
    """LockFur regions down limbs. segments: [(top, bottom, radius)]; the fur lies from top to bottom."""
    regs = []
    for k, (a, b, r) in enumerate(segments):
        a, b = np.asarray(a, float), np.asarray(b, float)
        regs.append(LockFur([(a, b, r + pad)], _n(b - a), width, length, amp, seed + k))
    return regs
