"""Innkeeper (#34), Medium, 25 mm base: a jovial, portly innkeeper standing on his tavern's flagstones,
leaning back a little behind a big belly, raising a foaming tankard in his right hand in a toast, his
left fist planted on his hip, a towel thrown over his left shoulder.

Head: bald crown with a horseshoe fringe of short hair round the back and sides; a broad, laughing face
(the forehead runs smoothly into a soft brow, so the brow no longer reads as goggles; raised, bushy
eyebrows; apple cheeks pushed up into crow's feet; a bulbous nose; an open, laughing mouth with the upper
teeth showing); a bushy moustache whose ends sweep up, and a full, bushy beard of strand clumps down to
the collarbones; fleshy ears. Body: a shirt with an open neck and lacing, its sleeves rolled up above the
elbows (two thick rolls) over thick forearms with hair streaking along them; a waistcoat over the shirt
(its edges stand proud of the shirt, an open V at the neck, four domed buttons straining across the
belly with pull creases fanning between them, front points at the hem); a long waist apron tied under
the belly, hanging straight off the belly to below the knee (soft vertical folds, a rolled hem, a pocket
with a wooden spoon in it), its ties running round the waist to a bow with two hanging tails at the
back; a ring of keys on the right hip. Breeches with folds at the knee, low boots. Tankard: wooden
staves (grooves between them), three iron hoops, a foot ring, a handle through his fist, a head of
foam overflowing the rim with a drip running down the side. Towel: a cloth strip over the shoulder,
woven stripes and a rolled hem at each end, a fold along it. Flagstone base.

Realism pass: the naturalistic head of the bandit kit (open eyes under lids, temples, cheekbones, a
defined jaw, ears) in place of the cartoon face, keeping a fleshy nose tip, apple cheeks, crow's feet,
forehead creases and finer, lifted brows; a smile with the lower lip showing under the moustache instead
of the open mouth with teeth. The beard is a rounded, trimmed mass with eleven combed locks of uneven
width and length curving in to the chin (the pitted noise texture and the loose clumps are gone); the
moustache is smooth with curled-up ends. The horseshoe fringe is grown out of the scalp as a thin layer
that feathers out at its upper edge, at the nape and round the ears, with combed strand grooves, instead
of a ring of strand clumps that read as a roll. The apron drapes: small pleats gathered at the ties open
into a few deep, slanting folds toward a hem that rises over each fold (the straight grooves are gone).
The towel is a soft, cupped cloth with ripples along it, its ends lifting off the body, a rolled hem and
woven stripes at each end. The tankard's foam is a low cap rolling over the rim in an uneven lip, a few
merged bubbles on top and two runs spilling down the side (instead of a heap of spheres). The lacing
eyelets at the neck give way to two small placket buttons; the pitting groove in the rolled sleeves is
gone. Base: a small ale keg on its side (bulging staves, four hoops, a bung, a wooden tap in the head)
and a dropped cork. FDM leaves off the crow's feet and forehead creases, the hair grooves, the stave joints, the
placket buttons and the keg's chime (a flat head), and thickens the apron (1.3 mm), the foam runs and
the bung.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Sphere
from detailed.biped import grad, lerp, tube
from detailed.canine import _basis, _n
from detailed.folk import Torus, cloth_noise
from detailed.goblin_boss import Disc
from detailed.bandit_kit import head_ops as natural_head_ops
from detailed.human import (add_strap, arm_ops, boot_ops, fist_ops, leg_ops, sleeve_folds, solve_pose,
                            surface_ring, torso_ops)
from detailed.tailor import band_panel, groove_line, shell_panel, streak_texture, surface_path

META = {"name": "Innkeeper", "diam": 25.0, "size": "M", "height": 31.0, "color": (150, 132, 112)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "innkeeper",
        "weapons": [], "gear": ["tankard", "towel", "keys", "apron", "wooden spoon", "keg", "cork"], "armor": "none",
        "features": ["bald", "moustache", "beard", "boots", "plump"], "pose": "toasting"}
INFO = {}
CROWN = 31.0


def pose(H):
    s = 1.02
    g = H - 0.15
    za = g + 1.35 * s
    p = {"scale": s, "pelvis": (0.0, 0.6, 0.0), "pelvis_rot": (-3, 0, -3), "chest_rot": (-9, 0, 6),
         "head_rot": (-8, 5, -6),
         "ankle": {1: (2.35, 0.2, za), -1: (-2.3, 0.6, za)},
         "toe": {1: (0.45, -1.0, 0), -1: (-0.4, -1.0, 0)},
         "knee_pole": {1: (0.35, -1.0, 0.0), -1: (-0.35, -1.0, 0.0)},
         "hand": {1: (4.8, 0.6, H + 14.0), -1: (-2.7, -6.4, H + 19.6)},
         "elbow_pole": {1: (1.0, 0.8, 0.0), -1: (-1.0, 0.1, -0.8)}}
    J0 = solve_pose(p)
    p["pelvis"] = (0.0, 0.6, H + CROWN - (J0["crown"][2] - J0["pelvis"][2]))
    J0 = solve_pose(p)
    pel = J0["pelvis"]
    p["hand"][1] = tuple(pel + J0["Rp"] @ np.array([4.55, 0.55, 1.35]) * s)  # fist on the hip
    return p, g


# ------------------------------------------------------------------ head
def face_ops(J, P):
    """Jovial features on the naturalistic head: a fleshy nose, apple cheeks, soft bushy brows, crow's
    feet, plump earlobes. Returns (ops, det)."""
    s, R = J["hs"], J["Rh"]
    rf = config.r_feature
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * s, R)
    ops = [("add", Sphere(P((0, -2.6, -0.78)), 0.36 * s), 0.14),  # fleshy nose tip
           ("add", E((0, -1.25, -1.55), (1.45, 1.05, 0.9)), 0.5)]  # well-fed jowls (under the beard)
    det = []
    for sx in (-1, 1):
        ops.append(("add", Sphere(P((sx * 0.36, -2.44, -0.86)), 0.22 * s), 0.1))  # rounded nostril wings
        ops.append(("add", Sphere(P((sx * 0.98, -1.78, -0.72)), 0.48 * s), 0.4))  # apple cheeks
        for j in range(3):  # bushy brows, arched and lifted at the inner ends (good humour)
            x0 = 0.28 + 0.27 * j
            b0 = P((sx * x0, -2.08 + 0.08 * j, 0.66 + 0.06 * math.sin(j * 0.9)))
            b1 = P((sx * (x0 + 0.36), -2.03 + 0.09 * j, 0.71 + 0.07 * math.sin(j * 0.9 + 0.7)))
            det.append(("add", Cone(b0, b1, rf(0.1 * s), rf(0.08 * s)), 0.04))
        if not config.FDM:
            for a in (-30, -5, 22):  # crow's feet (laughter lines)
                d = np.array([sx * math.cos(math.radians(a)), 0.35, math.sin(math.radians(a))])
                p0 = np.array([sx * 1.02, -1.92, -0.02])
                det.append(("sub", Cone(P(p0), P(p0 + d * 0.5), 0.045 * s), 0.025))
            for z in (1.05, 1.32):  # forehead creases running up into the bald crown
                pts = [P((x, -2.0 + 0.16 * x * x - 0.12 * (z - 1.0), z)) for x in np.linspace(-0.85, 0.85, 7)]
                det += [("sub", Cone(a_, b_, 0.045 * s), 0.025) for a_, b_ in zip(pts[:-1], pts[1:])]
        det.append(("add", E((sx * 1.9, 0.12, -0.72), (0.24, 0.3, 0.26)), 0.1))  # plump earlobes
    return ops, det


def beard_ops(J, P):
    """Full, rounded beard mass (trimmed to the collarbones), smiling mouth, a moustache combed out to
    the sides with curled-up ends. Returns (mass ops, mouth ops, moustache ops)."""
    s, R = J["hs"], J["Rh"]
    rf = config.r_feature
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * s, R)
    mass = [("add", E((0, -1.6, -2.15), (1.5, 0.95, 1.05)), 0.5),
            ("add", E((0, -1.25, -2.75), (1.7, 1.05, 1.05)), 0.5),
            ("add", E((0, -1.35, -3.3), (1.3, 0.85, 0.75)), 0.45)]
    for sx in (-1, 1):
        mass.append(("add", E((sx * 1.32, -0.95, -1.6), (0.5, 0.85, 1.0)), 0.35))  # over the jaw to the ears
        mass.append(("add", E((sx * 1.62, -0.2, -1.0), (0.34, 0.6, 0.7)), 0.25))  # sideburns
    # the lower lip shows in a gap of the beard below the moustache; the mouth smiles at the corners
    mouth = [("sub", E((0, -2.38, -1.66), (0.5, 0.36, 0.13)), 0.06),
             ("add", E((0, -2.26, -1.72), (0.38, 0.16, 0.12)), 0.05)]  # lower lip
    for sx in (-1, 1):
        mouth.append(("sub", Cone(P((sx * 0.3, -2.36, -1.62)), P((sx * 0.62, -2.22, -1.48)), 0.06 * s), 0.03))  # lifted corners
    mous = []
    for sx in (-1, 1):
        pts = [P((sx * 0.06, -2.55, -1.2)), P((sx * 0.55, -2.46, -1.38)), P((sx * 1.05, -2.2, -1.42)),
               P((sx * 1.38, -1.92, -1.22)), P((sx * 1.46, -1.78, -0.92))]
        rr = [0.3 * s, 0.29 * s, 0.24 * s, rf(0.17 * s), rf(0.13 * s)]
        for i in range(len(pts) - 1):
            mous.append(("add", Cone(pts[i], pts[i + 1], rr[i], rr[i + 1]), 0.1))
    return mass, mouth, mous


def fringe(f, J, P, rng):
    """Horseshoe fringe: close-cropped hair round the back and sides of the bald head, grown out of the
    scalp as a thin layer that feathers out to nothing at its upper edge and at the nape (so it reads as
    hair growing from the scalp, not a roll laid on it), clear of the ears; combed strand grooves run
    down and back across it (resin)."""
    s, R, C = J["hs"], J["Rh"], J["head"]
    th = config.fdm_pick(0.26, 0.4)

    def local(X, Y, Z):
        return np.stack([X - C[0], Y - C[1], Z - C[2]], -1) @ R / s

    def edge(a):  # upper edge: above the ears at the back, dipping toward the ears at the sides
        return 0.55 + 0.3 * np.cos(a)

    def region(X, Y, Z):
        Q = local(*np.broadcast_arrays(X, Y, Z))
        a = np.arctan2(Q[..., 0], Q[..., 1] - 0.2)
        d = np.maximum.reduce([Q[..., 2] - edge(a), -1.6 - Q[..., 2], -0.15 - Q[..., 1]])
        for sx in (-1, 1):  # keep the ears clear
            e = np.sqrt((((Q - np.array([sx * 1.85, 0.32, -0.4])) / np.array([0.6, 0.75, 1.05])) ** 2).sum(-1))
            d = np.maximum(d, (1.0 - e) * 0.6)
        return d * s

    def taper(X, Y, Z):
        Q = local(*np.broadcast_arrays(X, Y, Z))
        a = np.arctan2(Q[..., 0], Q[..., 1] - 0.2)
        top = np.clip((edge(a) - Q[..., 2]) / 0.7, 0.0, 1.0) ** 0.8
        bot = np.clip((Q[..., 2] + 1.6) / 0.6, 0.0, 1.0)
        fr = np.clip((Q[..., 1] + 0.15) / 0.5, 0.0, 1.0)
        for sx in (-1, 1):  # thinning out round the ears instead of stopping at a wall
            e = np.sqrt((((Q - np.array([sx * 1.85, 0.32, -0.4])) / np.array([0.6, 0.75, 1.05])) ** 2).sum(-1))
            fr = fr * np.clip((e - 1.0) / 0.45, 0.0, 1.0)
        return top * bot * fr

    shell_panel(f, th, region, C - 3.0 * s, C + 3.0 * s, k=0.08, taper=taper)
    if config.FDM:
        return
    for a in np.linspace(-1.75, 1.75, 30) + rng.normal(0, 0.02, 30):  # combed strand grooves
        u = np.array([math.sin(a), math.cos(a), 0.0])
        z0 = 0.55 + 0.3 * math.cos(a) - 0.4
        o = P(np.array([0, 0.2, z0]))
        q0 = f.surface_point(o, R @ u, t_max=4.0 * s)
        q1 = f.surface_point(P(np.array([0, 0.2, z0 - 0.55])), R @ _n(u - np.array([math.sin(a), 0, 0]) * 0.1), t_max=4.0 * s)
        if q0 is None or q1 is None:
            continue
        Qs = [(R.T @ (q - C)) / s for q in (q0, q1)]
        if any(abs(abs(qq[0]) - 1.85) < 0.6 and qq[1] < 1.0 and qq[2] < 0.5 for qq in Qs):
            continue  # not across the ears
        f.sub(Cone(q0 - grad(f, q0) * 0.02, q1 - grad(f, q1) * 0.02, 0.05), k=0.02)


# ------------------------------------------------------------------ tankard
def tankard(f, hand, ax, back, seed):
    """Wooden tankard held by its handle in a fist at `hand` (handle along ax, the back of the hand toward
    `back`). Returns the tankard's top centre."""
    rf = config.r_feature
    ax = _n(ax)
    bk = _n(np.asarray(back, float) - ax * (np.asarray(back, float) @ ax))
    rm, hm = 1.2, 3.0  # radius, height
    c = hand - bk * (rm + 1.05)  # tankard axis: the body sits on the palm side of the handle
    bot, top = c - ax * hm * 0.5, c + ax * hm * 0.5
    f.add(Cone(bot, top, rm * 1.06, rm * 0.96), k=0.05)  # body, tapering a little upward
    f.add(Torus(bot + ax * 0.12, ax, rm * 1.07, rf(0.22)), k=0.04)  # foot ring
    for t in (0.12, 0.5, 0.86):  # iron hoops
        rr = rm * (1.06 - 0.1 * t) + 0.04
        z = bot + ax * hm * t
        f.add(Cone(z - ax * 0.17, z + ax * 0.17, rr, rr), k=0.03)
        f.add(Torus(z, ax, rr, rf(0.13)), k=0.03)
    if not config.FDM:  # stave joints between the hoops
        M = _basis(ax, bk)
        for a in np.linspace(0, 2 * math.pi, 11, endpoint=False):
            d = M[:, 0] * math.cos(a) + M[:, 1] * math.sin(a)
            for t0, t1 in ((0.2, 0.42), (0.58, 0.78)):
                p0 = bot + ax * hm * t0 + d * (rm * (1.06 - 0.1 * t0) + 0.02)
                p1 = bot + ax * hm * t1 + d * (rm * (1.06 - 0.1 * t1) + 0.02)
                f.sub(Cone(p0, p1, 0.06), k=0.03)
    # handle: a C from the upper hoop round through the fist to the lower hoop
    hp = [bot + ax * hm * 0.82 + bk * rm * 0.9, hand + ax * 1.05 + bk * 0.05, hand, hand - ax * 1.05 + bk * 0.05,
          bot + ax * hm * 0.2 + bk * rm * 0.95]
    tube(f, hp, config.r_haft(0.36), k=0.08)
    # rim, then the head of foam: a low, softly domed cap standing a little proud of the rim, rolling over
    # it in an uneven lip, two runs spilling down the side; a few small bubbles on top
    M = _basis(ax, bk)
    rng = np.random.default_rng(seed)
    f.add(Torus(top, ax, rm * 0.93, rf(0.15)), k=0.03)
    f.add(Ellipsoid(top + ax * 0.28, (rm * 0.92, rm * 0.92, 0.62), M), k=0.12)  # cap
    ph = rng.uniform(0, 2 * math.pi, 2)
    for a in np.linspace(0, 2 * math.pi, 14, endpoint=False):  # the lip rolling over the rim
        d = M[:, 0] * math.cos(a) + M[:, 1] * math.sin(a)
        w = 0.5 + 0.5 * math.sin(2 * a + ph[0]) * math.sin(3 * a + ph[1])
        f.add(Sphere(top + d * (rm * 0.98 + 0.06 * w) + ax * (0.1 + 0.08 * w), 0.3 + 0.08 * w), k=0.2)
    for (x, y, z, r) in ((0.35, -0.3, 0.72, 0.36), (-0.4, 0.2, 0.68, 0.32), (0.05, 0.45, 0.78, 0.28)):
        f.add(Sphere(top + M[:, 0] * x + M[:, 1] * y + ax * z, r), k=0.18)  # bubbles, merged into the cap
    for ang, ln in ((math.pi, 1.3), (math.pi * 0.72, 0.7)):  # runs of foam down the outside
        dd = M[:, 0] * math.cos(ang) + M[:, 1] * math.sin(ang)
        d0 = top + dd * rm * 1.0 + ax * 0.05
        pts = [d0, d0 - ax * ln * 0.5 + dd * 0.1, d0 - ax * ln + dd * 0.06]
        tube(f, pts, [config.fdm_pick(0.32, 0.6), config.fdm_pick(0.26, 0.55), config.fdm_pick(0.24, 0.55)], k=0.1)
        f.add(Sphere(pts[-1] - ax * 0.05, rf(0.3)), k=0.06)  # the gathered drop at the end
    return top


def towel(f, tpts, tw, tt, seed):
    """A soft cloth strip laid along the surface points tpts (front end first): a cupped cross-section
    with ripples along it, the hanging ends lifting a little off the body, a rolled hem and two woven
    stripes at each end."""
    rf = config.r_feature
    P0 = [np.asarray(q, float) for q in tpts]
    m = len(P0)
    N = [grad(f, q) for q in P0]
    C = []
    for i, (q, nq) in enumerate(zip(P0, N)):
        lift = 0.14 * max(0.0, 1.0 - min(i, m - 1 - i) / 2.0)  # the last two points at each end hang free
        C.append(q + nq * (0.5 * tt + 0.12 + lift))
    C = np.array(C)
    segs = []
    arc = 0.0
    for i in range(m - 1):
        a, b = C[i], C[i + 1]
        tg = _n(b - a)
        nq = _n(N[i] + N[i + 1])
        nq = _n(nq - tg * (nq @ tg))
        wd = np.cross(tg, nq)
        segs.append((a, b - a, float((b - a) @ (b - a)), wd, nq, arc))
        arc += float(np.linalg.norm(b - a))
    d_first, d_last = _n(C[0] - C[1]), _n(C[-1] - C[-2])
    hw = 0.5 * tw

    def sdf(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        d = np.full(X.shape, 1e3)
        for a, ab, l2, wd, nq, ph in segs:
            tg_ = ab / math.sqrt(l2)
            t = np.clip(((X - a[0]) * ab[0] + (Y - a[1]) * ab[1] + (Z - a[2]) * ab[2]) / l2, 0.0, 1.0)
            px, py, pz = X - a[0] - ab[0] * t, Y - a[1] - ab[1] * t, Z - a[2] - ab[2] * t
            u = px * wd[0] + py * wd[1] + pz * wd[2]
            v = px * nq[0] + py * nq[1] + pz * nq[2]
            al = np.abs(px * tg_[0] + py * tg_[1] + pz * tg_[2])  # beyond the segment's ends
            uc = np.clip(u / hw, -1.2, 1.2)
            sl = ph + t * math.sqrt(l2)  # arc length along the towel
            v = v + 0.22 * uc * uc - 0.1 * np.sin(3.6 * u + 0.8 * sl)  # cupped, rippled cloth
            rr = 0.4 * tt
            q0 = np.abs(u) - hw + rr
            q1 = (np.abs(v) - 0.5 * tt) / 1.12 + rr
            dd = np.sqrt(np.maximum(q0, 0) ** 2 + np.maximum(q1, 0) ** 2 + al ** 2) + np.minimum(np.maximum(q0, q1), 0) - rr
            d = np.minimum(d, dd)
        for p, dn in ((C[0], d_first), (C[-1], d_last)):  # square-cut ends
            d = np.maximum(d, (X - p[0]) * dn[0] + (Y - p[1]) * dn[1] + (Z - p[2]) * dn[2])
        return d

    lo, hi = C.min(0) - tw - 1.0, C.max(0) + tw + 1.0
    f.add(Func(sdf, lo, hi), k=0.1)
    for (e, prev), (_, ab_, _, wd, nq, ph), sl in (((C[0], C[1]), segs[0], 0.0), ((C[-1], C[-2]), segs[-1], arc)):
        dl = _n(e - prev)
        hem = []
        for u in np.linspace(-hw * 0.96, hw * 0.96, 7):  # rolled hem following the cupped edge
            uc = u / hw
            hem.append(e - dl * 0.2 + wd * u + nq * (-0.22 * uc * uc + 0.1 * math.sin(3.6 * u + 0.8 * sl)))
        tube(f, hem, rf(config.fdm_pick(0.3, 0.55)), k=0.05)
        for off in (0.6, 0.9):  # woven stripes
            st = [q - dl * off + nq * (0.5 * tt - 0.02) for q in hem]
            tube(f, st, config.fdm_pick(rf(0.11), 0.5), k=0.03)


class Barrel(Func):
    """Barrel along axis d (unit) centred at c: length L, end radius r0, bulging to r1 at the middle."""

    def __init__(self, c, d, L, r0, r1):
        self.c, self.d, self.L, self.r0, self.r1 = np.asarray(c, float), _n(d), float(L), float(r0), float(r1)
        e = max(L / 2, r1) + 0.6
        super().__init__(self._d, self.c - e, self.c + e)

    def _d(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        px, py, pz = X - self.c[0], Y - self.c[1], Z - self.c[2]
        a = px * self.d[0] + py * self.d[1] + pz * self.d[2]
        rr = np.sqrt(np.maximum(px * px + py * py + pz * pz - a * a, 0.0))
        u = np.clip(2.0 * a / self.L, -1.0, 1.0)
        q0 = (rr - (self.r0 + (self.r1 - self.r0) * (1.0 - u * u))) * 0.95
        q1 = np.abs(a) - self.L / 2
        rnd = 0.12
        q0, q1 = q0 + rnd, q1 + rnd
        return np.sqrt(np.maximum(q0, 0) ** 2 + np.maximum(q1, 0) ** 2) + np.minimum(np.maximum(q0, q1), 0) - rnd


def base_props(f, H, seed):
    """A small ale keg lying on its side (staves, four hoops, a bung, a wooden tap in one head) and a
    cork dropped on the flagstones."""
    rf = config.r_feature
    up = np.array([0, 0, 1.0])
    d = _n(np.array([math.cos(math.radians(62)), math.sin(math.radians(62)), 0.0]))
    L, r0, r1 = 4.0, 1.35, 1.6
    c = np.array([-6.9, 4.6, H + r0 - 0.15])
    f.add(Barrel(c, d, L, r0, r1), k=0.15)
    for t in (-0.43, -0.25, 0.25, 0.43):  # iron hoops
        u = 2 * t
        r = r0 + (r1 - r0) * (1 - u * u)
        f.add(Torus(c + d * L * t, d, r + 0.02, config.fdm_pick(0.17, 0.45)), k=0.04)
    for sg in (-1, 1):  # chime: the stave ends standing proud of the recessed head
        e = c + d * sg * (L / 2 - 0.05)
        if not config.FDM:  # (the thin rim of the chime is left off for FDM: a flat head)
            f.add(Torus(e, d, r0 - 0.12, 0.2), k=0.04)
            f.sub(Cone(e - d * sg * 0.35, e + d * sg * 0.3, r0 - 0.42), k=0.06)
    if not config.FDM:
        M = _basis(d, up)
        for a in np.radians(np.arange(0, 360, 24)):  # stave joints
            v = M[:, 0] * math.cos(a) + M[:, 1] * math.sin(a)
            if v @ up < -0.55:
                continue  # under the keg, buried in the base
            pts = []
            for u in np.linspace(-0.92, 0.92, 7):
                r = r0 + (r1 - r0) * (1 - u * u)
                pts.append(c + d * u * L / 2 + v * (r + 0.02))
            tube(f, pts, 0.05, k=0.02, op="sub")
    f.add(Cone(c + up * (r1 - 0.2), c + up * (r1 + 0.25), config.fdm_pick(0.36, 0.55), config.fdm_pick(0.3, 0.52)), k=0.05)  # bung in the top stave
    tap = c + d * (L / 2 - 0.1) - up * 0.35  # wooden tap low in the front head
    f.add(Cone(tap, tap + d * 1.0, config.fdm_pick(0.3, 0.5)), k=0.05)
    f.add(Cone(tap + d * 0.75 - up * 0.05, tap + d * 0.75 - up * 0.55, config.fdm_pick(0.26, 0.45), config.fdm_pick(0.22, 0.42)), k=0.04)  # spout
    f.add(Box(tap + d * 0.45 + up * 0.38, (0.16, 0.3, 0.26), 0.06, _basis(d, up)), k=0.04)  # handle
    # a cork dropped on the floor, lying on its side
    q = np.array([6.4, -6.0, H + 0.45])
    cd = _n(np.array([1.0, 0.45, 0.0]))
    f.add(Cone(q - cd * 0.55, q + cd * 0.55, 0.48, 0.4), k=0.06)


# ------------------------------------------------------------------ model
def build(seed=34):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(0.115)
    p, g = pose(H)
    J = solve_pose(p)
    s = J["s"]
    hs, Rh, Rc, Rp = J["hs"], J["Rh"], J["Rc"], J["Rp"]
    pel = J["pelvis"]
    rf = config.r_feature
    rng = np.random.default_rng(seed)
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)
    Pp = lambda q: pel + Rp @ (np.asarray(q, float) * s)
    up_c = Rc @ np.array([0, 0, 1.0])
    fwd_c = Rc @ np.array([0, -1.0, 0])
    ops, det = [], []
    ops += torso_ops(J, belly=1.6, chest_mul=1.08)
    ops.append(("add", Ellipsoid(Pp((0, -1.75, 2.35)), np.array([3.55, 3.3, 3.05]) * s, Rp), 1.0 * s))  # big belly
    ops.append(("add", Ellipsoid(Pc((0, -0.4, 0.4)), np.array([3.45, 2.5, 2.6]) * s, Rc), 1.0 * s))  # heavy chest
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.12, bare_forearm=True)
        ops += leg_ops(J, sx, trouser=1.2)
        b, _d = boot_ops(J, sx, cuff=False, top=0.33, ground=g)  # ankle creases dropped: the breeches hide them
        ops += b
    hb, hd, P = natural_head_ops(J, ears=True, hair=None, jaw=1.12, age=0.55)
    fo, fd = face_ops(J, P)
    mass, mouth, mous = beard_ops(J, P)
    rh, lh = J[("hand", -1)], J[("hand", 1)]
    t_ax = _n((0.04, -0.18, 1.0))
    t_bk = (-0.9, 0.05, 0.05)
    fb_r, fd_r = fist_ops(rh, t_ax, t_bk, s=s * 1.08, rh=config.r_haft(0.36))
    fb_l, fd_l = fist_ops(lh, (0.0, -0.25, 1.0), (0.85, 0.35, -0.25), s=s * 1.08, rh=0.4)
    allops = ops + det + hb + hd + fo + fd + mass + fb_r + fb_l
    los, his = zip(*[q.bbox() for op, q, _k in allops if op == "add"])
    lo, hi = np.min(los, 0) - 1.4, np.max(his, 0) + 1.4
    lo[:2] = np.minimum(lo[:2], -R_top)
    hi[:2] = np.maximum(hi[:2], R_top)
    lo[2] = max(lo[2], H - 1.0)
    hi[2] = max(hi[2], rh[2] + 4.5)
    f = Field(lo, hi, h)
    for op, q, k in ops:
        q.pad = max(q.pad, 2.5)
        f.apply(q, op, k)
    for op, q, k in det:
        f.apply(q, op, k)
    # ---- shirt: rolled sleeves above the elbows; thick bare forearms with hair streaking along them
    for sx in (-1, 1):
        sh, el, wr = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
        ax_u = _n(el - sh)
        f.add(Cone(sh + up_c * 0.2, el - ax_u * 1.2, 1.38 * s, 1.2 * s), k=0.45)  # loose upper sleeve
        roll = el - ax_u * 1.25
        f.add(Torus(roll, ax_u, 1.15 * s, rf(0.44 * s)), k=0.18)
        f.add(Torus(roll - ax_u * 0.58, ax_u, 1.2 * s, rf(0.38 * s)), k=0.15)
        sleeve_folds(f, sh, el, 1.32 * s, n=2, s=s, side=up_c)
        axf = _n(wr - el)
        f.add(Ellipsoid(lerp(el, wr, 0.33), np.array([0.92, 0.92, 1.7]) * s, _basis(axf, (0, 0, 1.0))), k=0.35)
        f.add(Sphere(wr + _n(np.cross(axf, up_c)) * sx * 0.45 * s, 0.24 * s), k=0.12)  # wrist bone
    # ---- waistcoat: grown out of the shirt over the chest, back and belly; open V, armholes, points
    zt_v = J["neck"][2] - 0.5
    z_close = Pc((0, 0, -1.6))[2]
    z_hem = Pp((0, 0, 1.3))[2]
    neck_c = J["neck"]
    arms = [(J[("sh", sx)], J[("elbow", sx)]) for sx in (-1, 1)]

    def vest_region(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y = X - pel[0], Y - pel[1]
        front = y < -0.4
        hem = z_hem - 0.9 * np.clip(1.0 - np.abs(np.abs(x) - 1.3) / 1.3, 0.0, 1.0) * front  # front points
        d = hem - Z  # no top cut: the waistcoat runs over the shoulders to the neck
        vw = 1.45 * np.clip((Z - z_close) / max(zt_v - z_close, 1e-3), 0.0, 1.0) ** 0.8
        d_v = np.where(front, vw - np.abs(x - 0.0), -1e3)  # the open V at the neck
        d = np.maximum(d, d_v)
        d = np.maximum(d, 1.25 * s - np.sqrt((X - neck_c[0]) ** 2 + (Y - neck_c[1]) ** 2))  # neck
        return d

    def vest_taper(X, Y, Z):
        """1 on the body, falling to 0 toward the armholes: the shell feathers out under the sleeves
        instead of ending in a step that would graze the shoulder at a shallow angle."""
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        w = np.ones(X.shape)
        for c, e in arms:
            ab = e - c
            tt = np.clip(((X - c[0]) * ab[0] + (Y - c[1]) * ab[1] + (Z - c[2]) * ab[2]) / float(ab @ ab), -0.3, 1.0)
            dd = np.sqrt((X - c[0] - ab[0] * tt) ** 2 + (Y - c[1] - ab[1] * tt) ** 2 + (Z - c[2] - ab[2] * tt) ** 2)
            w = np.minimum(w, np.clip((dd - 1.9 * s) / 0.9, 0.0, 1.0))
        return w

    vlo = np.array([pel[0] - 6.0, pel[1] - 7.5, z_hem - 1.5])
    vhi = np.array([pel[0] + 6.0, pel[1] + 5.0, zt_v + 0.5])
    shell_panel(f, config.fdm_pick(0.42, 0.55), vest_region, vlo, vhi, k=0.05, taper=vest_taper)
    cloth_noise(f, J, seed, amp=0.03, cell=1.2, keep_clear=[(J["head"], 3.2 * hs), (rh, 1.8), (lh, 1.8)])
    # buttons straining across the belly (on his left front edge), pull creases fanning out between them
    btn = []
    for t in np.linspace(0.0, 1.0, 4):
        z = z_close - 0.2 - (z_close - 0.2 - (z_hem + 0.6)) * t
        q = f.surface_point(np.array([pel[0] + 0.55, pel[1] - 1.0, z]), (0, -1.0, 0), t_max=8.0)
        if q is not None:
            btn.append(q)
    for q in btn:
        nq = grad(f, q)
        f.add(Disc(q + nq * 0.1, nq, max(rf(0.34), 0.36), config.fdm_pick(0.32, 0.6), rr=0.12), k=0.05)
        f.add(Sphere(q + nq * 0.2, max(rf(0.24), 0.3)), k=0.04)
        if not config.FDM:  # strain creases from the button toward the far edge
            uu = _n(np.cross((0, 0, 1.0), nq))
            for dz in (-0.25, 0.0, 0.25):
                a0 = q - uu * 0.5 + np.array([0, 0, dz * 0.6])
                a1 = q - uu * 1.9 + np.array([0, 0, dz * 1.7])
                f.sub(Cone(a0 + nq * 0.03, a1 + nq * 0.03, 0.065, 0.04), k=0.03)
    # shirt collar: open neck with a lacing
    collar = surface_ring(f, J["neck"] - up_c * 0.5 * s, up_c, fwd_c, 0.3, n=30, out=0.0, t_max=4.0)
    for a_, b_ in zip(collar, collar[1:] + collar[:1]):
        if np.linalg.norm(b_ - a_) < 1.4:
            f.add(Cone(a_, b_, rf(0.28)), k=0.12)
    if collar:
        front = max(collar, key=lambda q_: q_ @ fwd_c)
        f.sub(Cone(front + fwd_c * 0.15, front + fwd_c * 0.15 - up_c * 2.0, 0.3, 0.12), k=0.12)
        if not config.FDM:  # two small shirt buttons down the placket below the open neck
            for z in (1.35, 2.0):
                q0 = f.surface_point(front - up_c * z - fwd_c * 1.2 + Rc @ np.array([0.22, 0, 0]), fwd_c, t_max=3.5)
                if q0 is not None:
                    nq = grad(f, q0)
                    f.add(Disc(q0 + nq * 0.04, nq, 0.2, 0.18, rr=0.07), k=0.03)
    # ---- waist apron: a sheet hanging straight off the belly to below the knee
    z_at = Pp((0, 0, 1.05))[2]  # apron top (the ties), under the belly
    belly_front = f.surface_point(np.array([pel[0], pel[1], z_at + 0.3]), (0, -1.0, 0), t_max=9.0)
    y0 = belly_front[1] + 0.25 if belly_front is not None else pel[1] - 4.5
    z_ab = J[("knee", 1)][2] - 1.6
    t_ap = config.fdm_pick(0.85, 1.3)
    cx = pel[0] - 0.1

    def apron_yc(u, dep):
        """Sheet centre (y) at width u and depth dep below the ties: gathered into small pleats at the
        ties, opening into a few deep, slightly slanting drape folds toward the hem."""
        ramp = np.clip(dep / 4.5, 0.0, 1.0)
        top = np.clip(1.0 - dep / 1.6, 0.0, 1.0)
        edge = np.clip(1.0 - (np.abs(u) / 3.3) ** 4, 0.25, 1.0)  # the folds die out at the side edges
        folds = (0.42 * np.sin(1.9 * u + 0.5 + 0.1 * dep) + 0.2 * np.sin(3.3 * u + 2.1 - 0.08 * dep)) * ramp ** 1.2 * edge
        return y0 + 0.08 * u * u + 0.04 * dep + folds + 0.08 * np.sin(6.5 * u) * top * edge

    def apron(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        u = X - cx
        dep = np.clip(z_at - Z, 0.0, None)
        yc = apron_yc(u, dep)
        e = 0.02
        gu = (apron_yc(u + e, dep) - yc) / e
        gz = (apron_yc(u, dep + e) - yc) / e
        lip = np.sqrt(1.0 + gu * gu + gz * gz)  # keep the distance (near) Lipschitz across the folds
        d_sheet = (np.abs(Y - yc) - 0.5 * t_ap * lip) / lip  # constant thickness across the folds
        w = 3.0 + 0.1 * dep
        d_side = np.abs(u) - w
        zb = z_ab + 0.22 * np.sin(1.9 * u + 0.5) + 0.1 * np.sin(3.3 * u + 2.1)  # hem rises over each fold
        d_z = np.maximum(Z - z_at, zb - Z)
        rr = 0.3 * t_ap
        q0 = np.maximum(d_side, d_z) + rr
        q1 = d_sheet + rr
        d = np.sqrt(np.maximum(q0, 0) ** 2 + np.maximum(q1, 0) ** 2) + np.minimum(np.maximum(q0, q1), 0) - rr
        bead = (np.sqrt((Y - yc) ** 2 + (Z - zb - 0.32) ** 2) - config.fdm_pick(0.42, 0.62)) / lip  # rolled hem
        return np.minimum(d, np.maximum(bead, d_side))

    alo = np.array([cx - 5.5, y0 - 3.0, z_ab - 1.2])
    ahi = np.array([cx + 5.5, y0 + 3.0, z_at + 0.6])
    f.add(Func(apron, alo, ahi), k=0.15)
    # waist ties round the waist over the apron top, bow at the back with two tails
    wc = np.array([pel[0], pel[1] - 0.6, z_at + 0.15])
    ties = surface_ring(f, wc, (0, 0, 1.0), (0, -1.0, 0), 0.3, n=44, out=0.05, t_max=8.0)
    add_strap(f, ties, wc, config.fdm_min(0.65, 1.15), config.fdm_min(0.5, 0.9), k=0.08)
    if ties:
        back = max(ties, key=lambda q_: q_[1])
        nb = grad(f, back)
        for sg in (-1, 1):  # bow loops
            lc = back + nb * 0.35 + np.array([sg * 0.8, 0, 0.1])
            f.add(Torus(lc, _n(nb + np.array([sg * 0.2, 0, 0])), 0.55, rf(0.3)), k=0.06)
        f.add(Ellipsoid(back + nb * 0.35, (0.42, 0.32, 0.38)), k=0.06)  # knot
        for sg, ln in ((-1, 4.0), (1, 3.2)):  # tails
            pts = [back + nb * 0.35]
            for dz in np.linspace(0.7, ln, 5):
                o = np.array([back[0] + sg * 0.3 * dz / ln, pel[1], back[2] - dz])
                q2 = f.surface_point(o, (sg * 0.15, 1.0, 0), t_max=8.0)
                if q2 is not None:
                    pts.append(q2)
            if len(pts) > 1:
                band_panel(f, pts, config.fdm_min(0.7, 1.1), config.fdm_pick(0.45, 0.8), k=0.05)
        # keys on the right hip, hanging from the ties
        side = min(ties, key=lambda q_: q_[0])
        ns = grad(f, side)
        kr = side + ns * 0.55 - np.array([0, 0, 0.75])
        f.add(Torus(kr, (0.15, 1.0, 0.0), 0.62, rf(0.15)), k=0.05)
        for j, (dx, ln, ang) in enumerate(((-0.25, 2.0, -0.25), (0.05, 2.3, 0.0), (0.3, 1.8, 0.3))):
            top = kr - np.array([0, 0, 0.55]) + np.array([dx, 0, 0]) + ns * 0.1 * j
            dirk = _n(np.array([ang, 0, -1.0]))
            e = top + dirk * (0.55 + ln)
            f.add(Torus(top + dirk * 0.25, (0.15, 1.0, 0.0), 0.32, rf(0.13)), k=0.04)  # bow
            f.add(Cone(top + dirk * 0.5, e, rf(0.17)), k=0.04)  # shaft
            f.add(Box(e - dirk * 0.25 + ns * 0.18, (0.12, 0.22, 0.2), 0.04, _basis(dirk, ns)), k=0.03)  # bit
    # apron pocket with a wooden spoon in it; soft fold grooves
    pc = np.array([cx + 1.4, y0 - 0.2, z_at - 2.3])
    q = f.surface_point(pc + np.array([0, 2.0, 0]), (0, -1.0, 0), t_max=5.0)
    if q is not None:
        nq = grad(f, q)
        uu = _n(np.cross((0, 0, 1.0), nq))
        Mq = np.stack([uu, np.cross(nq, uu), nq], 1)
        f.add(Box(q + nq * 0.02, (1.05, 0.95, config.fdm_min(0.16, 0.55)), 0.12, Mq), k=0.04)
        if not config.FDM:
            f.sub(Box(q + nq * 0.2 + np.cross(nq, uu) * 0.68, (0.95, 0.05, 0.08), 0.02, Mq), k=0.02)  # hem stitch
        sp0 = q + nq * 0.35 + uu * 0.35 + np.array([0, 0, 0.2])
        sp1 = sp0 + np.array([0.35, -0.05, 2.0])
        f.add(Cone(sp0, sp1, config.r_haft(0.3)), k=0.05)  # spoon handle
        f.add(Ellipsoid(sp0 - np.array([0, 0, 0.2]), (0.55, 0.32, 0.65)), k=0.06)  # bowl in the pocket
    # breeches: folds behind and over the knee
    for sx in (-1, 1):
        kn, hp, an = J[("knee", sx)], J[("hip", sx)], J[("ankle", sx)]
        ax = _n(an - kn)
        cuff = kn + ax * 0.75 * s  # breeches end below the knee in a buttoned cuff over the stockings
        f.add(Torus(cuff, ax, 1.08 * s * 1.2, rf(0.32 * s)), k=0.1)
        q = f.surface_point(cuff, Rp @ np.array([sx * 1.0, -0.25, 0]), t_max=3.0)
        if q is not None:
            f.add(Sphere(q, rf(0.26)), k=0.03)
    # ---- towel over the left shoulder
    rays = []
    for z in np.linspace(-3.0, 1.4, 7):
        rays.append((Pc((2.35, 0.2, z)), fwd_c + up_c * 0.05))
    for a in np.linspace(0.15, math.pi - 0.15, 7):
        rays.append((Pc((2.45, 0.35, 1.6)), _n(fwd_c * math.cos(a) + up_c * math.sin(a))))
    for z in np.linspace(1.4, -2.8, 6):
        rays.append((Pc((2.35, 0.35, z)), -fwd_c + up_c * 0.05))
    tpts = surface_path(f, rays, t_max=7.0)
    tw, tt = 2.4, config.fdm_pick(0.75, 1.0)
    if len(tpts) > 3:
        towel(f, tpts, tw, tt, seed)
    # ---- head, beard, fringe
    for op, q_, k in hb + hd:
        q_.pad = max(q_.pad, 0.5)
        f.apply(q_, op, k)
    for op, q_, k in fo + fd:
        f.apply(q_, op, k)
    for op, q_, k in mass:
        f.apply(q_, op, k)
    # groomed beard: locks combed down from the cheeks and chin, of uneven width and length, curving in
    # to a rounded end; fine strand grooves run along each lock (resin)
    brng = np.random.default_rng(seed + 6)
    locks = []
    for j, a0 in enumerate(np.linspace(-1.25, 1.25, 11)):
        a0 += brng.uniform(-0.05, 0.05)
        zend = -3.7 + 0.5 * abs(a0) ** 2 + brng.uniform(-0.2, 0.2)
        pts, dirs = [], []
        for i, zz in enumerate(np.linspace(-1.95, zend, 6)):
            t = i / 5
            a = a0 * (1 - 0.32 * t) + 0.07 * math.sin(2.4 * t + 1.7 * j)
            d_loc = np.array([math.sin(a) * 1.2, -math.cos(a), 0.0])
            sp = f.surface_point(P((0, -0.7, zz)), Rh @ d_loc, t_max=4.5)
            if sp is not None:
                pts.append(sp - _n(Rh @ d_loc) * (0.55 if i == 0 else 0.2))  # the first point tucked under the moustache
                dirs.append(_n(Rh @ d_loc))
        if len(pts) > 2:
            r0 = brng.uniform(0.4, 0.52)
            rr = [max((r0 - 0.22 * (i / (len(pts) - 1)) ** 1.5) * hs, config.fdm_pick(0.3, 0.5)) for i in range(len(pts))]
            locks.append((pts, dirs, rr))
            tube(f, pts, rr, k=config.fdm_pick(0.22, 0.26))
    for op, q_, k in mouth + mous:
        f.apply(q_, op, k)
    fringe(f, J, P, rng)
    # ---- forearm hair, then the hands and the tankard
    if not config.FDM:
        for sx in (-1, 1):
            el, wr = J[("elbow", sx)], J[("wrist", sx)]
            streak_texture(f, el, wr, 1.35 * s, 0.05, seed + 10 + sx, cell=0.2, stretch=0.2, t0=0.2, t1=0.85, band=0.2)
    top = tankard(f, rh, t_ax, t_bk, seed + 2)
    INFO["tankard_top"] = float(top[2] - H)
    for op, q_, k in fb_r + fd_r + fb_l + fd_l:
        f.apply(q_, op, k)
    base_props(f, H, seed)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    INFO["crown"] = float(J["crown"][2] - H)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + m_body


def measure_height(m):
    """Crown of the bald head above the base top."""
    return INFO.get("crown")


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), INFO, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/innkeeper.py",
#  "items": [
#   {"id": "detail:innkeeper", "name": "Innkeeper", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/innkeeper.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["bald", "beard", "boots", "moustache", "plump"],
#     "gear": ["apron", "cork", "keg", "keys", "tankard", "towel", "wooden spoon"],
#     "pose": ["toasting"],
#     "race": ["human"],
#     "role": ["innkeeper"]}}
#  ]}
# ///
