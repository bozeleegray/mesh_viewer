"""Tiefling Warlock (#26), Medium, 25 mm base: a tiefling warlock standing with the weight on the left leg,
the right hand held out at chest height palm up under a floating orb of eldritch energy whose tendrils
swirl down round the fingers and wrist, the left hand carrying a closed pact tome by its spine at the hip
with its sigil cover turned forward.

Head: a narrow tiefling face (sharp brows, high cheekbones, a narrow pointed chin, a faint smirk) with long
pointed ears; ram-like horns rising from the brow, curling back over the ears and round toward the cheeks,
ridged along their length; long hair slicked back over the crown and falling in a curtain over the back of
the collar and the cloak.

Body: a fitted coat (double row of buttons down a raised placket, piped front edges) with a high standing
collar open at the throat; long coattails split at the back and cut away at the front, with rolled hems;
fitted sleeves with turned cuffs; trousers and high boots. A short cloak (a shoulder cape) hangs from both
shoulders to the small of the back, fastened by a clasp at each shoulder. A pointed tail leaves the coat's
back vent and sweeps round to the right, its spade tip lying on the base.

Orb: a sphere with swirling grooves over the open right palm; three tendrils spiral from it down round the
hand to the wrist. Tome: a thick closed book (boards proud of the page block, pages lined on three edges),
a strap clasp across the fore-edge with a buckle, a raised sigil (a ring, a horned crescent and a
three-pointed star) on the front cover. Flagstone base.

Realism pass: the naturalistic head of the bandit kit (open eyes under lids, nostril wings, lips) in
place of the old blob head, given tiefling features: brows low at the nose sweeping up to sharp outer
points, high, hard cheekbones over hollow cheeks, a narrow pointed chin, a smirk drawn up at the left
corner, and flat leaf ears swept back under the horn coils. The ram horns are rebuilt as one swept
distance field with an elliptic section (broad across the coil, flatter in its plane) that roots at the
top of the brow, sweeps up and back over the skull, curls down behind the ear and forward to a blunt point
beside the temple, the coil widening outward as it turns; shallow growth grooves ring it at a steady
pitch and fade out toward the smooth tip, instead of a round tube strung with rings. Hair: the noodle
locks and dripping strand clumps are gone; the hair is slicked back, a cap over the skull with its
hairline cut back from the brow and temples and strands combed back over the crown, running into one
curtain over the nape, the collar and the back of the cloak that ends between the shoulder blades in five
pointed locks of different lengths, with partings and strand grooves. Body: muscled arms and legs and cut
boots from the bandit kit; the ball deltoids are dropped for squared coat shoulders with a seam; slim
sleeve folds. The short cloak no longer ends in a flat rim round the neck: a yoke slopes up to the collar
behind the neck, with folds fanning down the back either side of the hair, pinned by a clasp at the front
of each shoulder; the standing collar is lower. Orb: a smooth sphere with four grooves swirling from pole
to pole (no stacked rings); the three tendrils taper as they spiral down round the hand and fade into
wisps at the wrist. The tome hangs from its spine in the left fist (a knuckled gripping hand), its sigil
cover turned forward and out, the sigil redrawn upright for the landscape cover; the tail is thicker at
the root and the spade has a midrib. FDM leaves off the lids (kit), brows, smirk, ear folds, hair and
curtain grooves, horn grooves, shoulder seams, sleeve and cloak folds, orb grooves and spade midrib,
gives the locks blunt ends and keeps the tendrils 1.0-1.1 mm thick.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailed.biped import lerp, tube
from detailed.canine import _basis, _n
from detailed.folk import Torus
from detailkit import config
from detailkit import rustmodel
from detailkit.sdf import Box, Cone, Ellipsoid, Func, Sphere

META = {"name": "Tiefling Warlock", "diam": 25.0, "size": "M", "height": 31.0, "color": (128, 112, 126)}
TAGS = {"category": "hero", "race": "tiefling", "creature_type": "humanoid", "role": "warlock",
        "weapons": [], "gear": ["orb", "pact tome"], "armor": "none", "features": ["pointed ears", "horns",
        "long hair", "coat", "cape", "boots", "tail", "magic effect"], "pose": "standing"}
INFO = {}


def build():
    return rustmodel.build("tiefling_warlock", INFO)  # dnd-models/src/models/tiefling_warlock.rs


# used by other Python models

def horn_spine(P, sx, hs):
    """Ram horn centreline (head frame): rooted at the top of the brow, sweeping up and back over the skull,
    curling down behind the ear and forward again to a point beside the temple, the coil widening outward
    as it turns. Returns (points, radii, plane normal)."""
    pts, rr = [P((sx * 0.75, -0.8, 1.2))], [0.62 * hs]
    n = 44
    for i in range(n):
        u = i / (n - 1)
        a = math.radians(150 - 330 * u)
        r = 1.6 * (1 - 0.48 * u)
        x = sx * (1.0 + 1.25 * min(u / 0.42, 1.0) ** 0.8 + 0.3 * max(u - 0.42, 0.0) + 2.2 * max(u - 0.85, 0.0) ** 1.5)
        pts.append(P((x, 0.5 + r * math.cos(a), 1.0 + r * math.sin(a))))
        rr.append(max(config.r_feature((0.7 - 0.46 * u ** 0.8) * hs), config.fdm_pick(0.38, 0.62)))  # blunt tip, printable
    return pts, rr


def horn_field(pts, rr, side, seed, ridges=True):
    """Horn body as one distance function: an elliptic section (broad across the coil's side face, flatter
    in the plane of the coil) swept along pts, with shallow growth grooves ringing it at a steady pitch
    that fade out toward the smooth tip."""
    P0 = np.asarray(pts, float)
    R0 = np.asarray(rr, float)
    A, B = P0[:-1], P0[1:]
    AB = B - A
    L = np.linalg.norm(AB, axis=1)
    T = AB / L[:, None]
    side = _n(side)
    Bn = np.array([_n(side - t * (t @ side)) for t in T])  # across the coil (about the head's left-right)
    Nn = np.cross(T, Bn)
    cum = np.r_[0.0, np.cumsum(L)]
    Ltot = cum[-1]
    pitch, amp = 0.3, (0.035 if ridges and not config.FDM else 0.0)
    rng = np.random.default_rng(seed)
    jit = rng.uniform(-0.25, 0.25, 64)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        best = np.full(X.shape, 1e3)
        arc = np.zeros(X.shape)
        for i in range(len(A)):
            dx, dy, dz = X - A[i, 0], Y - A[i, 1], Z - A[i, 2]
            tt = np.clip((dx * T[i, 0] + dy * T[i, 1] + dz * T[i, 2]) / L[i], 0.0, 1.0)
            vx, vy, vz = dx - T[i, 0] * L[i] * tt, dy - T[i, 1] * L[i] * tt, dz - T[i, 2] * L[i] * tt
            r = R0[i] + (R0[i + 1] - R0[i]) * tt
            a_, b_ = r * 1.12, r * 0.84  # across, in-plane
            db = vx * Bn[i, 0] + vy * Bn[i, 1] + vz * Bn[i, 2]
            dn = vx * Nn[i, 0] + vy * Nn[i, 1] + vz * Nn[i, 2]
            dt = vx * T[i, 0] + vy * T[i, 1] + vz * T[i, 2]  # beyond the segment ends (rounded caps)
            e = np.sqrt((db / a_) ** 2 + (dn / b_) ** 2 + (dt / b_) ** 2)
            d = (e - 1.0) * b_
            m = d < best
            best = np.where(m, d, best)
            arc = np.where(m, cum[i] + tt * L[i], arc)
        if amp > 0:
            u = arc / Ltot
            k = np.floor(arc / pitch).astype(int) % 64
            fr = (arc / pitch + 0.25 * jit[k]) % 1.0 - 0.5
            fade = np.clip((0.88 - u) / 0.2, 0.0, 1.0) * np.clip((u - 0.03) / 0.06, 0.0, 1.0)
            best = best + amp * fade * np.exp(-(fr / 0.16) ** 2)
        return best
    lo, hi = P0.min(0) - R0.max() * 1.3 - 0.3, P0.max(0) + R0.max() * 1.3 + 0.3
    return Func(fn, lo, hi)


def tome(f, c, fwd, up, seed, sig=None):
    """Closed book centred at c: covers face fwd, spine along -side; the sigil is on the -fwd cover, drawn in
    the (right, up) axes `sig` (default: side, up). Returns (spine centre, side)."""
    fwd, up = _n(fwd), _n(up)
    sd = np.cross(up, fwd)  # toward the fore-edge
    M = np.stack([sd, fwd, up], 1)  # local x: width, y: thickness, z: height
    W, T, Hh = 1.75, 0.75, 2.25  # half sizes
    bt = config.fdm_pick(0.5, 0.6)
    rf = config.r_feature
    for sg in (-1, 1):  # boards
        f.add(Box(c + fwd * sg * (T - bt / 2), (W, bt / 2, Hh), 0.12, M), k=0.03)
    f.add(Box(c + sd * -0.12, (W - 0.12, T - bt + 0.02, Hh - 0.15), 0.06, M), k=0.02)  # page block
    f.add(Cone(c - sd * W - up * Hh, c - sd * W + up * Hh, T + 0.05), k=0.08)  # rounded spine
    for zz in (-1.2, 0.0, 1.2):  # raised bands on the spine
        q = c - sd * (W + 0.05) + up * zz
        f.add(Box(q, (0.18, T + 0.1, 0.15), 0.08, M), k=0.03)
    if not config.FDM:  # lined page edges on the fore-edge, top and bottom
        for j in range(3):
            yy = -T + bt + 0.25 + j * (2 * (T - bt) - 0.5) / 2
            f.sub(Cone(c + sd * (W - 0.12) + fwd * yy - up * (Hh - 0.3), c + sd * (W - 0.12) + fwd * yy + up * (Hh - 0.3), 0.05), k=0.02)
            for zs in (-1, 1):
                f.sub(Cone(c + up * zs * (Hh - 0.15) + fwd * yy - sd * (W - 0.4), c + up * zs * (Hh - 0.15) + fwd * yy + sd * (W - 0.3), 0.05), k=0.02)
    # strap clasp across the fore-edge, buckle on the front cover
    sw = config.fdm_min(0.75, 1.0)
    st = config.fdm_min(0.4, 0.6)
    f.add(Box(c + sd * (W + 0.05), (st / 2 + 0.05, T + st / 2, sw / 2), 0.08, M), k=0.03)
    f.add(Box(c + fwd * (T + st / 2) + sd * (W - 0.55), (0.6, st / 2, sw / 2), 0.08, M), k=0.03)
    f.add(Box(c - fwd * (T + st / 2) + sd * (W - 0.55), (0.6, st / 2, sw / 2), 0.08, M), k=0.03)
    bc = c - fwd * (T + st + 0.05) + sd * (W - 1.05)
    f.add(Torus(bc, fwd, 0.38, rf(0.12)), k=0.02)
    f.add(Sphere(bc, rf(0.15)), k=0.02)
    # sigil on the front cover (-fwd): ring, horned crescent, three-pointed star
    sr, su = (sd, up) if sig is None else sig
    ss = 1.0 if sig is None else 0.78  # hung from the spine the cover is landscape: a smaller sigil above the buckle
    sc = c - fwd * T + sr * -0.2 + su * (0.25 if sig is None else 0.6)
    rs = rf(0.11)
    f.add(Torus(sc - fwd * 0.04, fwd, 1.05 * ss, rs), k=0.02)
    cres = [sc + (sr * 0.8 * math.cos(a) + su * (0.8 * math.sin(a) + 0.05)) * ss - fwd * 0.08 for a in np.radians(np.linspace(200, 340, 9))]
    tube(f, cres, rs, k=0.02)
    for a in np.radians((90, 210, 330)):
        e = sc + (sr * math.cos(a) + su * math.sin(a)) * 0.62 * ss - fwd * 0.08
        f.add(Cone(sc - fwd * 0.08, e, rs * 1.2, rs * 0.8), k=0.02)
    return c - sd * W, sd


def face_ops(J, P):
    """Tiefling features over the naturalistic head: sharp brows sweeping up at the outer ends, high, hard
    cheekbones over hollow cheeks, a narrow pointed chin, a faint smirk; long ears swept back and out under
    the horn coils. Returns (face ops, ear ops)."""
    hs, Rh = J["hs"], J["Rh"]
    rf = config.r_feature
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)
    ops = [("add", Sphere(P((0, -1.97, -2.1)), 0.34 * hs), 0.3),  # narrow pointed chin
           ("add", Cone(P((0, -2.2, 0.25)), P((0, -2.5, -0.55)), 0.17 * hs, 0.21 * hs), 0.1)]  # straight, narrow bridge
    for sx in (-1, 1):
        ops.append(("add", E((sx * 1.05, -1.6, -0.32), (0.52, 0.42, 0.27)), 0.2))  # high, hard cheekbones
        ops.append(("sub", E((sx * 1.02, -2.0, -1.02), (0.32, 0.18, 0.34)), 0.25))  # hollow under them
        if not config.FDM:  # brows: low at the nose, sweeping up to a sharp outer point
            br = [P((sx * x, -2.17 + 0.13 * x * x, 0.4 + 0.32 * (x - 0.2) ** 1.4)) for x in np.linspace(0.2, 1.2, 6)]
            for a_, b_ in zip(br[:-1], br[1:]):
                ops.append(("add", Cone(a_, b_, 0.075 * hs, 0.065 * hs), 0.03))
    if not config.FDM:  # smirk: the left mouth corner drawn up and in
        ops.append(("sub", Cone(P((0.38, -2.3, -1.46)), P((0.62, -2.2, -1.34)), 0.06 * hs), 0.03))
        ops.append(("add", E((0.62, -2.08, -1.32), (0.16, 0.12, 0.12)), 0.06))
    ears = []
    for sx in (-1, 1):
        base = P((sx * 1.75, 0.35, -0.75))
        tip = P((sx * 2.8, 1.45, -0.8))
        mid = lerp(base, tip, 0.45) + Rh @ np.array([sx * 0.12, 0, 0.05]) * hs
        nrm = _n(Rh @ np.array([sx * 1.0, -0.35, 0.25]))
        M = _basis(nrm, tip - base)
        Me = np.stack([M[:, 0], M[:, 1], M[:, 2]], 1)
        ears.append(("add", Ellipsoid(lerp(base, tip, 0.42), np.array([0.62 * hs, 1.1 * hs, config.fdm_pick(0.32, 0.5)]), Me), 0.12))  # flat leaf blade
        ears.append(("add", Cone(base, mid, 0.34 * hs, 0.26 * hs), 0.1))
        ears.append(("add", Cone(mid, tip, 0.26 * hs, rf(0.13)), 0.12))
        if not config.FDM:
            ears.append(("sub", Ellipsoid(lerp(base, mid, 0.6) + nrm * 0.32, np.array([0.24, 0.42, 0.09]) * hs, Me), 0.08))  # inner fold
    return ops, ears


def measure_height(m):
    """Crown of the skull above the base top (the horns rise above it)."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/tiefling_warlock.py",
#  "items": [
#   {"id": "detail:tiefling_warlock", "name": "Tiefling Warlock", "kind": "hero", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/tiefling_warlock.jpg", "hp_note": "Player character", "engraved": "Player character",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "environment": ["any"],
#     "features": ["boots", "cape", "coat", "horns", "long hair", "magic effect", "pointed ears", "tail"],
#     "gear": ["orb", "pact tome"],
#     "pose": ["standing"],
#     "race": ["tiefling"],
#     "role": ["warlock"]}}
#  ]}
# ///
