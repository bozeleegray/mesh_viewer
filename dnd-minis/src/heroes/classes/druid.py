"""Druid: a calm nature priest standing weight-on-one-leg, a gnarled staff in the right hand (the head splits
into four twisting roots clutching a crystal, leaves sprouting from twig stubs), a seedling growing from the
open left palm, a raven perched on the left shoulder (port of the Human Druid detail pass, #46, onto any
race; the race supplies the head, hair and feet).

Robe: homespun, ending mid-shin with an uneven beaded hem and a slit up the left front; bare forearms with
rolled sleeve cuffs; bare shins and feet (or the race's own feet). A rope belt with a knotted bow and two
frayed hanging ends, a leather pouch with a flap and drawstring and a tied herb bundle on the left hip. A
short mantle over the shoulders, its hood down and rolled on the back, covered in three staggered rows of
overlapping leaves with feathers along the bottom row, fastened at the throat by a wooden toggle and cord
loop. Headgear: a circlet of woven twigs with leaves and two small antler tines. Forest-floor base.
"""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Ellipsoid, Func, Sphere
from detailed.biped import grad, lerp, rope_ops, tube
from detailed.canine import _basis, _n
from detailed.druid import hem_z, long_ell, mantle_prim, raven, rotx, rotz
from detailed.folk import Dress, Torus, cloth_noise, herb_bundle_ops
from detailed.human import Blade, arm_ops, leg_ops, open_hand_ops, surface_ring, torso_ops
from detailed.wizard_mentor import Crystal

from heroes.core import ClassKit
from heroes.headgear import fitted
from heroes import parts

UP = np.array([0, 0, 1.0])
TAGS = {"role": "druid", "weapons": ["staff"], "gear": ["pouch", "herb bundle", "rope belt", "seedling", "raven"],
        "armor": "none", "features": ["robe", "leaf mantle", "feathers", "circlet", "antlers", "bare feet"],
        "pose": "standing"}


class Druid(ClassKit):
    KEY = "druid"
    NAME = "Druid"
    RUST = True
    HEADGEAR = ("circlet", "none")
    BASE = "earth"
    TAGS = TAGS

    def stance(self, hero):
        return {"pelvis_rot": (0, 4, 0), "chest_rot": (0, -3, 0), "head_rot": (4, 0, 12),
                "toe": {1: (0.259, -0.966, 0), -1: (-0.17, -0.98, 0)},
                "elbow_pole": {1: (0.7, 0.9, -0.5), -1: (-0.6, 1.0, -0.4)},
                "feet": {1: (2.39, -1.08), -1: (-1.71, 0.3)}, "crouch": 0.985, "pelvis_xy": (-0.4, 0.5),
                "hands": {1: (-0.19, -4.85, -8.83), -1: (-0.32, -4.45, -7.47)}}

    def setup(self, hero):
        J, s, gi = hero.J, hero.s, hero.girth
        pel, Rp = J["pelvis"], hero.Rp
        self.waist = pel + Rp @ (np.array([0, 0, 1.3]) * s)
        kn, an = J[("knee", 1)], J[("ankle", 1)]
        self.zb = lerp(kn, an, 0.55)[2]
        self.robe = Dress((pel[0], pel[1] - 0.05 * s, 0), 3.2 * s * gi, 2.6 * s * gi, self.waist[2] + 0.6 * s, self.zb,
                          flare=0.25, folds=(0.26, 12), hem_amp=0.25, bead=config.fdm_pick(0.45, 0.7), seed=hero.seed, back_bulge=0.4)
        self.mant = mantle_prim(J) if not hero.has("no_cloak") else None
        rh = J[("hand", -1)]
        self.B = np.array([rh[0] - 1.4 * s, rh[1] - 0.8 * s, hero.H - 0.2])
        self.sd = _n(rh - self.B)
        self.T = self.B + self.sd * ((J["crown"][2] + 1.0 * s - self.B[2]) / self.sd[2])
        hero.extents.append(self.T + self.sd * 4.0)

    def body_ops(self, hero):
        J = hero.J
        b = hero.body["bulk"]
        ops = torso_ops(J, belly=0.1 + hero.body["belly"], chest_mul=0.95 * hero.body["chest_mul"])
        for sx in (-1, 1):
            ops += arm_ops(J, sx, sleeve=1.0 * b, bare_forearm=True)
        return ops, []

    def prims(self, hero):
        return [("add", self.robe, 0)] + ([("add", self.mant, 0)] if self.mant is not None else [])

    def dress(self, f, hero):
        J, s, gi = hero.J, hero.s, hero.girth
        Rp, Rc = hero.Rp, hero.Rc
        rf, fp, fm = config.r_feature, config.fdm_pick, config.fdm_min
        rng = np.random.default_rng(hero.seed)
        pel, waist, zb = J["pelvis"], self.waist, self.zb
        b = hero.body["bulk"]
        f.apply(self.robe, "add", 0.8)
        kn, an = J[("knee", 1)], J[("ankle", 1)]
        zk = kn[2] - 0.2 * s

        def slit(X, Y, Z):
            t = np.clip((kn[2] - Z) / (kn[2] - an[2]), 0.0, 1.0)
            cx = kn[0] + (an[0] - kn[0]) * t
            cy = kn[1] + (an[1] - kn[1]) * t
            w = 0.6 * s * np.clip((zk - Z) / max(zk - zb, 1e-3), 0.0, 1.0)
            return np.maximum(np.maximum(np.abs(X - cx) - w, (Z - zk)), np.maximum(zb - 0.6 - Z, Y - (cy + 0.3 * s)))
        f.apply(Func(slit, (kn[0] - 2, kn[1] - 6, zb - 1.5), (kn[0] + 3, kn[1] + 3, zk + 0.5)), "sub", 0.1)
        for sx in (-1, 1):
            for op, q, k in leg_ops(hero.J, sx, trouser=1.0 * b):
                f.apply(q, op, k)
            bo, de = parts.footwear(hero, sx, "bare")
            for op, q, k in bo + de:
                f.apply(q, op, k)
        for sx in (-1, 1):  # rolled sleeve cuffs
            el, wr = J[("elbow", sx)], J[("wrist", sx)]
            f.add(Torus(lerp(el, wr, 0.2), _n(wr - el), 0.88 * s * b, rf(0.3)), k=0.2)
        cloth_noise(f, J, hero.seed, amp=0.05, cell=1.4, keep_clear=[(J["head"], 3.0 * hero.hs)])
        mant = self.mant
        hood_c = ravsite = None
        if mant is not None:
            f.apply(mant, "add", 0.35)
            hq = f.surface_point(hero.Pc((0, 0.4, 1.5)), Rc @ np.array([0, 1.0, 0.0]), t_max=8.0 * s)
            if hq is not None:  # hood down, rolled on the back
                bk = Rc @ np.array([0, 1.0, 0.0])
                hood_c = hq
                f.add(Ellipsoid(hq + bk * 0.25 * s + UP * 0.35 * s, np.array([2.5, 1.4, 1.5]) * s * gi, Rc), k=0.5)
                f.add(Ellipsoid(hq + bk * 0.45 * s - UP * 0.95 * s, np.array([2.3, 1.3, 1.1]) * s * gi, Rc @ rotz(8)), k=0.5)
                f.sub(Cone(hq + bk * 1.7 * s + Rc @ np.array([-2.4, 0, -0.35]) * s, hq + bk * 1.75 * s + Rc @ np.array([2.4, 0, -0.15]) * s, 0.14), k=0.1)
            ravsite = f.surface_point(J[("sh", 1)] + np.array([0.3, 0, 0]), UP, t_max=8.0)
            sc = fp(1.0, 1.3) * max(0.75, s)
            for row in range(3):
                n_row = fp(16, 10)
                step = (2 * math.pi - 2 * math.radians(26)) / n_row
                for j in range(n_row):
                    phi = math.radians(26) + step * (j + 0.5 * (row % 2)) + rng.normal(0, 0.03)
                    yl = 0.2 - 3.3 * math.cos(phi)
                    q = f.surface_point(hero.Pc((0, 0.3, hem_z(J, yl) + 0.75 + 0.9 * row)), Rc @ np.array([math.sin(phi), -math.cos(phi), 0.0]),
                                        t_max=9.0 * s * gi)
                    if q is None or abs(mant(*q)) > 0.3:
                        continue
                    nrm = grad(f, q)
                    dn = -UP + nrm * (UP @ nrm)
                    if np.linalg.norm(dn) < 0.35:
                        continue
                    dn = _n(dn)
                    if (hood_c is not None and np.linalg.norm(q - hood_c) < 2.4 * s) or (ravsite is not None and np.linalg.norm(q - ravsite) < 2.0):
                        continue
                    tl = math.radians(fp(11, 5))
                    dd = dn * math.cos(tl) + nrm * math.sin(tl)
                    p0 = q - nrm * fp(0.05, 0.25)
                    if row == 0 and j % 3 == 2:  # feather
                        Ln = 2.0 * sc
                        pts_ = [p0, p0 + dd * Ln * 0.5, p0 + dd * Ln]
                        f.add(Blade(pts_, np.array(fp([0.2, 0.36, 0.14], [0.3, 0.45, 0.35])) * sc, fp(0.66, 1.35), nrm), k=0.05)
                        f.add(Cone(p0 + nrm * 0.05, pts_[2] + nrm * 0.05, rf(0.12), rf(0.12)), k=0.04)
                    else:
                        Ln = 1.6 * sc
                        f.add(Blade([p0, p0 + dd * Ln * 0.5, p0 + dd * Ln], np.array(fp([0.24, 0.52, 0.16], [0.35, 0.6, 0.4])) * sc,
                                    fp(0.64, 1.35), nrm), k=0.05)
            tq = f.surface_point(hero.Pc((0.0, 0.0, -0.2)), Rc @ np.array([0, -1.0, 0.0]), t_max=8.0 * s)
            if tq is not None:  # wooden toggle and cord loop
                sdv = hero.side_c
                tc_ = tq + hero.fwd_c * 0.25
                ts = max(0.8, s)
                f.add(Cone(tc_ - sdv * 0.7 * ts, tc_ + sdv * 0.7 * ts, 0.35 * ts), k=0.1)
                f.add(Sphere(tc_ + sdv * 0.72 * ts, 0.38 * ts), k=0.06)
                f.add(Torus(tc_ - sdv * 0.45 * ts, sdv, 0.5 * ts, rf(0.15)), k=0.06)
        self.ravsite = ravsite
        axis_p, fwd_p = Rp @ UP, Rp @ np.array([0, -1.0, 0])
        tm = 9.0 * s * gi
        belt = surface_ring(f, waist, axis_p, fwd_p, 0.3, n=44, out=0.15, t_max=tm)
        if belt:
            for op, q, k in rope_ops(belt + [belt[0]], fp(0.4, 0.62)):
                f.apply(q, op, k)
        kd = Rp @ _n((-0.55, -1.0, 0))
        kq = f.surface_point(waist, kd, t_max=tm)
        if kq is not None:  # knotted bow and frayed ends
            kc = kq + kd * 0.2
            Mk = _basis(kd, UP)
            ks = max(0.8, s)
            f.add(Ellipsoid(kc, np.array([0.75, 0.35, 0.4]) * ks, Mk @ rotz(35)), k=0.1)
            f.add(Ellipsoid(kc, np.array([0.75, 0.35, 0.4]) * ks, Mk @ rotz(-35)), k=0.1)
            for ox, ln in ((-0.3, 4.5), (0.35, 3.5)):
                pts_ = [kc]
                for dz in np.linspace(0.8, ln, 6):
                    o = waist - np.array([0, 0, dz * s]) + Rp @ np.array([ox * s, 0.3 * s, 0])
                    q2 = f.surface_point(o, _n(kd + Rp @ np.array([ox * 0.4, 0, 0])), t_max=tm)
                    if q2 is not None:
                        pts_.append(q2 + grad(f, q2) * 0.28)
                if len(pts_) > 2:
                    for op, q, k in rope_ops(pts_, fp(0.38, 0.6)):
                        f.apply(q, op, k)
                    e = pts_[-1]
                    for t_ in (-0.3, 0.0, 0.3):
                        f.add(Cone(e, e + np.array([t_ * 0.6, 0.1 * abs(t_), -0.8]), rf(0.18), rf(0.15)), k=0.05)
        qp = f.surface_point(np.array([pel[0], pel[1] - 0.05, waist[2] - 1.45 * s]), Rp @ _n((1.0, -0.2, 0)), t_max=tm)
        if qp is not None:  # leather pouch
            nn = grad(f, qp)
            Mp = _basis(nn, UP)
            ps = max(0.8, s)
            c = qp + nn * 0.4 * ps
            f.add(Ellipsoid(c, np.array([0.7, 0.85, 0.5]) * ps, Mp), k=0.2)
            f.add(Ellipsoid(c + UP * 0.45 * ps + nn * 0.1, np.array([0.72, 0.4, 0.5]) * ps, Mp @ rotx(-18)), k=0.12)
            f.add(Torus(c + UP * 0.55 * ps, _n(UP + nn * 0.2), 0.45 * ps, rf(0.15)), k=0.06)
            f.add(Cone(c + UP * 1.35 * ps, c + UP * 0.6 * ps + nn * 0.1, rf(0.15), rf(0.15)), k=0.08)
        qb = f.surface_point(np.array([pel[0], pel[1] - 0.05, waist[2] - 0.7 * s]), Rp @ _n((0.72, -0.7, 0)), t_max=tm)
        if qb is not None:  # herb bundle
            nb = grad(f, qb)
            top = qb + nb * 0.35
            down = _n(np.array([0, 0, -1.0]) + nb * 0.3)
            for op, q, k in herb_bundle_ops(top, down, s=0.8 * max(0.8, s), n=6, length=2.4 * max(0.8, s), seed=hero.seed):
                f.apply(q, op, k)
            f.add(Torus(top + down * 0.5, down, 0.34, rf(0.14)), k=0.04)
            f.add(Cone(top + UP * 0.7, top + down * 0.2, rf(0.15), rf(0.15)), k=0.06)

    def headgear(self, f, hero, P):
        if hero.cover != "circlet":
            return
        J2, P2 = fitted(hero)
        circlet(f, hero, J2, P2)

    def hands(self, f, hero):
        J, s, race = hero.J, hero.s, hero.race
        rf, rh_, fp = config.r_feature, config.r_haft, config.fdm_pick
        rh, lh = J[("hand", -1)], J[("hand", 1)]
        hm = hero.body.get("hand_mul", 1.0)
        for op, q, k in open_hand_ops(lh, (0.1, -1.0, 0.25), (0, 0, 1.0), s=s * hm):
            f.apply(q, op, k)
        sb = lh + UP * 0.35 * s  # seedling from the palm
        st = sb + UP * 2.4 * max(0.8, s) + np.array([0.0, -0.05, 0.0])
        f.add(Cone(sb - UP * 0.2, st, rf(0.3), rf(0.3)), k=0.1)
        for sx in (-1, 1):
            ld = _n(np.array([sx * 0.9, -0.2, 0.4]))
            nl = _n(UP - ld * (UP @ ld))
            f.add(Blade([st - ld * 0.1, st + ld * 0.8, st + ld * 1.8], fp([0.2, 0.45, 0.06], [0.55, 0.7, 0.5]), fp(0.64, 1.25), nl), k=0.1)
        B, T, sd = self.B, self.T, self.sd
        r_foot, r_top = rh_(0.7), rh_(0.55)
        rs = r_top
        L = float(np.linalg.norm(T - B))
        uu = _n(np.cross(sd, (0.3, 0.6, 0.1)))
        vv = np.cross(sd, uu)
        t_h = float(np.linalg.norm(rh - B)) / L
        shaft = []
        for t in np.linspace(0, 1, 26):
            env = min(1.0, t * L / 2.0) * float(np.clip(abs(t - t_h) * L / 2.5, 0.0, 1.0)) * min(1.0, (1 - t) * L / 1.5)
            shaft.append(B + sd * (t * L) + 0.25 * env * (math.sin(t * 9.0 + 0.4) * uu + math.cos(t * 7.0 + 1.1) * vv))
        rr_ = [r_foot + (r_top - r_foot) * i / (len(shaft) - 1) for i in range(len(shaft))]
        tube(f, shaft, rr_, k=0.05)
        for t_ in (0.14, 0.3, 0.7, 0.8, 0.9):
            i = int(round(t_ * (len(shaft) - 1)))
            if abs(t_ - t_h) * L < 1.6:
                continue
            r0 = rr_[i] * 1.15
            f.add(Ellipsoid(shaft[i], (r0, r0, r0 * 2.5), _basis(sd, uu)), k=0.3)
        if not config.FDM:
            for i in range(120):
                t = 0.5 + 0.42 * i / 119
                a = i * 0.42
                j = min(int(t * (len(shaft) - 1)), len(shaft) - 1)
                q = shaft[j] + (uu * math.cos(a) + vv * math.sin(a)) * rr_[j] * 0.98
                if np.linalg.norm(q - rh) > 1.4:
                    f.sub(Sphere(q, 0.12), k=0.03)
        Tt = shaft[-1]
        cr = Tt + sd * 1.9
        f.add(Ellipsoid(Tt, (rs * 1.5, rs * 1.5, rs * 1.3), _basis(sd, uu)), k=0.2)
        f.add(Crystal(cr, sd, fp(0.7, 0.95), 1.2, 1.5, alpha=58, spin=10), k=0.03)
        twig_sites = []
        for k_ in range(4):
            a0 = k_ * math.pi / 2 + 0.4
            path, rrs = [], []
            for t in np.linspace(0, 1, 10):
                rho = float(np.interp(t, [0, 0.3, 0.75, 1.0], [0.4, 0.98, 0.98, 0.6])) + fp(0.0, 0.25)
                a = a0 + 2.3 * t + 0.1 * math.sin(t * 9 + k_)
                pt = Tt + sd * float(np.interp(t, [0, 1], [-0.3, 3.35])) + (uu * math.cos(a) + vv * math.sin(a)) * rho
                path.append(pt)
                rrs.append(max(rs * 0.8, fp(0, 0.65)) * (1 - t) + fp(0.3, 0.65) * t)
                twig_sites.append((pt, (uu * math.cos(a) + vv * math.sin(a)), t))
            tube(f, path, rrs, k=0.1)
        leaf_t = fp(0.62, 1.2)
        for k_, t_ in ((0, 0.2), (1, 0.5), (2, 0.75), (3, 0.3), (0, 0.85), (2, 0.4)):
            pt, rd, _t = twig_sites[k_ * 10 + int(t_ * 9)]
            dd = _n(rd * 0.9 + sd * 0.7 + 0.2 * np.cross(sd, rd))
            f.add(Cone(pt, pt + dd * 0.7, fp(0.3, 0.5), fp(0.3, 0.5)), k=0.08)
            f.add(long_ell(pt + dd * 1.35, dd, rd, fp(0.8, 1.0), fp(0.4, 0.6), leaf_t), k=0.08)
        for t_, sg in ((t_h + 0.045 + 1.2 / L, -1), (t_h - 0.06 - 1.0 / L, 1)):
            i = int(round(min(max(t_, 0.05), 0.95) * (len(shaft) - 1)))
            dd = _n(np.array([-0.8 * sg, -0.3, 0.6]))
            f.add(Cone(shaft[i], shaft[i] + dd * 0.6, rf(0.15), rf(0.15)), k=0.08)
            f.add(long_ell(shaft[i] + dd * 1.2, dd, UP, 0.8, 0.4, leaf_t), k=0.08)
        back = (-0.8, 0.45, 0.2)
        fb, fd = race.fist(hero, rh, sd, back, rh=(r_foot + r_top) / 2)
        for op, q, k in fb + fd:
            f.apply(q, op, k)
        race.hand_detail(f, hero, rh, sd, back)
        if not hero.has("wings") and not hero.has("no_raven"):
            raven(f, J, hero.seed)


def circlet(f, hero, J2, P2):
    """Circlet of woven twigs round the brow with leaves and two small branching antler tines."""
    hs = J2["hs"]
    rf, fp = config.r_feature, config.fdm_pick
    ring = [P2((2.15 * math.sin(a), 0.25 - 2.45 * math.cos(a), 0.75 + 0.25 * math.cos(a))) for a in np.linspace(-math.pi, math.pi, 37)]
    for j in range(2):  # two twisted twigs
        tw = [q + hero.Rh @ np.array([0, 0, 0.12 * math.sin(6 * a + j * math.pi)]) * hs
              for q, a in zip(ring, np.linspace(-math.pi, math.pi, 37))]
        tube(f, tw, rf(fp(0.2, 0.32) * max(1.0, hs)), k=0.06)
    for i in range(0, 36, 3):  # leaves pointing back along the band
        a = -math.pi + 2 * math.pi * i / 36
        if abs(a) > 2.5:
            continue
        q = ring[i]
        out = _n(q - P2((0, 0.25, 0.75)))
        tg = _n(ring[i + 1] - ring[i])
        c = q + out * 0.15 * hs + tg * 0.5 * hs
        f.add(long_ell(c, _n(tg + hero.Rh @ np.array([0, 0, 0.3])), out, 0.7 * hs, 0.32 * hs, fp(0.5, 1.0)), k=0.06)
    if hero.has("horns"):
        return
    for sx in (-1, 1):  # antler tines rising from the band above the temples
        root = P2((sx * 1.75, -0.6, 1.4))
        tip = P2((sx * 2.45, 0.1, 3.0))
        mid = lerp(root, tip, 0.5) + hero.Rh @ np.array([sx * 0.25, 0, 0]) * hs
        tube(f, [root, mid, tip], [rf(0.32 * hs), rf(0.26 * hs), rf(0.18 * hs)], k=0.08)
        br = lerp(root, tip, 0.45)
        f.add(Cone(br, br + hero.Rh @ np.array([sx * 0.1, -0.7, 0.55]) * hs, rf(0.22 * hs), rf(0.15 * hs)), k=0.06)


KIT = Druid()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/classes/druid.py", "class": {"key": "druid", "name": "Druid"}}
# ///
