"""Paladin: knight in full plate standing square in salute, a longsword held upright before the face, a heater
shield with a cross pattee on the left forearm (port of the Dragonborn Paladin detail pass, #27, onto any
race; the race supplies the head, and tails, scales and claws where it has them).

Armour: a breastplate grown over the torso with a medial ridge, a rolled trim at the waist and an engraved
line above it; a two-lame gorget; pauldrons of a square-cut cap with a rolled rim and four flaring, riveted
lames over the top and outside of the arm; vambraces with rolled cuffs and rounded elbow cops; cuisses over
the front and outside of the thighs with rolled lower edges, winged poleyns, closed greaves with rolled
lower edges and four overlapping sabaton lames on each foot. A belt with a buckle; a tabard hanging front
and back from the belt to below the knees in deep folds, a raised diamond badge on the front panel; a cloak
with irregular folds deepening toward a rolled hem, a yoke sloping up to a rolled collar, a round clasp on
each shoulder. Longsword: bevelled blade with a fuller, ricasso, cross-guard with swept wing tips, a raised
langet, wrapped grip and wheel pommel. Shield: a flat-topped heater with a rolled rim and a raised cross
pattee with a sunken boss. The head is bare to show the race. Flagstone base.
"""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Box, Cone, Ellipsoid, Sphere
from detailed.arms import Plate, longsword
from detailed.biped import grad, lerp, tube
from detailed.bugbear import Drape
from detailed.canine import _basis, _n
from detailed.folk import Torus, cloth_noise
from detailed.goblin_boss import Disc
from detailed.hooded_stranger import Cloak
from detailed.human import Inter, Plane, Union, add_strap, arm_ops, leg_ops, surface_ring, torso_ops
from detailed.tailor import groove_line, ridge_line, shell_panel

from heroes.core import ClassKit
from heroes import parts

SWORD_UP = (0.0, 0.06, 1.0)
BLADE = 11.0
GRIP = 2.0
HEATER = [(-3.3, 3.5), (3.3, 3.5), (3.3, 1.0), (2.95, -1.5), (2.0, -3.5), (0.0, -5.1), (-2.0, -3.5), (-2.95, -1.5), (-3.3, 1.0)]
TAGS = {"role": "paladin", "weapons": ["longsword"], "gear": ["heater shield", "tabard", "belt"], "armor": "plate",
        "features": ["cloak", "pauldrons", "gorget", "breastplate", "greaves", "sabatons"], "pose": "saluting"}


def pattee(r, w0=0.45, w1=1.15):
    """Cross pattee outline: four arms flaring from half-width w0 at the centre to w1 at radius r."""
    ring = []
    for k in range(4):
        ca, sa = math.cos(k * math.pi / 2), math.sin(k * math.pi / 2)
        ring += [(x * ca - y * sa, x * sa + y * ca) for x, y in ((w0, -w0), (r, -w1), (r, w1))]
    return ring


def heater_cross(f, c, nrm, up_hint, size=1.0):
    """Heater shield at c facing nrm: rolled rim and a raised cross pattee with a sunken boss."""
    nrm = _n(nrm)
    v = _n(np.asarray(up_hint, float) - nrm * (np.asarray(up_hint, float) @ nrm))
    u = np.cross(v, nrm)
    t = config.fdm_pick(0.85, 1.2)
    rf = config.r_feature
    poly = [(x * size, y * size) for x, y in HEATER]
    f.add(Plate(c, u, v, poly, t, rr=0.2), k=0.0)
    front = c + nrm * t / 2
    W = lambda x, y, z=0.0: front + u * x + v * y + nrm * z
    rim = []
    pts = poly + poly[:1]
    for (x0, y0), (x1, y1) in zip(pts[:-1], pts[1:]):
        for tt in np.linspace(0, 1, 4, endpoint=False):
            rim.append(W((x0 + (x1 - x0) * tt) * 0.95, (y0 + (y1 - y0) * tt) * 0.95 - 0.08, 0.0))
    rim.append(rim[0])
    tube(f, rim, max(t * 0.5, rf(0.35)), k=0.05)
    et = config.fdm_pick(0.55, 0.9)
    f.add(Plate(W(0, 0.2 * size, et / 2 - 0.15), u, v, pattee(2.35 * size, 0.42 * size, 1.0 * size), et, rr=0.1), k=0.04)
    f.add(Disc(W(0, 0.2 * size, et - 0.1), nrm, 0.62 * size, config.fdm_pick(0.35, 0.6), rr=0.1), k=0.03)
    if not config.FDM:
        f.sub(Sphere(W(0, 0.2 * size, et + 0.18), 0.32 * size), k=0.04)
    return u, v


class Paladin(ClassKit):
    KEY = "paladin"
    NAME = "Paladin"
    RUST = True
    HEADGEAR = ("none",)
    BASE = "flagstone"
    TAGS = TAGS

    def stance(self, hero):
        return {"pelvis_rot": (0, 0, -4), "chest_rot": (-2, 0, -4), "head_rot": (0, 0, 0),
                "toe": {1: (0.3, -0.95, 0), -1: (-0.3, -0.95, 0)},
                "knee_pole": {1: (0.15, -1.0, 0.0), -1: (-0.15, -1.0, 0.0)},
                "elbow_pole": {1: (1.0, 0.4, -0.5), -1: (-1.0, 0.2, -0.8)},
                "feet": {1: (2.17, -1.13), -1: (-2.17, 0.38)}, "crouch": 0.971, "pelvis_xy": (0.0, 0.71),
                "hands": {1: (0.68, -2.03, -10.57), -1: (3.7, -5.6, -3.9)}}

    def setup(self, hero):
        J, s, gi = hero.J, hero.s, hero.girth
        pel = J["pelvis"]
        self.zt = pel[2] + 1.0 * s
        self.z_sh = J["chest"][2] + 2.6 * s
        self.cloak = None
        if not hero.has("no_cloak"):
            self.cloak = Cloak((pel[0] - 0.1 * s, pel[1] + 1.2 * s, 0), 4.1 * s * gi, 2.95 * s * gi, self.z_sh, hero.g + 2.3 * s,
                               config.fdm_pick(1.15, 1.5), flare=0.13, open0=1.4, open1=1.6, folds=(0.5 * min(1.0, s), 12),
                               hem_amp=0.22, vent=0.0, yaw=4)
        self.sax = _n(SWORD_UP)
        self.blade = BLADE * min(1.0, 0.55 + 0.45 * s)
        rh = J[("hand", -1)]
        self.tip = rh + self.sax * (self.blade + 0.9 + GRIP / 2)
        hero.extents.append(self.tip + self.sax)

    def body_ops(self, hero):
        J = hero.J
        b = hero.body["bulk"]
        ops = torso_ops(J, chest_mul=1.12 * hero.body["chest_mul"], belly=hero.body["belly"])
        det = []
        for sx in (-1, 1):
            ops += arm_ops(J, sx, sleeve=1.12 * b)
            ops += leg_ops(J, sx, trouser=1.1 * b)
            bo, de = parts.footwear(hero, sx, "boots", top=0.45, cuff=False)
            ops += bo
            det += de
        return ops, det

    def prims(self, hero):
        return [("add", self.cloak, 0)] if self.cloak is not None else []

    def dress(self, f, hero):
        J, s, gi = hero.J, hero.s, hero.girth
        Rp, Rc, up_c, fwd_c = hero.Rp, hero.Rc, hero.up_c, hero.fwd_c
        pel, rf, zt = J["pelvis"], config.r_feature, self.zt
        b = hero.body["bulk"]
        rh, lh = J[("hand", -1)], J[("hand", 1)]
        arms = [(J[("sh", sx)], J[("elbow", sx)]) for sx in (-1, 1)]
        neck_c = J["neck"]

        def bp_region(X, Y, Z):
            X, Y, Z = np.broadcast_arrays(X, Y, Z)
            d = np.maximum((zt + 0.9 * s) - Z, 1.5 * s - np.sqrt((X - neck_c[0]) ** 2 + (Y - neck_c[1]) ** 2))
            return np.maximum(d, Z - (neck_c[2] - 0.4 * s))

        def taper(X, Y, Z):
            X, Y, Z = np.broadcast_arrays(X, Y, Z)
            w_ = np.ones(X.shape)
            for c, e in arms:
                ab = e - c
                tt = np.clip(((X - c[0]) * ab[0] + (Y - c[1]) * ab[1] + (Z - c[2]) * ab[2]) / float(ab @ ab), -0.3, 1.0)
                dd = np.sqrt((X - c[0] - ab[0] * tt) ** 2 + (Y - c[1] - ab[1] * tt) ** 2 + (Z - c[2] - ab[2] * tt) ** 2)
                w_ = np.minimum(w_, np.clip((dd - 1.9 * s * b) / 0.8, 0.0, 1.0))
            return w_
        R = 7.0 * s * gi
        shell_panel(f, config.fdm_pick(0.5, 0.65), bp_region, np.array([pel[0] - R, pel[1] - R, zt]),
                    np.array([pel[0] + R, pel[1] + R, neck_c[2] - 0.2 * s]), k=0.06, taper=taper)
        med = [f.surface_point(hero.Pc((0, 0.2, z)), fwd_c, t_max=6.0 * s * gi) for z in np.linspace(-2.6, 2.0, 8)]
        ridge_line(f, [q for q in med if q is not None], rf(0.25), k=0.1)
        wz = np.array([pel[0], pel[1], zt + 1.0 * s])
        trim = surface_ring(f, wz, Rp @ np.array([0, 0, 1.0]), Rp @ np.array([0, -1.0, 0]), 0.3, n=44, out=0.05, t_max=8.0 * s * gi)
        if trim:
            tube(f, trim + trim[:1], rf(0.3), k=0.08)
        if not config.FDM:
            eng = surface_ring(f, wz + np.array([0, 0, 0.75 * s]), Rp @ np.array([0, 0, 1.0]), Rp @ np.array([0, -1.0, 0]), 0.0, n=44,
                               t_max=8.0 * s * gi)
            if eng:
                groove_line(f, eng + eng[:1], r=0.07, k=0.03, sink=0.02, max_gap=1.6)
        for dz, r in ((0.55, 2.35), (1.25, 2.0)):  # gorget
            c0 = J["neck"] - up_c * (1.6 - dz) * s
            hl = config.fdm_pick(0.35, 0.6) * max(0.75, s)
            f.add(Cone(c0 - up_c * hl, c0 + up_c * hl, r * s * gi, (r - 0.2) * s * gi), k=0.08)
            f.add(Torus(c0 + up_c * hl, up_c, (r - 0.2) * s * gi, rf(0.18)), k=0.04)
        # belt and tabard
        bc0 = np.array([pel[0], pel[1], zt + 0.35 * s])
        belt = surface_ring(f, bc0, Rp @ np.array([0, 0, 1.0]), Rp @ np.array([0, -1.0, 0]), 0.4, n=44, out=0.1, t_max=8.0 * s * gi)
        add_strap(f, belt, bc0, config.fdm_min(0.75 * s, 1.3), config.fdm_min(0.42, 1.0), k=0.1)
        if belt:
            parts.buckle(f, min(belt, key=lambda q: q @ (Rp @ np.array([0, 1.0, 0]))), s)
        kz = J[("knee", 1)][2] - 1.6 * s
        tt_ = config.fdm_pick(0.8, 1.35)
        qf = f.surface_point(np.array([pel[0], pel[1], zt]), (0, -1.0, 0), t_max=8.0 * s * gi)
        qb = f.surface_point(np.array([pel[0], pel[1], zt]), (0, 1.0, 0), t_max=8.0 * s * gi)
        yf = qf[1] if qf is not None else pel[1] - 3.0 * s
        yb = qb[1] if qb is not None else pel[1] + 3.0 * s
        f.add(Drape(pel[0], 1.75 * s * gi, 2.0 * s * gi, yf - 0.35, yf - 0.95 * s, zt + 0.2 * s, kz, tt_, hero.seed + 40,
                    lam=2.1 * s, fold=0.42 * s, phase=0.3), k=0.1)
        if not hero.has("tail"):
            f.add(Drape(pel[0], 1.85 * s * gi, 2.1 * s * gi, yb + 0.35, yb + 1.2 * s, zt + 0.2 * s, kz + 0.6 * s, tt_,
                        hero.seed + 41, lam=2.1 * s, fold=0.42 * s, phase=1.4), k=0.1)
        q = f.surface_point(np.array([pel[0], yf - 0.6, zt - 3.0 * s]) + np.array([0, 2.0, 0]), (0, -1.0, 0), t_max=4.0)
        if q is not None:  # diamond badge on the front panel
            nq = grad(f, q)
            Md = np.stack([_n(np.array([1.0, 0, 0]) - nq * nq[0]), np.array([0, 0, 1.0]), nq], 1) @ np.array(
                [[math.cos(math.pi / 4), -math.sin(math.pi / 4), 0], [math.sin(math.pi / 4), math.cos(math.pi / 4), 0], [0, 0, 1]])
            f.add(Box(q + nq * 0.05, (0.75 * s, 0.75 * s, config.fdm_min(0.2, 0.45)), 0.08, Md), k=0.04)
        cloth_noise(f, J, hero.seed, amp=0.03, cell=1.3,
                    keep_clear=[(J["head"], 4.5 * hero.hs), (rh, 2.0), (lh, 2.0), (J["chest"], 4.5 * s)])
        if self.cloak is not None:
            self.dress_cloak(f, hero)
        self.plate_limbs(f, hero)

    def dress_cloak(self, f, hero):
        J, s, gi = hero.J, hero.s, hero.girth
        up_c, fwd_c, Rc = hero.up_c, hero.fwd_c, hero.Rc
        pel, cloak, z_sh = J["pelvis"], self.cloak, self.z_sh
        f.apply(cloak, "add", 0.3)
        yc = np.array([pel[0] - 0.1 * s, pel[1] + 1.2 * s, z_sh])
        nk = J["neck"]
        yoke = Union([Ellipsoid(yc, np.array([4.1 * s * gi + 0.8, 2.95 * s * gi + 0.8, 1.9 * s]), _basis((0, 0, 1.0), (0, -1.0, 0))),
                      Ellipsoid(nk - up_c * 0.3 * s + fwd_c * 0.05 * s, np.array([2.4 * gi, 2.2 * gi, 2.45]) * s, Rc)], k=1.5 * s)
        behind = Plane(nk + fwd_c * 0.1 * s, fwd_c)
        f.add(Inter(Inter(yoke, behind, 0.4), Plane(np.array([0, 0, z_sh - 0.3 * s]), (0, 0, -1.0)), 0.3), k=1.1)
        col = []
        for a in np.linspace(-1.5, 1.5, 13):
            d = _n(np.cos(a) * -fwd_c + np.sin(a) * hero.side_c)
            q = f.surface_point(nk + up_c * (1.0 * s - 0.45 * abs(a) * s), d, t_max=6.0 * s)
            if q is not None:
                col.append(q)
        cr = config.fdm_pick(0.5, 0.62) * s
        for i, (a_, b_) in enumerate(zip(col[:-1], col[1:])):
            if np.linalg.norm(b_ - a_) < 2.0:
                ra = cr * min(1.0, 0.45 + 0.55 * min(i, len(col) - 1 - i) / 2.0)
                rb = cr * min(1.0, 0.45 + 0.55 * min(i + 1, len(col) - 2 - i) / 2.0)
                f.add(Cone(a_, b_, ra, rb), k=0.3)
        hem = []
        for a in np.radians(np.arange(-180, 181, 10)):
            th = (a - cloak.yaw + math.pi) % (2 * math.pi) - math.pi
            if abs(th) < cloak.o1 + 0.03:
                continue
            d = np.array([math.sin(a), -math.cos(a), 0.0])
            zh = cloak.zb + 0.35 + cloak.hem_amp * (math.sin(5 * th + 1.3) + 0.4 * math.sin(13 * th + 0.4))
            q = f.surface_point(np.array([pel[0] - 0.1 * s, pel[1] + 1.1 * s, zh]), d, t_max=10.0 * s * gi)
            if q is not None:
                hem.append(q)
        for a_, b_ in zip(hem[:-1], hem[1:]):
            if np.linalg.norm(b_ - a_) < 2.5:
                f.add(Cone(a_, b_, config.fdm_pick(0.55, 0.8)), k=0.25)
        for e in (col[0], col[-1]) if len(col) > 1 else ():
            q = f.surface_point(e - fwd_c * 1.5 * s + up_c * 0.3 * s, fwd_c + up_c * 0.6, t_max=4.0)
            if q is not None:
                nq = grad(f, q)
                f.add(Disc(q + nq * 0.2, nq, 0.75 * max(0.75, s), config.fdm_pick(0.45, 0.8), rr=0.15), k=0.05)
                f.add(Sphere(q + nq * 0.4, 0.42 * max(0.75, s)), k=0.05)

    def plate_limbs(self, f, hero):
        J, s, g = hero.J, hero.s, hero.g
        rf = config.r_feature
        b = hero.body["bulk"]
        pt = config.fdm_pick(0.02, 0.06)
        parts.pauldrons(f, hero, cap_r=(2.15, 2.2, 1.15))
        for sx in (-1, 1):
            sh, el, wr = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
            axf = _n(wr - el)
            f.add(Cone(el + axf * 0.6 * s, wr + axf * 0.1 * s, 1.15 * s * b, 0.95 * s * b), k=0.08)  # vambrace
            f.add(Torus(wr + axf * 0.05 * s, axf, 0.93 * s * b, rf(0.18)), k=0.03)
            if not config.FDM:
                eo = _n(el - lerp(sh, wr, 0.5))
                f.add(Ellipsoid(el + eo * 0.55 * s * b, np.array([0.8, 0.8, 0.42]) * s * b, _basis(eo, axf)), k=0.1)
            if hero.has("taur"):
                continue
            hp, kn, an = J[("hip", sx)], J[("knee", sx)], J[("ankle", sx)]
            kfw = _n(np.array([J[("toe", sx)][0], J[("toe", sx)][1], 0.0]))
            side_k = np.cross(kfw, (0, 0, 1.0))
            th_ax = _n(kn - hp)
            cf = _n(kfw * 0.85 - side_k * sx * 0.55)
            ca, cb = lerp(hp, kn, 0.18), kn - th_ax * 0.55 * s
            f.add(Inter(Cone(ca, cb, 1.72 * s * b, 1.42 * s * b), Plane(lerp(ca, cb, 0.5) - cf * 0.15 * s, -cf), 0.15), k=pt)
            f.add(Inter(Torus(cb, th_ax, 1.42 * s * b, rf(0.16)), Plane(cb - cf * 0.25 * s, -cf), 0.05), k=0.03)
            f.add(Ellipsoid(kn + kfw * 0.62 * s * b, np.array([1.15, 0.65, 1.15]) * s * b, _basis(kfw, (0, 0, 1.0))[:, [0, 2, 1]]), k=0.15)
            f.add(Torus(kn + kfw * 0.75 * s * b, kfw, 0.95 * s * b, rf(0.16)), k=0.04)
            f.add(Ellipsoid(kn + kfw * 0.2 * s - side_k * sx * 0.85 * s * b, np.array([0.45, 0.8, 0.8]) * s * b), k=0.2)
            sh_ax = _n(an - kn)
            g0, g1 = kn + sh_ax * 0.95 * s, an - sh_ax * 0.1 * s
            f.add(Cone(g0, g1, 1.28 * s * b, 1.0 * s * b), k=0.12)
            f.add(Torus(g1, sh_ax, 0.98 * s * b, rf(0.14)), k=0.03)
            if hero.race.FEET:
                continue
            for j in range(4):  # sabatons
                x = (0.3 + 0.58 * j) * s
                top = f.surface_point(np.array([an[0], an[1], g + 0.55 * s]) + kfw * x, (0, 0, 1.0), t_max=1.9 * s)
                if top is None:
                    continue
                nrm = _n(kfw * (0.35 + 0.2 * j) + np.array([0, 0, 1.0]))
                c0 = top + nrm * config.fdm_pick(0.0, 0.08) + kfw * 0.15 * s
                f.add(Ellipsoid(c0, np.array([1.08 - 0.07 * j, 0.62, config.fdm_pick(0.26, 0.5)]) * np.array([s, s, 1.0]),
                                _basis(nrm, side_k)[:, [1, 0, 2]]), k=pt)

    def hands(self, f, hero):
        J, s, race = hero.J, hero.s, hero.race
        rf = config.r_feature
        rh, lh = J[("hand", -1)], J[("hand", 1)]
        sax = self.sax
        g_, gc, pc = longsword(f, self.tip, -sax, (0.0, -1.0, 0.0), blade=self.blade, grip=GRIP,
                                **({} if s >= 0.9 or config.FDM else {"t": 0.85, "te": 0.45}))  # small hero: thicker blade
        nn = _n(np.array([0.0, -1.0, 0.0]) - sax * (np.array([0.0, -1.0, 0.0]) @ sax))
        wd = np.cross(nn, -sax)
        for sg in (-1, 1):
            e = g_ - sax * (0.55 - 0.08 * 7.84) + wd * sg * 2.8
            f.add(Cone(e, e + wd * sg * 0.35 - sax * 0.8, rf(0.34), rf(0.26)), k=0.05)
        f.add(Plate(g_ - sax * 0.75, -sax, wd, [(0.0, -0.42), (1.25, 0.0), (0.0, 0.42)], config.fdm_pick(0.85, 1.25), rr=0.12), k=0.05)
        r_out = _n(np.array([-0.3, -1.0, 0.0]) - sax * (np.array([-0.3, -1.0, 0.0]) @ sax))
        back_r = -np.cross(sax, r_out)
        fb, fd = race.fist(hero, rh, sax, r_out, rh=config.r_haft(0.45))
        for op, q, k in fb + fd:
            f.apply(q, op, k)
        race.hand_detail(f, hero, rh, sax, r_out)
        sh_n = _n((0.75, -1.0, 0.0))
        el, wr = J[("elbow", 1)], J[("wrist", 1)]
        fa = lerp(el, wr, 0.55)
        t_s = config.fdm_pick(0.85, 1.2)
        size = min(1.0, 0.5 + 0.5 * s)
        sc_c = fa + sh_n * (1.1 * s * hero.body["bulk"] + t_s / 2 + 0.25) + np.array([0, 0, -0.9 * s])
        sc_c = parts.keep_on_base(hero, sc_c, 3.6 * size)
        heater_cross(f, sc_c, sh_n, (0, 0, 1.0), size=size)
        axf = _n(wr - el)
        for t_ in (0.3, 0.85):
            f.add(Torus(lerp(el, wr, t_), axf, 1.1 * s * hero.body["bulk"], rf(0.3)), k=0.06)
        l_ax = _n((0.05, 0.1, 1.0))
        l_out = _n(np.cross(sh_n, (0, 0, 1.0))) * -1.0
        fb, fd = race.fist(hero, lh, l_ax, l_out, rh=0.4)
        for op, q, k in fb + fd:
            f.apply(q, op, k)
        race.hand_detail(f, hero, lh, l_ax, l_out)
        parts.gauntlet_lames(f, hero, [(rh, r_out, -1), (lh, l_out, 1)])


KIT = Paladin()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/classes/paladin.py", "class": {"key": "paladin", "name": "Paladin"}}
# ///
