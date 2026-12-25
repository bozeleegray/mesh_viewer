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

from detailkit import config
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Noise2, Noise3, Sphere, frame, rot_matrix
from detailkit.bases import base_dims, textured_base
from detailed.canine import FlatCone, _basis, _n, _tip, fur_pass
from detailed.biped import grad, lerp, limb_ops, rays_points, strap, tube

META = {"name": "Bugbear", "diam": 25.0, "size": "M", "height": 36.0, "color": (140, 116, 92)}
TAGS = {"category": "monster", "race": "bugbear", "creature_type": "humanoid", "role": "warrior",
        "weapons": ["morningstar"], "gear": ["plank shield", "belt"], "armor": "none", "features": ["fangs",
        "loincloth", "claws", "fur", "hunched", "muscular"], "pose": "creeping"}
HEAD_TOP = None
CRANIUM = ((0, 0.3, 0.3), (2.4, 2.6, 2.35))


def _perp(d, axis):
    """Unit component of d perpendicular to axis."""
    a = _n(axis)
    d = np.asarray(d, float)
    return _n(d - a * (d @ a))


def _seg_ell(a, b, t, radii, off=(0, 0, 0), up=(0, -1, 0)):
    """Ellipsoid along segment a-b at fraction t (radii: side, `up`-ward, along the segment)."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    u, v, w = frame(b - a, up=_perp(up, b - a))
    return Ellipsoid(a + (b - a) * t + np.asarray(off, float), radii, np.stack([u, v, w], 1))


# ------------------------------------------------------------------ fur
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


def first_hit(f, o, d, t_max=9.0):
    """First zero crossing walking out from o (inside) along d, or None (Field.surface_point returns
    the last one, which can be on a neighbouring limb)."""
    d = _n(d)
    o = np.asarray(o, float)
    ts = np.arange(0.0, t_max, f.h * 0.5)
    vals = f.sample(o + ts[:, None] * d)
    idx = np.nonzero((vals[:-1] < 0) & (vals[1:] >= 0))[0]
    if len(idx) == 0:
        return None
    i = idx[0]
    return o + (ts[i] + (ts[i + 1] - ts[i]) * vals[i] / (vals[i] - vals[i + 1])) * d


def add_lock(f, o, d, flow, ln, w, lift=0.05, split=False):
    """A separate long lock of fur laid on the surface hit by the ray o + t d, lying along `flow`:
    two blade segments, each end snapped back onto the surface (seen from o) so the lock follows the
    body's curve, with its tip lifted a little off it."""
    o = np.asarray(o, float)
    p = first_hit(f, o, d)
    if p is None:
        return
    th = config.fdm_pick(0.9, 1.1)
    pts, nrms = [p], [grad(f, p)]
    for _ in range(2):
        q = pts[-1] + _perp(flow, nrms[-1]) * ln * 0.5
        s = first_hit(f, o, q - o, t_max=float(np.linalg.norm(q - o)) + 3.0)
        if s is None:
            return
        pts.append(s)
        nrms.append(grad(f, s))
    tg0 = _n(pts[1] - pts[0])
    pts[0] = pts[0] - nrms[0] * 0.45 - tg0 * 0.3
    pts[1] = pts[1] + nrms[1] * lift * 0.4
    pts[2] = pts[2] + nrms[2] * lift
    wm = w * config.fdm_pick(0.62, 0.72)  # tapering to a fine point (FDM keeps the wider lock)
    for (a, b, na, wa, wb) in ((pts[0], pts[1], nrms[0], w, wm), (pts[1], pts[2], nrms[1], wm, config.r_feature(0.16))):
        side = np.cross(na, _n(b - a))
        f.add(FlatCone(a, b, wa, wb, th, side=side, rr=0.3 * th), k=config.fdm_pick(0.1, 0.15))
    if split and not config.FDM:  # grooves splitting the lock into strands that part toward the tip
        s0 = np.cross(nrms[0], _n(pts[1] - pts[0]))
        for o_ in ((0.0,) if w < 0.7 else (-0.22, 0.22)):
            f.sub(Cone(lerp(pts[0], pts[1], 0.35) + nrms[0] * th * 0.62 + s0 * o_ * w,
                       lerp(pts[1], pts[2], 0.75) + nrms[1] * th * 0.58 + s0 * o_ * w * 0.5, 0.12), k=0.04)


# ------------------------------------------------------------------ hide loincloth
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


# ------------------------------------------------------------------ crude round shield
class PlankDisc(Func):
    """Crude round shield: a disc of radius Rs (with an irregular, noisy outline) and thickness t,
    centre c, local-to-world frame M (columns: plank direction, across the planks, outward normal)."""

    def __init__(self, c, M, Rs, t, seed):
        self.c, self.M, self.Rs, self.t = np.asarray(c, float), np.asarray(M, float), float(Rs), float(t)
        self.nz = Noise2(0.9, seed)
        r = self.Rs + 0.4
        ext = np.abs(self.M) @ np.array([r, r, self.t])
        super().__init__(self._d, self.c - ext, self.c + ext)

    def _d(self, X, Y, Z):
        dx, dy, dz = X - self.c[0], Y - self.c[1], Z - self.c[2]
        M = self.M
        a = M[0, 0] * dx + M[1, 0] * dy + M[2, 0] * dz
        b = M[0, 1] * dx + M[1, 1] * dy + M[2, 1] * dz
        n = M[0, 2] * dx + M[1, 2] * dy + M[2, 2] * dz
        ang = np.arctan2(b, a)
        rr = self.Rs + 0.22 * self.nz(np.cos(ang) * 2.0 + 3.0, np.sin(ang) * 2.0 + 3.0)
        rr = rr - 0.12 * (np.abs(np.sin(ang * 2.0 + 0.4)) > 0.97)  # chipped plank ends
        d2 = np.sqrt(a * a + b * b) - rr
        dn = np.abs(n) - self.t / 2
        k = 0.2
        q0, q1 = d2 + k, dn + k
        return np.sqrt(np.maximum(q0, 0) ** 2 + np.maximum(q1, 0) ** 2) + np.minimum(np.maximum(q0, q1), 0) - k


# ------------------------------------------------------------------ head
def ear_ops(b0, tip, n_hint):
    """Cupped ear from b0 to tip, its bowl opening toward n_hint: rounded blade with a hollowed bowl
    (rolled rim left round it), inner fold and tragus, and a tuft of long hairs at the tip."""
    rf = config.r_feature
    b0, tip = np.asarray(b0, float), np.asarray(tip, float)
    e = _n(tip - b0)
    L = float(np.linalg.norm(tip - b0))
    n = _perp(n_hint, e)
    s = np.cross(n, e)
    t = config.fdm_pick(1.15, 1.4)
    M = np.stack([s, n, e], 1)
    ops = [("add", FlatCone(b0, lerp(b0, tip, 0.72), 1.4, 1.0, t, side=s, rr=0.4 * t), 0.3),
           ("add", Ellipsoid(lerp(b0, tip, 0.66), (1.05, t * 0.5, 0.62 * L * 0.5), M), 0.3),  # rounded tip
           ("add", Ellipsoid(b0 + e * 0.1 * L - n * 0.1, (1.2, 0.8, 0.9), M), 0.4)]  # thick root
    ops.append(("sub", Ellipsoid(b0 + e * 0.46 * L + n * (t * 0.5 + 0.25), (0.62, 0.55, 0.36 * L), M), 0.15))  # the bowl
    ops.append(("add", Cone(b0 + e * 0.2 * L + n * t * 0.15 - s * 0.2, b0 + e * 0.6 * L + n * t * 0.2 + s * 0.1,
                            rf(0.26), rf(0.18)), 0.12))  # inner fold
    ops.append(("add", Sphere(b0 + e * 0.12 * L + n * t * 0.4 + s * 0.35, 0.36), 0.1))  # tragus
    for j in range(config.fdm_pick(3, 1)):  # short tuft of hairs off the rounded tip
        sp = (j - 1) * 0.3 if not config.FDM else 0.0
        o = b0 + e * 0.8 * L
        ops.append(("add", Cone(o, tip + e * (0.25 + 0.15 * (j % 2)) + s * sp - n * 0.1,
                                rf(0.3), _tip(0.16)), 0.08))
    return ops


def head_ops(c, R):
    """Bearish goblinoid head (local -Y forward). Returns (body ops, detail ops, ear ops, info)."""
    C = np.asarray(c, float)
    P = lambda q: C + R @ np.asarray(q, float)
    E = lambda q, rad: Ellipsoid(P(q), rad, R)
    rf = config.r_feature
    body = [("add", E(*CRANIUM), 0.0),
            ("add", E((0, -1.95, 0.95), (2.3, 0.95, 0.75)), 0.5),  # heavy brow ridge
            ("add", E((0, -2.75, -0.6), (1.6, 1.45, 1.05)), 0.7),  # short broad muzzle
            ("add", Cone(P((0, -2.4, 0.55)), P((0, -3.6, -0.15)), 0.6, 0.72), 0.4),  # broad nose bridge
            ("add", E((0, -2.4, -1.95), (1.2, 1.3, 0.55)), 0.4),  # lower jaw, dropped open
            ("add", E((0, -3.15, -2.1), (0.8, 0.55, 0.45)), 0.3),  # chin
            ("add", E((0, 0.3, -1.4), (2.3, 2.0, 1.6)), 0.8)]  # jowls and cheek ruff
    for sx in (-1, 1):
        body.append(("add", E((sx * 1.6, -1.1, -0.7), (1.0, 1.1, 1.0)), 0.6))  # cheeks
        body.append(("add", E((sx * 0.95, -2.2, 1.0), (0.85, 0.65, 0.55)), 0.3))  # brow bosses
        body.append(("add", E((sx * 0.72, -3.4, -1.15), (0.75, 0.8, 0.55)), 0.3))  # upper lip, heavy flews
    det = []
    det.append(("add", E((0, -4.0, -0.3), (0.98, 0.42, 0.55)), 0.15))  # wide, flat nose pad
    det.append(("sub", Cone(P((0, -4.45, -0.05)), P((0, -4.4, -0.75)), 0.08), 0.05))  # septum groove
    for sx in (-1, 1):
        det.append(("add", E((sx * 0.7, -3.92, -0.45), (0.38, 0.36, 0.36)), 0.15))  # flared nostril wings
        det.append(("sub", E((sx * 0.43, -4.38, -0.48), (0.26, 0.2, 0.16)), 0.06))  # nostrils
        det.append(("sub", Sphere(P((sx * 0.95, -2.55, 0.35)), 0.45), 0.12))  # deep eye sockets
        det.append(("add", Sphere(P((sx * 0.95, -2.38, 0.33)), 0.3), 0.04))  # small eyes
        det.append(("add", Ellipsoid(P((sx * 0.95, -2.5, 0.6)), (0.45, 0.22, config.fdm_pick(0.14, 0.28)), R), 0.06))  # heavy lids
        det.append(("sub", Cone(P((sx * 0.25, -3.05, 1.0)), P((sx * 0.18, -3.15, 0.45)), 0.08), 0.05))  # frown furrows
        det.append(("sub", Cone(P((sx * 1.15, -2.55, -1.35)), P((sx * 0.85, -3.35, -1.55)), 0.11), 0.06))  # mouth corners
        det.append(("add", Cone(P((sx * 0.6, -3.6, -1.2)), P((sx * 0.63, -3.66, -1.85)), rf(0.28), _tip(0.17)), 0.05))  # upper fangs
        det.append(("add", Cone(P((sx * 0.62, -3.3, -2.05)), P((sx * 0.68, -3.5, -1.3)), rf(0.29), _tip(0.17)), 0.05))  # lower fangs
    det.append(("sub", Ellipsoid(P((0, -3.0, -1.6)), config.fdm_pick((0.8, 1.05, 0.26), (0.7, 0.8, 0.22)), R), 0.12))  # open mouth
    ears = []
    for sx in (-1, 1):  # cupped ears, up and back, the bowls opening forward and out
        ears += ear_ops(P((sx * 2.0, 0.6, 1.3)), P((sx * 3.4, 1.6, 3.05)), R @ np.array([sx * 0.45, -1.0, 0.2]))
    info = {"muzzle": (P((0, -2.6, -0.8)), P((0, -4.3, -0.6)), 1.3), "skull": (P((0, 1.5, 0.3)), P((0, -2.0, 0.6)), 2.8),
            "nose": (P((0, -4.0, -0.3)), P((0, -4.4, -0.5)), 0.85), "lips": (P((-0.9, -3.4, -1.5)), P((0.9, -3.4, -1.5)), 0.6)}
    return body, det, ears, info


# ------------------------------------------------------------------ limbs, hands and feet
def arm_ops(J):
    """Muscled long arm through shoulder, elbow and wrist."""
    S, E, W = (np.asarray(j, float) for j in J)
    ua, fa = E - S, W - E
    fl_u = _perp(fa, ua)  # flexion side of the upper arm (toward the forearm)
    fl_f = _perp(-ua, fa)  # flexion side of the forearm
    out_f = _n(np.cross(fa, fl_f))
    return [("add", Cone(S, E, 1.65, 1.3), 0.7),
            ("add", Sphere(E, 1.35), 0.5),
            ("add", Cone(E, W, 1.45, 0.9), 0.6),
            ("add", _seg_ell(S, E, 0.1, (2.0, 2.0, 2.2)), 0.9),  # deltoid cap
            ("add", _seg_ell(S, E, 0.55, (1.3, 1.3, 2.2), fl_u * 0.65), 0.6),  # biceps
            ("add", _seg_ell(S, E, 0.45, (1.4, 1.4, 2.6), -fl_u * 0.6), 0.6),  # triceps
            ("add", Sphere(E - fl_u * 0.95, 0.75), 0.4),  # olecranon
            ("add", _seg_ell(E, W, 0.27, (1.55, 1.45, 2.1), out_f * 0.4 + fl_f * 0.3), 0.6),  # forearm mass
            ("add", _seg_ell(E, W, 0.35, (1.3, 1.25, 1.9), -out_f * 0.35 + fl_f * 0.1), 0.5),  # flexors
            ("add", _seg_ell(E, W, 0.93, (1.05, 0.8, 0.9), up=fl_f), 0.4)]  # flattened wrist


def grip_hand_ops(c, axis, out, rh, a1=235.0, thumb_end=1):
    """Big clawed hand gripping a bar of radius rh at c: back of the hand toward `out`, four
    three-segment fingers with knuckles wrapped round the bar to angle a1, a claw at each fingertip,
    thumb over the index finger at the `thumb_end` (+1 / -1 along axis) end. Returns (ops, claw ops)."""
    c = np.asarray(c, float)
    u, v, w = frame(axis, up=out)
    rf = config.fdm_pick(0.42, 0.52)
    sp = 0.86
    ops = [("add", Ellipsoid(c + v * (rh + 0.75), (1.15, 0.8, 1.75), np.stack([u, v, w], 1)), 0.35)]
    claws = []
    rr = rh + rf * 0.95
    ring = lambda z, a, r=rr: c + w * z + r * (math.cos(a) * v + math.sin(a) * u)
    for kf in range(4):
        z = (kf - 1.5) * sp
        a0, j1, j2 = math.radians(-35), math.radians(60), math.radians(145)
        ae = math.radians(a1)
        ops.append(("add", Sphere(ring(z, a0, rr + 0.22), rf * 1.18), 0.15))  # knuckle
        for p, q in ((a0, j1), (j1, j2), (j2, ae)):
            ops.append(("add", Cone(ring(z, p), ring(z, q), rf), 0.1))
        for q in (j1, j2):
            ops.append(("add", Sphere(ring(z, q, rr + 0.05), rf * 1.08), 0.08))  # finger joints
        tp = ring(z, ae)
        tg = -math.sin(ae) * v + math.cos(ae) * u  # direction of increasing angle
        inward = -(math.cos(ae) * v + math.sin(ae) * u)
        p1 = tp + tg * 0.55 + inward * 0.05
        claws.append(("add", Cone(tp - tg * 0.1, p1, config.r_feature(0.3), config.r_feature(0.22)), 0.05))
        claws.append(("add", Cone(p1, p1 + tg * 0.35 + inward * 0.35, config.r_feature(0.22), _tip(0.14)), 0.04))
    zt = thumb_end * (1.5 * sp + 0.2)
    t0 = c + v * (rh + 0.5) + u * (rh + 0.5) + w * (zt - thumb_end * 0.4)
    t1 = c + v * 0.1 - u * (rh + 0.55) + w * (zt + thumb_end * 0.15)
    ops.append(("add", Cone(t0, t1, 0.5, 0.42), 0.2))  # thumb over the index finger
    ops.append(("add", Ellipsoid(c + v * (rh + 0.4) + u * (rh + 0.4) + w * (zt - thumb_end * 0.9), (0.75, 0.6, 0.9),
                                 np.stack([u, v, w], 1)), 0.3))  # thumb pad
    tgt = _n(t1 - t0)
    claws.append(("add", Cone(t1, t1 + tgt * 0.55 - v * 0.3, config.r_feature(0.28), _tip(0.1)), 0.05))
    return ops, claws


def foot_ops(ankle, fwd, s=1.0, ground=None):
    """Broad, digitigrade-ish clawed foot: raised heel, long instep to a broad ball pad, four knuckled
    toes. Returns (body ops, detail ops)."""
    a = np.asarray(ankle, float)
    fw = _n(np.array([fwd[0], fwd[1], 0.0]))
    sd = np.cross(fw, (0, 0, 1))
    g = ground
    up = np.array([0, 0, 1.0])
    M = _basis((0, 0, 1), fw)
    at = lambda p, z: np.array([p[0], p[1], g + z * s])
    ball = at(a + fw * 2.1 * s, 0.85)
    ops = [("add", Ellipsoid(at(a - fw * 0.45 * s, 1.45), np.array([1.0, 1.0, 1.15]) * s, M), 0.5),  # raised heel
           ("add", Cone(a - up * 0.3 * s, ball, 1.15 * s, 1.0 * s), 0.5),  # instep
           ("add", Ellipsoid(at(a + fw * 1.6 * s, 0.75), np.array([1.75, 1.35, 0.8]) * s, M), 0.5),  # broad sole
           ("add", Ellipsoid(at(a + fw * 2.2 * s, 0.4), np.array([1.65, 0.95, 0.55]) * s, M), 0.4)]  # ball pad
    det = []
    for x, ln in ((-1.25, 1.2), (-0.42, 1.5), (0.42, 1.5), (1.25, 1.2)):
        root = at(ball + fw * 0.55 * s + sd * x * s, 0.75)
        kn = at(root + fw * 0.6 * ln * s + sd * x * 0.08 * s, 0.95)
        tp = at(root + fw * ln * s + sd * x * 0.15 * s, 0.55)
        ops.append(("add", Cone(root, kn, 0.6 * s, 0.53 * s), 0.2))
        ops.append(("add", Sphere(kn, 0.55 * s), 0.12))
        ops.append(("add", Cone(kn, tp, 0.53 * s, 0.45 * s), 0.12))
        c0 = tp + fw * 0.15 * s + up * 0.2 * s
        c1 = c0 + fw * 0.55 * s + up * 0.0
        c2 = np.array([*(c1 + fw * 0.45 * s)[:2], g - 0.6])  # the point buried in the ground
        det.append(("add", Cone(c0, c1, config.r_feature(0.33 * s), config.r_feature(0.25 * s)), 0.05))  # hooked claws
        det.append(("add", Cone(c1, c2, config.r_feature(0.3 * s), _tip(0.2)), 0.04))
    for x in (-0.84, 0.0, 0.84):  # clefts between the toes
        m = at(ball + fw * 1.0 * s + sd * x * s, 1.1)
        det.append(("sub", Cone(m - fw * 0.5 * s, m + fw * 1.0 * s - up * 0.25 * s, 0.13 * s), 0.06))
    return ops, det


# ------------------------------------------------------------------ morningstar and shield
def morningstar(f, grip, head_c):
    g, hc = np.asarray(grip, float), np.asarray(head_c, float)
    d = _n(hc - g)
    rh = config.r_haft(0.6)
    rf = config.r_feature
    tube(f, [g - d * 2.6, hc - d * 1.0], [rh * 1.1, rh], k=0.05)  # haft
    f.add(Sphere(g - d * 2.7, rh * 1.4), k=0.1)  # knob
    for t in np.arange(-2.2, 1.8, 0.24):  # grip wrap
        f.add(Cone(g + d * t, g + d * (t + 0.16), rh + 0.13), k=0.04)
    f.add(Cone(hc - d * 2.3, hc - d * 1.2, rh + 0.3, rh + 0.38), k=0.05)  # iron collar
    Rh = 1.55
    f.add(Sphere(hc, Rh), k=0.3)
    u = _n(np.cross(d, (0, 0, 1.0)) if abs(d[2]) < 0.95 else np.cross(d, (1.0, 0, 0)))
    v = np.cross(d, u)
    for ax in (u, v):  # iron bands round the ball
        ring = [hc + Rh * 1.02 * (math.cos(a) * d + math.sin(a) * ax) for a in np.radians(np.linspace(0, 360, 19))]
        tube(f, ring, rf(0.24), k=0.04)
    n_sp = 14
    ga = math.pi * (3 - math.sqrt(5))
    for i in range(n_sp):  # spikes on a Fibonacci sphere, none pointing back down the haft
        z = 1 - 2 * (i + 0.5) / n_sp
        if z < -0.75:
            continue
        r = math.sqrt(1 - z * z)
        dv = _n(z * d + r * (math.cos(ga * i) * u + math.sin(ga * i) * v))
        f.add(Cone(hc + dv * (Rh - 0.2), hc + dv * (Rh + 1.1), rf(0.5), _tip(0.22)), k=0.08)


def shield(f, c, nrm, up_hint, seed, t):
    c, nrm = np.asarray(c, float), _n(nrm)
    M = _basis(nrm, up_hint)  # columns: plank direction (a), across the planks (b), normal (c)
    a_, b_ = M[:, 0], M[:, 1]
    Rs = 3.35
    f.add(PlankDisc(c, M, Rs, t, seed), k=0.0)
    front = c + nrm * t / 2
    for y in (-1.5, 0.0, 1.5):  # plank seams across the front
        f.sub(Cone(front + b_ * (y + 0.75) - a_ * 3.4, front + b_ * (y + 0.75) + a_ * 3.4, 0.13), k=0.05)
    f.add(Cone(c - nrm * t * 0.6 + b_ * 1.6 - a_ * 2.4, c - nrm * t * 0.6 - b_ * 1.6 - a_ * 2.4, 0.5), k=0.15)  # back battens
    f.add(Cone(c - nrm * t * 0.6 + b_ * 1.6 + a_ * 2.4, c - nrm * t * 0.6 - b_ * 1.6 + a_ * 2.4, 0.5), k=0.15)
    f.add(Ellipsoid(front, (1.0, 1.0, 0.65), M), k=0.1)  # iron boss
    f.add(Cone(front + nrm * 0.45, front + nrm * 0.95, config.r_feature(0.38), _tip(0.22)), k=0.05)  # boss spike
    for y in (-2.25, -0.75, 0.75, 2.25):  # nails into the battens
        for x in (-2.4, 2.4):
            if x * x + y * y < (Rs - 0.35) ** 2:
                f.add(Sphere(front + a_ * x + b_ * y, config.r_feature(0.24)), k=0.03)
    for j in range(3):  # three claw gouges
        o = front + a_ * (-1.6 + 0.45 * j) + b_ * 0.9
        f.sub(Cone(o, o + a_ * 1.1 - b_ * 1.9, 0.14, 0.08), k=0.04)


# ------------------------------------------------------------------ model
def build(seed=61):
    global HEAD_TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(0.118)
    Z = lambda z: H + z
    g = H + 0.05
    rng = np.random.default_rng(seed)
    ops, det = [], []
    lean = rot_matrix(28, 0, 0)
    # ---- hunched torso
    ops += [("add", Ellipsoid((0, 1.5, Z(15.5)), (3.4, 2.6, 2.6)), 0.0),  # pelvis
            ("add", Ellipsoid((0, -0.4, Z(20.2)), (3.6, 3.0, 3.2)), 1.5),  # belly
            ("add", Ellipsoid((0, -2.0, Z(25.6)), (4.5, 3.0, 3.5), lean), 1.5),  # chest
            ("add", Ellipsoid((0, 0.5, Z(28.5)), (4.2, 2.9, 2.8), lean), 1.6),  # hunched upper back
            ("add", Cone((0, -2.2, Z(28.8)), (0, -4.0, Z(31.4)), 2.4, 1.9), 1.0)]  # short thick neck
    for sx in (-1, 1):
        ops.append(("add", Sphere((sx * 4.8, -2.0, Z(28.6)), 1.95), 1.2))  # shoulders
        ops.append(("add", Ellipsoid((sx * 2.3, -3.6, Z(25.4)), (2.2, 1.4, 1.9), lean), 1.0))  # pectorals
    head_c = np.array([0.0, -4.9, Z(33.3)])
    head_R = rot_matrix(-6, 0, 0)
    hb, hd, ears, hinfo = head_ops(head_c, head_R)
    ops += hb
    det += hd
    # ---- crouched legs, left foot leading
    legs = {1: [(2.5, 1.6, Z(15.0)), (3.9, -3.4, Z(9.2)), (4.3, -1.6, Z(3.1))],
            -1: [(-2.5, 1.7, Z(15.0)), (-4.0, -0.9, Z(8.6)), (-4.4, 3.6, Z(3.1))]}
    for sx, J in legs.items():
        J = [np.array(j) for j in J]
        ops += limb_ops(J, [2.3, 1.7, 1.15], k=0.8)
        ops.append(("add", Ellipsoid(lerp(J[0], J[1], 0.45), (2.2, 2.3, 3.0), _basis(J[1] - J[0], (0, 1, 0))), 0.9))  # thigh
        ops.append(("add", Ellipsoid(lerp(J[1], J[2], 0.35) + np.array([0, 0.5, 0]), (1.5, 1.6, 2.2), _basis(J[2] - J[1], (0, 1, 0))), 0.6))  # calf
        fo, fd = foot_ops(J[2], (0.15 * sx, -1.0, 0), s=1.05, ground=g)
        ops += fo
        det += fd
        legs[sx] = J
    # ---- long muscled arms
    rh = config.r_haft(0.6)
    r_grip = np.array([-6.3, -5.6, Z(23.6)])
    ms_head = np.array([-7.1, 1.5, Z(32.4)])
    dms = _n(ms_head - r_grip)
    o_r = _n(np.array([-1.0, -0.4, -0.2]) - dms * (np.array([-1.0, -0.4, -0.2]) @ dms))
    arms = {-1: [np.array((-4.8, -2.0, Z(28.6))), np.array((-7.5, -3.2, Z(22.0))), None],
            1: [np.array((4.8, -2.0, Z(28.6))), np.array((7.0, -3.8, Z(21.8))), np.array((2.7, -6.6, Z(21.2)))]}
    arms[-1][2] = r_grip + o_r * (rh + 0.85) + _n(arms[-1][1] - r_grip) * 1.1
    for sx, J in arms.items():
        ops += arm_ops(J)
    # ---- field
    los, his = zip(*[p.bbox() for op, p, _k in ops if op == "add"])
    lo, hi = np.min(los, 0) - 2.0, np.max(his, 0) + 2.0
    lo[:2] = np.minimum(lo[:2], -R_top)
    hi[:2] = np.maximum(hi[:2], R_top)
    hi[2] = max(hi[2], Z(37.5))
    f = Field(lo, hi, h)
    f.apply_ops(ops)
    # ---- fur: directional locks, short on the face, shaggy on the shoulders, forearms and calves
    regions = [StrandFur([hinfo["muzzle"]], head_R @ np.array([0, 1.0, 0.35]), 0.28, 0.55, 0.08, seed),
               StrandFur([hinfo["skull"]], head_R @ np.array([0, 1.0, 0.1]), 0.35, 0.8, 0.12, seed + 1)]
    for sx in (-1, 1):
        S, E, W = arms[sx]
        regions.append(StrandFur([(head_c + head_R @ np.array([sx * 1.8, -0.3, -1.2]), head_c + head_R @ np.array([sx * 1.8, 1.5, -1.6]), 1.4)],
                               head_R @ np.array([sx * 0.5, 0.8, -0.6]), 0.45, 1.2, 0.2, seed + 2 + sx))  # cheek ruff
        regions.append(StrandFur([(S + np.array([0, 0.3, 0.6]), S - np.array([sx * 1.5, -0.8, 0.4]), 2.6)],
                               (sx * 0.45, 0.25, -1.0), 0.6, 1.8, 0.24, seed + 5 + sx))  # shoulder mantle
        regions.append(StrandFur([(lerp(S, E, 0.35), E, 1.7)], E - S, 0.5, 1.4, 0.2, seed + 8 + sx))  # upper arm
        regions.append(StrandFur([(E, lerp(E, W, 0.85), 1.9)], _n(E - W) + np.array([0, 0, -0.9]), 0.6, 1.8, 0.24, seed + 11 + sx))  # forearm
        Hp, K, A = legs[sx]
        regions.append(StrandFur([(Hp, lerp(Hp, K, 0.85), 2.4)], (0, 0.2, -1.0), 0.5, 1.3, 0.19, seed + 14 + sx))  # thigh
        regions.append(StrandFur([(K, A, 1.9)], (0, 0.3, -1.0), 0.6, 1.8, 0.24, seed + 17 + sx))  # calf
        regions.append(StrandFur([(A, A + np.array([0.15 * sx, -4.0, -2.0]), 1.6)], (0, -1.0, -0.4), 0.35, 0.7, 0.1, seed + 20 + sx))  # foot
    regions.append(StrandFur([((0, -2.6, Z(26.5)), (0, -2.0, Z(21.0)), 2.6)], (0, -0.15, -1.0), 0.45, 1.1, 0.16, seed + 23))  # chest
    body_fur = StrandFur([], (0, 0.4, -1.0), 0.55, 1.4, 0.2, seed + 24)
    fur_pass(f, regions, body_fur, quiet=[hinfo["nose"], hinfo["lips"]], band=0.9)
    for op, p, k in det + ears:
        f.apply(p, op, k)
    # ---- long locks standing off the shoulder mantle (on resin the fringes elsewhere are left to the strand fur)
    for sx in (-1, 1):
        S, E, W = arms[sx]
        for row, (zo, el) in enumerate(((0.3, 0.45),)):  # shoulder mantle: one row of short locks
            for az in np.radians(np.linspace(-60, 60, 4) + rng.uniform(-8, 8)):
                d = _n((sx * math.cos(az), math.sin(az), el))
                add_lock(f, S + np.array([0, 0, zo]), d, (sx * 0.4, 0.15, -1.0), rng.uniform(1.4, 1.8), config.fdm_pick(0.7, 0.8))
    if config.FDM:  # FDM cannot show the strand fur, so it keeps the original fringes of long locks
        for sx in (-1, 1):
            S, E, W = arms[sx]
            ax = _n(W - E)
            u, v, _w = frame(ax, up=(0, 0, 1))
            flow = _n(_n(E - W) + np.array([0, 0, -1.2]))
            for t in (0.2, 0.42, 0.64):  # fringe under the forearm
                for a in np.radians(np.linspace(200, 340, 4) + rng.uniform(-12, 12)):
                    add_lock(f, lerp(E, W, t), math.cos(a) * u + math.sin(a) * v, flow, rng.uniform(1.6, 2.1), 0.6)
            for a in np.radians((150, 210, 270)):  # tuft off the elbow
                ue, ve, _ = frame(E - S, up=(0, 0, 1))
                add_lock(f, E, math.cos(a) * ue + math.sin(a) * ve - _n(W - E) * 0.6, (0, 0.2, -1.0), 1.7, 0.65)
            Hp, K, A = legs[sx]
            for t in (0.25, 0.5, 0.72):  # calf locks hanging over the ankles
                for a in np.radians(np.linspace(10, 170, 5) + rng.uniform(-10, 10)):
                    add_lock(f, lerp(K, A, t), (math.cos(a), math.sin(a), 0.0), (0, 0.3, -1.0), rng.uniform(1.6, 2.1), 0.65)
        for x in (-1.6, 0.0, 1.6):  # hackles down the upper back
            for t in (0.0, 0.5, 1.0):
                o = lerp((x, -1.0, Z(29.5)), (x * 1.2, 1.0, Z(25.0)), t)
                add_lock(f, o, (x * 0.25, 1.0, 0.7 - 0.6 * t), (x * 0.15, 0.6, -1.0), rng.uniform(1.8, 2.3), 0.75)
    # ---- hide straps crossing on the chest and back
    for s_ in (-1, 1):
        a0, a1 = np.array([s_ * 4.2, -1.8, Z(29.2)]), np.array([-s_ * 3.2, -0.6, Z(18.0)])
        rays = [(lerp(a0, a1, t), _n((0, -1.0, 0.45))) for t in np.linspace(0, 1, 10)]
        b0, b1 = np.array([s_ * 3.8, 0.4, Z(29.8)]), np.array([-s_ * 3.0, 2.0, Z(17.0)])
        rays_b = [(lerp(b0, b1, t), _n((0, 1.0, 0.3))) for t in np.linspace(0, 1, 10)]
        strap(f, rays_points(f, rays, off=0.0, t_max=6.0), 1.1, 0.4, rivets=0)
        strap(f, rays_points(f, rays_b, off=0.0, t_max=6.0), 1.1, 0.4, rivets=0)
    rp = f.surface_point((0, -1.0, Z(23.9)), (0, -1.0, 0.3))
    if rp is not None:  # ring where the straps cross
        f.add(Ellipsoid(rp, (0.75, 0.45, 0.75), _basis((0, -1, 0.3), (0, 0, 1))), k=0.1)
    # ---- hide loincloth, front and back, folded with a ragged hem (tucked under the belt)
    th = config.fdm_pick(1.0, 1.2)
    f.add(Drape(-0.1, 2.2, 2.7, -3.0, -4.7, Z(17.2), Z(10.0), th, seed + 40, lam=2.8, fold=0.4, phase=0.6), k=0.1)
    f.add(Drape(0.2, 2.6, 3.0, 3.5, 5.2, Z(17.2), Z(10.6), th, seed + 41, lam=3.0, fold=0.42, phase=2.0), k=0.1)
    # ---- belt with an iron buckle
    belt = rays_points(f, [((0, 0.4, Z(16.8)), (math.cos(a), math.sin(a), 0.0)) for a in np.radians(np.arange(0, 360, 12))], off=0.0, t_max=7.0)
    strap(f, belt, 1.4, 0.5, closed=True)
    bp = f.surface_point((-0.7, 0.4, Z(16.8)), (0, -1.0, 0))
    if bp is not None:
        bn = grad(f, bp)
        bt = _n(np.cross((0, 0, 1), bn))
        Rb = np.stack([bt, bn, np.cross(bt, bn)], 1)
        bc = bp + bn * 0.45
        f.add(Box(bc, (0.95, config.fdm_pick(0.3, 0.5), 1.0), 0.18, Rb), k=0.08)  # frame
        f.sub(Box(bc + bn * config.fdm_pick(0.25, 0.45), (0.55, 0.35, 0.55), 0.1, Rb), k=0.04)
        f.add(Cone(bc + bt * 0.75 + bn * 0.05, bc - bt * 0.25 + bn * 0.12, config.r_haft(0.3)), k=0.04)  # prong
        f.add(Box(bp + bn * 0.35 - bt * 1.9 - np.array([0, 0, 1.1]), (0.6, config.fdm_pick(0.3, 0.55), 1.3), 0.2, Rb), k=0.15)  # strap end
    # ---- morningstar in the clawed right hand
    morningstar(f, r_grip, ms_head)
    hops, hclaws = grip_hand_ops(r_grip, dms, o_r, rh, thumb_end=1)
    for op, p, k in hops + hclaws:
        f.apply(p, op, k)
    # ---- shield strapped to the left forearm, the hand on its grip bar
    el, wr = arms[1][1], arms[1][2]
    fa = _n(wr - el)
    nrm = np.array([-fa[1], fa[0], 0.0])  # horizontal, square to the forearm, facing forward
    nrm = _n(nrm if nrm[1] < 0 else -nrm)
    t_sh = config.fdm_pick(1.0, 1.25)
    so = 2.0
    sc = wr + fa * 0.9 + nrm * so  # centre grip behind the boss
    bar_ax = _n(np.cross(nrm, fa))
    rb = config.r_haft(0.45)
    bar_c = wr + fa * 0.9 + nrm * (so - t_sh / 2 - rb - 0.05)
    f.add(Cone(bar_c - bar_ax * 2.0, bar_c + bar_ax * 2.0, rb), k=0.05)  # grip bar
    for s_ in (-1, 1):
        f.add(Cone(bar_c + bar_ax * s_ * 1.8, bar_c + bar_ax * s_ * 1.8 + nrm * (rb + 0.4), 0.5), k=0.1)
    hops, hclaws = grip_hand_ops(bar_c, bar_ax, -nrm, rb, a1=165.0, thumb_end=1)
    for op, p, k in hops + hclaws:
        f.apply(p, op, k)
    for t in (0.62, 0.9):  # arm straps holding the shield to the forearm
        a = lerp(el, wr, t)
        f.add(Cone(a, a + nrm * (so - t_sh / 2 + 0.1), 0.55), k=0.15)
        ring = rays_points(f, [(a, math.cos(q) * _n(np.cross(fa, nrm)) + math.sin(q) * nrm) for q in np.radians(np.arange(0, 360, 30))], t_max=3.5)
        strap(f, ring, 0.85, 0.4, closed=True)
    shield(f, sc, nrm, (0, 0, 1), seed + 9, t_sh)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    cz = head_c + head_R @ np.array(CRANIUM[0], float)
    ext = math.sqrt(sum((head_R[2, i] * r) ** 2 for i, r in enumerate(CRANIUM[1])))
    HEAD_TOP = float(cz[2] + ext - H)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + m_body


def measure_height(m):
    """Crown of the head (ears excluded) above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bugbear.py",
#  "items": [
#   {"id": "detail:bugbear", "name": "Bugbear", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 36.0, "preview": "dnd-minis/previews/detail/bugbear.jpg", "hp": 27, "armor_class": 16, "challenge": 1.0, "stat_block": "Bugbear (SRD 5.1)", "engraved": "HP 27",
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
