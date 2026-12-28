"""Cleric: armoured battle-priest with a flanged mace raised beside the right shoulder and a heater shield
bearing a sun on the left forearm (port of the Dwarf Cleric detail pass, #22, onto any race).

A broad stance. A mail hauberk to the knee (ring relief on the skirt, the sleeves and over the shoulders)
under a barrel-chested cuirass (front and back plates, a plackart over the belly, a rolled neck edge); a
cleric's tabard hangs over it front and back from the neck to below the belt (stiff edges widening to the
hem, a hem bead, slanting drape folds, a sun embroidered on the front skirt); a wide belt with a large
buckle; plate pauldrons (a dome with a rolled edge and three half lames); gauntlets with flared cuffs and
lames over the backs of the hands; plate greaves and fan-winged poleyns over heavy boots. The holy symbol is
a domed medallion (rolled rim, a rayed sun in relief, a bail) on a chain of alternating links round the
neck. Mace: a wrapped haft, a collared pommel, six bevelled flanges on a collared core and a top spike.
Shield: a bowed heater shield with a rolled rim and a raised sun. Headgear: a riveted spangenhelm skull cap
(four riveted ridges, a finial boss, a nasal bar unless the race has a muzzle) with hinged cheek guards;
the face stays open. Base: a closed prayer book behind the right heel.
"""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Box, Cone, Ellipsoid, Sphere
from detailed.arms import Plate
from detailed.biped import grad, lerp, tube
from detailed.canine import _basis, _n
from detailed.dwarf import belt_top, cheek_guard, heavy_boot, skull_cap, wide_belt
from detailed.dwarf_cleric import cuirass, greaves, prayer_book
from detailed.folk import Dress, Torus, cloth_noise
from detailed.goblin_boss import Disc
from detailed.human import Inter, Plane, arm_ops, grip_wrap, leg_ops, torso_ops
from detailed.tailor import mail_texture, shell_panel, surface_path

from heroes.core import ClassKit
from heroes.headgear import fitted
from heroes import parts

MACE_UP = _n((-0.32, 0.3, 1.0))
H_LO, H_HI = 1.8, 5.2
TAGS = {"role": "cleric", "weapons": ["flanged mace"], "gear": ["heater shield", "holy symbol", "chain", "belt",
                                                                "tabard", "prayer book"],
        "armor": "mixed", "features": ["helm", "cheek guards", "cuirass", "mail hauberk", "greaves", "boots"],
        "pose": "broad stance"}


def sun_poly(r0, r1, n=12, phase=0.0):
    """Outline of a rayed sun: n points alternating between radii r1 (ray tips) and r0."""
    out = []
    for i in range(2 * n):
        a = phase + math.pi * i / n
        r = r1 if i % 2 == 0 else r0
        out.append((r * math.cos(a), r * math.sin(a)))
    return out


def heater_shield_sun(f, c, nrm, up_hint, size=1.0):
    """Bowed heater shield with a rolled rim and a raised sun (disc and twelve rays). Returns (frame, t)."""
    c, nrm = np.asarray(c, float), _n(nrm)
    M = _basis(nrm, up_hint)
    a_, b_ = M[:, 0], M[:, 1]
    t = config.fdm_pick(0.9, 1.25)
    rf = config.r_feature
    w, hh = 3.6 * size, 4.3 * size
    poly = [(-w, hh), (w, hh)]
    poly += [(w * math.cos(th), 0.9 * size - 5.2 * size * math.sin(th)) for th in np.linspace(0, math.pi / 2, 8)]
    poly += [(-w * math.cos(th), 0.9 * size - 5.2 * size * math.sin(th)) for th in np.linspace(math.pi / 2, 0, 9)[1:]]
    plate = Plate(c, a_, b_, poly, t, rr=0.2)
    bow = Sphere(c - nrm * (30.0 - t / 2 - 0.15), 30.0)
    f.add(Inter(plate, bow, 0.05), k=0.0)
    W = lambda x, y, z=0.0: c + a_ * x + b_ * y + nrm * z
    ring = [W(x, y) for x, y in poly] + [W(*poly[0])]
    tube(f, ring, max(t * 0.6, rf(0.4)), k=0.05)
    zf = t / 2 + 0.35
    te = config.fdm_pick(0.45, 0.75)
    sc = W(0, 0.7 * size, zf)
    f.add(Plate(sc - nrm * 0.3, a_, b_, sun_poly(1.1 * size, 2.3 * size, 12), te * 0.7 + 0.3, rr=0.08), k=0.04)  # rays, rooted in the bowed face
    f.add(Disc(sc + nrm * te * 0.35, nrm, 1.05 * size, te, rr=0.12), k=0.04)  # disc
    if not config.FDM:
        f.add(Torus(sc + nrm * te * 0.85, nrm, 0.62 * size, 0.1), k=0.02)
    return M, t


def sun_medallion(f, hero, c_hint):
    """Domed medallion with a rolled rim, a rayed sun in relief and a bail, on a chain of alternating links
    (a cord on FDM) round the neck."""
    J, s = hero.J, hero.s
    rf = config.r_feature
    up_c, side_c = hero.up_c, hero.side_c
    fwd_xy = _n(hero.fwd_c * np.array([1, 1, 0]))
    q0 = f.surface_point(c_hint - fwd_xy * 3.0 * s * hero.girth, fwd_xy, t_max=10.0 * s * hero.girth)
    if q0 is None:
        return
    nq = _n(fwd_xy * 0.85 + grad(f, q0) * 0.15)
    Mh = _basis(nq, up_c)
    ah, bh = Mh[:, 0], Mh[:, 1]
    R0 = 1.15 * max(0.8, s)
    td = config.fdm_pick(0.5, 0.7)
    dc = q0 + nq * (td / 2 + 0.05)
    f.add(Disc(dc, nq, R0, td, rr=0.15), k=0.06)
    f.add(Torus(dc + nq * td * 0.35, nq, R0 - 0.08, rf(0.15)), k=0.03)
    zf = dc + nq * (td / 2)
    te = config.fdm_pick(0.28, 0.4)
    f.add(Plate(zf + nq * te / 2, ah, bh, sun_poly(0.42 * R0, 0.85 * R0, 8, math.pi / 8), te, rr=0.04), k=0.02)
    f.add(Disc(zf + nq * te, nq, 0.38 * R0, te, rr=0.06), k=0.02)
    bail = dc + bh * (R0 + 0.2)
    f.add(Torus(bail, ah, 0.32, rf(0.13)), k=0.03)
    for sx in (-1, 1):
        a0 = bail + bh * 0.2
        a1 = J["neck"] + side_c * sx * 1.35 * s * hero.girth - up_c * 0.3 * s
        mid = lerp(a0, a1, 0.5) + side_c * sx * 0.6 * s
        path = []
        for i in range(13):
            t_ = i / 12
            pp = (1 - t_) ** 2 * a0 + 2 * (1 - t_) * t_ * mid + t_ * t_ * a1
            qq = f.surface_point(pp - fwd_xy * 2.5 * s, fwd_xy, t_max=6.0 * s)
            if qq is not None:
                path.append(qq + grad(f, qq) * 0.12)
        if len(path) < 3:
            continue
        if config.FDM:
            tube(f, path, 0.5, k=0.04)
            continue
        L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(path, axis=0), axis=1))]
        for j, u in enumerate(np.arange(0.1, L[-1], 0.62)):
            i = min(np.searchsorted(L, u, side="right") - 1, len(path) - 2)
            if L[i + 1] - L[i] > 1.3:  # a gap in the surface path: no link hanging in the air
                continue
            tt = (u - L[i]) / max(L[i + 1] - L[i], 1e-6)
            c = lerp(path[i], path[i + 1], tt)
            ax = _n(path[i + 1] - path[i])
            ng = grad(f, c)
            ring_ax = ng if j % 2 == 0 else _n(np.cross(ax, ng))
            ring_ax = _n(ring_ax - ax * (ring_ax @ ax))
            f.add(Torus(c - ng * 0.08, ring_ax, 0.36, rf(0.1)), k=0.02)


def tabard_sun(f, hero, z_top, z_hem):
    """Tabard: front and back panels grown off the armour (stiff edges), a hem bead, slanting drape folds,
    a sun embroidered on the front skirt."""
    J, s = hero.J, hero.s
    pel, cc = J["pelvis"], J["chest"]
    rf = config.r_feature
    fwd_c, side_c = hero.fwd_c, hero.side_c
    t = config.fdm_pick(0.55, 0.9)
    gi = hero.girth
    hw = lambda Z: (1.35 * s + 0.8 * s * np.clip((z_top - 1.0 * s - Z) / (7.0 * s), 0.0, 1.0)) * gi

    def mk(front):
        def region(X, Y, Z):
            X, Y, Z = np.broadcast_arrays(X, Y, Z)
            q = np.stack([X - cc[0], Y - cc[1], Z - cc[2]], -1)
            fw, sd = q @ fwd_c, q @ side_c
            fwd_term = -(fw - 0.3) if front else (fw + 0.3)
            return np.maximum.reduce([z_hem - Z, Z - z_top, fwd_term, np.abs(sd) - hw(Z)])
        return region
    R = 9.0 * s * gi
    lo, hi = np.array([cc[0] - R, cc[1] - R, z_hem - 1]), np.array([cc[0] + R, cc[1] + R, z_top + 1])
    for front in (True, False):
        shell_panel(f, t, mk(front), lo, hi, k=0.05)
    zb = belt_top(J, config.fdm_min(1.15, 1.5))
    for front in (True, False):
        dxy = _n((fwd_c if front else -fwd_c) * np.array([1, 1, 0]))
        hem = []
        for u in np.linspace(-1.0, 1.0, 11):
            q = f.surface_point(np.array([pel[0], pel[1], z_hem + 0.2]) + side_c * u * (hw(z_hem) - 0.15), dxy, t_max=8.0 * s * gi)
            if q is not None:
                hem.append(q)
        if len(hem) > 3:
            tube(f, hem, rf(config.fdm_pick(0.22, 0.45)), k=0.05)
        if not config.FDM:
            for u in (-0.62, 0.62):
                rays = [(np.array([pel[0], pel[1], z]) + side_c * (u * 1.75 * s * gi + 0.15 * (zb - 1.6 * s - z)), dxy)
                        for z in np.linspace(zb - 1.6 * s, z_hem + 0.5 * s, 7)]
                pts = surface_path(f, rays, t_max=8.0 * s * gi)
                for a_, b_ in zip(pts[:-1], pts[1:]):
                    f.sub(Cone(a_, b_, 0.09), k=0.05)
    zc = 0.5 * (zb - 1.0 * s + z_hem) + 0.2 * s
    q = f.surface_point(np.array([pel[0], pel[1], zc]), _n(fwd_c * np.array([1, 1, 0])), t_max=8.0 * s * gi)
    if q is not None:
        nq = grad(f, q)
        Ma = _basis(nq, (0, 0, 1.0))
        r = 0.95 * s
        f.add(Plate(q + nq * 0.05, Ma[:, 0], Ma[:, 1], sun_poly(0.5 * r, r, 10), config.fdm_pick(0.3, 0.45), rr=0.06), k=0.03)


class Cleric(ClassKit):
    KEY = "cleric"
    NAME = "Cleric"
    RUST = True
    HEADGEAR = ("skullcap", "none")
    BASE = "flagstone"
    TAGS = TAGS

    def stance(self, hero):
        return {"pelvis_rot": (0, 0, -12), "chest_rot": (4, 0, -6), "head_rot": (-2, 0, 14),
                "toe": {1: (0.35, -1.0, 0), -1: (-0.35, -1.0, 0)},
                "knee_pole": {1: (0.35, -1.0, 0.0), -1: (-0.35, -1.0, 0.0)},
                "elbow_pole": {1: (1.0, 0.1, -0.7), -1: (-1.0, 0.5, -0.6)},
                "feet": {1: (2.13, -1.6), -1: (-2.21, 1.4)}, "crouch": 0.96, "pelvis_xy": (0.0, 0.0),
                "hands": {1: (-0.74, -3.6, -6.4), -1: (-0.9, -3.4, -4.2)}}

    def setup(self, hero):
        J, s, gi = hero.J, hero.s, hero.girth
        pel = J["pelvis"]
        self.zt = pel[2] + 1.0 * s
        self.hauberk = Dress((pel[0], pel[1] + 0.05, 0), 3.5 * s * gi, 2.7 * s * gi, self.zt, J[("knee", 1)][2] + 0.6 * s,
                             flare=0.2, folds=(0.12, 12), hem_amp=0.12, bead=config.fdm_pick(0.3, 0.55), seed=hero.seed)
        self.ms = min(1.0, 0.55 + 0.45 * s)  # mace size
        rh = J[("hand", -1)]
        hero.extents.append(rh + MACE_UP * (H_HI + 3.5) * self.ms)

    def body_ops(self, hero):
        J = hero.J
        b = hero.body["bulk"]
        ops = torso_ops(J, belly=0.3 + hero.body["belly"], chest_mul=1.15 * hero.body["chest_mul"])
        det = []
        for sx in (-1, 1):
            ops += arm_ops(J, sx, sleeve=1.16 * b)
            ops += leg_ops(J, sx, trouser=1.08 * b)
            bo, de = parts.footwear(hero, sx, "boots", top=0.55)
            ops += bo
            det += de
        return ops, det

    def prims(self, hero):
        return [("add", self.hauberk, 0)]

    def dress(self, f, hero):
        J, s = hero.J, hero.s
        up_c, fwd_c, Rc = hero.up_c, hero.fwd_c, hero.Rc
        pel, rf = J["pelvis"], config.r_feature
        b = hero.body["bulk"]
        for sx in (-1, 1):
            if not hero.race.FEET:
                heavy_boot(f, J, sx, hero.g)
            greaves(f, J, sx, s)
        pitch, amp = config.fdm_pick(0.82, 1.3), config.fdm_pick(0.075, 0.11)
        for sx in (-1, 1):
            sh, el, wr = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
            for a, bb in ((sh, el), (el, wr)):
                ax = _n(bb - a)

                def where(X, a=a, bb=bb, ax=ax, first=a is sh):
                    q = X - a
                    tt = (q @ ax) / float(np.linalg.norm(bb - a))
                    perp = np.linalg.norm(q - np.outer(q @ ax, ax), axis=1)
                    return (tt > (0.5 if first else 0.05)) & (tt < 1.1) & (perp < 1.8 * s * b)
                mail_texture(f, where, a, ax, -up_c if sx < 0 else up_c, pitch, amp)
        f.apply(self.hauberk, "add", 0.3)
        mail_texture(f, lambda X: (X[:, 2] < self.zt - 0.2) & (X[:, 2] > self.hauberk.zb - 0.6)
                     & (np.hypot(X[:, 0] - pel[0], X[:, 1] - pel[1]) < 6.5 * s * hero.girth),
                     (pel[0], pel[1], 0), (0, 0, 1.0), (0, 1.0, 0), pitch, amp)
        cc = J["chest"]
        mail_texture(f, lambda X: (X[:, 2] > cc[2] + 1.0 * s) & (X[:, 2] < J["neck"][2] + 0.6)
                     & (np.linalg.norm(X - cc, axis=1) < 6.5 * s * hero.girth), cc, up_c, fwd_c, pitch, amp)
        cloth_noise(f, J, hero.seed, amp=0.03, cell=1.3,
                    keep_clear=[(J["head"], 3.8 * hero.hs), (J[("hand", -1)], 2.0), (J[("hand", 1)], 2.0)])
        z_neck = cuirass(f, J)
        tabard_sun(f, hero, z_neck - 0.35 * s, self.hauberk.zb + 1.0 * s)
        wide_belt(f, J)
        for sx in (-1, 1):  # pauldrons: a dome with a rolled edge, three half lames
            sh, el = J[("sh", sx)], J[("elbow", sx)]
            ax = _n(el - sh)
            out = _n(Rc @ np.array([sx * 1.0, 0, 0.45]))
            dc = sh + out * 0.35 * s + up_c * 0.3 * s
            f.add(Ellipsoid(dc, np.array([2.0, 2.05, 1.3]) * s * b, _basis(out, fwd_c)), k=0.12)
            f.add(Torus(dc + out * 0.55 * s * b, out, 1.92 * s * b, rf(0.24)), k=0.06)
            for k_ in range(3):
                c0 = sh + ax * (1.05 + 0.68 * k_) * s + out * 0.15 * s
                rr = (1.62 - 0.1 * k_) * s * 1.1 * b
                half = Plane(c0, -_n(out - ax * (out @ ax)))
                f.add(Inter(Cone(c0 - ax * 0.32 * s, c0 + ax * 0.36 * s, rr + 0.08, rr + 0.02), half), k=0.12)
                f.add(Inter(Torus(c0 + ax * 0.33 * s, ax, rr - 0.03, rf(0.12)), half), k=0.12)
                if k_ == 0:
                    q = f.surface_point(c0, out, t_max=3.0 * b)
                    if q is not None:
                        f.add(Sphere(q, rf(0.2)), k=0.03)
        for sx in (-1, 1):
            el, wr = J[("elbow", sx)], J[("wrist", sx)]
            axf = _n(wr - el)
            f.add(Cone(wr - axf * 1.15 * s, wr + axf * 0.2 * s, 1.3 * s * b, 0.9 * s * b), k=0.08)
            f.add(Torus(wr - axf * 1.1 * s, axf, 1.26 * s * b, rf(0.16)), k=0.03)
        z_belt = belt_top(J, config.fdm_min(1.15, 1.5))
        zc = max(cc[2] - 0.6 * s, z_belt + 1.4 * s)
        sun_medallion(f, hero, np.array([cc[0], cc[1], zc]))

    def headgear(self, f, hero, P):
        if hero.cover != "skullcap":
            return
        J2, P2 = fitted(hero)
        hs, rf = J2["hs"], config.r_feature
        for op, q, k in skull_cap(J2, P2):
            f.apply(q, op, k)
        c, r = np.array([0, 0.25, 0.6]), np.array([2.55, 2.75, 2.5])
        for phi in np.radians([0, 90, 180, 270]):
            pts = [P2(c + r * np.array([math.cos(el) * math.sin(phi), -math.cos(el) * math.cos(phi), math.sin(el)]) * 1.01)
                   for el in np.linspace(0.12, 1.45, 9)]
            tube(f, pts, rf(0.24 * hs), k=0.06)
            if not config.FDM:
                for q in pts[1:7:2]:
                    f.add(Sphere(q + _n(q - P2(c)) * 0.2 * hs, rf(0.17 * hs)), k=0.03)
        f.add(Sphere(P2(c + np.array([0, 0, r[2] * 1.02])), 0.42 * hs), k=0.12)
        if not hero.has("muzzle"):
            a, b = np.array(P2((0, -2.62, 0.95))), np.array(P2((0, -2.98, -0.42)))
            v = _n(b - a)
            side = hero.Rh @ np.array([1.0, 0, 0])
            nrm = _n(np.cross(v, side))
            if nrm @ (hero.Rh @ np.array([0, -1.0, 0])) < 0:
                nrm = -nrm
            M = np.stack([side, nrm, v], 1)
            L = float(np.linalg.norm(b - a))
            f.add(Box(lerp(a, b, 0.5), (config.fdm_min(0.26 * hs, 0.55), config.fdm_pick(0.3, 0.5), L / 2), 0.1, M), k=0.06)
            f.add(Box(b - v * 0.1, (config.fdm_min(0.36 * hs, 0.6), config.fdm_pick(0.32, 0.5), 0.22), 0.12, M), k=0.04)
        for sx in (-1, 1):
            op, q, k = cheek_guard(J2, P2, sx)
            f.apply(q, op, k)

    def hands(self, f, hero):
        J, s, race = hero.J, hero.s, hero.race
        rf = config.r_feature
        rh, lh = J[("hand", -1)], J[("hand", 1)]
        up, ms = MACE_UP, self.ms
        rhh = config.r_haft(0.45)
        f.add(Cone(rh - up * H_LO * ms, rh + up * H_HI * ms, rhh), k=0.05)
        grip_wrap(f, rh + up * 0.2, up, 2.6 * ms, rhh, turns=5, s=s)
        f.add(Sphere(rh - up * H_LO * ms, 0.6 * ms), k=0.05)
        f.add(Torus(rh - up * (H_LO - 0.45) * ms, up, rhh + 0.1, rf(0.16)), k=0.04)
        top = rh + up * H_HI * ms
        f.add(Cone(top - up * 0.3 * ms, top + up * 2.4 * ms, 0.62 * ms, 0.55 * ms), k=0.06)
        f.add(Torus(top - up * 0.15 * ms, up, 0.68 * ms, rf(0.22)), k=0.05)
        f.add(Torus(top + up * 2.35 * ms, up, 0.6 * ms, rf(0.18)), k=0.05)
        Ub = _n(np.cross(up, (0, -1.0, 0)))
        Vb = np.cross(up, Ub)
        ft = config.fdm_pick(0.62, 1.0)
        for a in np.radians(np.arange(0, 360, 60) + 15):
            d = math.cos(a) * Ub + math.sin(a) * Vb
            f.add(Plate(top, d, up, [(0.2 * ms, 0.15 * ms), (1.15 * ms, 0.55 * ms), (1.25 * ms, 1.45 * ms),
                                     (1.05 * ms, 2.0 * ms), (0.2 * ms, 2.25 * ms)], ft, rr=0.1), k=0.05)
        f.add(Cone(top + up * 2.4 * ms, top + up * 3.1 * ms, 0.42 * ms, rf(0.18)), k=0.06)
        back_r = (-0.75, 0.0, -0.3)
        fb, fd = race.fist(hero, rh, up, back_r, rh=rhh)
        for op, q, k in fb + fd:
            f.apply(q, op, k)
        race.hand_detail(f, hero, rh, up, back_r)
        sh_n = _n((0.3, -1.0, 0.05))
        el, wr = J[("elbow", 1)], J[("wrist", 1)]
        fa = lerp(el, wr, 0.6)
        size = min(1.0, 0.5 + 0.5 * s)
        sc_c = fa + sh_n * (0.95 * s * hero.body["bulk"] + config.fdm_pick(0.9, 1.25) / 2 - 0.1) + hero.side_c * 1.4 * s
        sc_c = parts.keep_on_base(hero, sc_c, 4.6 * size)
        heater_shield_sun(f, sc_c, sh_n, (0, 0, 1.0), size=size)
        back_l = _n(np.cross(sh_n, (0, 0, 1.0))) * -1.0
        fb, fd = race.fist(hero, lh, (0.05, 0.1, 1.0), back_l, rh=0.4)
        for op, q, k in fb + fd:
            f.apply(q, op, k)
        race.hand_detail(f, hero, lh, (0.05, 0.1, 1.0), back_l)
        parts.gauntlet_lames(f, hero, [(rh, back_r, -1), (lh, back_l, 1)])
        # prayer book on the flagstones behind the right heel
        an = J[("ankle", -1)]
        bx, by = an[0] - 3.2, an[1] + 3.0
        rr = math.hypot(bx, by)
        lim = hero.R_top - 2.2
        if rr > lim:
            bx, by = bx * lim / rr, by * lim / rr
        prayer_book(f, (bx, by), math.radians(-35), hero.H)


KIT = Cleric()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/classes/cleric.py", "class": {"key": "cleric", "name": "Cleric"}}
# ///
