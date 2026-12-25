"""Tikbalang, Medium, 25 mm base: the tall, horse-headed trickster spirit of Philippine folklore that makes travellers
walk in circles. It sits in a balete tree with a cigar, its knees level with its shoulders, crooking a finger at
whoever is on the path. The last one left a salakot behind.

Detail pass (modelled from scratch; it was a small kit body with a stub of a head on three fat sausages of root):
- Head: a real horse's skull under the skin (cheek disc, facial crest, hollow above the eye, flared nostrils), turned
  over its right shoulder with the lips pulled back off two rows of big flat teeth.
- Body: gaunt, with ribs, collar bones, shoulder blades and a knobbed spine; arms and legs far too long. The legs are a
  horse's: high knee, hock, cannon, feathered fetlock and a hoof.
- Mane: shaggy locks down the neck, and in it the three thick spines of the legend (pluck one and it must serve you).
- Hands: long, knuckled fingers. The right hangs over the knee and beckons, the left holds the cigar.
- Clothes: a woven bahag with its long front flap over the root, and an amulet on a cord.
- Balete: a strangler fig, its roots plaited round a core and broken off above, one buttress arching out as the seat.

Base (earth): fig roots, fallen leaves and the traveller's salakot.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Local, Noise3, OpList, Sphere, frame, rot_matrix, smax
from detailed.canine import _n
from detailed.folk import Torus
from detailed.loft import Loft, cord as _cord, curve, lock, muscle, no_specks

META = {"name": "Tikbalang", "diam": 25.0, "size": "M", "height": 25.0, "color": (92, 70, 54)}
TAGS = {"category": "monster", "race": "tikbalang", "creature_type": "fey", "role": "trickster",
        "weapons": ["hooves", "claws"], "gear": ["cigar", "amulet"], "armor": "none",
        "features": ["horse head", "long limbs", "mane spines", "hooves", "balete tree", "salakot"],
        "pose": "perched on a root with its knees at its shoulders, beckoning"}
HEAD_TOP = None
A = lambda *q: np.array(q, float)  # noqa: E731

# joints, above the base top
PEL, WAIST, CHEST, NECK = A(-0.8, 2.0, 8.9), A(-0.8, 1.9, 11.4), A(-0.9, 0.7, 14.4), A(-1.0, -0.2, 17.2)
POLL = A(-1.2, -1.2, 22.0)
HIP = {-1: A(-2.4, 1.5, 9.0), 1: A(0.8, 1.5, 9.0)}
KNEE = {-1: A(-7.0, -1.6, 17.8), 1: A(5.0, -2.2, 17.6)}
HOCK = {-1: A(-6.0, -1.7, 6.6), 1: A(4.4, -1.9, 7.4)}
FET = {-1: A(-5.6, -5.0, 2.0), 1: A(4.6, -5.0, 2.9)}
SHO = {-1: A(-3.5, 0.0, 16.4), 1: A(1.6, -0.1, 16.3)}
ELB = {-1: A(-7.4, -3.0, 19.4), 1: A(5.6, -3.2, 19.3)}
WRI = {-1: A(-7.6, -6.3, 15.0), 1: A(7.7, -5.0, 22.6)}
TREE = A(4.7, 5.7, 0)


def cord(pts, rs):
    """`loft.cord`, never thinner than 1.1 mm on FDM."""
    return _cord([np.asarray(p, float) for p in pts], [config.fdm_pick(r, max(r, 0.55)) for r in rs])


# ------------------------------------------------------------------ body
def torso_ops(U):
    fp = config.fdm_pick
    o = OpList()
    o.add(Loft([(*U(PEL - (0, 0, 0.8)), 1.7, 1.2, 1.3), (*U(PEL + (0, 0, 0.6)), 1.85, 1.3, 1.25), (*U(WAIST), 1.3, 1.0, 1.05), (*U(CHEST - (0, 0.1, 1.2)), 1.95, 1.4, 1.5),
                (*U(CHEST + (0, -0.2, 0.7)), 2.2, 1.55, 1.6), (*U(NECK - (0, -0.2, 0.7)), 1.7, 1.1, 1.0)], (0, 1, 0.3), n=16), 0)
    # neck: deep and arched like a horse's
    o.add(Loft([(*U(NECK + (0, 0.5, -1.4)), 1.3, 1.5, 1.3), (*U(NECK + (0, 0.3, 0.8)), 0.98, 1.45, 1.2), (*U(NECK + (-0.05, -0.1, 2.9)), 0.85, 1.4, 1.15), (*U(POLL + (0, 0.1, -0.6)), 0.85, 1.2, 1.1)], (0, 1, 0.2), n=14), 0.7)
    for s in (-1, 1):
        o.add(muscle(U(NECK + (s * 0.6, -0.4, -0.8)), U(POLL + (s * 0.55, -0.5, -1.6)), 0.36, 0.5), 0.25)
        o.add(cord([U(NECK + (s * 0.3, -1.1, -1.4)), U(NECK + (s * 1.4, -0.9, -0.95)), U(SHO[s] + (0, -0.4, 0.5))], [0.3, 0.3, 0.36]), 0.15)  # collar bone
        o.add(Ellipsoid(U(CHEST + (s * 1.25, 1.35, 1.0)), (0.9, 0.4, 1.4), rot_matrix(12, s * -14, s * 12)), 0.3)  # shoulder blade
        o.add(muscle(U(CHEST + (s * 0.4, -1.5, 0.9)), U(SHO[s] + (0, -0.5, -0.4)), 0.8, 0.4, 0.55), 0.4)  # pectoral
        for i in range(4):  # ribs, sloping down to the front
            z = 0.55 - 0.72 * i
            r, dep = 2.12 - 0.13 * i, 1.5 - 0.09 * i
            pts = []
            for a in np.linspace(80, -62, 8):
                a = math.radians(a)
                pts.append(U(CHEST + (s * r * math.cos(a), 0.0 + 0.16 * i + dep * math.sin(a), z - 0.45 * (1 - math.sin(a)))))
            o.add(_cord(pts, [0.24] * 8), 0.14)
        o.add(Ellipsoid(U(PEL + (s * 1.45, -0.75, 1.1)), (0.55, 0.5, 0.6)), 0.4)  # hip bone
    sp = curve([U(PEL + (0, 1.2, 0.4)), U(WAIST + (0, 1.0, 0)), U(CHEST + (0, 1.5, -0.4)), U(CHEST + (0, 1.45, 1.6)), U(NECK + (0, 1.6, 0.0))], 13)
    for i, q in enumerate(sp):
        o.add(Ellipsoid(q, (0.36, 0.42, 0.33)), 0.16)
    o.sub(_cord([U(WAIST + (0, -1.15, 1.2)), U(WAIST + (0, -1.2, -0.6))], [0.13, 0.13]), 0.3)
    # legs
    for s in (-1, 1):
        h, k, c, t = (U(d[s]) for d in (HIP, KNEE, HOCK, FET))
        m = h + (k - h) * 0.45
        o.add(Loft([(*h, 1.35, 1.3, 1.3), (*(h + (k - h) * 0.3 + (0, 0, -0.25)), 1.2, 1.15, 1.35), (*m, 1.0, 0.95, 1.2), (*(h + (k - h) * 0.8), 0.68, 0.7, 0.8), (*k, 0.72, 0.74, 0.74)], (0, -0.5, 1), n=14), 0.5)
        o.add(Sphere(k + (0, -0.12, 0.2), 0.86), 0.3)  # knee cap
        o.add(cord([h + (k - h) * 0.25 + (0, -0.8, 0.6), h + (k - h) * 0.6 + (0, -0.6, 0.45), k + (0, -0.4, 0.4)], [0.3, 0.36, 0.28]), 0.3)
        # shin: calf at the top, tendon down to the point of the hock
        d = c - k
        o.add(Loft([(*k, 0.72, 0.7, 0.72), (*(k + d * 0.2), 0.78, 0.72, 1.12), (*(k + d * 0.42), 0.64, 0.62, 0.92), (*(k + d * 0.75), 0.48, 0.5, 0.52), (*c, 0.56, 0.6, 0.62)], (0, -1, 0), n=16), 0.25)
        o.add(cord([k + d * 0.4 + (0, 0.8, 0), k + d * 0.75 + (0, 0.62, 0), c + (0, 0.85, 0.45)], [0.24, 0.26, 0.36]), 0.18)
        o.add(Ellipsoid(c + (0, 0.45, 0.15), (0.5, 0.72, 0.66)), 0.25)
        e = t - c
        o.add(Loft([(*c, 0.56, 0.6, 0.6), (*(c + e * 0.3), 0.44, 0.46, 0.5), (*(c + e * 0.75), 0.42, 0.44, 0.5), (*t, 0.58, 0.6, 0.64)], (0, -0.7, 0.7), n=10), 0.2)
        # pastern and hoof
        b = t + (0, -0.75, -0.85)
        o.add(cord([t, b], [0.52, 0.6]), 0.15)
        z0 = t[2] - 1.95

        def hoof(X, Y, Z, b=b, z0=z0):
            z = Z - z0
            y = Y - b[1] + 0.33 * z
            rr = np.sqrt((X - b[0]) ** 2 + (y / 1.12) ** 2)
            d = rr - (1.22 - 0.27 * z)
            return smax(d, np.abs(z - 0.7) - 0.75, 0.15) * 0.85
        o.add(Func(hoof, A(b[0] - 1.6, b[1] - 1.9, z0 - 0.1), A(b[0] + 1.5, b[1] + 1.6, z0 + 1.6)), 0.05)
    # arms
    for s in (-1, 1):
        a, e, w = (U(d[s]) for d in (SHO, ELB, WRI))
        d, g = e - a, w - e
        o.add(Ellipsoid(a + (s * 0.1, 0, 0.1), (1.0, 0.95, 1.0)), 0.5)
        o.add(Loft([(*a, 0.85, 0.85, 0.85), (*(a + d * 0.4), 0.62, 0.78, 0.7), (*(a + d * 0.75), 0.5, 0.52, 0.55), (*e, 0.56, 0.56, 0.56)], (0, 0, 1), n=10), 0.35)
        o.add(Sphere(e + (0, 0.1, 0.18), 0.58), 0.2)
        o.add(Loft([(*e, 0.55, 0.55, 0.55), (*(e + g * 0.25), 0.62, 0.62, 0.72), (*(e + g * 0.6), 0.44, 0.46, 0.5), (*w, 0.42, 0.42, 0.42)], (0, 0, 1), n=12), 0.22)
        o.add(cord([e + g * 0.3 + (s * 0.35, 0, 0.35), e + g * 0.9 + (s * 0.12, 0, 0.3)], [0.24, 0.2]), 0.18)
        o.add(Sphere(w + (s * 0.3, 0, 0.12), fp(0.3, 0.4)), 0.15)
    return o.ops


def hand_ops(w, d, back, s, curls, spread=9.0, L=1.0):
    """Long hand from the wrist w along d; back: direction of the back of the hand; s: side (thumb toward -s in the
    frame). curls: for the four fingers from the index, degrees each joint bends to the palm."""
    fp = config.fdm_pick
    o = OpList()
    d = _n(d)
    back = _n(np.asarray(back, float) - (np.asarray(back, float) @ d) * d)
    q = _n(np.cross(d, back)) * s  # toward the little finger
    M = np.stack([q, d, back], 1)
    o.add(Ellipsoid(w + d * 0.95 * L, (0.95, 1.2 * L, 0.42), M), 0.25)
    for i in range(4):
        x = (i - 1.5) * fp(0.6, 0.72)
        p = w + d * (1.75 - 0.08 * abs(i - 1)) * L + q * x
        o.add(Sphere(p + back * 0.12, 0.36), 0.12)  # knuckle
        yaw = math.radians((i - 1.5) * spread)
        f0 = d * math.cos(yaw) + q * math.sin(yaw)
        pts, ang = [p], 0.0
        for j, ln in enumerate((1.35, 1.0, 0.75)):
            ang += math.radians(curls[i] * (0.8 if j == 0 else 1.0))
            pts.append(pts[-1] + (f0 * math.cos(ang) - back * math.sin(ang)) * ln * L * (1.0 if i in (1, 2) else 0.88))
        for j in range(3):
            o.add(Cone(pts[j], pts[j + 1], fp(0.33 - 0.015 * j, 0.52), fp(0.31, 0.5)), 0.04)
        for j in (1, 2):
            o.add(Sphere(pts[j] + back * 0.04, fp(0.37, 0.54)), 0.05)
        o.add(Cone(pts[3], pts[3] + _n(pts[3] - pts[2]) * 0.55, 0.32, fp(0.2, 0.42)), 0.02)  # nail
    t0 = w + d * 0.6 * L - q * 0.75
    t1 = t0 + (d * 0.75 - q * 0.65 - back * 0.25) * L
    t2 = t1 + (d * 0.95 - q * 0.05 - back * 0.45) * L
    o.add(cord([t0, t1, t2], [0.42, 0.36, 0.3]), 0.15)
    return o.ops


# ------------------------------------------------------------------ head: -y along the face, z up, origin at the poll
def head_ops(L):
    fp = config.fdm_pick
    o = OpList()
    P = L.p
    up = L.R @ A(0, 0, 1)
    o.add(L.ell((0, -0.8, -0.35), (1.3, 1.6, 1.3)), 0)
    o.add(Loft([(*P((0, -0.6, -0.4)), 1.15, 1.15, 1.3), (*P((0, -2.0, -0.45)), 1.12, 0.98, 1.1), (*P((0, -3.8, -0.85)), 0.76, 0.78, 0.6), (*P((0, -5.4, -1.2)), 0.8, 0.74, 0.5), (*P((0, -6.5, -1.45)), 0.86, 0.68, 0.5)], up, n=14), 0.4)
    # lower jaw, dropped
    o.add(Loft([(*P((0, -0.9, -1.7)), 0.95, 0.7, 0.8), (*P((0, -2.6, -2.35)), 0.7, 0.5, 0.6), (*P((0, -4.5, -3.0)), 0.6, 0.4, 0.45), (*P((0, -5.7, -3.3)), 0.7, 0.36, 0.5)], up, n=12), 0.3)
    o.add(L.ell((0, -5.7, -3.65), (0.55, 0.6, 0.4)), 0.2)  # chin
    for s in (-1, 1):
        o.add(L.ell((s * 0.72, -1.25, -1.5), (0.55, 1.35, 1.35)), 0.25)  # cheek disc
        o.add(_cord([P((s * 1.0, -1.9, -0.75)), P((s * 1.0, -3.0, -1.0)), P((s * 0.78, -4.0, -1.2))], [0.3, 0.28, 0.16]), 0.18)  # facial crest
        o.add(L.ell((s * 0.62, -6.35, -1.15), (0.5, 0.7, 0.6)), 0.2)  # nostril wing
        o.sub(L.ell((s * 1.0, -6.6, -1.05), (0.42, 0.36, 0.34), rot_matrix(25, 0, s * 20)), 0.08)
        o.sub(_cord([P((s * 0.85, -3.4, -0.35)), P((s * 0.88, -4.6, -0.65)), P((s * 0.8, -5.6, -0.7))], [0.1, 0.2, 0.12]), 0.35)  # beside the nasal bone
        # eye
        e = A(s * 1.08, -1.75, 0.05)
        o.sub(L.ell(e + (s * 0.1, 0.85, 0.35), (0.35, 0.5, 0.35)), 0.3)  # hollow above it
        o.sub(L.ell(e + (s * 0.15, 0, 0), (0.42, 0.68, 0.5)), 0.15)
        o.add(L.sphere(e, 0.5), 0.0)
        o.add(_cord([P(e + (s * 0.05, 0.75, -0.05)), P(e + (s * 0.34, 0.25, 0.42)), P(e + (s * 0.3, -0.35, 0.4)), P(e + (s * -0.02, -0.85, -0.1))], [0.2, 0.27, 0.27, 0.16]), 0.08)
        o.add(_cord([P(e + (s * 0.05, 0.7, -0.1)), P(e + (s * 0.28, 0.0, -0.45)), P(e + (s * -0.02, -0.8, -0.15))], [0.15, 0.2, 0.14]), 0.08)
        if not config.FDM:
            o.sub(L.sphere(e + (s * 0.52, -0.12, -0.02), 0.17), 0.03)
        # ear: a leaf with a hollow front, pricked
        a, b, c = A(s * 0.72, 0.0, 0.7), A(s * 1.15, 0.15, 1.9), A(s * 1.05, 0.0, 3.3)
        o.add(Loft([(*P(a), 0.42, 0.45, 0.45), (*P(b), fp(0.42, 0.55), 0.66, 0.66), (*P(b + (c - b) * 0.55), fp(0.36, 0.52), 0.48, 0.48), (*P(c), fp(0.28, 0.5), 0.28, 0.28)], L.R @ A(1, 0, 0), n=12, cap=1.0), 0.15)
        o.sub(_cord([P(a + (s * 0.1, -0.42, 0.5)), P(b + (0, -0.5, 0)), P(b + (c - b) * 0.6 + (0, -0.42, 0))], [0.14, 0.27, 0.1]), 0.08)
    # lips drawn back, gums and teeth
    n = fp(5, 4)
    for row in (0, 1):
        base_y, base_z = (-6.75, -1.95) if row == 0 else (-5.98, -2.98)
        for i in range(n):  # incisors round the front of the jaw
            t = (i - (n - 1) / 2) / ((n - 1) / 2)
            x = 0.7 * math.sin(t * 1.25)
            y = base_y + 0.62 * (1 - math.cos(t * 1.25))
            o.add(L.box((x, y + 0.25, base_z + (0.0 if row == 0 else 0.05)), (fp(0.2, 0.27), 0.36, 0.42), 0.07, rot_matrix(0, 0, math.degrees(t * 0.9))), 0.0)
        for s in (-1, 1):  # cheek teeth showing where the lip is pulled up
            for j in range(fp(4, 0)):
                y = -5.6 + 0.62 * j
                z = (-1.8 + 0.1 * j) if row == 0 else (-2.75 + 0.21 * j)
                o.add(L.box((s * (0.56 + 0.02 * j), y, z), (0.3, 0.29, 0.34), 0.07), 0.0)
    for s in (-1, 1):
        o.add(_cord([P((s * 0.25, -7.05, -1.55)), P((s * 0.72, -6.6, -1.6)), P((s * 0.85, -5.6, -1.45)), P((s * 0.82, -4.2, -1.3)), P((s * 0.85, -2.95, -1.6))], [0.24, 0.27, 0.22, 0.22, 0.2]), 0.12)
        o.add(_cord([P((s * 0.2, -6.25, -3.4)), P((s * 0.62, -5.8, -3.35)), P((s * 0.72, -4.4, -2.85)), P((s * 0.85, -2.95, -1.85))], [0.24, 0.25, 0.22, 0.2]), 0.12)
    o.add(Loft([(*P((0, -2.8, -2.1)), 0.4, 0.3, 0.4), (*P((0, -4.4, -2.55)), 0.42, 0.25, 0.4), (*P((0, -5.4, -2.75)), 0.38, 0.24, 0.35)], up, n=8), 0.05)  # tongue
    return o.ops


def mane_ops(U, L, rng):
    ops = []
    P = L.p
    crest = curve([P((0, -0.6, 1.0)), P((0, 0.6, 0.7)), U(NECK + (-0.05, 1.35, 2.7)), U(NECK + (0, 1.7, 0.8)), U(NECK + (0, 1.75, -1.2)), U(CHEST + (0, 1.6, 0.6))], 15)
    for i, q in enumerate(crest[1:]):
        u = i / 13
        for s in (-1, 1):
            j = rng.uniform(-1, 1, 3)
            d = A(s * (0.75 + 0.2 * j[0]), 0.75, 0.35)
            ops.append(("add", lock(q + (s * 0.12, -0.25, 0), d, 3.1 - 0.7 * u + 0.5 * j[1], 0.55, (0.1 * j[2], 0.75, 0.5), (s * 0.15, 0.55, -1.0)), 0.06))
        if i % 2 == 0:  # standing row over the parting
            ops.append(("add", lock(q, (0.2 * rng.uniform(-1, 1), 0.8, 0.9), 2.0, 0.5, (0, 0.6, -0.8), (0, 1.0, -0.5)), 0.08))
    for x in (-0.35, 0.05, 0.4):  # forelock
        ops.append(("add", lock(P((x * 0.6, -0.2, 1.0)), L.R @ A(x * 0.5, -1.0, 0.45), 2.2, 0.42, L.R @ A(1, 0.1, 0), L.R @ A(x * 0.3, -0.7, -1.0)), 0.06))
    # the three spines
    tip = config.fdm_pick(0.3, 0.5)
    for i, (k, ln, x) in enumerate(((2, 4.4, 0.10), (5, 5.0, -0.14), (8, 4.4, 0.12))):
        q = crest[k]
        d = _n(A(x, 0.95, 0.75 - 0.3 * i))
        e = q + d * ln
        ops.append(("add", cord([q - d * 0.4, q + d * ln * 0.5 + (0, 0, -0.15), e + (0, 0, 0.1)], [0.58, 0.48, tip]), 0.05))
        for r in ((0.42, 0.6) if not config.FDM else ()):  # quill bands
            ops.append(("add", Torus(q + d * ln * r + (0, 0, -0.14), d, 0.45, 0.13), 0.04))
    return ops


def fur_ops(U, rng):
    """Feathered fetlocks, and the tail over the back of the root."""
    ops = []
    for s in (-1, 1):
        t = U(FET[s])
        for a in np.linspace(-1.3, 1.3, 6):  # feathers lying down over the pastern
            d = A(math.sin(a), math.cos(a), 0)
            ops.append(("add", lock(t + d * 0.32 + (0, 0, 0.55), d * 0.35 + (0, 0, -0.9), 2.0, 0.42, (math.cos(a), -math.sin(a), 0), d * 0.25 + (0, 0, -1)), 0.1))
    r = U(PEL + (0, 1.4, -0.4))
    dock = [r, r + (-0.4, 1.4, 0.3), r + (-0.8, 2.3, -0.8)]
    ops.append(("add", cord(dock, [0.55, 0.5, 0.45]), 0.2))
    for i in range(9):
        j = rng.uniform(-1, 1, 3)
        x = (i - 4) / 4
        ops.append(("add", lock(dock[1] + (dock[2] - dock[1]) * (i % 3) / 2, (0.35 * x - 0.1, 0.8, -0.1), 7.2 + 0.7 * j[0], 0.72, (1, 0.2 * j[1], 0), (0.28 * x - 0.12, 0.35, -1.35), wob=0.05), 0.08))
    return ops


def cloth_ops(U):
    """Bahag: twisted belt and a long woven flap falling over the root."""
    o = OpList()
    c = U(PEL + (0, 0, 1.25))
    ring = [c + (1.95 * math.cos(a), 1.32 * math.sin(a), 0.12 * math.sin(2 * a) - 0.25 * math.sin(a)) for a in np.linspace(0, 2 * math.pi, 19)]
    o.add(cord(ring, [0.36] * 19), 0.05)
    o.add(Ellipsoid(c + (0, -1.6, 0.1), (0.6, 0.45, 0.45)), 0.1)
    t = config.fdm_pick(0.34, 0.55)
    line = curve([c + (0, -1.5, 0), c + (0.05, -2.15, -1.7), c + (0.1, -2.7, -3.2), c + (0.0, -2.75, -5.2), c + (0.15, -3.0, -6.8)], 12)
    fl = Loft([(*q, t, 1.0 + 0.045 * i, 1.0 + 0.045 * i) for i, q in enumerate(line)], (1, 0, 0), n=16, blade=True)
    x0, z0 = c[0], c[2]
    amp = config.fdm_pick(0.09, 0.0)

    def weave(X, Y, Z):
        z, x = (z0 - Z), X - x0
        band = (np.abs((z % 2.3) - 1.15) < 0.62)
        zig = np.abs(((x + 4.0) % 1.0) - 0.5) * 1.1 + ((z % 2.3) - 1.15)
        rel = np.where(band, np.cos(zig * 2 * math.pi / 0.8), 0.4 * np.cos(z * 2 * math.pi / 0.52))
        return amp * rel * np.clip((1.0 - np.abs(x)) / 0.2, 0, 1)  # plain selvedge
    o.add(Displace(fl, weave, 0.1), 0.04)
    e = line[-1]
    for i in range(config.fdm_pick(5, 3)):  # fringe
        x = (i / (config.fdm_pick(5, 3) - 1) - 0.5) * 2.4
        o.add(cord([e + (x, 0, 0.1), e + (x * 1.05, -0.1, -0.95)], [0.32, 0.3]), 0.03)
    # amulet
    n = U(NECK)
    pts = [n + (-1.15, 0.2, 0.0), n + (-0.85, -1.15, -1.1), n + (0, -1.75, -2.2), n + (0.85, -1.15, -1.1), n + (1.15, 0.2, 0.0)]
    o.add(cord(curve(pts, 11), [0.25] * 11), 0.05)
    q = n + (0, -1.95, -2.6)
    o.add(Ellipsoid(q, (0.72, 0.36, 0.72)), 0.05)
    o.sub(Torus(q + (0, -0.36, 0), A(0, 1, 0), 0.42, 0.1), 0.03) if not config.FDM else None
    return o.ops


# ------------------------------------------------------------------ tree and ground
def tree_ops(U, rng):
    fp = config.fdm_pick
    ops = []
    bark = Noise3(1.3, 11)
    fine = Noise3(0.5, 12)
    skin = lambda X, Y, Z: 0.12 * bark(X, Y, 0.35 * Z) + 0.12 * fine(X, Y, 0.16 * Z)  # noqa: E731
    add = lambda p, k=0.12: ops.append(("add", Displace(p, skin, 0.2), k))  # noqa: E731
    add(Loft([(*U(TREE + (0, 0, z)), r, r, r) for z, r in ((-0.5, 3.0), (4, 2.3), (10, 1.9), (16, 1.8), (23.0, 1.9))], None, n=14), 0)
    # plaited roots: two families winding opposite ways, fusing where they cross
    for fam, n, w in ((1, 6, 1.5), (-1, 5, 1.9)):
        for i in range(n):
            a0 = 2 * math.pi * i / n + (0.4 if fam < 0 else 0)
            j = rng.uniform(-1, 1, 5)
            top = 23.5
            rows = []
            for u in np.linspace(0, 1, 9):
                a = a0 + fam * w * u + 0.22 * math.sin(5 * u + 3 * j[1])
                r = 2.05 + 1.3 * (1 - u) ** 3 + 0.15 * j[2]
                rad = (0.85 if fam > 0 else 0.62) * (1 - 0.35 * u) * (1 + 0.15 * j[3])
                rad = max(rad, fp(0.4, 0.6))
                rows.append((*U(TREE + (r * math.cos(a), r * math.sin(a), -0.3 + top * u)), rad, rad, rad))
            add(Loft(rows, None, n=26, cap=0.9), 0.15)
    # snapped off above: a slanting break with splinters standing round it
    c = U(TREE + (0, 0, 19.2))
    jag = Noise3(1.25, 13)

    def snap(X, Y, Z):
        x, y = X - c[0], Y - c[1]
        return (c[2] + 0.45 * x + 0.35 * y + 1.7 * jag(X, Y, 0.0 * Z) + 0.35 * np.hypot(x, y) - Z) * 0.5
    ops.append(("sub", Func(snap, c - (4, 4, 5), c + (4, 4, 6)), 0.1))
    # the seat: a buttress root arching out to the rim on its right
    seat = [(*U(q), r, r * 1.05, r * 1.25) for q, r in ((TREE + (-0.5, -0.5, 7.0), 1.5), (A(2.4, 4.2, 7.0), 1.5), (A(-0.8, 2.6, 6.2), 1.45), (A(-4.6, 2.2, 5.0), 1.3), (A(-7.8, 2.6, 2.7), 1.2), (A(-10.0, 3.2, 0.2), 1.1))]
    add(Loft(seat, (0, 0, 1), n=18), 0.5)
    twist = lambda ph, r: [np.asarray(q[:3]) + q[3] * 0.95 * A(0, math.cos(ph + 1.1 * i), math.sin(ph + 1.1 * i)) for i, q in enumerate(seat)]  # noqa: E731
    for ph in (0.3, 2.4, 4.5):
        add(cord(twist(ph, 0.5), [0.6, 0.55, 0.5, 0.5, 0.45, 0.4]), 0.15)
    # props dropping from the seat to the ground
    for x, y, z, dx in ((-0.4, 3.3, 5.6, 0.5), (-3.2, 2.9, 5.0, -0.5), (1.9, 3.6, 6.0, 0.3)):
        add(cord([U(A(x, y, z)), U(A(x + dx, y + 0.2, z * 0.5)), U(A(x + dx * 0.4, y - 0.3, -0.3))], [0.6, 0.52, 0.75]), 0.25)
    # ground roots
    for pts, r in (((TREE + (0, -2.5, 0.6), A(5.2, 1.0, 0.8), A(3.4, -2.5, 0.35), A(4.8, -6.0, 0.35), A(7.0, -8.8, -0.2)), 0.95), ((TREE + (2, -1.5, 0.6), A(8.8, 1.5, 0.6), A(9.4, -2.0, 0.2), A(10.6, -4.5, -0.3)), 0.8),
                   ((A(2.6, 4.0, 0.5), A(-1.0, 0.6, 0.5), A(-3.4, -2.8, 0.2), A(-6.6, -4.8, 0.1), A(-9.8, -6.0, -0.3)), 0.8), ((TREE + (-2, 1, 0.8), A(0.0, 7.6, 0.6), A(-3.2, 7.8, 0.3), A(-6.0, 9.2, -0.3)), 0.8),
                   ((A(-1.0, 0.6, 0.3), A(-1.6, -2.4, 0.2), A(-0.4, -4.8, -0.3)), 0.6)):
        m = curve([U(p) for p in pts], 9)
        add(cord(m, r * np.linspace(1.0, 0.55, 9)), 0.3)
    add(Ellipsoid(U(A(4.7, -5.75, 0.1)), (1.7, 1.7, 0.95)), 0.4)  # burl under the left hoof
    # leafy twigs sprouting from the bark
    for q, d, n in ((TREE + (0.3, -2.0, 16.6), A(0.35, -0.8, 0.5), 5), (TREE + (2.0, -1.4, 11.5), A(0.75, -0.75, 0.5), 5), (TREE + (0.4, 2.2, 14.0), A(-0.5, 0.75, 0.6), 5)):
        d = _n(d)
        side = _n(np.cross(d, (0, 0, 1)))
        nrm = np.cross(side, d)
        tw = curve([U(q) - d * 0.6, U(q) + d * 1.0 + (0, 0, 0.2), U(q) + d * 2.3 + (0, 0, 0.1)], n)
        ops.append(("add", cord(tw, [0.42] * (n - 1) + [0.34]), 0.1))
        for i in range(1, n):
            sg = 1 if i % 2 else -1
            e = _n(d * 0.65 + side * sg - nrm * 0.25) if i < n - 1 else _n(d - nrm * 0.4)
            leaf(ops, tw[i] + e * 0.95, e, nrm, 1.05)
    return ops


def leaf(ops, c, along, nrm, L=1.0):
    """Pointed oval leaf with a midrib."""
    along = _n(along)
    nrm = _n(np.asarray(nrm, float) - (np.asarray(nrm, float) @ along) * along)
    M = np.stack([np.cross(along, nrm), along, nrm], 1)
    ops.append(("add", Ellipsoid(c, (0.62 * L, 1.15 * L, config.fdm_pick(0.44, 0.62)), M), 0.05))
    if not config.FDM:
        ops.append(("sub", Cone(c - along * 0.9 * L + nrm * 0.5, c + along * 0.9 * L + nrm * 0.47, 0.13), 0.05))


def salakot_ops(U):
    """Wide woven hat with a finial, lying tipped against the root."""
    p = U(A(-0.6, -8.2, 1.15))
    u, v, w = frame(_n(A(0.12, -0.62, 0.8)))

    def f(X, Y, Z):
        d = X - p[0], Y - p[1], Z - p[2]
        a, b, h = (k[0] * d[0] + k[1] * d[1] + k[2] * d[2] for k in (u, v, w))
        r = np.hypot(a, b)
        th = np.arctan2(b, a)
        rel = 0.08 * np.cos(r * 2 * math.pi / 0.72) * np.cos(th * 9) * np.clip(r - 0.5, 0, 1) if not config.FDM else 0.0
        return smax((h - 1.55 * (1 - (r / 3.0) ** 1.25)) * 0.72 - rel * 0.8, smax(r - 2.95, -h - 0.35, 0.15), 0.18)
    ops = [("add", Func(f, p - 3.2, p + 3.2), 0.03), ("add", Torus(p - w * 0.05, w, 2.85, 0.3), 0.05)]
    ops.append(("add", Sphere(p + w * 1.75, 0.5), 0.1))
    ops.append(("add", Cone(p + w * 1.7, p + w * 2.5, 0.36, config.fdm_pick(0.3, 0.5)), 0.05))
    ops.append(("add", Ellipsoid(p - (0, 0, 0.9), (2.2, 2.0, 0.9)), 0.1))  # earth under it
    return ops


def cigar_ops(c, d):
    r = config.fdm_pick(0.42, 0.6)
    d = _n(d)
    a, b = c - d * 1.3, c + d * 2.3
    o = OpList()
    o.add(Cone(a, b, r * 0.9, r), 0.03)
    o.add(Torus(c - d * 0.6, d, r * 0.95, 0.13), 0.03) if not config.FDM else None
    o.add(Sphere(b + d * 0.1, r * 1.12), 0.04)
    return o.ops


def put(f, ops):
    """Field.apply_ops with windows wide enough for the final growth, which would otherwise cut round tips off flat."""
    for (op, p, k), r in zip(ops, f.blend_reach(ops)):
        f.apply(p, op, k, reach=max(r, 0.2))


def build(seed=1521):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    rng = np.random.default_rng(seed)
    U = lambda q: np.asarray(q, float) + A(0, 0, H)  # noqa: E731
    f = Field((-R, -R, H - 0.7), (R, R, H + 30.5), config.vox(0.08))
    put(f, tree_ops(U, rng) + salakot_ops(U))
    gops = []
    for _ in range(16):  # fallen leaves
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(5.0, 10.6)
        t = rng.uniform(0, 2 * math.pi)
        leaf(gops, A(math.cos(a) * r, math.sin(a) * r, H + 0.12), (math.cos(t), math.sin(t), rng.uniform(-0.1, 0.25)), (0, 0, 1), 0.9)
    put(f, gops)
    # the figure on its own, so that it does not melt into the tree
    w = Field(f.lo, f.lo + f.h * (f.n - 1), f.h)
    put(w, torso_ops(U))
    hide, streak = Noise3(0.8, seed), Noise3(0.33, seed + 1)
    X, Y, Z = w.grid()
    b = np.abs(w.d) < 0.4
    Xb, Yb, Zb = (np.broadcast_to(q, w.d.shape)[b] for q in (X, Y, Z))
    w.d[b] += (0.05 * hide(Xb, Yb, Zb) + 0.045 * streak(Xb, Yb, 0.3 * Zb)).astype(np.float32)
    L = Local(U(POLL), rot_matrix(0, 0, -34) @ rot_matrix(10, 0, 0) @ rot_matrix(0, -7, 0), 1.0)
    put(w, mane_ops(U, L, rng) + fur_ops(U, rng))
    h = Field(f.lo, f.lo + f.h * (f.n - 1), f.h)
    put(h, head_ops(L))
    w.d = np.minimum(w.d, h.d)
    del h
    put(w, cloth_ops(U))
    wr = {s: U(WRI[s]) for s in (-1, 1)}
    put(w, hand_ops(wr[-1], (0.6, -0.62, -0.15), (0.0, -0.2, -1.0), 1, (30, 62, 68, 72)))
    dl, bl = _n((-0.1, -0.1, 1.0)), _n((0.45, -0.85, 0.0))
    put(w, hand_ops(wr[1], dl, bl, -1, (6, 10, 42, 50)))
    q = -_n(np.cross(dl, bl))
    put(w, cigar_ops(wr[1] + dl * 3.0 - bl * 0.15 - q * 0.65, bl + dl * 0.25))
    # grow everything a little: hair tips, fingers and bark splinters end just under the smallest printable size
    f.d = np.minimum(f.d - config.fdm_pick(0.03, 0.09), w.d - config.fdm_pick(0.035, 0.15)).astype(np.float32)
    del w
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.broadcast_to(np.sqrt(X ** 2 + Y ** 2) - (R - 0.15), f.d.shape)).astype(np.float32)
    f.fill_voids()
    HEAD_TOP = float(L.p((0, 0.0, 3.3))[2] - H)
    m = f.to_manifold()
    if config.QUALITY == "print":
        m = m.simplify(0.013)
    base, _ = textured_base(D, "earth", seed=seed)
    out = no_specks(base + m, n=400)
    parts = out.decompose()
    if len(parts) > 1:
        print("pieces", sorted((round(p.volume(), 2), [round(v, 1) for v in p.bounding_box()]) for p in parts)[:-1])
    return max(parts, key=lambda q: q.volume()) if len(parts) > 1 else out


def measure_height(m):
    """Tips of the ears above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/tikbalang.py",
#  "items": [
#   {"id": "detail:tikbalang", "name": "Tikbalang", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/tikbalang.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["forest", "jungle"],
#     "features": ["balete tree", "hooves", "horse head", "long limbs", "mane spines", "salakot"],
#     "gear": ["amulet", "cigar"],
#     "origin": ["philippine"],
#     "pose": ["perched on a root with its knees at its shoulders, beckoning"],
#     "race": ["tikbalang"],
#     "role": ["trickster"],
#     "weapons": ["claws", "hooves"]}}
#  ]}
# ///
