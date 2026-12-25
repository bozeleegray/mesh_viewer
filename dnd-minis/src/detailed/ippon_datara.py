"""Ippon-datara, Medium, 25 mm base: the one-footed bellows spirit of Japanese (Kii, Nara) folklore, a one-eyed,
one-legged mountain giant said to be the ghost of a smith who lost an eye watching the furnace and a leg pumping
the great foot-bellows (tatara); it is seen only on the twentieth of the twelfth month and leaves single footprints
a foot wide in the snow. It stands on its single leg at a mountain forge, one great eye blazing, a huge hammer
raised over an anvil with a glowing ingot, the foot-bellows and a clay furnace beside it.

Built directly as one signed-distance field in the 25 mm frame: a hulking, hunched body in a ragged leather apron,
one thick leg on a huge flat foot, powerful muscled arms (deltoids, biceps, forearms, pectorals, trapezius) marked
with scars and burn scars, one raising a banded cross-peen sledge and one holding tongs on the anvil; a bald head
whose single huge eye (bulging eyeball, iris ring, pupil, heavy lids, radiating blaze creases) fills the face under
a scowling brow, a broad nose, a heavy jaw and a scowling mouth, wild hair at the back; an anvil on a stump with an
ingot and star-burst sparks, a rectangular clay tatara furnace (tapered walls, clay courses, rows of tuyere holes, a
charcoal-filled open top with flames, a slag tap hole and a lumpy slag run), the foot-bellows board with its duct,
and a single giant footprint in the snow.

Base (rocky): a snowy mountain forge.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, frame, rot_matrix
from detailed.folk import Dress, Torus
from detailed.undead import Tube, spline

META = {"name": "Ippon-datara", "diam": 25.0, "size": "M", "height": 17.0, "color": (120, 90, 70)}
TAGS = {"category": "monster", "race": "ippon_datara", "creature_type": "giant", "role": "smith spirit",
        "weapons": ["cross-peen sledge hammer"],
        "gear": ["tongs", "anvil", "foot-bellows", "leather apron", "tatara furnace"], "armor": "none",
        "features": ["one huge eye", "one leg", "forge", "muscled arms", "scars", "burn scars", "tuyeres",
                     "slag run", "star-burst sparks"],
        "pose": "standing on one leg, hammer raised over the anvil"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _R(w, up=(0, 0, 1)):
    """Local-to-world matrix whose local z is along w."""
    u, v, w = frame(w, up)
    return np.column_stack([u, v, w])


def _cyl(a, b, r, rr=0.08):
    """Flat-capped cylinder from a to b with edges rounded by rr."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    ax = b - a
    L = float(np.linalg.norm(ax))
    ax = ax / L
    m = (a + b) / 2

    def fn(X, Y, Z):
        dx, dy, dz = X - m[0], Y - m[1], Z - m[2]
        t = dx * ax[0] + dy * ax[1] + dz * ax[2]
        q = np.sqrt(np.maximum(dx * dx + dy * dy + dz * dz - t * t, 0.0))
        e1, e2 = q - (r - rr), np.abs(t) - (L / 2 - rr)
        return np.minimum(np.maximum(e1, e2), 0.0) + np.sqrt(np.maximum(e1, 0) ** 2 + np.maximum(e2, 0) ** 2) - rr
    e = r + L / 2
    return Func(fn, m - e, m + e)


def _wedge(c, u, w, L, t0, t1, q0, rr=0.1):
    """Cross-peen wedge from c along u (length L); half-thickness along w tapers t0 -> t1, half-width q0."""
    v = np.cross(u, w)

    def fn(X, Y, Z):
        dx, dy, dz = X - c[0], Y - c[1], Z - c[2]
        s = dx * u[0] + dy * u[1] + dz * u[2]
        t = dx * w[0] + dy * w[1] + dz * w[2]
        q = dx * v[0] + dy * v[1] + dz * v[2]
        ht = t0 + (t1 - t0) * np.clip(s / L, 0, 1) - rr
        ex_ = [np.abs(t) - ht, np.abs(q) - (q0 - rr), np.maximum(-s, s - (L - rr))]
        out = np.sqrt(sum(np.maximum(x, 0) ** 2 for x in ex_))
        return out + np.minimum(np.maximum(np.maximum(ex_[0], ex_[1]), ex_[2]), 0) - rr
    e = L + max(t0, q0) + 0.1
    return Func(fn, c - e, c + e)


def _star(f, c, r, rng, length=1.0):
    """Crisp star-burst spark: a four-point sparkle facing the front (long rays up/down/left/right, short
    diagonal rays), tapering from a fat core to fine points."""
    f.add(Sphere(c, r), k=0.02)
    tip = config.fdm_pick(0.25, 0.26)
    R = rot_matrix(0, rng.uniform(-20, 20), 0)
    rays = [((1, 0, 0), 1.0), ((-1, 0, 0), 1.0), ((0, 0, 1), 1.0), ((0, 0, -1), 1.0),
            ((1, 0, 1), 0.55), ((-1, 0, 1), 0.55), ((1, 0, -1), 0.55), ((-1, 0, -1), 0.55)]
    for d, ln in rays:
        d = R @ _n(d)
        f.add(Cone(c, c + d * length * ln, r * 0.95, tip), k=0.015)


def _surf(a, b, ra, rb, t, phi, out=0.0):
    """Point on the surface of a limb segment a->b (radii ra->rb) at fraction t, angle phi (deg) round it."""
    u, v, w = frame(b - a)
    p = a + (b - a) * t
    r = ra + (rb - ra) * t + out
    ph = math.radians(phi)
    return p + r * (math.cos(ph) * u + math.sin(ph) * v)


def _arm_marks(f, a, b, ra, rb, rng, scars, burns):
    """Scar grooves and burn-scar craters on a limb segment."""
    for (t, ph, dt, dph) in scars:
        p0 = _surf(a, b, ra, rb, t, ph, 0.04)
        pm = _surf(a, b, ra, rb, t + dt / 2, ph + dph / 2, 0.06)
        p1 = _surf(a, b, ra, rb, t + dt, ph + dph, 0.04)
        f.sub(Tube([p0, pm, p1], [0.07, 0.1, 0.07]), k=0.03)
    for (t, ph, s) in burns:
        p = _surf(a, b, ra, rb, t, ph, 0.08)
        nrm = _n(p - (a + (b - a) * t))
        R = _R(nrm)
        f.sub(Ellipsoid(p, (0.42 * s, 0.32 * s, 0.14), R @ rot_matrix(0, 0, rng.uniform(0, 180))), k=0.06)
        off = R @ np.array([0.35 * s, 0.1, 0])
        f.add(Ellipsoid(p + off - nrm * 0.06, (0.42 * s, 0.3 * s, 0.1), R @ rot_matrix(0, 0, rng.uniform(0, 180))), k=0.12)  # raised keloid


def build(seed=8383):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    rng = np.random.default_rng(seed)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 18.0), config.vox(config.fdm_pick(0.072, 0.085)))
    nz = Noise3(0.8, seed)
    nz2 = Noise3(0.35, seed + 1)
    G = H + 0.2
    # ---- snow patch with a single giant footprint
    f.add(Displace(Ellipsoid(np.array([-5.0, -5.0, G - 0.2]), (4.5, 3.5, 0.9)), lambda X, Y, Z: 0.1 * nz(X, Y, Z), 0.12), k=0.3)
    f.sub(Ellipsoid(np.array([-5.5, -5.5, G + 0.7]), (1.3, 2.0, 0.4), rot_matrix(0, 0, 20)), k=0.08)
    # ---- clay tatara: a rectangular box furnace with tapered walls, laid tangentially at the back right
    fu = np.array([6.3, 4.2, G - 0.3])
    th = math.degrees(math.atan2(fu[1], fu[0]))
    Rf = rot_matrix(0, 0, th)
    ex, ey = Rf[:, 0], Rf[:, 1]  # ex points out from the centre, ey along the furnace
    A0, B0, HT, rr = 1.5, 2.4, 3.9, 0.45

    def _loc(X, Y):
        dx, dy = X - fu[0], Y - fu[1]
        return dx * ex[0] + dy * ex[1], dx * ey[0] + dy * ey[1]

    def _wall(X, Y, Z):
        lx, ly = _loc(X, Y)
        h = Z - fu[2]
        a, b = A0 - 0.1 * h, B0 - 0.08 * h
        qx, qy = np.abs(lx) - a + rr, np.abs(ly) - b + rr
        return np.sqrt(np.maximum(qx, 0) ** 2 + np.maximum(qy, 0) ** 2) + np.minimum(np.maximum(qx, qy), 0) - rr

    def _tatara(X, Y, Z):
        h = Z - fu[2]
        return np.maximum(_wall(X, Y, Z), np.maximum(h - HT, -0.2 - h))
    flo, fhi = fu - np.array([3.2, 3.2, 0.3]), fu + np.array([3.2, 3.2, HT + 0.2])
    f.add(Displace(Func(_tatara, flo, fhi), lambda X, Y, Z: 0.04 * nz(X * 1.5, Y * 1.5, Z * 1.5) + 0.03 * nz2(X, Y, Z), 0.08), k=0.15)
    for hk in (1.75, 2.85):  # shallow clay courses (grooves only at the wall surface)
        f.sub(Func(lambda X, Y, Z, hk=hk: np.sqrt((_wall(X, Y, Z) + 0.03) ** 2 + (Z - fu[2] - hk) ** 2) - 0.09,
                   np.array([flo[0], flo[1], fu[2] + hk - 0.3]), np.array([fhi[0], fhi[1], fu[2] + hk + 0.3])), k=0.04)
    # open top: a trough of glowing charcoal
    wt = config.fdm_pick(0.55, 0.7)

    def _trough(X, Y, Z):
        lx, ly = _loc(X, Y)
        h = Z - fu[2]
        return np.maximum(np.maximum(np.abs(lx) - (A0 - 0.1 * HT - wt), np.abs(ly) - (B0 - 0.08 * HT - wt)), (HT - 0.8) - h)
    f.sub(Func(_trough, np.array([flo[0], flo[1], fu[2] + HT - 0.9]), fhi + np.array([0, 0, 0.2])), k=0.05)
    for i in range(9):
        p = fu + ex * rng.uniform(-0.55, 0.55) + ey * (-1.5 + 0.37 * i) + np.array([0, 0, HT - 0.55 + rng.uniform(0, 0.15)])
        f.add(Sphere(p, rng.uniform(0.32, 0.42)), k=0.06)
    for j, (sy, hgt) in enumerate(((-1.0, 1.9), (0.0, 2.6), (1.0, 1.7))):  # flames rising out of the charge
        b = fu + ey * sy + np.array([0, 0, HT - 0.3])
        wob = ex * (0.25 if j % 2 else -0.25)
        f.add(Tube(spline([b, b + wob + np.array([0, 0, 0.5 * hgt]), b - wob * 0.5 + np.array([0, 0, hgt])], 3),
                   list(np.linspace(0.6, rf(0.2), 7))), k=0.15)
    # rows of tuyere holes along both long walls, with clay nozzle collars
    for side in (-1, 1):
        for ly in (-1.5, -0.5, 0.5, 1.5):
            h = 1.1
            p = fu + ex * side * (A0 - 0.1 * h) + ey * ly + np.array([0, 0, h])
            f.sub(Cone(p + ex * side * 0.4, p - ex * side * 0.7, 0.34, 0.3), k=0.04)
    # slag tap hole at the front end and a lumpy slag run spilling onto the ground
    tap = fu - ey * (B0 - 0.03) + np.array([0, 0, 0.75])
    f.sub(Ellipsoid(tap, (0.45, 0.45, 0.38), _R(-ey)), k=0.05)
    sl = [tap - ey * 0.05 - np.array([0, 0, 0.3]), tap - ey * 0.7 - np.array([0, 0, 0.55]),
          np.array([8.4, 0.9, G + 0.05]), np.array([8.3, -0.3, G - 0.05]), np.array([7.8, -1.2, G - 0.1])]
    f.add(Displace(Tube(spline(sl, 4), list(np.linspace(0.38, 0.6, 17))), lambda X, Y, Z: 0.08 * nz2(X * 0.8, Y * 0.8, Z * 0.8), 0.09), k=0.15)
    f.add(Displace(Ellipsoid(np.array([7.7, -1.5, G - 0.15]), (1.0, 0.8, 0.4)), lambda X, Y, Z: 0.08 * nz2(X * 1.5, Y * 1.5, Z), 0.09), k=0.2)
    for q in ((8.9, 0.0), (7.0, -0.6), (8.6, -1.6)):  # cooled slag droplets
        f.add(Sphere(np.array([q[0], q[1], G - 0.05]), 0.33), k=0.1)
    # ---- foot-bellows board with its pivot post and a duct to the inner tuyeres
    bl = np.array([0.9, 6.9, G + 0.5])
    f.add(Box(bl, (2.3, 1.2, 0.5), 0.1, rot_matrix(8, 0, 0)), k=0.05)
    f.add(Tube([bl + np.array([0, 0, 0.6]), bl + np.array([0, 0, 1.6])], [0.35, 0.35]), k=0.03)
    duct_end = fu - ex * (A0 + 0.15) + ey * 1.5 + np.array([0, 0, 0.75])
    d0 = bl + np.array([2.0, -0.6, 0.0])
    f.add(Tube([d0, (d0 + duct_end) / 2 + np.array([0, 0, 0.2]), duct_end], [config.r_haft(0.4)] * 3), k=0.06)
    # ---- anvil on a stump with a glowing ingot and star-burst sparks
    an = np.array([-3.0, -1.0, G])
    f.add(Func(lambda X, Y, Z: np.maximum(np.sqrt((X - an[0]) ** 2 + (Y - an[1]) ** 2) - 1.4, np.maximum(Z - (an[2] + 2.2), (an[2] - 0.5) - Z)),
               an - np.array([1.6, 1.6, 0.6]), an + np.array([1.6, 1.6, 2.3])), k=0.05)  # stump
    f.add(Box(an + np.array([0, 0, 2.7]), (1.4, 0.6, 0.45), 0.05), k=0.05)  # anvil face
    f.add(Box(an + np.array([0, 0, 2.25]), (0.5, 0.45, 0.25), 0.05), k=0.05)
    f.add(Cone(an + np.array([-1.4, 0, 2.8]), an + np.array([-2.4, 0, 2.85]), 0.45, rf(0.2)), k=0.05)  # horn
    f.add(Box(an + np.array([0.2, 0, 3.3]), (0.7, 0.3, 0.2 if rf(0.2) == 0.2 else 0.3), 0.08), k=0.03)  # glowing ingot
    src = an + np.array([0.2, -0.1, 3.4])
    for (dx, dy, dz, s) in ((-1.5, -0.8, 1.4, 1.0), (0.9, -1.0, 2.1, 0.85), (1.7, -0.5, 0.9, 0.7), (-0.5, -1.3, 2.9, 0.75)):
        tipp = an + np.array([dx, dy, 3.4 + dz])
        f.add(Tube([src, (src + tipp) / 2 + np.array([0, 0, 0.15]), tipp],
                   [0.36, 0.33, 0.32]), k=0.02)  # spark trail
        _star(f, tipp, 0.4, rng, length=1.0 * s)
    # ---- the hulking one-legged smith
    c = np.array([1.5, 0.5])
    ft = np.array([c[0], c[1] - 0.5, G + 0.5])
    f.add(Ellipsoid(ft + np.array([0, -0.8, 0]), (1.4, 2.2, 0.6)), k=0.2)  # huge flat foot
    for k_ in range(5):
        f.add(Sphere(ft + np.array([-0.8 + 0.4 * k_, -2.9, 0.0]), 0.38), k=0.06)
    hip = np.array([c[0], c[1], G + 5.0])
    kn = np.array([c[0], c[1] - 0.6, G + 2.8])
    f.add(Tube([hip, kn, ft + np.array([0, 0, 0.4])], [1.5, 1.2, 1.0]), k=0.35)  # one thick leg
    f.add(Ellipsoid(kn + np.array([0, -0.35, 0.9]), (0.9, 0.6, 1.1)), k=0.3)  # thigh mass above the knee
    f.add(Ellipsoid(kn + np.array([0, 0.45, -0.9]), (0.85, 0.7, 1.0)), k=0.3)  # calf
    f.add(Dress((c[0], c[1], G + 3.2), 1.9, 1.6, G + 6.8, G + 3.2, flare=0.12, folds=(0.25, 8), hem_amp=0.3, bead=0.3, ragged=0.4, seed=seed), k=0.2)  # leather apron/kilt
    tc = np.array([c[0], c[1], G + 8.4])
    Rb = rot_matrix(15, 0, 0)
    f.add(Ellipsoid(tc, (2.4, 1.7, 2.3), Rb), k=0.7)  # hunched body
    # chest, shoulder and back muscle masses
    for sx in (-1, 1):
        f.add(Ellipsoid(tc + Rb @ np.array([1.15 * sx, -1.35, 0.9]), (1.0, 0.55, 0.75), Rb @ rot_matrix(0, 15 * sx, 0)), k=0.3)  # pectoral
        f.add(Ellipsoid(tc + Rb @ np.array([1.2 * sx, 0.3, 2.0]), (1.0, 0.8, 0.55), Rb @ rot_matrix(0, -25 * sx, 0)), k=0.35)  # trapezius
        f.add(Ellipsoid(tc + Rb @ np.array([1.1 * sx, 1.3, 0.8]), (0.9, 0.5, 1.0), Rb @ rot_matrix(0, 0, 20 * sx)), k=0.3)  # shoulder blade
        f.add(Ellipsoid(tc + Rb @ np.array([1.5 * sx, -0.4, -0.6]), (0.6, 1.0, 1.1), Rb), k=0.35)  # lats
    f.sub(Tube([tc + Rb @ np.array([0, 1.75, 1.6]), tc + Rb @ np.array([0, 1.85, 0.0]), tc + Rb @ np.array([0, 1.6, -1.4])], [0.14, 0.17, 0.14]), k=0.15)  # spine furrow
    f.sub(Tube([tc + Rb @ np.array([-0.05, -1.95, 1.3]), tc + Rb @ np.array([0, -1.95, 0.6])], [0.1, 0.1]), k=0.1)  # sternum line
    f.add(Box(tc + np.array([0, -1.65, -0.9]), (0.85, 0.3, 1.3), 0.2, Rb), k=0.15)  # apron bib
    # right arm raises the great hammer; left holds tongs on the anvil
    sh_r = tc + np.array([-2.3, -0.3, 1.3])
    el_r = sh_r + np.array([-0.8, -0.6, 1.8])
    hd_r = el_r + np.array([0.6, -0.4, 1.6])
    sh_l = tc + np.array([2.3, -0.3, 1.0])
    hd_l = an + np.array([1.6, -0.6, 3.6])
    el_l = (sh_l + hd_l) / 2 + np.array([0.6, -0.8, -1.0])
    for (sh, el, hd, sx) in ((sh_r, el_r, hd_r, -1), (sh_l, el_l, hd_l, 1)):
        f.add(Tube([sh, el, hd], [1.0, 0.75, 0.62]), k=0.35)
        f.add(Sphere(hd, 0.7), k=0.12)
        f.add(Ellipsoid(sh + np.array([0.15 * sx, 0, 0.1]), (1.05, 1.0, 0.95)), k=0.3)  # deltoid
        ua = el - sh
        Ru = _R(ua, (0, -1, 0))
        f.add(Ellipsoid(sh + ua * 0.55 + Ru @ np.array([0, 0.35, 0]), (0.72, 0.72, 0.95), Ru), k=0.25)  # biceps
        f.add(Ellipsoid(sh + ua * 0.45 - Ru @ np.array([0, 0.35, 0]), (0.7, 0.66, 1.0), Ru), k=0.25)  # triceps
        fa = hd - el
        Rl = _R(fa, (0, -1, 0))
        f.add(Ellipsoid(el + fa * 0.3 + Rl @ np.array([0.2 * sx, 0.15, 0]), (0.72, 0.68, 0.95), Rl), k=0.25)  # forearm
    f.add(Tube([hd_l, an + np.array([0.4, 0, 3.45])], [0.36, 0.34]), k=0.03)  # tongs
    # scars and burn scars on both arms (forearms burnt by the forge)
    _arm_marks(f, el_r, hd_r, 0.75, 0.62, rng, [(0.35, 180, 0.25, 50), (0.55, 140, 0.2, -40), (0.6, 250, 0.18, 30)],
               [(0.72, 200, 1.0), (0.45, 60, 0.8)])
    _arm_marks(f, sh_r, el_r, 1.0, 0.75, rng, [(0.3, 200, 0.3, 30), (0.42, 210, 0.22, 25)], [(0.65, 100, 0.8)])
    _arm_marks(f, el_l, hd_l, 0.75, 0.62, rng, [(0.3, 90, 0.25, -45), (0.5, 120, 0.2, 40)],
               [(0.62, 70, 1.0), (0.4, 300, 0.85), (0.8, 30, 0.7)])
    _arm_marks(f, sh_l, el_l, 1.0, 0.75, rng, [(0.5, 60, 0.3, 30)], [(0.35, 110, 0.9)])
    # the great sledge: a banded cross-peen head on a long haft
    hh = hd_r + np.array([-0.2, -1.6, 1.2])
    hb = hd_r + np.array([0.1, 0.5, -0.4])
    dh = _n(hh - hb)
    uh = _n(np.cross(dh, np.array([1.0, 0, 0])))  # head axis: +uh peen (up/back), -uh striking face
    f.add(Tube([hb, hh + dh * 0.5], [config.r_haft(0.4), config.r_haft(0.36)]), k=0.04)  # haft
    f.add(_cyl(hh - uh * 1.3, hh + uh * 0.3, 0.7, 0.14), k=0.03)  # poll
    f.add(_cyl(hh - uh * 1.5, hh - uh * 1.2, 0.6, 0.14), k=0.06)  # chamfered striking face
    f.add(_wedge(hh + uh * 0.2, uh, dh, 1.35, 0.7, config.fdm_pick(0.3, 0.4), 0.66), k=0.04)  # cross-peen wedge
    for s_ in (-1.05, -0.5):  # raised iron bands
        f.add(_cyl(hh + uh * (s_ - 0.15), hh + uh * (s_ + 0.15), 0.84, 0.13), k=0.07)
    f.add(_cyl(hh + dh * 0.5, hh + dh * 0.82, config.r_haft(0.36) + 0.04), k=0.03)  # haft end wedged through the eye
    # bald head with a single huge, blazing eye
    hc = tc + np.array([0, -1.5, 2.7])
    f.add(Tube([tc + np.array([0, -0.6, 1.8]), hc + np.array([0, 0.4, -0.7])], [1.05, 0.95]), k=0.4)
    f.add(Ellipsoid(hc, (1.5, 1.4, 1.6)), k=0.3)
    f.add(Ellipsoid(hc + np.array([0, -0.55, -1.05]), (1.2, 0.95, 0.7)), k=0.3)  # heavy jaw
    e = hc + np.array([0, -1.05, 0.3])
    f.sub(Sphere(e + np.array([0, -0.1, 0]), 1.08), k=0.18)  # deep socket
    f.add(Sphere(e, 0.98), k=0.02)  # the great eyeball, bulging out of the face
    f.add(Torus(e + np.array([0, -0.5, 0]), (0, 1, 0), 0.86, 0.17), k=0.05)  # lid rim round the eyeball
    f.add(Ellipsoid(e + np.array([0, -0.5, 0.82]), (1.0, 0.42, 0.24), rot_matrix(-20, 0, 0)), k=0.08)  # heavy upper lid
    f.add(Torus(e + np.array([0, -0.82, 0]), (0, 1, 0), 0.45, 0.09), k=0.03)  # iris ring
    f.sub(Sphere(e + np.array([0, -1.18, 0]), 0.36), k=0.03)  # pupil
    for j in range(12):  # blaze creases radiating from the socket
        a = math.radians(15 + 30 * j)
        if math.sin(a) > 0.9:
            continue  # the brow takes the top
        d = np.array([math.cos(a), 0, math.sin(a)])
        p0 = e + d * 1.38 + np.array([0, 0.2, 0])
        p1 = e + d * 1.75 + np.array([0, 0.65, 0])
        f.sub(Tube([p0, p1], [0.09, 0.07]), k=0.04)
    for sx in (-1, 1):  # scowling brow, a V over the eye
        f.add(Ellipsoid(hc + np.array([0.55 * sx, -1.15, 1.35]), (0.75, 0.45, 0.3), rot_matrix(0, 22 * sx, 0)), k=0.15)
    f.add(Ellipsoid(hc + np.array([0, -1.5, -0.85]), (0.5, 0.35, 0.28)), k=0.1)  # broad squat nose
    for sx in (-1, 1):
        f.sub(Sphere(hc + np.array([0.22 * sx, -1.72, -0.98]), 0.12), k=0.03)  # flared nostrils
    f.sub(Ellipsoid(hc + np.array([0, -1.45, -1.35]), (0.6, 0.25, 0.14 if rf(0.14) == 0.14 else 0.2)), k=0.04)  # scowl
    for j in range(9):  # wild hair at the back
        a = math.radians(-100 + 25 * j)
        d = np.array([math.sin(a), math.cos(a), 0])
        p = hc + d * 1.25 + np.array([0, 0.3, 0.3])
        f.add(Cone(p, p + d * 1.0 + np.array([0, 0.6, -0.8]), 0.5, rf(0.28)), k=0.12)
    tops = [hh + uh * 1.55, hh - uh * 1.48, hh + dh * 0.82]
    HEAD_TOP = float(max(p[2] for p in tops) + 0.6 - H)
    # ---- FDM growth and clip to the base
    if config.FDM:
        f.d = (f.d - 0.2).astype(np.float32)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        big = [p for p in parts if p.volume() > 1.0]
        m = big[0]
        for p in big[1:]:
            m = m + p
    base, _ = textured_base(META["diam"], "rocky", seed=seed)
    return base + m


def measure_height(m):
    """Top of the raised hammer above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ippon_datara.py",
#  "items": [
#   {"id": "detail:ippon_datara", "name": "Ippon-datara", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 17.0, "preview": "dnd-minis/previews/detail/ippon_datara.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["giant"],
#     "environment": ["arctic", "mountain"],
#     "features": ["burn scars", "forge", "muscled arms", "one huge eye", "one leg", "scars", "slag run", "star-burst sparks", "tuyeres"],
#     "gear": ["anvil", "foot-bellows", "leather apron", "tatara furnace", "tongs"],
#     "origin": ["japanese"],
#     "pose": ["standing on one leg, hammer raised over the anvil"],
#     "race": ["ippon_datara"],
#     "role": ["smith spirit"],
#     "weapons": ["cross-peen sledge hammer"]}}
#  ]}
# ///
