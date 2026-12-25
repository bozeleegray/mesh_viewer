"""Owlbear (#73), Large, 50 mm base: reared up on its hind legs to threaten, the right forelimb
raised high and the left swiping forward with the claws spread, the head thrust forward and the
beak gaping in a roar.

Realism pass: a grizzly build rather than a plush toy. A long torso leaning forward from heavy
haunches: a tucked abdomen (no pot belly), a deep ribcage and broad chest, and the grizzly's big
shoulder hump of muscle rising behind the neck. Heavy forelimbs without joint balls: a deltoid and
triceps mass on the upper arm, a point of the elbow, a thick forearm with its muscle belly high on the
extensor side and a mass of long hanging fur behind. Bear forepaws: a broad flat paw with five short
toes in a shallow arc, long, curved, tapering claws spread in a swipe, digital, metacarpal and carpal
pads. Powerful hind legs: one thigh mass over the hamstrings and rump, a kneecap, a calf with an
Achilles tendon to the heel, and long plantigrade feet flat on the ground with five toes and short
claws.
Great-horned-owl head: a broad, flat-faced skull; a facial disc of two dishes with radiating
feather grooves, framed by a rim of two staggered rows of short pointed feathers; deep-set, forward
eyes with large pupils sunk in sockets under a heavy feathered brow ridge that drops in a V-shaped
scowl to the beak; a strongly hooked, laterally compressed raptor beak (cere with nostrils, the
culmen curving down to a sharp hook, the lower mandible dropped for an open gape whose corners run
back under the facial feathers); bristle feathers over the base of the beak; ear tufts of three
layers of curved, graded feathers rising from the outer ends of the brows.
Feathers and fur: carved overlapping feather rows (FeatherFur, scalloped tips staggered row to row)
on the crown, nape, throat and breast, small on the head and larger on the breast, grading into
directional lock fur (bugbear.LockFur) on the body: short on the paws and feet, long on the hump,
flanks, forearm backs and breeches.
Packed-earth base with a few stones.

Second realism pass: the ear tufts no longer fan out into eight separate feathers (they read as antlers
or fingers); the feathers lie bundled in one tapering tuft that sweeps back and out, only the tips
parting into feathered ends. The stub tail is smaller and tucked into the rump fur instead of standing
out as a ball, and the palm's metacarpal pad on the raised paw is a broad low bar instead of a lip.

Conventions: millimetres, Z up, the owlbear faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Field, Noise3, Sphere, field_from_ops, frame, rot_matrix
from detailed.bugbear import LockFur, _seg_ell
from detailed.canine import FlatCone, _n, _smoothstep, fur_pass, paw_frame, surface_groove
from detailed.parts import bezier_tube_ops

META = {"name": "Owlbear", "diam": 50.0, "size": "L", "height": 45.0, "color": (150, 128, 104)}
TAGS = {"category": "monster", "race": "owlbear", "creature_type": "monstrosity", "role": "monster",
        "weapons": [], "gear": [], "armor": "none", "features": ["open mouth", "fur", "feathers", "claws", "beak"], "pose": "rearing"}
HEAD_TOP = None


def grad(f, p, e=None):
    """Unit outward normal of the field at p (central differences)."""
    e = f.h if e is None else e
    p = np.asarray(p, float)
    o = np.eye(3) * e
    g = np.array([f.sample([p + o[k]])[0] - f.sample([p - o[k]])[0] for k in range(3)])
    return _n(g) if np.linalg.norm(g) > 1e-9 else np.array([0, -1.0, 0])


def lerp(a, b, t):
    a = np.asarray(a, float)
    return a + (np.asarray(b, float) - a) * t


def bez(p0, p1, p2, t):
    p0, p1, p2 = (np.asarray(p, float) for p in (p0, p1, p2))
    return (1 - t) ** 2 * p0 + 2 * (1 - t) * t * p1 + t ** 2 * p2


# ------------------------------------------------------------------ feathers as a surface pass
class FeatherFur:
    """Overlapping contour feathers for canine.fur_pass (duck-types FurRegion), carved into the
    surface. caps: capsules where it applies; flow: the way the feathers point (root to tip); width /
    length: feather size (mm); amp: step between rows (mm). Feathers sit in rows across the flow,
    staggered by half a feather from row to row; each rises from its root, tucked under the row above,
    to a rounded, scalloped tip that laps over the root of the row below."""

    def __init__(self, caps, flow, width, length, amp, seed):
        self.caps, self.W, self.L, self.amp = caps, float(width), float(length), float(amp)
        u, v, w = frame(flow)
        self.U = np.stack([u, v, w])
        self.n_row = Noise3(1.0, seed, n=96)
        self.n_a = Noise3(1.0, seed + 17, n=96)
        self.n_b = Noise3(1.0, seed + 41, n=96)

    def value(self, P):
        q = P @ self.U.T
        a, b, c = q[:, 0], q[:, 1], q[:, 2]
        W, L = self.W, self.L
        t = c / L + 0.3 * self.n_row(a / (W * 3.0), b / (W * 3.0), c / (L * 4.0))  # rows wave gently
        r = np.floor(t)
        fr = t - r
        st = 0.5 * (np.mod(r, 2.0))  # stagger alternate rows
        aa = a / W + st + 0.18 * self.n_a(a / (W * 2.0), b / (W * 2.0), r * 0.37)
        bb = b / W + st + 0.18 * self.n_b(a / (W * 2.0), b / (W * 2.0), r * 0.37)
        ua, ub = aa - np.floor(aa) - 0.5, bb - np.floor(bb) - 0.5
        u = np.clip(2.0 * np.sqrt(ua ** 2 + ub ** 2) / 1.15, 0.0, 1.0)  # 0 on the rachis, 1 at the edge
        tipc = 0.95 - 0.7 * u ** 2  # scalloped (rounded) feather tip
        s = np.clip(fr / tipc, 0.0, 1.0)
        rise = s ** 0.75  # root tucked under, rising to the tip
        drop = np.clip(1.0 - (fr - tipc) / 0.1, 0.0, 1.0)  # quick fall-off past the tip edge
        hgt = np.where(fr <= tipc, rise, drop)
        hgt = hgt * (1.0 - 0.6 * _smoothstep(0.62, 1.0, u))  # feathers part along their sides
        return self.amp * (0.55 - hgt)


# ------------------------------------------------------------------ limbs
def foreleg_ops(J, down):
    """Heavy bear forelimb: humerus, a deltoid / triceps mass, point of the elbow, a thick forearm
    with its muscle belly high on the extensor side, a mass of long hanging fur behind the forearm and
    a broad wrist. No joint spheres. J: shoulder, elbow, wrist; down: the side the fur hangs to."""
    sh, el, wr = (np.asarray(p, float) for p in J)
    down = _n(down)
    ops = [("add", Cone(sh, el, 4.0, 3.3), 1.0),  # upper arm
           ("add", Cone(el, wr, 3.2, 2.35), 0.8)]  # forearm
    ext = _n(np.cross(_n(el - sh), _n(wr - el)))  # normal of the arm plane
    back = _n(el - sh - _n(wr - el) * ((el - sh) @ _n(wr - el)))  # away from the elbow crook
    ops.append(("add", _seg_ell(sh, el, 0.35, (4.3, 4.4, 4.6), up=back), 1.2))  # deltoid / triceps mass
    ops.append(("add", _seg_ell(sh, el, 0.75, (3.2, 3.5, 2.6), off=back * 0.9, up=back), 0.9))  # triceps over the elbow
    ops.append(("add", Sphere(el + back * 2.0, 1.7), 0.8))  # point of the elbow (olecranon)
    ops.append(("add", _seg_ell(el, wr, 0.28, (3.3, 3.5, 3.5), off=back * 0.4, up=back), 0.9))  # forearm muscle belly
    ops.append(("add", _seg_ell(el, wr, 0.5, (2.2, 2.4, 3.6), off=down * 1.7 + back * 0.5, up=down), 0.9))  # hanging forearm fur
    ops.append(("add", _seg_ell(el, wr, 0.92, (2.7, 2.2, 1.7), up=ext), 0.6))  # broad wrist
    return ops


def hindleg_ops(J, sx):
    """Powerful bear hind leg: one thigh mass over the femur, hamstrings and rump, a kneecap, a calf
    (gastrocnemius) with an Achilles tendon down to the heel. J: hip, knee, ankle."""
    hp, kn, an = (np.asarray(p, float) for p in J)
    back = np.array([0, 1.0, 0.0])
    ops = [("add", Cone(hp, kn, 4.6, 3.4), 1.2),  # femur under the thigh
           ("add", Cone(kn, an, 3.2, 2.0), 0.9)]  # shin
    ops.append(("add", _seg_ell(hp, kn, 0.42, (4.0, 4.6, 5.8), off=np.array([sx * 0.4, 0.4, 0]), up=-back), 1.4))  # thigh
    ops.append(("add", Ellipsoid(hp + np.array([sx * 0.6, 2.2, -1.4]), (3.4, 3.5, 4.8), rot_matrix(-15, 0, 0)), 1.4))  # hamstrings / rump
    ops.append(("add", Sphere(kn - back * 1.4 + np.array([0, 0, 0.3]), 1.8), 0.8))  # kneecap
    ops.append(("add", _seg_ell(kn, an, 0.3, (2.6, 2.8, 3.4), off=back * 1.1, up=back), 1.0))  # calf
    ops.append(("add", Cone(lerp(kn, an, 0.45) + back * 1.5, an + back * 1.0 + np.array([0, 0, -0.7]), 1.3, 0.95), 0.6))  # Achilles
    return ops


# ------------------------------------------------------------------ paws and feet
def forepaw_ops(c, fdir, udir, s=1.0, spread=1.0):
    """Bear forepaw: a broad, flat paw with five short toes in a shallow arc, long curved claws fanned
    out for a swipe, and pads on the palm. c: paw centre; fdir: toe direction; udir: back of the paw
    (palm opposite). Returns (body ops, detail ops)."""
    M = paw_frame(fdir, udir)  # columns: side, toes, dorsal
    P = lambda q: np.asarray(c, float) + s * (M @ np.asarray(q, float))
    E = lambda q, rad: Ellipsoid(P(q), np.asarray(rad, float) * s, M)
    rf = config.r_feature
    body, det = [], []
    body.append(("add", E((0, -0.1, 0.05), (2.35, 1.9, 1.05)), 0.0))  # broad, flat paw
    body.append(("add", E((0, -1.6, 0.15), (2.0, 1.5, 1.15)), 0.6))  # heel of the paw into the wrist
    for x in (-1.9, -0.95, 0.0, 0.95, 1.9):
        xs = x * spread
        y = 1.55 - 0.14 * abs(x) ** 1.6
        body.append(("add", E((xs, y, 0.2), (0.74, 0.8, 0.7)), 0.4))  # short toe, fused into the paw
        a = math.radians(x * 7.0 * spread)  # claws fanned out
        d = np.array([math.sin(a), math.cos(a), 0.0])
        b = np.array([xs, y + 0.5, 0.4])
        ln = 2.3 - 0.2 * abs(x)
        q1 = b + d * ln * 0.7 + np.array([0, 0, 0.75])
        q2 = b + d * ln * 0.95 + np.array([0, 0, -1.6])  # long claws curving toward the palm
        det += bezier_tube_ops(P(b), P(q1), P(q2), rf(0.55 * s), rf(0.15 * s), n=10, k=0.1)
        det.append(("add", E((xs * 0.97, y - 0.05, -0.5), (0.48, 0.5, 0.24)), 0.1))  # digital pad
    det.append(("add", E((0, 0.15, -0.92), (2.0, 0.85, 0.2)), 0.4))  # metacarpal pad, a broad low transverse bar
    det.append(("add", E((0, -1.75, -0.92), (0.75, 0.5, 0.26)), 0.2))  # carpal pad
    for x in (-1.42, -0.48, 0.48, 1.42):
        xs = x * spread
        det.append(("sub", Cone(P((xs, 1.05, 0.95)), P((xs, 2.05, 0.6)), 0.13 * s), 0.08))  # clefts between toes
    return body, det


def hindfoot_ops(heel, fwd, side, s=1.0, g=0.0):
    """Long plantigrade hind foot flat on the ground. heel: back of the sole at ground level; fwd:
    toe direction (horizontal). Five toes in a shallow arc with short, thick claws."""
    heel = np.asarray(heel, float)
    f = _n(np.array([fwd[0], fwd[1], 0.0]))
    sd = np.cross(f, (0, 0, 1.0))
    P = lambda x, y, z: heel + s * (sd * x + f * y + np.array([0, 0, z]))
    M = np.stack([sd, f, np.array([0, 0, 1.0])], 1)
    rf = config.r_feature
    body = [("add", Ellipsoid(P(0, 3.6, 1.05), np.array([2.1, 4.0, 1.25]) * s, M), 0.5),  # sole
            ("add", Ellipsoid(P(0, 1.0, 1.55), np.array([1.85, 1.7, 1.6]) * s, M), 0.7),  # heel
            ("add", Ellipsoid(P(-side * 0.2, 4.0, 1.9), np.array([1.7, 2.6, 1.15]) * s, M), 0.7)]  # instep
    det = []
    for i, x in enumerate((-1.75, -0.88, 0.0, 0.88, 1.75)):
        y = 7.15 - 0.22 * abs(x) ** 1.5 - (0.3 if (x * side) < -1.0 else 0.0)  # inner toe set back a little
        body.append(("add", Ellipsoid(P(x * 1.05, y, 0.75), np.array([0.62, 0.72, 0.68]) * s, M), 0.35))
        a = math.radians(x * 6.0)
        d = sd * math.sin(a) + f * math.cos(a)
        b = P(x * 1.05, y + 0.55, 0.85)
        det += bezier_tube_ops(b, b + d * 0.7 * s + np.array([0, 0, 0.1]) * s, b + d * 1.05 * s + np.array([0, 0, -0.5]) * s,
                               rf(0.42 * s), rf(0.24 * s), n=6, k=0.06)
    return body, det


# ------------------------------------------------------------------ head
def beak_ops(pts_fn, n, w0, w1, h0, h1, side, k=0.12):
    """Laterally compressed horn sheath along a curve: ellipsoids with half width w and half depth h
    (in the plane of the curve) tapering from the base to the tip."""
    ops = []
    ts = np.linspace(0.0, 1.0, n + 1)
    side = _n(side)
    for t0, t1 in zip(ts[:-1], ts[1:]):
        a, b = pts_fn(t0), pts_fn(t1)
        tm = 0.5 * (t0 + t1)
        tg = _n(b - a)
        pp = _n(np.cross(tg, side))
        sd = np.cross(pp, tg)
        Mx = np.stack([sd, pp, tg], 1)
        rad = (config.r_feature(w0 + (w1 - w0) * tm), config.r_feature(h0 + (h1 - h0) * tm),
               0.5 * np.linalg.norm(b - a) + 0.6 * config.r_feature(w0 + (w1 - w0) * tm))
        ops.append(("add", Ellipsoid(0.5 * (a + b), rad, Mx), k))
    return ops


def head_ops(c, R, s=1.0):
    """Great-horned-owl head. c: cranium centre; R: local-to-world rotation (local -Y forward); s:
    scale. Returns (body ops, detail ops, info). The disc, brow, beak and tufts are details applied
    after the fur pass."""
    C = np.asarray(c, float)
    P = lambda q: C + s * (R @ np.asarray(q, float))
    E = lambda q, rad, RR=None: Ellipsoid(P(q), np.asarray(rad, float) * s, R if RR is None else R @ RR)
    rf = config.r_feature
    body, det = [], []
    body.append(("add", E((0, 0.5, 0.4), (4.8, 4.0, 3.9)), 0.0))  # broad cranium
    body.append(("add", E((0, -1.5, -0.7), (4.7, 3.0, 3.7)), 1.2))  # flat face mass
    body.append(("add", E((0, 2.0, -2.6), (4.3, 3.6, 3.4)), 1.5))  # back of the head into the neck
    body.append(("add", E((0, -1.8, -3.6), (3.2, 2.6, 1.9)), 1.2))  # chin and throat under the beak
    for sx in (-1, 1):
        body.append(("add", E((sx * 3.55, -0.8, -1.3), (1.6, 2.6, 2.8)), 0.9))  # cheek ruff behind the disc
    # ---- details after the fur pass
    for sx in (-1, 1):
        det.append(("sub", Sphere(P((sx * 2.0, -7.55, -0.5)), 4.45 * s), 0.6))  # the two dishes of the facial disc
    det.append(("add", E((0, -3.75, 0.9), (0.85, 0.8, 1.7)), 0.5))  # feathered ridge between the dishes
    # beak: cere, a hooked upper mandible flattened side to side, the lower mandible dropped for the gape
    side = R @ np.array([1.0, 0, 0])
    det.append(("add", E((0, -4.15, 0.1), (1.0, 0.85, 0.8)), 0.3))  # cere
    for sx in (-1, 1):
        det.append(("sub", E((sx * 0.45, -4.85, 0.35), (0.16, 0.2, 0.12)), 0.04))  # nostrils in the cere
    u0, u1, u2 = P((0, -4.35, 0.15)), P((0, -6.9, 0.1)), P((0, -6.35, -3.05))
    det += beak_ops(lambda t: bez(u0, u1, u2, t), 14, 0.95 * s, 0.17 * s, 1.15 * s, 0.22 * s, side, k=0.12 * s)  # culmen and hook
    det.append(("add", E((0, -5.0, -0.75), (0.82, 1.0, 0.95)), 0.25))  # base of the upper mandible, deep
    l0, l1, l2 = P((0, -3.9, -1.95)), P((0, -5.1, -2.6)), P((0, -5.15, -4.15))
    det += beak_ops(lambda t: bez(l0, l1, l2, t), 9, 0.78 * s, 0.22 * s, 0.6 * s, 0.22 * s, side, k=0.1 * s)  # lower mandible
    det.append(("sub", E((0, -4.7, -2.0), (0.55, 1.15, 0.55), rot_matrix(-20, 0, 0)), 0.08))  # the open gape
    for sx in (-1, 1):
        det.append(("sub", Cone(P((sx * 0.75, -4.4, -1.55)), P((sx * 2.3, -3.25, -2.0)), 0.24 * s), 0.12))  # gape corners
    info = {"P": P, "R": R, "s": s, "skull": P((0, 1.0, 1.0)), "face": P((0, -2.0, 0.0)),
            "eyes": [P((sx * 1.95, -3.0, 0.15)) for sx in (-1, 1)], "nape": P((0, 2.6, -1.0)),
            "beak": P((0, -5.5, -1.5))}
    return body, det, info


def face_details(f, info):
    """Facial disc grooves, deep-set eyes, the scowling brow, the rim ruff, bristles over the beak
    and the layered ear tufts."""
    P, R, s = info["P"], info["R"], info["s"]
    rf = config.r_feature
    fwd = R @ np.array([0, -1.0, 0])
    up = R @ np.array([0, 0, 1.0])
    for sx, ec in zip((-1, 1), info["eyes"]):
        # radiating feather grooves from the eye socket out to the rim
        o = P((sx * 1.95, 0.5, 0.15))
        for j, a in enumerate(np.linspace(0, 2 * math.pi, config.fdm_pick(30, 16), endpoint=False)):
            if math.sin(a) > 0.55:
                continue  # none under the brow
            rd = R @ np.array([math.cos(a), 0, math.sin(a)])
            d0 = _n(ec - o + rd * 2.05 * s)
            d1 = _n(ec - o + rd * (3.5 + 0.25 * (j % 2)) * s)
            surface_groove(f, o, d0, d1, config.fdm_pick(0.11, 0.2), 0.07, n=6)
        # deep-set eye: a socket, the eyeball sunk in it, a large pupil
        ed = _n(fwd + side_vec(R, sx) * 0.12)
        f.sub(Sphere(ec + ed * 0.25 * s, 1.75 * s), k=0.3)  # socket
        f.add(Sphere(ec - ed * 0.55 * s, 1.55 * s), k=0.06)  # eyeball, its front below the socket rim
        f.sub(Sphere(ec + ed * 1.55 * s, 0.62 * s), k=0.06)  # pupil
        # lower lid: a soft rim along the bottom of the socket
        lid = [ec + (R @ np.array([math.cos(a), 0, math.sin(a)])) * 1.65 * s + ed * 0.55 * s
               for a in np.radians(np.linspace(200, 340, 7))]
        for p0, p1 in zip(lid[:-1], lid[1:]):
            f.add(Cone(p0, p1, rf(0.22 * s)), k=0.12)
    # brow ridge: heavy, feathered, dropping from the tuft roots down and in to the cere (the scowl);
    # it overhangs the top of each eye
    for sx in (-1, 1):
        pts = [P((sx * 0.45, -4.25, 0.95)), P((sx * 1.6, -3.95, 1.75)), P((sx * 2.75, -3.2, 2.35)), P((sx * 3.6, -2.2, 2.85))]
        rads = [0.45, 0.55, 0.55, 0.5]
        for (p0, p1), (r0, r1) in zip(zip(pts[:-1], pts[1:]), zip(rads[:-1], rads[1:])):
            f.add(Cone(p0, p1, r0 * s, r1 * s), k=0.35)
        f.add(Ellipsoid(P((sx * 1.9, -3.55, 1.3)), np.array([1.45, 0.55, 0.42]) * s, R @ rot_matrix(0, -sx * 24, 0)), k=0.3)  # overhang
        # short feathers laid along the brow, pointing out and up toward the tufts
        t = config.fdm_pick(0.6, 1.05)
        for u in np.linspace(0.05, 0.9, 9):
            q = lerp(pts[0], pts[-1], u)
            n = grad(f, q)
            p = f.surface_point(q - n * 1.5, n, t_max=4.0)
            if p is None:
                continue
            dirv = _n(pts[-1] - pts[0])
            dirv = _n(dirv - n * (dirv @ n))
            f.add(FlatCone(p - dirv * 0.45 * s - n * 0.25, p + dirv * 1.1 * s + n * 0.05, 0.5 * s, rf(0.2 * s), t,
                           side=np.cross(n, dirv), rr=0.35 * t), k=0.12)
    # bristle feathers over the base of the beak, from the ridge between the dishes
    t = config.fdm_pick(0.55, 1.0)
    for sx in (-1, 0, 1):
        b0 = P((sx * 0.55, -3.9, 0.9))
        tip = P((sx * 0.75, -4.75, -0.1))
        f.add(FlatCone(b0, tip, 0.45 * s, rf(0.15 * s), t, side=side_vec(R, 1) if sx == 0 else _n(np.cross(fwd, tip - b0)), rr=0.3 * t), k=0.15)
    # rim: a heart-shaped ridge around the disc, projected onto the surface from inside the head
    o = P((0, 0.0, 0.0))
    pts = []
    for a in np.linspace(0, 2 * math.pi, 52, endpoint=False):
        x, z = 4.45 * math.sin(a), 3.75 * math.cos(a) - 0.75
        if abs(math.sin(a)) < 0.45 and math.cos(a) > 0:
            z -= 1.2 * (1 - abs(math.sin(a)) / 0.45)  # notch at the top: the brows meet over the beak
        p = f.surface_point(o, R @ _n((x, -3.0, z)), t_max=14.0)
        if p is not None and math.cos(a) < 0.75:  # the brow carries the rim over the top
            pts.append(p)
    for a, b in zip(pts[:-1], pts[1:]):
        if np.linalg.norm(a - b) < 2.0 * s:
            f.add(Cone(a, b, 0.42 * s), k=0.3)
    # two staggered rows of short pointed feathers laid over the rim, tips toward the disc
    t = config.fdm_pick(0.7, 1.05)
    cen = P((0, -4.0, -0.5))
    for i, p in enumerate(pts):
        n = grad(f, p)
        inward = cen - p
        inward = _n(inward - n * (inward @ n))
        ln = (1.35 if i % 2 == 0 else 0.95) * s
        off = (0.0 if i % 2 == 0 else 0.35) * s
        tip = p + inward * (ln - off)
        f.add(FlatCone(p - inward * (0.4 * s + off) - n * 0.35, tip - n * 0.1, 0.6 * s, rf(0.22 * s), t,
                       side=np.cross(n, inward), rr=0.35 * t), k=0.15)
    # ear tufts: three layers of curved feathers graded in length, fanned, rising up, out and back
    # from the outer ends of the brows
    t = config.fdm_pick(0.8, 1.12)
    for sx in (-1, 1):
        root = P((sx * 3.25, -1.7, 3.1))
        f.add(Ellipsoid(P((sx * 3.0, -1.3, 2.8)), np.array([1.3, 1.25, 0.9]) * s, R), k=0.6)
        layers = [(0.55, 4.9, (-0.5, 0.0, 0.5)), (0.0, 4.0, (-0.55, 0.0, 0.55)), (-0.5, 2.9, (-0.4, 0.4))]  # back, middle, front
        for dy, ln0, fan in layers:
            for k, u in enumerate(fan):
                ang = math.radians(20 + 7 * u)  # leaning outward, the feathers lying together in one tuft
                ln = (ln0 - 0.55 * abs(u)) * s
                d0 = R @ _n((sx * math.sin(ang), 0.25 + 0.08 * dy, math.cos(ang)))
                b0 = root + R @ np.array([sx * 0.3 * u, 0.7 * dy, -0.2]) * s
                bend = R @ np.array([sx * 0.25, 0.55, 0.0])  # the tip half sweeps back and out
                mid = b0 + d0 * ln * 0.5
                part = R @ np.array([sx * 0.32 * u, 0.12 * dy, 0.0])  # the tips part a little: a bundled tuft with feathered ends
                tip = mid + _n(d0 + bend * 0.6 + part) * ln * 0.5
                sd = np.cross(fwd, tip - b0)
                f.add(FlatCone(b0, mid, 0.72 * s, 0.6 * s, t, side=sd, rr=0.3 * t), k=0.35)
                f.add(FlatCone(mid, tip, 0.6 * s, rf(0.14 * s), t, side=sd, rr=0.3 * t), k=0.1)
                if not config.FDM and dy < 0.3:  # rachis groove down the front of the feather
                    nf = _n(fwd - _n(tip - b0) * (fwd @ _n(tip - b0)))
                    f.sub(Cone(lerp(b0, mid, 0.5) + nf * t * 0.55, lerp(mid, tip, 0.6) + nf * t * 0.55, 0.09), k=0.04)


def side_vec(R, sx):
    return R @ np.array([float(sx), 0.0, 0.0])


# ------------------------------------------------------------------ model
def build(seed=73):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(0.15)
    g = H + 0.15
    ops, det = [], []
    # ---- torso: a long grizzly torso reared up and leaning forward; heavy haunches, a tucked
    # abdomen, a deep ribcage and broad chest, and the big shoulder hump behind the neck
    ops += [("add", Ellipsoid((0, 4.0, H + 13.8), (7.3, 6.4, 6.0)), 0.0),  # haunches / pelvis
            ("add", Ellipsoid((0, 2.6, H + 19.0), (6.7, 5.5, 5.8), rot_matrix(8, 0, 0)), 2.5),  # abdomen, tucked
            ("add", Ellipsoid((0, 0.2, H + 24.0), (8.2, 6.5, 7.2), rot_matrix(22, 0, 0)), 2.5),  # deep ribcage
            ("add", Ellipsoid((0, -4.0, H + 26.0), (6.8, 3.6, 4.8), rot_matrix(20, 0, 0)), 2.2),  # broad chest
            ("add", Ellipsoid((0, -0.4, H + 29.0), (10.0, 5.6, 4.8)), 2.5),  # shoulder girdle
            ("add", Ellipsoid((0, 2.6, H + 28.6), (7.0, 4.6, 4.6), rot_matrix(-20, 0, 0)), 2.5),  # back rising into the hump
            ("add", Ellipsoid((0, 3.4, H + 31.8), (6.2, 4.8, 4.8), rot_matrix(-30, 0, 0)), 2.5),  # shoulder hump
            ("add", Ellipsoid((0, -3.4, H + 33.0), (5.6, 5.2, 4.4), rot_matrix(25, 0, 0)), 2.5)]  # thick neck
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid((sx * 8.3, -1.2, H + 28.6), (4.2, 4.8, 4.9)), 2.0))  # shoulders
        ops.append(("add", Ellipsoid((sx * 5.6, 2.4, H + 29.4), (3.2, 3.8, 4.6), rot_matrix(-22, 0, 0)), 2.0))  # shoulder blades
        ops.append(("add", Ellipsoid((sx * 5.6, 1.0, H + 21.5), (2.4, 4.4, 5.0)), 2.0))  # flank
    head_c = np.array([0.0, -6.2, H + 38.2])
    head_R = rot_matrix(-4, 0, 0) @ rot_matrix(0, 5, 0) @ rot_matrix(0, 0, 9)
    hb, hd, info = head_ops(head_c, head_R, s=1.22)
    ops += hb
    det += hd
    # ---- hind legs: powerful, knees forward, on long plantigrade feet flat on the ground
    legs = {}
    for sx, dy in ((-1, 1.0), (1, -1.4)):  # left foot a little ahead of the right
        J = [(sx * 5.0, 4.0 + dy * 0.3, H + 14.0), (sx * 5.8, -0.9 + dy, H + 8.7), (sx * 6.0, 3.9 + dy, g + 2.6)]
        legs[sx] = J
        ops += hindleg_ops(J, sx)
        b, d = hindfoot_ops((sx * 6.1, 5.2 + dy, g - 0.15), (sx * 0.12, -1.0, 0), sx, s=1.15, g=g)
        ops += b
        det += d
    # ---- forelimbs: the right raised high beside the head, the left swiping forward
    arms = {-1: ([(-8.6, -1.4, H + 29.4), (-13.9, -2.4, H + 32.6), (-15.0, -5.8, H + 38.0)],
                 (-15.5, -7.7, H + 41.0), (-0.12, -0.35, 1.0), (0.1, 1.0, 0.3), 1.12),
            1: ([(8.6, -1.4, H + 29.0), (12.8, -4.6, H + 26.4), (13.4, -9.0, H + 29.4)],
                (13.6, -11.0, H + 31.0), (0.05, -0.7, 0.7), (0.7, 0.35, 0.45), 1.2)}
    for sx, (J, pc, fd, ud, spread) in arms.items():
        ops += foreleg_ops(J, (sx * 0.2, 0.35, -1.0))
        b, d = forepaw_ops(pc, fd, ud, s=1.42, spread=spread)
        ops += b
        det += d
    ops.append(("add", Ellipsoid((0, 9.6, H + 12.4), (1.3, 0.9, 1.1), rot_matrix(-30, 0, 0)), 1.4))  # stub tail, short and tucked under the rump fur
    # ---- field
    los, his = zip(*[p.bbox() for op, p, _k in ops + det if op == "add"])
    lo, hi = np.min(los, 0) - 1.5, np.max(his, 0) + 1.5
    f = Field(lo, hi, h)
    f.apply_ops(ops)  # windows sized to the largest later blend radius (#99)
    # ---- feathers on the head, neck and breast grading into directional fur on the body
    hc, hR = head_c, head_R
    arm_caps = lambda a, b, r: [(lerp(J[0], J[1], a), lerp(J[1], J[2], b), r) for J, *_ in arms.values()]
    regions = [
        FeatherFur([(hc + hR @ np.array([0, -1.0, 2.5]), hc + hR @ np.array([0, 3.0, 1.5]), 4.6)], hR @ np.array([0, 1.0, -0.15]),
                   0.75, 0.65, 0.13, seed),  # crown: small feathers swept back
        FeatherFur([(hc + hR @ np.array([0, 3.5, -2.0]), (0, 1.2, H + 32.5), 4.6)], (0, 0.55, -0.85), 1.0, 0.9, 0.18, seed + 1),  # nape
        FeatherFur([(hc + hR @ np.array([0, -1.5, -4.5]), (0, -6.2, H + 30.5), 4.2)], (0, 0.3, -1.0), 1.05, 0.9, 0.2, seed + 2),  # throat
        FeatherFur([((0, -6.0, H + 29.0), (0, -5.4, H + 22.5), 5.6)], (0, 0.2, -1.0), 1.5, 1.25, 0.26, seed + 3),  # breast
        LockFur([((0, 3.8, H + 33.5), (0, 4.8, H + 27.0), 5.2)], (0, 0.55, -0.85), 0.6, 2.2, 0.34, seed + 4),  # hump: long
        LockFur([((sx * 7.2, 1.8, H + 24.5), (sx * 7.0, 3.0, H + 16.0), 4.4) for sx in (-1, 1)], (0, 0.35, -1.0), 0.55, 2.0, 0.32, seed + 5),  # flanks
        LockFur([((0, -2.8, H + 20.0), (0, -1.0, H + 15.0), 4.2)], (0, 0.15, -1.0), 0.45, 1.2, 0.2, seed + 6),  # belly
        LockFur(arm_caps(0.1, 0.0, 3.8), (0, 0.3, -1.0), 0.5, 1.6, 0.26, seed + 7),  # upper arms
        LockFur(arm_caps(1.0, 0.75, 3.4), (0, 0.3, -1.0), 0.55, 2.1, 0.32, seed + 8),  # forearms: long hanging behind
        LockFur([(np.asarray(J[2]), np.asarray(pc), 2.6) for J, pc, *_ in arms.values()], (0, 0.2, -1.0), 0.3, 0.45, 0.05, seed + 9),  # paws
        LockFur([(np.asarray(J[0]), np.asarray(J[1]), 4.8) for J in legs.values()], (0, 0.35, -1.0), 0.5, 1.7, 0.28, seed + 10),  # thighs
        LockFur([((sx * 6.4, 7.0, H + 13.0), (sx * 7.0, 5.0, H + 8.0), 3.6) for sx in (-1, 1)], (0, 0.4, -1.0), 0.55, 2.0, 0.3, seed + 11),  # breeches
        LockFur([(np.asarray(J[1]), np.asarray(J[2]), 3.0) for J in legs.values()], (0, 0.2, -1.0), 0.4, 0.9, 0.14, seed + 12),  # lower legs
        LockFur([(np.asarray(J[2]) + (0, 0, -1.5), np.asarray(J[2]) + (0, -6.5, -1.6), 2.4) for J in legs.values()], (0, 0.0, -1.0),
                0.28, 0.4, 0.05, seed + 13),  # feet: short
    ]
    body_fur = LockFur([], (0, 0.4, -1.0), 0.5, 1.6, 0.26, seed + 14)
    quiet = [(info["face"], info["beak"], 2.0)]
    fur_pass(f, regions, body_fur, quiet=quiet, band=1.0)
    for op, p, k in det:
        f.apply(p, op, k)
    face_details(f, info)
    Z = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    global HEAD_TOP
    top = f.surface_point(head_c, (0, 0, 1))
    HEAD_TOP = float(top[2] - H) if top is not None else None
    # ---- a few stones on the ground
    rng = np.random.default_rng(seed + 5)
    gops = []
    for (x, y) in ((-12.0, -10.0), (16.5, 6.0), (-10.0, 13.5), (4.0, 16.0), (15.5, -12.0)):
        rad = np.array([rng.uniform(1.2, 2.0), rng.uniform(1.0, 1.6), rng.uniform(0.7, 1.1)])
        gops.append(("add", Ellipsoid((x, y, H + 0.1), rad, rot_matrix(0, 0, rng.uniform(0, 180))), 0.2))
    stones = field_from_ops(gops, config.vox(0.12), pad=0.6)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + stones.to_manifold() + m_body


def measure_height(m):
    """Crown of the head above the base top (ear tufts excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/owlbear.py",
#  "items": [
#   {"id": "detail:owlbear", "name": "Owlbear", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 45.0, "preview": "dnd-minis/previews/detail/owlbear.jpg", "hp": 59, "armor_class": 13, "challenge": 3.0, "stat_block": "Owlbear (SRD 5.1)", "engraved": "HP 59",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["feywild", "forest", "hills", "jungle", "mountain"],
#     "features": ["beak", "claws", "feathers", "fur", "open mouth"],
#     "pose": ["rearing"],
#     "race": ["owlbear"],
#     "role": ["monster"]}}
#  ]}
# ///
