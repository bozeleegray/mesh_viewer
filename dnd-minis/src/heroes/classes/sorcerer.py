"""Sorcerer: innate caster in a casting stance, a jagged lightning bolt striking the floor from the thrown-out
right palm, a short carved wand in the left hand (port of the Half-Elf Sorcerer detail pass onto any race;
the race supplies the head and hair).

Left foot forward and turned out, right foot back, weight forward, chest and head turned toward the casting
side. The right arm is thrown out forward with an open, spread hand; from its palm a zig-zag lightning bolt
strikes the floor (three forks, crackle sparks at the palm, a scorch burst at the strike point); the left
hand holds a wand pointing forward-down (ringed handle, spiral groove, pommel, rounded tip). A folded
under-robe and an open outer coat with rolled front edges whose hem is swept back and sideways by the magic
(flattened folds, billowing lobes, tubular fold ridges), a stiff standing collar open in front with rolled
edges, billowing sleeves with hollow turned cuffs and long wind-pushed drapes, a sash with a knot and two
wind-blown, fringed tails. An arcane ring with twelve raised runes is fused to the hem and held on the floor
by three flame-like wisps. Soft shoes. Bare head. Flagstone base.
"""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Box, Cone, Ellipsoid, Func, Sphere
from detailed import bandit_kit as kit
from detailed.biped import grad, lerp, tube
from detailed.canine import _basis, _n
from detailed.folk import Dress, Torus, cloth_noise
from detailed.human import add_strap, open_hand_ops, surface_ring, torso_ops
from detailed.sorcerer import collar_shell, wedge_w

from heroes.core import ClassKit

WAND_DIR = _n((0.15, -0.86, -0.5))
TAGS = {"role": "sorcerer", "weapons": ["wand"], "gear": ["sash", "arcane ring"], "armor": "none",
        "features": ["robe", "coat", "standing collar", "magic effect", "lightning"], "pose": "casting"}


class Sorcerer(ClassKit):
    KEY = "sorcerer"
    NAME = "Sorcerer"
    RUST = True
    HEADGEAR = ("none",)
    BASE = "flagstone"
    TAGS = TAGS

    def stance(self, hero):
        return {"pelvis_rot": (1, 0, -8), "chest_rot": (3, 0, -7), "head_rot": (3, 0, -10),
                "toe": {1: (0.34, -0.94, 0), -1: (-0.3, -0.95, 0)},
                "knee_pole": {1: (0.1, -1.0, 0.0), -1: (-0.1, -1.0, 0.0)},
                "elbow_pole": {1: (0.6, 0.8, -0.5), -1: (-0.3, 0.5, -0.9)},
                "feet": {1: (2.31, -3.15), -1: (-2.13, 1.67)}, "crouch": 0.913, "pelvis_xy": (0.28, -0.28),
                "hands": {1: (-0.08, -1.97, -10.61), -1: (0.55, -7.35, -3.21)}}

    def setup(self, hero):
        J, s, gi = hero.J, hero.s, hero.girth
        pel, Rp = J["pelvis"], hero.Rp
        k = s / 1.08
        self.k = k
        self.waist = pel + Rp @ (np.array([0, 0, 1.3]) * s)
        self.cx, self.cy = pel[0], pel[1] - 0.05 * s
        self.z_top = J["chest"][2] + 2.6 * k
        g, cx, cy = hero.g, self.cx, self.cy
        self.under = Dress((cx, cy, 0), 3.0 * s * gi, 2.5 * s * gi, self.waist[2] + 0.5 * k, g - 0.15, flare=0.115,
                           folds=(0.22, 14), hem_amp=0.15, bead=0.24, seed=hero.seed, back_bulge=0.3)
        self.over_raw = Dress((cx, cy, 0), 2.75 * k * gi, 2.2 * k * gi, self.z_top, g - 0.2, flare=0.115, folds=(0.3, 13),
                              hem_amp=0.22, bead=0.3, seed=hero.seed + 1, back_bulge=0.4, yaw=8)
        olo, ohi = self.over_raw.bbox()
        wz, zt, zh = self.waist[2], self.z_top, hero.H

        def wedge(X, Y, Z):
            w = wedge_w(Z, wz, zt, zh) * k
            return np.maximum(np.abs(X - cx - 0.05 * (zt - Z)) - w / 2, Y - (cy + 0.4 * k))
        over_raw = self.over_raw
        self.over = Func(lambda X, Y, Z: np.maximum(over_raw(X, Y, Z), -wedge(X, Y, Z)), olo, ohi)
        self.wedge_args = (wz, zt, zh)

    def body_ops(self, hero):
        J = hero.J
        b = hero.body["bulk"]
        ops = torso_ops(J, belly=hero.body["belly"], chest_mul=0.9 * hero.body["chest_mul"]) + kit.torso_extra_ops(J)
        for sx in (-1, 1):
            ops += kit.arm_ops(J, sx, sleeve=0.95 * b)
        return ops, []

    def prims(self, hero):
        return [("add", self.under, 0), ("add", self.over, 0)]

    def dress(self, f, hero):
        J, s, k = hero.J, hero.s, self.k
        Rp, Rc, Rh = hero.Rp, hero.Rc, hero.Rh
        rf, rh_ = config.r_feature, config.r_haft
        H, g, cx, cy = hero.H, hero.g, self.cx, self.cy
        rng = np.random.default_rng(hero.seed)
        waist, z_top = self.waist, self.z_top
        f.apply(self.under, "add", 0.6)
        f.apply(self.over, "add", 0.5)
        over_raw = self.over_raw
        d_full = z_top - (g - 0.2)
        for th_d, ext in ((40, 0.8), (70, 1.1), (100, 1.3), (130, 1.5), (160, 1.4), (190, 1.2), (220, 0.9)):
            th = math.radians(th_d + 8)
            r_h = float(over_raw.rc(th, d_full - 1.4 * k))
            rad = np.array([math.sin(th), -math.cos(th), 0.0])
            c0 = np.array([cx, cy, 0]) + rad * (r_h + (ext - 1.0) * k) + np.array([0, 0, H + 0.5 * k])
            f.add(Ellipsoid(c0, np.array([2.0, 1.0, 1.0]) * k, _basis(np.array([0, 0, 1.0]), rad)), k=0.6)
        for th_d, ext in ((85, 1.4), (125, 1.5), (165, 1.3)):
            th = math.radians(th_d + 8)
            r_h = float(over_raw.rc(th, d_full - 1.4 * k))
            rad = np.array([math.sin(th), -math.cos(th), 0.0])
            c0 = np.array([cx, cy, 0]) + rad * (r_h + (ext - 0.4) * k) + np.array([0, 0, H + 0.8 * k])
            f.add(Ellipsoid(c0, np.array([1.6, 1.0, 0.8]) * k, _basis(np.array([0, 0, 1.0]), rad)), k=0.6)
        tm = 10.0 * s * hero.girth
        for th_d in np.sort(rng.uniform(55, 305, 7)):
            th = math.radians(th_d)
            dd = np.array([math.sin(th), -math.cos(th), 0.0])
            fpts = []
            for z in np.linspace(waist[2] - 0.5 * k, H + 0.8 * k, 6):
                q = f.surface_point(np.array([cx, cy, z]), dd, t_max=tm)
                if q is not None:
                    fpts.append(q + dd * 0.05)
            if len(fpts) > 2:
                tube(f, fpts, [rf(0.25) + 0.3 * k * j / (len(fpts) - 1) for j in range(len(fpts))], k=0.4)
        if not hero.race.FEET:  # soft shoes under the hem
            for sx in (-1, 1):
                an = J[("ankle", sx)]
                fw = _n(np.array([J[("toe", sx)][0], J[("toe", sx)][1], 0.0]))
                q = f.surface_point(np.array([an[0], cy, H + 0.6 * k]), fw, t_max=tm)
                c0 = (q - fw * 0.5 * k) if q is not None else an.copy()
                c0 = np.array([c0[0], c0[1], H + 0.55 * k])
                f.add(Ellipsoid(c0, np.array([0.85, 1.3, 0.6]) * k, _basis((0, 0, 1), fw)), k=0.3)
                tube(f, [c0 + fw * 0.8 * k, c0 + fw * 1.7 * k, c0 + fw * 2.2 * k + np.array([0, 0, -0.1 * k])],
                     [0.6 * k, 0.45 * k, rf(0.3)], k=0.2)
        b = hero.body["bulk"]
        for sx in (-1, 1):  # billowing sleeves
            sh, el, wr = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
            ax = _n(wr - el)
            cuff = wr + ax * 0.35 * s
            drop = (3.0 if sx == -1 else 2.3) * k
            f.add(Cone(sh + np.array([0, 0, 0.2 * s]), el, 1.3 * s * b, 1.1 * s * b), k=0.5)
            f.add(Cone(el - ax * 0.4 * s, cuff, 1.12 * s * b, 1.9 * s * 0.92 * b), k=0.4)
            d0 = lerp(el, cuff, 0.25) + np.array([0, 0.2, -0.4]) * k
            d1 = cuff + np.array([0, 0.6, 0.0]) * k + np.array([0, 0, -drop]) - ax * 0.4 * s
            f.add(Cone(d0, d1, 0.8 * s * b, 1.05 * s * b), k=0.7)
            f.add(Cone(lerp(d0, d1, 0.5) + np.array([0, 0.2, 0]) * k, d1 + np.array([0, 0.25, -0.2]) * k, 0.8 * s * b, 0.95 * s * b), k=0.4)
            f.sub(Cone(cuff - ax * 0.7 * s, cuff + ax * 2.0 * s, config.fdm_pick(0.9, 0.75) * s * b, config.fdm_pick(1.2, 0.95) * s * b), k=0.35)
            f.add(Torus(cuff - ax * 0.15 * s, ax, 1.9 * s * 0.88 * b, rf(0.32 * s)), k=0.12)
            f.add(Cone(wr - ax * 1.2 * s, wr + ax * 0.6 * s, 0.62 * s * b, 0.56 * s * b), k=0.15)
        cloth_noise(f, J, hero.seed, amp=0.05, cell=1.4, keep_clear=[(J["head"], 3.0 * hero.hs)])
        wz, zt, zh = self.wedge_args
        for sg in (-1, 1):  # rolled front edges of the coat
            pts = []
            for z in np.linspace(z_top - 0.8 * k, H + 0.1, 16):
                w = float(wedge_w(np.array(z), wz, zt, zh)) * k
                q = f.surface_point(np.array([cx + 0.05 * (z_top - z) + sg * (w / 2 + 0.1), cy + 0.3 * k, z]), (0, -1.0, 0), t_max=tm)
                if q is not None:
                    pts.append(q + np.array([0, 0.05, 0]))
            if len(pts) > 1:
                tube(f, pts, rf(0.28), k=0.12)
        up_c = hero.up_c
        cb = J["neck"] + np.array([0, 0.35 * k, 0]) - up_c * 0.9 * k
        col_t = config.fdm_min(0.6, 1.0)
        cr0, cr1, ch = 2.4 * s * hero.girth, 2.9 * s * hero.girth, 2.4 * k
        collar, fw_c, sd_c = collar_shell(cb, up_c, _n(Rh @ np.array([0, -1.0, 0])), ch, cr0, cr1, col_t, 50)
        f.add(collar, k=0.2)
        top_c = cb + up_c * ch
        tube(f, [top_c + (fw_c * math.cos(a) + sd_c * math.sin(a)) * cr1 for a in np.radians(np.linspace(52, 308, 17))], rf(0.3), k=0.1)
        for sg in (-1, 1):
            a = math.radians(50 * sg)
            dr = fw_c * math.cos(a) + sd_c * math.sin(a)
            tube(f, [cb + dr * cr0, top_c + dr * cr1], rf(0.25), k=0.1)
        belt = surface_ring(f, waist, Rp @ np.array([0, 0, 1.0]), Rp @ np.array([0, -1.0, 0]), 0.3, n=44, out=0.1, t_max=tm)
        add_strap(f, belt, waist, 1.0 * k, config.fdm_min(0.4, 1.0), k=0.14)
        kd = Rp @ _n((0.75, -1.0, 0))
        kq = f.surface_point(waist, kd, t_max=tm)
        if kq is not None:
            f.add(Ellipsoid(kq + kd * 0.3 * k, np.array([0.7, 0.55, 0.6]) * k, _basis(kd, (0, 0, 1))), k=0.12)
            for ox, ln, lift in ((-0.25, 5.2, 0.9), (0.3, 4.2, 1.3)):
                pts = [kq + kd * 0.3 * k]
                for dz in np.linspace(0.8, ln, 5):
                    t = dz / ln
                    o = waist - np.array([0, 0, dz * k]) + Rp @ np.array([(0.7 + ox) * k, 0, 0])
                    q2 = f.surface_point(o, _n(kd + np.array([0.9 * t, 0, 0])), t_max=tm)
                    if q2 is not None:
                        pts.append(q2 + grad(f, q2) * 0.3 + np.array([lift * t ** 1.5, 0.5 * t, 0.0]) * k)
                for a_, b_ in zip(pts[:-1], pts[1:]):
                    M = _basis(b_ - a_, grad(f, b_) if f.sample(b_[None])[0] < 0.7 else np.array([0, -1.0, 0]))
                    f.add(Box(lerp(a_, b_, 0.5), (0.5 * k, config.fdm_min(0.38, 0.55), float(np.linalg.norm(b_ - a_)) / 2 + 0.15), 0.12, M), k=0.1)
                e = pts[-1]
                for t_ in (-0.3, 0.0, 0.3):
                    f.add(Cone(e, e + np.array([t_ * 0.6 + 0.2, 0.1, -0.8]) * k, rf(0.2), rf(0.18)), k=0.06)
        # arcane ring on the hem
        zr, Rr = H + 2.2 * k, min(5.7 * k * hero.girth, hero.R_top - 1.6)
        ctr = np.array([cx, cy, zr])
        rt = rh_(0.6)
        f.add(Torus(ctr, (0, 0, 1.0), Rr, rt), k=0.3)
        for a in [math.radians(a) for a in (40, 165, 285)]:
            rad = np.array([math.sin(a), -math.cos(a), 0.0])
            tang = np.array([math.cos(a), math.sin(a), 0.0])
            w0 = ctr + rad * Rr
            drop = zr - H + 0.1
            pts = [w0, w0 + rad * 0.15 + tang * 0.35 - np.array([0, 0, drop * 0.3]),
                   w0 + rad * 0.45 - tang * 0.15 - np.array([0, 0, drop * 0.62]),
                   w0 + rad * 0.6 + tang * 0.2 - np.array([0, 0, drop])]
            tube(f, pts, [rh_(0.5), rh_(0.45), rh_(0.4), rf(0.35)], k=0.15)
        upz = np.array([0, 0, 1.0])
        for i in range(12):
            a = math.radians(i * 30 + 15)
            rad = np.array([math.sin(a), -math.cos(a), 0.0])
            tang = np.array([math.cos(a), math.sin(a), 0.0])
            nn, vv = _n(rad + upz), _n(upz - rad)
            c0 = ctr + rad * Rr + nn * rt
            nb = int(rng.integers(2, 4))
            wd_ = config.fdm_pick(0.5, 1.0)
            for b_i in range(nb):
                ang_b = math.radians(float(rng.choice([0, 45, 90, 135])))
                dirb = tang * math.cos(ang_b) + vv * math.sin(ang_b)
                off = (b_i - (nb - 1) / 2) * (0.5 if nb == 3 else 0.7)
                cb_ = c0 + vv * off * 0.7 + tang * float(rng.uniform(-0.1, 0.1)) - nn * 0.05
                M = np.stack([_n(np.cross(dirb, nn)), nn, dirb], 1)
                f.add(Box(cb_, (wd_ / 2, 0.25, float(rng.uniform(0.6, 1.0)) / 2), 0.05, M), k=0.03)

    def hands(self, f, hero):
        J, s, race = hero.J, hero.s, hero.race
        rf, rh_ = config.r_feature, config.r_haft
        H = hero.H
        hm = hero.body.get("hand_mul", 1.0)
        rh, lh = J[("hand", -1)], J[("hand", 1)]
        rax = _n(rh - J[("wrist", -1)])
        rpalm = _n(np.array([0.1, -0.35, -1.0]) - rax * (np.array([0.1, -0.35, -1.0]) @ rax))
        for op, q, k in open_hand_ops(rh, rax, rpalm, s=s * hm, spread=1.3):
            f.apply(q, op, k)
        fb, fd = race.fist(hero, lh, WAND_DIR, (0.8, 0.25, 0.6), rh=rh_(0.5))
        for op, q, k in fb + fd:
            f.apply(q, op, k)
        race.hand_detail(f, hero, lh, WAND_DIR, (0.8, 0.25, 0.6))
        wd = WAND_DIR
        ws = max(0.8, min(1.0, s))
        hr = rh_(0.5) * 1.1
        f.add(Cone(lh - wd * 1.3 * ws, lh + wd * 1.3 * ws, hr, hr), k=0.05)
        for z in (-1.3, -0.85, 0.85, 1.3):
            f.add(Torus(lh + wd * z * ws, wd, hr + 0.15, max(rf(0.2), 0.3)), k=0.05)
        f.add(Ellipsoid(lh - wd * 1.9 * ws, np.array([0.7, 0.7, 0.85]) * ws, _basis(wd, (1, 0, 0))), k=0.12)
        tipc = lh + wd * 5.2 * ws
        tube(f, [lh + wd * 1.2 * ws, lh + wd * 3.3 * ws, tipc], [rh_(0.5), rh_(0.5) * 0.97, rh_(0.45)], k=0.05)
        f.add(Sphere(tipc, rh_(0.45)), k=0.05)
        if not config.FDM:
            u_ = _n(np.cross(wd, (0, 0, 1.0)))
            v_ = np.cross(wd, u_)
            for t in np.linspace(0, 1, 28):
                a = t * 2 * math.pi * 2.5
                f.sub(Sphere(lh + wd * (-0.8 + 1.6 * t) * ws + (u_ * math.cos(a) + v_ * math.sin(a)) * hr, 0.12), k=0.03)
        # lightning: forward almost horizontally, then zig-zags down to the strike point
        p0 = rh + rpalm * 0.3 * s
        d0 = _n(np.array([-0.1, -1.0, -0.15]))
        pa = p0 + d0 * 3.2 * min(1.0, s)
        S = np.array([pa[0] - 2.5, pa[1] - 4.5, H - 0.15])
        r = math.hypot(S[0], S[1])
        lim = hero.R_top - 1.6
        if r > lim:
            S[:2] *= lim / r
        pts = [p0, p0 + d0 * 1.6 * min(1.0, s), pa]
        n_z = max(8, int(round(14 * (pa[2] - H) / 13.0)))
        axis = _n(S - pa)
        la = _n(np.cross(axis, (0.0, 1.0, 0.0)))
        for i in range(1, n_z + 1):
            bp = pa + (S - pa) * (i / n_z)
            pts.append(S if i == n_z else bp + la * (0.62 if i % 2 else -0.62))
        nm = len(pts)
        tube(f, pts, [rh_(0.55 - 0.1 * i / (nm - 1)) for i in range(nm)], k=0.02)
        for i0 in (int(nm * 0.35), int(nm * 0.6), int(nm * 0.8)):
            md = _n(pts[i0 + 1] - pts[i0])
            lat = _n(np.cross(md, (0.0, 1.0, 0.0)))
            out = _n(md * math.cos(math.radians(50)) + lat * math.sin(math.radians(50)))
            zz = _n(np.cross(out, (0.0, 1.0, 0.0)))
            fp = [pts[i0]]
            for j in range(3):
                fp.append(fp[-1] + _n(out + zz * (0.7 if j % 2 else -0.7)) * 1.0)
            tube(f, fp, [rf(0.4), rf(0.37), rf(0.34), rf(0.3)], k=0.02)
            f.add(Cone(fp[-1], fp[-1] + _n(fp[-1] - fp[-2]) * 0.6, rf(0.3), rf(0.15)), k=0.02)
        la2 = _n(np.cross(d0, (0.0, 0.0, 1.0)))
        lb2 = np.cross(d0, la2)
        for k_ in range(6):
            ph = k_ * 2 * math.pi / 6 + 0.4
            dr = _n(la2 * math.cos(ph) + lb2 * math.sin(ph) + d0 * 0.25)
            a0 = p0 + d0 * 0.4 + dr * 0.25
            f.add(Cone(a0, a0 + dr * 1.2, rf(0.35), rf(0.15)), k=0.03)
        f.add(Torus(S + np.array([0, 0, 0.2]), (0, 0, 1.0), config.fdm_pick(0.9, 0.55), rf(0.15)), k=0.05)
        for k_ in range(5):
            ph = k_ * 2 * math.pi / 5 + 0.3
            dr = np.array([math.cos(ph), math.sin(ph), 0.0])
            ln = 1.2
            while np.hypot(*(S[:2] + dr[:2] * ln)) > hero.R_top - config.fdm_pick(0.2, 0.75) and ln > 0.3:
                ln -= 0.1
            f.add(Cone(S + np.array([0, 0, 0.25]), S + dr * ln + np.array([0, 0, 0.15]), rf(0.3), rf(0.2)), k=0.05)


KIT = Sorcerer()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/classes/sorcerer.py", "class": {"key": "sorcerer", "name": "Sorcerer"}}
# ///
