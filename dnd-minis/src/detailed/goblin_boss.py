"""Goblin Boss (#53), Small, 25 mm base: a scarred, older goblin chieftain standing in a commanding but
natural contrapposto: weight on the right leg (its hip higher, the pelvis shifted over that foot), the left
leg relaxed and set forward, both knees flexed by IK; the chest counter-tilted and turned back against the
hips, head up and turned toward the shield side; a forged scimitar raised high in the right hand to rally
the warband, and a wooden round shield carried forward on the left forearm.

Body: sinewy but heavier than a common goblin. A broad ribcage and a small paunch under the mail; thick
sternocleidomastoids and an Adam's apple; three-headed deltoids, fuller biceps and triceps, knobbly elbows,
corded forearms with tendons and a raised vein, bony wrists; quadriceps, hamstrings and knobbly knees,
a tibial crest, heavier calves and malleoli; long-toed feet with knuckles and hooked nails gripping the
rock (goblin (scimitar) kit). Healed scars: stitched welts across the sword forearm and upper arm.

Head (goblin (scimitar) kit): sloping forehead, heavy brow, deep-set hooded eyes with bags, a long hooked
nose, hollow cheeks, an underbite with uneven fangs (one broken), forehead creases, crow's feet,
nasolabial folds and warts, long ears with helix, antihelix, concha and a torn rim. Aged: sagging jowls
and a puckered cheek scar running down from under the left eye.

Armour: a mail shirt as a second layer over the body (ring texture), short sleeves with riveted edges,
cinched at the waist by a belt so it blouses over it, the skirt hanging heavy below in soft vertical folds
that deepen toward a hem dipping front and back between the legs, edged with a
row of riveted rings. Horned helm: a forged iron cap (spangenhelm) with a riveted brow band and rolled
rim, four frame bands (each one smooth strap with a single low rivet) meeting in a low boss at the apex, a neck guard of two riveted lames with a
rolled edge, dents in the iron, and two ridged horns
curving out and up from riveted iron collars. A hide cape hangs from the shoulders under a shaggy fur
collar, wrapping round the shoulder blades and falling in deepening drape folds to a ragged hem, with a
seam between two hides closed with slanted thong stitches; a trophy necklace of teeth on a cord; a belt with a buckle and a pouch.

Scimitar (goblin (scimitar) kit): a curved, distally tapered lenticular blade with a squared spine, ground
bevel, clipped point, fuller and nicks; knobbed crossguard, wrapped grip, beaked pommel, held in a knuckled
grip hand; cloth wraps spiral round the shins. Shield: a wooden round shield of
five planks with seams and wood grain (built in its own field, so the skin noise stays off it), a slightly
domed face, an iron rim with nails, a riveted domed boss and two sword cuts. Rocky base.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Noise3, Sphere, frame, rot_matrix
from detailed.canine import _basis, _n

META = {"name": "Goblin Boss", "diam": 25.0, "size": "S", "height": 19.0, "color": (122, 128, 96)}
TAGS = {"category": "monster", "race": "goblin", "creature_type": "humanoid", "role": "boss", "weapons": ["scimitar"],
        "gear": ["round shield", "pouch", "necklace", "belt"], "armor": "mail", "features": ["helm", "horns",
        "pointed ears", "fangs", "scars", "cape", "fur"], "pose": "commanding stance"}
HEAD_TOP = None


class Disc(Func):
    """Flat round disc of radius r and thickness t, centre c, normal n, rounded edge."""

    def __init__(self, c, n, r, t, rr=0.15):
        self.c, self.n, self.r, self.t, self.rr = np.asarray(c, float), _n(n), float(r), float(t), float(rr)
        super().__init__(self._d, self.c - self.r - self.t, self.c + self.r + self.t)

    def _d(self, X, Y, Z):
        dx, dy, dz = X - self.c[0], Y - self.c[1], Z - self.c[2]
        a = dx * self.n[0] + dy * self.n[1] + dz * self.n[2]
        rad = np.sqrt(np.maximum(dx * dx + dy * dy + dz * dz - a * a, 0.0))
        q0, q1 = rad - self.r + self.rr, np.abs(a) - self.t / 2 + self.rr
        return np.sqrt(np.maximum(q0, 0) ** 2 + np.maximum(q1, 0) ** 2) + np.minimum(np.maximum(q0, q1), 0) - self.rr


# ------------------------------------------------------------------ chain mail
def mail_pass(f, inside, seed, pitch=0.5, amp=0.075, band=0.35):
    """Ring texture over the voxels near the surface where `inside(P)` is true: staggered rows of rings
    in a cylindrical (angle, height) parametrisation round the body axis."""
    idx = np.nonzero(np.abs(f.d) < band)
    X = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    keep = inside(X)
    idx = tuple(i[keep] for i in idx)
    X = X[keep]
    u = np.arctan2(X[:, 0], -X[:, 1]) * 2.6  # arc length on a 2.6 mm reference radius
    v = X[:, 2]
    row = np.round(v / (pitch * 0.62))
    vu = u / pitch - 0.5 * (row % 2)
    cu = (np.round(vu) + 0.5 * (row % 2)) * pitch
    du = u - cu
    dv = v - row * pitch * 0.62
    r = np.sqrt(du ** 2 + (dv * 1.25) ** 2)
    rr = pitch * 0.34
    ringb = np.clip(1.0 - np.abs(r - rr) / (pitch * 0.17), 0.0, 1.0)
    f.d[idx] = (f.d[idx] - amp * ringb + amp * 0.35).astype(np.float32)


from detailed.biped import lerp, rays_points, strap, tube  # noqa: E402
from detailed.bugbear import Drape, _perp, _seg_ell  # noqa: E402
from detailed.human import fist_ops, two_bone  # noqa: E402
from detailed.orc_warrior import ShellCap, scar  # noqa: E402
from detailed.undead import Tube  # noqa: E402


def _kit():
    """The goblin kit (goblin.py imports Disc from this module, so it is imported lazily)."""
    from detailed import goblin, goblin_scimitar
    return goblin, goblin_scimitar


class Cape(Drape):
    """Hanging hide cape (bugbear Drape, with the goblin (scimitar) Flap's narrower ragged tongues of
    amplitude `rag`): its edges wrap forward round the shoulder blades, most at the top and less toward the
    hem, by `wrap` mm. The side edges are cut square to the hide, not to X, so a fold or the wrap meeting
    an edge never leaves a knife-edge wedge."""

    def __init__(self, *args, rag=0.45, wrap=0.9, **kw):
        super().__init__(*args, **kw)
        self.rag_amp, self.wrap = float(rag), float(wrap)
        self.lo = self.lo - np.array([0.0, self.wrap, 0.0])

    def _ys(self, x, Z):
        ys, s = super()._ys(x, Z)
        sc = np.clip(s, 0.0, 1.0)
        hw = self.h0 + (self.h1 - self.h0) * sc
        return ys - self.wrap * np.clip(x / hw, -1.2, 1.2) ** 2 * (1.0 - 0.55 * sc), s

    def _d(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x = X - self.x0
        ys, s = self._ys(x, Z)
        e = 0.03
        gx = (self._ys(x + e, Z)[0] - self._ys(x - e, Z)[0]) / (2 * e)
        gz = (self._ys(x, Z + e)[0] - self._ys(x, Z - e)[0]) / (2 * e)
        g2 = 1.0 + gx ** 2 + gz ** 2
        dp = np.abs(Y - ys) / np.sqrt(g2) - self.t / 2
        xm = x + (Y - ys) * gx / g2  # foot of the point on the mid-surface: the side edges stay square to the hide
        dx = (np.abs(xm) - (self.h0 + (self.h1 - self.h0) * s)) * np.sqrt(1.0 + gx ** 2)
        hem = self.z1 + self.rag_amp * self.rag(x / 1.1, 3.0)
        dz = np.maximum(hem - Z, Z - self.z0)
        rr = 0.3 * self.t
        q0, q1, q2 = dp + rr, dx + rr, dz + rr
        out = np.sqrt(np.maximum(q0, 0) ** 2 + np.maximum(q1, 0) ** 2 + np.maximum(q2, 0) ** 2)
        return out + np.minimum(np.maximum(np.maximum(q0, q1), q2), 0) - rr


class MailSkirt(Func):
    """Skirt of a mail shirt hanging under its own weight: an elliptic tube from z_top down to the hem whose
    centre and radii run from (ct, rt) to (cb, rb), with soft vertical folds deepening toward the hem
    (`folds` round, amplitude amp) and a hem that dips front and back."""

    def __init__(self, ct, cb, rt, rb, z_top, z_hem, folds, amp, seed):
        self.ct, self.cb = np.asarray(ct, float), np.asarray(cb, float)
        self.rt, self.rb = np.asarray(rt, float), np.asarray(rb, float)
        self.zt, self.zb, self.nf, self.amp = float(z_top), float(z_hem), float(folds), float(amp)
        self.ph = np.random.default_rng(seed).uniform(0, 6.28)
        m = max(self.rt.max(), self.rb.max()) + self.amp + 0.6
        c = np.vstack([self.ct, self.cb])
        super().__init__(self._d, (c[:, 0].min() - m, c[:, 1].min() - m, self.zb - 1.0), (c[:, 0].max() + m, c[:, 1].max() + m, self.zt + 0.6))

    def hem(self, th):
        th = np.asarray(th, float)
        return self.zb - 0.3 * np.cos(th) ** 2 + 0.1 * np.sin(11.0 * th + self.ph)  # dips front and back

    def frame_at(self, Z):
        s = np.clip((self.zt - Z) / (self.zt - self.zb), 0.0, 1.0)
        cx = self.ct[0] + (self.cb[0] - self.ct[0]) * s
        cy = self.ct[1] + (self.cb[1] - self.ct[1]) * s
        rx = self.rt[0] + (self.rb[0] - self.rt[0]) * s
        ry = self.rt[1] + (self.rb[1] - self.rt[1]) * s
        return s, cx, cy, rx, ry

    def _d(self, X, Y, Z):
        s, cx, cy, rx, ry = self.frame_at(Z)
        dx, dy = X - cx, Y - cy
        th = np.arctan2(dx, -dy)
        rho = np.sqrt((dx / rx) ** 2 + (dy / ry) ** 2)
        fold = self.amp * s ** 1.3 * np.sin(self.nf * th + 1.2 * np.sin(3.0 * th + self.ph))
        dr = (rho - 1.0) * np.minimum(rx, ry) - fold
        dz = np.maximum(Z - self.zt, self.hem(th) - Z)
        return np.maximum(dr * 0.8, dz)


class DomedDisc(Func):
    """Round shield board: centre c, frame M (columns: a, b, front normal), radius R, thickness t, the
    front face domed by `dome`."""

    def __init__(self, c, M, R, t, dome=0.0):
        self.c, self.M, self.R, self.t, self.dome = np.asarray(c, float), np.asarray(M, float), float(R), float(t), float(dome)
        r = self.R + self.t + self.dome
        super().__init__(self._d, self.c - r, self.c + r)

    def _d(self, X, Y, Z):
        dx, dy, dz = X - self.c[0], Y - self.c[1], Z - self.c[2]
        M = self.M
        qa = M[0, 0] * dx + M[1, 0] * dy + M[2, 0] * dz
        qb = M[0, 1] * dx + M[1, 1] * dy + M[2, 1] * dz
        qn = M[0, 2] * dx + M[1, 2] * dy + M[2, 2] * dz
        rad = np.sqrt(qa * qa + qb * qb)
        qn = qn - self.dome * np.clip(1.0 - (rad / self.R) ** 2, 0.0, 1.0)
        rr = min(0.3, self.t * 0.4)
        q0 = rad - self.R + rr
        q1 = np.abs(qn) - self.t / 2 + rr
        return np.sqrt(np.maximum(q0, 0) ** 2 + np.maximum(q1, 0) ** 2) + np.minimum(np.maximum(q0, q1), 0) - rr


# ------------------------------------------------------------------ body
def torso_parts(Lp, Lc):
    """Trunk: pelvis and belly in the pelvis frame Lp, ribcage and upper back in the chest frame Lc.
    Returns (ops, clothing shells [(centre, radii, R, k)], muscle shells for the mail)."""
    parts = [(Lp, (0, 0.15, 0.0), (1.9, 1.4, 1.2), 0.0),  # pelvis
             (Lp, (0, -0.3, 1.3), (1.75, 1.45, 1.15), 0.8),  # a small paunch
             (Lc, (0, -0.05, 1.6), (2.15, 1.55, 1.65), 0.8),  # broad ribcage
             (Lc, (0, 0.5, 2.45), (2.1, 1.2, 1.1), 0.7)]  # upper back
    shells = [(L.p(q), np.array(r, float), L.R, k) for L, q, r, k in parts]
    ops = [("add", Ellipsoid(c_, r_, R_), k) for c_, r_, R_, k in shells]
    mus = []
    for sx in (-1, 1):
        mus += [(Lc, (sx * 0.95, -1.15, 2.35), (0.95, 0.42, 0.68), None, 0.35),  # pectorals
                (Lc, (sx * 1.15, 1.35, 2.05), (0.85, 0.35, 1.1), rot_matrix(0, sx * 10, sx * 12), 0.3),  # scapulae
                (Lc, (sx * 1.75, 0.45, 1.1), (0.55, 1.0, 1.15), None, 0.45),  # latissimus
                (Lp, (sx * 1.6, -0.2, 1.2), (0.5, 0.95, 0.85), None, 0.5)]  # obliques over the hips
    for L, q, r, Rl, k in mus:
        ops.append(("add", L.ell(q, r, Rl), k))
    muscle_shells = [(L.p(q), np.array(r, float), L.R if Rl is None else L.R @ Rl, k) for L, q, r, Rl, k in mus]
    for sx in (-1, 1):  # trapezius sloping from the neck to the shoulders
        ops.append(("add", Lc.cone((sx * 0.3, 0.45, 3.2), (sx * 2.15, 0.3, 2.75), 0.62, 0.42), 0.45))
    return ops, shells, muscle_shells


def arm_ops(S, E, W):
    """Goblin (scimitar) arm with more bulk: fuller biceps and triceps, a thicker deltoid and corded
    forearm muscles."""
    _gk, gs = _kit()
    S, E, W = (np.asarray(j, float) for j in (S, E, W))
    ua, fa = E - S, W - E
    fl_u = _perp(fa, ua)
    fl_f = _perp(-ua, fa)
    out_f = _n(np.cross(fa, fl_f))
    side = _perp(np.array([np.sign(S[0]), 0.0, 0.25]), ua)
    return gs.arm_ops(S, E, W) + [
        ("add", _seg_ell(S, E, 0.18, (0.52, 0.5, 0.8), side * 0.18, up=fl_u), 0.2),  # deltoid bulk
        ("add", _seg_ell(S, E, 0.55, (0.38, 0.38, 0.78), fl_u * 0.27, up=fl_u), 0.15),  # biceps belly
        ("add", _seg_ell(S, E, 0.42, (0.4, 0.38, 0.85), -fl_u * 0.25, up=fl_u), 0.15),  # triceps
        ("add", _seg_ell(E, W, 0.25, (0.42, 0.38, 0.7), out_f * 0.22 + fl_f * 0.08, up=fl_f), 0.15),  # brachioradialis
        ("add", _seg_ell(E, W, 0.33, (0.38, 0.36, 0.72), -out_f * 0.18 + fl_f * 0.12, up=fl_f), 0.15)]  # flexors


def leg_ops(Hp, K, A, side):
    """Goblin (scimitar) leg with heavier quadriceps and calf."""
    _gk, gs = _kit()
    ops, sf = gs.leg_ops(Hp, K, A, side)
    Hp, K, A = (np.asarray(j, float) for j in (Hp, K, A))
    tf = _perp(_perp(K - (Hp + A) / 2, A - Hp), K - Hp)
    ops += [("add", _seg_ell(Hp, K, 0.55, (0.72, 0.6, 1.3), tf * 0.32, up=tf), 0.3),  # quadriceps
            ("add", _seg_ell(K, A, 0.3, (0.62, 0.58, 1.1), -sf * 0.35, up=sf), 0.25),  # calf
            ("add", gs._Limb(K, lerp(K, A, 0.85), sf, [(0.0, 0.52, 0.5, 0.0), (0.3, 0.46, 0.5, -0.06), (0.7, 0.36, 0.36, 0.0),
                                                       (1.0, 0.3, 0.3, 0.0)]), 0.2),  # heavier shin, a swept section
            ("add", _seg_ell(Hp, K, 0.82, (0.6, 0.55, 0.7), _n(np.cross(K - Hp, tf)) * side * 0.15, up=tf), 0.2)]  # above the knee
    return ops, sf


# ------------------------------------------------------------------ helm
def helm_ops(c, R, seed):
    """Forged horned helm on the goblin (scimitar) cranium: an iron cap with a rolled rim and a riveted
    brow band, four riveted frame bands rising to an apex knob, dents, and two ridged horns curving out and
    up from riveted iron collars. Returns (add ops, dent / groove ops)."""
    _gk, gs = _kit()
    C = np.asarray(c, float)
    P = lambda q: C + R @ np.asarray(q, float)
    rf = config.r_feature
    S = P(gs.CRANIUM[0])
    A = R @ _n((0, 0.3, 1.0))
    t = config.fdm_pick(0.6, 1.0)
    Rr = 2.08 + t / 2
    ro = Rr + t / 2  # outer surface
    u = _n(np.cross(A, R @ np.array([1.0, 0, 0])))
    w = np.cross(u, A)
    al = math.radians(76)
    sph = lambda th, az, r=ro: S + r * (math.cos(th) * A + math.sin(th) * (math.cos(az) * w + math.sin(az) * u))
    ops = [("add", ShellCap(S, Rr, t, A, 76), 0.08)]
    azs = np.radians(np.arange(0, 361, 10))
    # Rims and bands are each one Tube (the hard union of their segments): blending every short segment on
    # its own left a bead at each joint, so the iron read as strings of pearls.
    tb = lambda pts, r: ("add", Tube(pts, [r] * len(pts)), 0.06)
    ops.append(tb([sph(al, a) for a in azs], rf(0.27)))  # rolled rim
    bw = al - 0.17
    ops.append(tb([sph(bw, a, ro - 0.1) for a in azs], rf(0.24)))  # brow band, a flat strap more than a roll
    for a in np.radians(np.arange(0, 360, config.fdm_pick(45, 60))):
        ops.append(("add", Sphere(sph(bw, a, ro + 0.02), rf(0.13)), 0.04))  # low band rivets
    for a0 in np.radians((45, 135, 225, 315)):  # frame bands from the brow band to the apex
        ths = np.linspace(0.08, bw - 0.05, 7)
        ops.append(tb([sph(th, a0, ro - 0.1) for th in ths], rf(0.2)))
        ops.append(("add", Sphere(sph(ths[3], a0, ro + 0.0), rf(0.12)), 0.04))  # one low rivet per band
    # neck guard: two riveted lames flaring down over the back of the skull, the lower edge rolled
    Ab = R @ _n((0, 1.0, -0.25))
    ops.append(("add", ShellCap(S, Rr + 0.08, t, Ab, 50), 0.08))
    ub = _n(np.cross(Ab, R @ np.array([1.0, 0, 0])))
    wb = np.cross(ub, Ab)
    nb_ = lambda th, az, r: S + r * (math.cos(th) * Ab + math.sin(th) * (math.cos(az) * wb + math.sin(az) * ub))
    lb = math.radians(50)
    azb = np.radians(np.arange(5, 176, 10))  # az 0: the left side, 90: down
    ops.append(tb([nb_(lb, a, ro + 0.06) for a in azb], rf(0.25)))
    azm = np.radians(np.arange(-15, 196, 10))  # the overlap of a second, lower lame
    ops.append(tb([nb_(0.5, a, ro + 0.02) for a in azm], rf(0.2)))
    for a in np.radians((30, 150)):
        ops.append(("add", Sphere(nb_(0.5, a, ro + 0.12), rf(0.12)), 0.04))
    for a in np.radians((-115, -65)):
        ops.append(("add", Sphere(nb_(0.62, a, ro + 0.08), rf(0.13)), 0.04))  # rivets holding it to the cap
    ops.append(("add", Sphere(sph(0, 0, ro - 0.02), 0.34), 0.15))  # low apex boss where the bands meet
    cuts = []
    for th, az, r in ((0.55, 2.6, 0.55), (0.95, 4.1, 0.45), (0.4, 5.6, 0.4)):  # dents beaten into the iron
        cuts.append(("sub", Sphere(sph(th, az, ro + r - 0.1), r), 0.15))
    # horns: tapering, curving out and then up and forward, with growth ridges, set in riveted collars
    for sx in (-1, 1):
        p0, p1, p2 = P((sx * 1.75, 0.55, 1.3)), P((sx * 3.55, 0.65, 1.45)), P((sx * 3.85, -0.45, 3.45))
        ts = np.linspace(0, 1, 15)
        pts = [(1 - s) ** 2 * p0 + 2 * (1 - s) * s * p1 + s * s * p2 for s in ts]
        rs = [0.7 + (rf(0.2) - 0.7) * s ** 0.9 for s in ts]
        ops += [("add", Cone(pts[i], pts[i + 1], rs[i], rs[i + 1]), 0.05) for i in range(len(ts) - 1)]
        tg = lambda s: _n(2 * (1 - s) * (p1 - p0) + 2 * s * (p2 - p1))
        bez = lambda s: (1 - s) ** 2 * p0 + 2 * (1 - s) * s * p1 + s * s * p2
        rad = lambda s: 0.7 + (rf(0.2) - 0.7) * s ** 0.9
        sc = 0.17  # collar round the horn root, riveted
        cu, cv, _cw = frame(tg(sc))
        ring = [bez(sc) + (rad(sc) + 0.02) * (math.cos(a) * cu + math.sin(a) * cv) for a in np.radians(np.arange(0, 361, 20))]
        ops.append(tb(ring, rf(0.2)))
        for a in np.radians((60, 240)):
            ops.append(("add", Sphere(bez(sc) + (rad(sc) + 0.16) * (math.cos(a) * cu + math.sin(a) * cv), rf(0.13)), 0.04))
        if not config.FDM:  # growth ridges: shallow grooves ringing the horn
            for s in np.linspace(0.3, 0.75, 5):
                cu, cv, _cw = frame(tg(s))
                ring = [bez(s) + (rad(s) + 0.07) * (math.cos(a) * cu + math.sin(a) * cv) for a in np.radians(np.arange(0, 361, 30))]
                cuts += [("sub", Cone(a, b, 0.07), 0.03) for a, b in zip(ring[:-1], ring[1:])]
    return ops, cuts


# ------------------------------------------------------------------ shield
def shield_ops(c, nrm, up_hint, R=2.9):
    """Wooden round shield: five planks with seams across a slightly domed face, an iron rim with nails, a
    riveted domed boss and two sword cuts; battens on the back. Returns (ops, frame M, t)."""
    rf = config.r_feature
    c, nrm = np.asarray(c, float), _n(nrm)
    M = _basis(nrm, up_hint)  # columns: a (across the planks), b (along the planks), n
    a_, b_ = M[:, 0], M[:, 1]
    t = config.fdm_pick(0.85, 1.1)
    dome = 0.25
    front = lambda qa, qb: c + a_ * qa + b_ * qb + nrm * (t / 2 + dome * max(0.0, 1 - (qa * qa + qb * qb) / R ** 2))
    ops = [("add", DomedDisc(c, M, R, t, dome), 0.0)]
    for qa in (-1.74, -0.6, 0.55, 1.7):  # plank seams
        span = math.sqrt(max(R * R - qa * qa, 0.0)) - 0.65
        pts = [front(qa + 0.03 * math.sin(qb), qb) for qb in np.linspace(-span, span, 7)]
        ops += [("sub", Cone(p + nrm * 0.05, q + nrm * 0.05, 0.1), 0.03) for p, q in zip(pts[:-1], pts[1:])]
    rim_r = max(rf(0.36), t / 2 + 0.06)
    ring = [c + R * (math.cos(a) * a_ + math.sin(a) * b_) + nrm * dome * 0.05 for a in np.radians(np.arange(0, 361, 8))]
    ops.append(("add", Tube(ring, [rim_r] * len(ring)), 0.08))  # iron rim, one smooth hoop
    for a in np.radians(np.arange(12, 360, config.fdm_pick(40, 72))):  # rim nails (fewer, as FDM makes them larger), low heads
        ops.append(("add", Sphere(front((R - 0.45) * math.cos(a), (R - 0.45) * math.sin(a)) - nrm * 0.06, rf(0.14)), 0.04))
    f0 = front(0, 0)
    ops.append(("add", Ellipsoid(f0 - nrm * 0.15, (1.15, 1.15, 0.75), M), 0.15))  # domed boss
    ops.append(("add", Ellipsoid(f0 - nrm * 0.12, (1.45, 1.45, config.fdm_pick(0.3, 0.45)), M), 0.1))  # flange
    for k in range(5):
        ang = 2 * math.pi * k / 5 + 0.3
        ops.append(("add", Sphere(front(1.25 * math.cos(ang), 1.25 * math.sin(ang)) + nrm * 0.1, rf(0.13)), 0.04))
    if not config.FDM:  # two sword cuts across the planks
        for (a0, b0), (a1, b1) in (((-2.2, 0.9), (-1.2, 1.9)), ((0.9, -2.2), (2.0, -1.1))):
            ops.append(("sub", Cone(front(a0, b0) + nrm * 0.05, front(a1, b1) + nrm * 0.05, 0.12, 0.05), 0.02))
    back = c - nrm * t / 2
    for qb in (-1.3, 1.3):  # battens on the back
        span = math.sqrt(max(R * R - qb * qb, 0.0)) - 0.5
        bt = config.fdm_pick(0.3, 0.55)
        ops.append(("add", Box(back + b_ * qb - nrm * (bt - 0.05), (span, bt, bt), 0.12, M), 0.06))
    return ops, M, t


# ------------------------------------------------------------------ model
def build(seed=53):
    global HEAD_TOP
    gk, gs = _kit()
    layer, member, skin_pass, texture = gk.layer, gk.member, gk.skin_pass, gk.texture
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.074, 0.08))
    Z = lambda z: H + z
    g = H + 0.05
    rf = config.r_feature
    # ---- contrapposto: pelvis over the right (standing) foot, left hip dropped and turned forward;
    # chest counter-tilted, turned back and thrust out
    pel = np.array([-0.35, 0.45, Z(8.15)])
    Rp = rot_matrix(4, 8, -10)
    Lp = Local(pel, Rp)
    Rc = rot_matrix(-6, -8, 7)
    Lc = Local(Lp.p((0, -0.05, 1.35)) + np.array([0.3, 0.0, 0.0]), Rc)
    ops, shells, mshells = torso_parts(Lp, Lc)
    sh = {sx: Lc.p((sx * 2.4, 0.2, 2.55)) for sx in (-1, 1)}
    for sx in (-1, 1):
        ops.append(("add", Sphere(sh[sx], 0.72), 0.35))
    # ---- neck and head: chin up, turned a little toward the shield side
    neck0 = Lc.p((0, 0.25, 2.9))
    head_c = Lc.p((0, -0.6, 5.75))
    head_R = rot_matrix(-7, -3, 12)
    P = lambda q: head_c + head_R @ np.asarray(q, float)
    ops.append(("add", Cone(neck0, P((0, 0.35, -1.0)), 0.98, 0.74), 0.45))
    for sx in (-1, 1):  # sternocleidomastoids
        ops.append(("add", Cone(P((sx * 1.05, 0.55, -1.05)), Lc.p((sx * 0.32, -1.2, 2.85)), config.fdm_pick(0.36, 0.5), config.fdm_pick(0.32, 0.5)), 0.25))
    ops.append(("add", Sphere(lerp(P((0, -0.9, -1.75)), Lc.p((0, -1.0, 3.0)), 0.45), 0.3), 0.2))  # Adam's apple
    hb, hd, ears = gs.head_ops(head_c, head_R)
    ops += hb
    E = lambda q, r: Ellipsoid(P(q), r, head_R)
    for sx in (-1, 1):  # aged: sagging jowls under the jaw angles
        ops.append(("add", E((sx * 1.0, -1.15, -1.45), (0.5, 0.55, 0.42)), 0.35))
    det = list(hd)
    # ---- legs: weight on the right, the left leg relaxed and set forward; knees flexed by IK
    hips = {sx: Lp.p((sx * 1.2, 0.15, -0.45)) for sx in (-1, 1)}
    ankles = {-1: np.array([-1.85, 0.85, Z(1.1)]), 1: np.array([2.2, -1.95, Z(1.1)])}
    poles = {-1: (-0.2, -1.0, 0.1), 1: (0.3, -1.0, 0.15)}
    legs, feet = {}, []
    for sx in (-1, 1):
        K, A = two_bone(hips[sx], ankles[sx], 3.8, 3.7, poles[sx])
        legs[sx] = [hips[sx], K, A]
        lo_, _sf = leg_ops(hips[sx], K, A, sx)
        ops += lo_
        fo, fd = gs.foot_ops(A, (0.25, -1.0, 0) if sx > 0 else (-0.35, -1.0, 0), g, sx, heel_lift=0.0, shin=K - A)
        ops += fo
        feet += fd
    # ---- arms: scimitar raised high in the right hand, shield carried forward on the left forearm
    rh = config.r_haft(0.42)
    r_hand = np.array([-4.55, -1.3, Z(16.6)])
    s_axis = _n((-0.18, -0.3, 1.0))
    r_out = _perp((-1.0, 0.25, 0.1), s_axis)
    r_el, _ = two_bone(sh[-1], r_hand + r_out * (rh + 0.7) - s_axis * 0.2, 2.95, 2.75, (-0.8, 0.45, -0.4))
    arms = {-1: [sh[-1], r_el, r_hand + r_out * (rh + 0.55) - s_axis * 0.15]}
    l_wr = np.array([3.05, -3.0, Z(9.75)])
    l_el, _ = two_bone(sh[1], l_wr, 2.95, 2.8, (0.6, 0.6, -0.8))
    arms[1] = [sh[1], l_el, l_wr]
    for sx, J in arms.items():
        ops += arm_ops(*J)
    helm, helm_cuts = helm_ops(head_c, head_R, seed)
    # ---- field (the raised scimitar and the shield are added later: make room for them)
    los, his = zip(*[p.bbox() for op, p, _k in ops + ears + helm if op == "add"])
    lo, hi = np.min(los, 0) - 1.5, np.max(his, 0) + 1.5
    tipp = r_hand + s_axis * 9.5
    lo = np.minimum(lo, tipp - 3.0)
    hi = np.maximum(hi, tipp + 3.0)
    lo[:2] = np.minimum(lo[:2], -R_top)
    hi[:2] = np.maximum(hi[:2], R_top)
    lo[2] = max(lo[2], H - 1.0)
    f = Field(lo, hi, h)
    f.apply_ops(ops)
    f.apply_ops(det)
    skin_pass(f, seed)
    gs.head_wrinkles(f, head_c, head_R, seed)  # before the ears, so no wart or crease lands on an ear
    f.apply_ops(ears)
    f.apply_ops(feet)
    # puckered scar from under the left eye down the cheek
    srays = [(head_c, head_R @ _n(q)) for q in ((0.55, -1.0, -0.3), (0.68, -0.92, -0.48), (0.82, -0.8, -0.66), (0.95, -0.66, -0.85))]
    spts = rays_points(f, srays, t_max=5.0)
    if len(spts) > 2:
        tube(f, [p - nn * 0.06 for p, nn in spts], 0.13, k=0.05)
        if not config.FDM:
            tube(f, [p + nn * 0.08 for p, nn in spts], 0.06, k=0.02, op="sub")
    # ---- forearm tendons and a vein; healed scars on the sword forearm and upper arm
    for sx, (S, E_, W) in arms.items():
        u, v, _w = frame(W - E_)
        for ang in (20, 75, 200, 250):
            a_ = math.radians(ang)
            d = math.cos(a_) * u + math.sin(a_) * v
            pts = [p - nn * 0.05 for p, nn in rays_points(f, [(lerp(E_, W, t), d) for t in (0.4, 0.6, 0.8, 0.97)], t_max=2.0)]
            if len(pts) > 2:
                tube(f, pts, [0.08, 0.1, 0.1, 0.09][:len(pts)], k=0.06)
        if not config.FDM:
            a_ = math.radians(140)
            rays = [(lerp(E_, W, t), math.cos(a_ + 0.5 * math.sin(7 * t)) * u + math.sin(a_ + 0.5 * math.sin(7 * t)) * v) for t in np.linspace(0.1, 0.85, 6)]
            pts = [p - nn * 0.04 for p, nn in rays_points(f, rays, t_max=2.0)]
            if len(pts) > 2:
                tube(f, pts, 0.09, k=0.06)  # raised vein
    S, E_, W = arms[-1]
    u, v, _w = frame(W - E_)
    scar(f, [(lerp(E_, W, t), _n(math.cos(1.3 + 1.6 * t) * u + math.sin(1.3 + 1.6 * t) * v)) for t in np.linspace(0.12, 0.42, 5)], r=0.1)
    u, v, _w = frame(E_ - S)
    scar(f, [(lerp(S, E_, t), _n(math.cos(2.2 + 1.4 * t) * u + math.sin(2.2 + 1.4 * t) * v)) for t in np.linspace(0.62, 0.88, 4)], r=0.1)
    # ---- mail shirt: a second layer over the trunk and upper arms, cinched at the belt, the skirt hanging
    gr = config.fdm_pick(0.32, 0.4)
    sops = [("add", Ellipsoid(c_, r_ + gr, R_), k) for c_, r_, R_, k in shells]
    sops += [("add", Ellipsoid(c_, r_ + gr, R_), k) for c_, r_, R_, k in mshells]
    for sx in (-1, 1):
        sops.append(("add", Lc.cone((sx * 0.3, 0.45, 3.2), (sx * 2.15, 0.3, 2.75), 0.62 + gr, 0.42 + gr), 0.45))
    zt = pel[2] + 1.2
    skirt = MailSkirt((pel[0] + 0.05, pel[1] - 0.2), (pel[0] + 0.55, pel[1] - 0.55), (2.25, 1.85), (3.05, 2.5),
                      zt, Z(5.4), 7, 0.32, seed + 3)
    sops.append(("add", skirt, 0.5))
    for sx in (-1, 1):
        J = arms[sx]
        sops.append(("add", Sphere(sh[sx], 0.72 + gr + 0.12), 0.45))
        sops.append(("add", Cone(J[0], lerp(J[0], J[1], 0.5), 0.72 + gr, 0.62 + gr), 0.3))  # short sleeves

    def shirt_cut(X, Y, Zg, d):
        for sx in (-1, 1):  # sleeve ends square to the upper arm
            J = arms[sx]
            ax = _n(J[1] - J[0])
            e = lerp(J[0], J[1], 0.5)
            plane = (X - e[0]) * ax[0] + (Y - e[1]) * ax[1] + (Zg - e[2]) * ax[2]
            near = np.sqrt((X - e[0]) ** 2 + (Y - e[1]) ** 2 + (Zg - e[2]) ** 2) < 2.0
            d = np.where(near, np.maximum(d, plane), d)
        return d
    ds = layer(f, sops, shirt_cut)
    in_shirt = member(f, ds)
    mail_pass(f, in_shirt, seed, pitch=config.fdm_pick(0.5, 0.75), amp=config.fdm_pick(0.075, 0.1))
    # riveted rings edging the hem (following its dips) and the sleeves
    _s, cx, cy, _rx, _ry = skirt.frame_at(Z(5.4))
    rays = []
    for a in np.radians(np.arange(0, 360, 8)):
        zz = float(skirt.hem(a)) + 0.32
        rays.append((np.array([cx, cy, zz]), np.array([math.sin(a), -math.cos(a), 0.0])))
    hem = rays_points(f, rays, t_max=5.0)
    run = []
    for p_n in hem + [None]:  # strap each unbroken run (the slits break the ring)
        if p_n is not None and (not run or np.linalg.norm(p_n[0] - run[-1][0]) < 0.9):
            run.append(p_n)
            continue
        if len(run) > 1:
            strap(f, run, 0.62, 0.24)
        run = [p_n] if p_n is not None else []
    for sx in (-1, 1):
        J = arms[sx]
        e = lerp(J[0], J[1], 0.47)
        cu, cv, _cw = frame(J[1] - J[0])
        rg = rays_points(f, [(e, math.cos(a) * cu + math.sin(a) * cv) for a in np.radians(np.arange(0, 360, 30))], t_max=2.5)
        if len(rg) > 3:
            strap(f, rg, 0.5, 0.22, closed=True)
    # ---- belt cinching the mail, buckle and pouch
    bc = Lp.p((0, -0.1, 1.05))
    belt = rays_points(f, [(bc, Rp @ np.array([math.cos(a), math.sin(a), 0.0])) for a in np.radians(np.arange(0, 360, 12))], t_max=5.0)
    strap(f, [(p - nn * 0.12, nn) for p, nn in belt], 0.8, 0.3, closed=True)
    nb = Rp @ np.array([0, -1.0, 0])
    bk = f.surface_point(bc, nb, t_max=5.0)
    if bk is not None:
        bM = _basis(nb, Rp @ np.array([0, 0, 1.0]))
        f.add(Box(bk + nb * 0.05, (0.48, 0.45, 0.3), 0.1, bM), k=0.04)  # buckle frame
        f.sub(Box(bk + nb * 0.48, (0.26, 0.24, 0.15), 0.05, bM), k=0.02)
        f.add(Cone(bk + nb * 0.25 + Rp @ np.array([0, 0, 0.3]), bk + nb * 0.25 - Rp @ np.array([0, 0, 0.3]), rf(0.09)), k=0.03)  # tongue
    dirv = Rp @ np.array([math.cos(math.radians(-35)), math.sin(math.radians(-35)), 0.0])
    p = f.surface_point(bc, dirv, t_max=5.0)
    if p is not None:  # pouch on the left hip
        dn = np.array([0, 0, -1.0])
        Mp = _basis(dirv, dn)
        c0 = p + dirv * 0.22 + dn * 0.5
        f.add(Box(c0, (0.55, 0.6, 0.38), 0.25, Mp), k=0.15)
        f.add(Box(c0 - dn * 0.28 + dirv * 0.2, (0.58, 0.36, config.fdm_pick(0.24, 0.3)), 0.12, Mp), k=0.1)  # flap
        f.add(Sphere(c0 + dirv * 0.46 - dn * 0.05, rf(0.13)), k=0.03)  # toggle
    # ---- trophy necklace: a cord with teeth round the neck, hanging lower at the front
    cord = []
    nc = Lc.p((0, 0.05, 2.85))
    for a in np.radians(np.arange(-90, 271, 15)):
        dirv = Rc @ np.array([math.cos(a), math.sin(a), 0.0])
        sag = 0.85 * max(0.0, -math.sin(a))
        p = f.surface_point(nc - np.array([0, 0, sag]), dirv, t_max=4.0)
        if p is not None:
            cord.append((p + dirv * 0.05, dirv, a))
    tube(f, [q for q, _d, _a in cord] + [cord[0][0]], rf(0.17), k=0.05)
    for q, dirv, a in cord:
        if -165 < math.degrees(a) < -15 and int(round(math.degrees(a))) % 30 == 15:
            L_ = 0.55 + 0.15 * math.sin(3 * a)
            tipv = _n(dirv * 0.35 + np.array([0, 0, -1.0]))
            f.add(Cone(q + dirv * 0.08, q + dirv * 0.28 + tipv * L_, rf(0.33), rf(0.2)), k=0.04)  # teeth
    # ---- hide cape from the shoulders, wrapping round the shoulder blades and falling in drape folds
    th = config.fdm_pick(0.9, 1.15)
    pb = f.surface_point(Lc.p((0, 0.3, 2.3)), (0, 1.0, 0), t_max=5.0)
    ph = f.surface_point(np.array([pel[0], pel[1], Z(7.2)]), (0, 1.0, 0), t_max=6.0)
    z_top, z_hem = Z(12.75), Z(3.6)
    y_top = (pb[1] if pb is not None else pel[1] + 2.0) - 0.1
    s_h = (z_top - Z(7.2)) / (z_top - z_hem)
    yh = (ph[1] if ph is not None else pel[1] + 2.2) + 0.95
    y_bot = max(y_top + 0.9, y_top + (yh - y_top) / s_h)
    cx0 = (sh[-1][0] + sh[1][0]) / 2
    cape = Cape(cx0, 2.35, 3.45, y_top, y_bot, z_top, z_hem, th, seed + 41, lam=config.fdm_pick(1.95, 2.3), fold=config.fdm_pick(0.6, 0.45), phase=0.6, rag=config.fdm_pick(0.45, 0.3), wrap=0.55)
    dc = layer(f, [("add", cape, 0.0)])
    texture(f, member(f, dc), 0.035, 0.7, seed + 7, stretch=(1.0, 1.5, 0.5), band=0.25)
    if not config.FDM:  # stitched seam between the two hides
        sp = rays_points(f, [(np.array((cx0 + 0.8, y_top - 1.0, Z(z))), (0, 1.0, 0)) for z in np.linspace(11.6, 4.6, 13)], t_max=7.0)
        sp = [q for q in sp if q[0][1] > y_top - 0.3]
        for (q, nq), (q2, _n2) in zip(sp[:-1], sp[1:]):
            f.sub(Cone(q, q2, 0.07), k=0.03)
        for (q, nq), (q2, _n2) in zip(sp[:-1], sp[1:]):  # slanted thong stitches across it, not paired pits
            m = (q + q2) / 2
            x = np.array((0.28, 0, 0)) + (q2 - q) * 0.25
            f.sub(Cone(m - x, m + x, 0.05), k=0.015)
    # shaggy fur collar over the cape's top edge, round the back and sides of the neck
    for a in np.radians(np.linspace(-205, 25, 17)):
        q = np.array([2.2 * math.cos(a), 0.3 - 1.3 * math.sin(a), 2.95])
        if q[1] < -0.55:
            continue
        lump = 0.58 + 0.12 * math.sin(5 * a)
        f.add(Ellipsoid(Lc.p(q), (lump, lump, lump * 0.85), Rc), k=0.25)
    idx = np.nonzero(np.abs(f.d) < 0.3)
    Pk = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    ql = (Pk - Lc.c) @ Rc
    collar = np.exp(-(((np.hypot(ql[:, 0] / 2.2, (ql[:, 1] - 0.3) / 1.3) - 1.0) / 0.38) ** 2 + ((ql[:, 2] - 2.95) / 0.8) ** 2))
    collar *= ql[:, 1] > -0.7
    nF = Noise3(0.4, seed + 5)
    fur = np.abs(nF(Pk[:, 0] * 0.7, Pk[:, 1] * 0.7, Pk[:, 2] * 1.6))
    f.d[idx] = (f.d[idx] + collar * (0.08 * fur - 0.03)).astype(np.float32)
    # ---- cloth wraps spiralling round the shins
    for sx in (-1, 1):
        _Hp, K, A = legs[sx]
        gs.wrap_spiral(f, lerp(A, K, 0.0), lerp(A, K, 0.42), 2.6, 0.42, seed + sx, tail=(sx * 0.2, -0.25, -0.4) if sx > 0 else None)
    # ---- helm
    f.apply_ops(helm)
    f.apply_ops(helm_cuts)
    # ---- scimitar raised in the right hand
    for op, p, k in gs.grip_hand_ops(r_hand, s_axis, r_out, rh, thumb_end=1):
        f.apply(p, op, k)
    edge = _perp((0.15, -1.0, -0.2), s_axis)
    gs.scimitar(f, r_hand, s_axis, edge, seed + 50, L=7.2)
    # ---- shield on the left forearm, the fist on its grip; the shield in its own field (wood grain)
    el, wr = arms[1][1], arms[1][2]
    fa = _n(wr - el)
    fb, fd = fist_ops(wr + fa * 0.45, (0, 0, 1.0), (1.0, 0.0, 0.0), s=0.72, rh=0.35)
    f.apply_ops(fb + fd)
    nrm = _n(np.array([0.45, -0.88, 0.1]))
    sc = lerp(el, wr, 0.55) + nrm * 1.15
    for t_ in (0.3, 0.8):  # arm straps to the shield's back
        a = lerp(el, wr, t_)
        f.add(Cone(a, a + nrm * 0.75, 0.4), k=0.1)
    sops_, M, t_sh = shield_ops(sc, nrm, (0.15, 0, 1.0))
    gf = Field(f.lo, f.lo, h)  # same grid as f
    gf.n = np.array(f.n)
    gf.d = np.full(f.d.shape, 1e3, np.float32)
    gf.apply_ops(sops_)
    idx = np.nonzero(np.abs(gf.d) < 0.25)
    Pk = gf.lo + gf.h * np.stack(idx, 1).astype(np.float64)
    q = (Pk - sc) @ M
    rad = np.hypot(q[:, 0], q[:, 1])
    wgt = np.clip((rad - 1.6) / 0.3, 0, 1) * np.clip((2.9 - 0.45 - rad) / 0.3, 0, 1) * (q[:, 2] > 0)
    if config.FDM:
        wgt *= 0.0
    nG = Noise3(1.0, seed + 3)
    grain = nG(q[:, 0] * 5.0, q[:, 1] * 0.45, q[:, 2] * 2.0) + 0.5 * nG(q[:, 0] * 11.0 + 7, q[:, 1] * 0.9, q[:, 2] * 3.0)
    gf.d[idx] = (gf.d[idx] + 0.04 * wgt * grain).astype(np.float32)
    f.d = np.minimum(f.d, gf.d)
    del gf
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    HEAD_TOP = gs.head_top(head_c, head_R) - H
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + m_body


def measure_height(m):
    """Crown of the head (helm and horns excluded) above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/goblin_boss.py",
#  "items": [
#   {"id": "detail:goblin_boss", "name": "Goblin Boss", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 19.0, "preview": "dnd-minis/previews/detail/goblin_boss.jpg", "hp": 21, "armor_class": 17, "challenge": 1.0, "stat_block": "Goblin Boss (SRD 5.2)", "engraved": "HP 21",
#    "tags": {
#     "armor": ["mail"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["arctic", "caves", "desert", "feywild", "forest", "grassland", "hills", "jungle", "mountain", "ruins", "sewer", "swamp", "underdark", "urban"],
#     "features": ["cape", "fangs", "fur", "helm", "horns", "pointed ears", "scars"],
#     "gear": ["belt", "necklace", "pouch", "round shield"],
#     "origin": ["britannic", "irish", "scottish"],
#     "pose": ["commanding stance"],
#     "race": ["goblin"],
#     "role": ["boss"],
#     "weapons": ["scimitar"]}}
#  ]}
# ///
