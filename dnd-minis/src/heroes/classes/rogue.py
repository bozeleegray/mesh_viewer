"""Rogue: a thief creeping forward in a deep crouch, hips pitched forward, back hunched, head lifted to
watch the way ahead, left foot placed in front of the right, a dagger held reversed (blade back along the
forearm) in each knuckled fist (port of the Halfling Rogue detail pass, #24, onto any race).

A pulled-up hood whose front edge sits at the hairline (the whole face clear), with a rolled hem round the
opening, a short shoulder cape and a soft point drooping down the back. A fitted leather jerkin (a closure
ridge down the front, rows of stitching along the closure and the shoulder and side seams, a stand collar,
a short skirt split front and back with a beaded hem) over shirt sleeves with folds, shirt cuffs and laced
leather bracers; a belt with a buckle and three flap pouches; a bandolier of four leaf-bladed throwing
knives from the left shoulder to the right hip; trousers rolled at mid-shin over soft boots. A cloak of one
draped shell hangs from a yoke under the cape, open at the front and trailing behind, its folds deepening
toward a rolled hem; a round clasp and a cord at the throat. Forest-path base.
"""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Box, Cone, Ellipsoid, Sphere
from detailed import bandit_kit as bk
from detailed.arms import Plate
from detailed.biped import grad, lerp
from detailed.canine import _basis, _n
from detailed.folk import Torus, cloth_noise
from detailed.goblin_boss import Disc
from detailed.halfling_rogue import CloakShell, cape_ops, hood_hem, stitch_lines
from detailed.human import Diff, Plane, Union
from detailed.human import (Blade, Skirt, add_ring, add_strap, dagger_ops, grip_wrap, sleeve_folds, surface_ring,
                            torso_ops)
from detailed.tailor import band_panel, groove_line, shell_panel, surface_path

from heroes.core import ClassKit
from heroes.headgear import fitted
from heroes import parts

DAG_X = 0.5
TAGS = {"role": "rogue", "weapons": ["daggers", "throwing knives"], "gear": ["bandolier", "pouches", "bracers", "belt"],
        "armor": "leather", "features": ["hood", "cloak", "jerkin", "boots"], "pose": "crouching"}


def hood_parts(J, P, ear_holes=False):
    """Pulled-up hood, its front edge at the hairline, falling onto the shoulders, a point drooping down
    the back; side openings for the ears only when the race's ears poke through. Returns (ops, plane)."""
    s, R = J["hs"], J["Rh"]
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * s, R)
    shell = Union([E((0, 0.3, 0.25), config.fdm_pick(1.0, 1.03) * np.array([2.9, 3.0, 2.85])),
                   E((0, 0.7, -2.5), (3.3, 2.7, 1.7)),
                   Cone(P((0, 1.9, 0.9)), P((0, 3.7, -1.9)), 1.25 * s, config.r_feature(0.4 * s))], k=0.85 * s)
    o_cut = P((0, -1.2, 0.0))
    n_cut = _n(R @ np.array([0, 1.0, 0.2]))
    cavity = Union([E((0, 0.2, 0.1), config.fdm_pick(1.0, 0.82) * np.array([2.2, 2.5, 2.2])), E((0, -0.8, -0.5), (1.95, 1.9, 2.4))], k=0.4 * s)
    hood = Diff(Diff(shell, Plane(o_cut, n_cut), 0.12 * s), cavity, 0.22 * s)
    if ear_holes:
        for sx in (-1, 1):
            hood = Diff(hood, E((sx * 2.45, 0.4, 0.15), (0.95, 0.8, 1.05)), 0.12 * s)
    return [("add", hood, 0.25)], (o_cut, n_cut)


class Rogue(ClassKit):
    KEY = "rogue"
    NAME = "Rogue"
    RUST = True
    HEADGEAR = ("hood", "none")
    BASE = "earth"
    TAGS = TAGS

    def stance(self, hero):
        return {"pelvis_rot": (18, 0, -10), "chest_rot": (16, 0, 8), "head_rot": (-26, 0, -6),
                "toe": {1: (0.15, -1.0, 0), -1: (-0.3, -1.0, 0)},
                "knee_pole": {1: (0.2, -1.0, 0.3), -1: (-0.2, -1.0, 0.3)},
                "elbow_pole": {1: (1.0, 0.6, -0.2), -1: (-1.0, 0.6, -0.2)},
                "feet": {1: (2.5, -3.5), -1: (-2.7, 3.3)}, "crouch": 0.8, "pelvis_xy": (0.0, 0.62),
                "hands": {1: (0.41, -5.01, -4.57), -1: (-0.57, -4.89, -6.56)}}

    def setup(self, hero):
        J, s, gi = hero.J, hero.s, hero.girth
        pel, Rp = J["pelvis"], hero.Rp
        self.wc = pel + Rp @ (np.array([0, 0, 1.55]) * s)
        z_mid = float(np.mean([0.5 * (J[("hip", sx)][2] + J[("knee", sx)][2]) for sx in (-1, 1)]))
        self.skirt = Skirt((pel[0], pel[1] - 0.3 * s, 0), 3.7 * s * gi, 2.8 * s * gi, self.wc[2] + 0.6 * s, z_mid,
                           config.fdm_pick(0.85, 1.1), flare=0.22, open0=0.1, open1=0.3, folds=(0.12, 9), hem_amp=0.12,
                           vent=0.25, yaw=-10)
        self.daggers, self.dhands = [], {}
        for sx in (-1, 1):
            hd_ = J[("hand", sx)]
            ax = _n(np.array([sx * DAG_X, 0.35, -1.0]))
            dg = dagger_ops(hd_, ax, (0.0, -1.0, 0.0), blade=3.4 * max(1.0, s / 0.8) ** 0.5, s=max(0.8, s))
            for i_, (op_, q_, k_) in enumerate(dg):
                if isinstance(q_, Blade):
                    dg[i_] = (op_, Blade(q_.p, np.maximum(q_.hw, [0.5, 0.5, 0.42, 0.0]), max(q_.t, config.fdm_pick(0.92, 1.15)), q_.n), k_)
            self.daggers += dg
            self.dhands[sx] = (hd_, ax)

    def body_ops(self, hero):
        J = hero.J
        b = hero.body["bulk"]
        ops = torso_ops(J, belly=0.2 + hero.body["belly"], chest_mul=1.0 * hero.body["chest_mul"]) + bk.torso_extra_ops(J)
        det = []
        for sx in (-1, 1):
            ops += bk.arm_ops(J, sx, sleeve=1.1 * b)
            ops += bk.leg_ops(J, sx, trouser=1.06 * b)
            bo, de = parts.footwear(hero, sx, "softboots", top=0.5, cuff=False)
            ops += bo
            det += de
        return ops, det

    def prims(self, hero):
        return [("add", self.skirt, 0)] + self.daggers

    def dress(self, f, hero):
        J, s, gi = hero.J, hero.s, hero.girth
        Rp, Rc, up_c, fwd_c = hero.Rp, hero.Rc, hero.up_c, hero.fwd_c
        pel, neck, rf = J["pelvis"], J["neck"], config.r_feature
        up_p = Rp @ np.array([0, 0, 1.0])
        wc, skirt = self.wc, self.skirt
        b = hero.body["bulk"]
        f.apply(skirt, "add", 0.25)
        b_pt = wc - up_p * config.fdm_pick(1.2, 0.3) * s
        arms = [(J[("sh", sx)], J[("elbow", sx)]) for sx in (-1, 1)]

        def region(X, Y, Z):
            X, Y, Z = np.broadcast_arrays(X, Y, Z)
            d_top = (X - neck[0]) * up_c[0] + (Y - neck[1]) * up_c[1] + (Z - neck[2]) * up_c[2] + 0.25 * s
            d_bot = -((X - b_pt[0]) * up_p[0] + (Y - b_pt[1]) * up_p[1] + (Z - b_pt[2]) * up_p[2])
            q = np.stack([X - neck[0], Y - neck[1], Z - neck[2]], -1)
            along = q @ up_c
            perp = np.linalg.norm(q - along[..., None] * up_c, axis=-1)
            return np.maximum(np.maximum(d_top, d_bot), 1.25 * s - perp)

        def taper(X, Y, Z):
            X, Y, Z = np.broadcast_arrays(X, Y, Z)
            w = np.ones(X.shape)
            for c, e in arms:
                ab = e - c
                tt = np.clip(((X - c[0]) * ab[0] + (Y - c[1]) * ab[1] + (Z - c[2]) * ab[2]) / float(ab @ ab), -0.3, 1.0)
                dd = np.sqrt((X - c[0] - ab[0] * tt) ** 2 + (Y - c[1] - ab[1] * tt) ** 2 + (Z - c[2] - ab[2] * tt) ** 2)
                w = np.minimum(w, np.clip((dd - 1.6 * s * b) / 0.7, 0.0, 1.0))
            return w
        R = 7.0 * s * gi
        shell_panel(f, config.fdm_pick(0.65, 0.75), region, np.minimum(pel, neck) - R, np.maximum(pel, neck) + R, k=0.06, taper=taper)
        cloth_noise(f, J, hero.seed, amp=0.03, cell=1.1,
                    keep_clear=[(J["head"], 3.4 * hero.hs), (J[("hand", -1)], 2.0), (J[("hand", 1)], 2.0)])
        add_ring(f, surface_ring(f, neck - up_c * 0.25 * s, up_c, fwd_c, 0.3, n=32, out=0.0, t_max=4.0 * s), 0.35 * max(0.8, s), k=0.12)
        hemb = []
        for a_ in np.radians(np.arange(-180, 180, 6)):
            hemb.append(f.surface_point(np.array([skirt.c[0], skirt.c[1], skirt.zb + 0.35]), np.array([math.sin(a_), -math.cos(a_), 0.0]),
                                        t_max=6.0 * s * gi))
        for a_, b_ in zip(hemb, hemb[1:] + hemb[:1]):
            if a_ is not None and b_ is not None and np.linalg.norm(b_ - a_) < 1.0:
                f.add(Cone(a_, b_, rf(0.3)), k=0.1)
        for sx in (-1, 1):  # sleeves: folds, shirt cuffs, laced bracers
            el, wr, sh = J[("elbow", sx)], J[("wrist", sx)], J[("sh", sx)]
            sleeve_folds(f, el, sh, 1.05 * s * b, n=3, s=s, side=wr - el)
            axw = _n(wr - el)
            f.add(Torus(wr - axw * 0.05, axw, 0.66 * s * b + 0.05, rf(0.2)), k=0.06)
            a, bb = lerp(el, wr, 0.45), lerp(el, wr, 0.9)
            f.add(Cone(a, bb, 0.98 * s * b, 0.85 * s * b), k=0.06)
            ax = _n(bb - a)
            for t in (0.0, 1.0):
                f.add(Torus(lerp(a, bb, t), ax, (0.98 - 0.13 * t) * s * b - 0.03, rf(0.12)), k=0.04)
            M = _basis(ax, _n(np.array([sx * 0.7, 0.0, 1.0])))
            wd, out = M[:, 0], M[:, 1]
            if not config.FDM:
                for sg in (-1, 1):
                    pts = []
                    for t in np.linspace(0.12, 0.88, 9):
                        q = f.surface_point(lerp(a, bb, t) + wd * sg * (-0.4 + 0.8 * (t - 0.12) / 0.76) * s, out, t_max=2.0 * b)
                        if q is not None:
                            pts.append(q)
                    groove_line(f, pts, r=0.05, max_gap=1.0)
        if not hero.race.FEET:  # trouser cuffs rolled over the boot tops, laid on the leg's surface
            for sx in (-1, 1):
                kn, an = J[("knee", sx)], J[("ankle", sx)]
                ring = surface_ring(f, lerp(kn, an, 0.5), _n(kn - an), hero.fwd_p, 0.0, n=24, out=0.05, t_max=3.0 * s * b)
                if len(ring) > 8:
                    add_ring(f, ring, rf(0.25), k=0.1)
        self.bandolier(f, hero)
        belt = surface_ring(f, wc, Rp @ np.array([0, 0.12, 1.0]), Rp @ np.array([0, -1.0, 0]), 0.4, n=44, out=0.1, t_max=8.0 * s * gi)
        add_strap(f, belt, wc, config.fdm_min(0.7 * max(0.8, s), 1.2), config.fdm_min(0.6, 1.0), k=0.1)
        if belt:
            front = min(belt, key=lambda q: q @ (Rp @ np.array([0, 1.0, 0])))
            parts.buckle(f, front, max(0.8, s))
        for ang in (62, -62, -150):
            a = math.radians(ang)
            d = Rp @ np.array([math.sin(a), -math.cos(a), 0.0])
            q = f.surface_point(wc - up_p * 0.9 * s, d, t_max=8.0 * s * gi)
            if q is None:
                continue
            M = _basis(d, up_p)
            ps = max(0.8, s) / 0.8
            c = q + d * config.fdm_pick(0.4, 0.5) * ps - up_p * 0.1
            pz = config.fdm_pick(0.45, 0.62) * ps
            f.add(Box(c, (config.fdm_pick(0.65, 0.78) * ps, config.fdm_pick(0.75, 0.9) * ps, pz), config.fdm_pick(0.3, 0.25), M), k=0.12)
            f.add(Box(c + M[:, 1] * 0.55 * ps + d * 0.1, (config.fdm_pick(0.7, 0.83) * ps, config.fdm_pick(0.4, 0.55) * ps, pz), 0.2, M), k=0.05)
            f.add(Sphere(c + M[:, 1] * 0.18 * ps + d * (pz + 0.05), rf(0.18)), k=0.03)
        if not hero.has("no_cloak"):
            for op, q, k in cape_ops(J):
                f.apply(q, op, k)
        stitch_lines(f, J)
        q = f.surface_point(neck - up_c * 0.3 * s, fwd_c + up_c * 0.2, t_max=5.0 * s)
        if q is not None:  # round clasp and cord at the throat
            nq = grad(f, q)
            f.add(Disc(q + nq * 0.15, nq, 0.62 * max(0.8, s), config.fdm_pick(0.4, 0.8), rr=0.12), k=0.05)
            f.add(Sphere(q + nq * 0.4, rf(0.26)), k=0.05)
            cord = []
            for x in np.linspace(-3.0, 3.0, 13):
                qq = f.surface_point(hero.Pc((x, 0.0, 2.2 - 0.12 * abs(x))), fwd_c + up_c * 0.4, t_max=5.0 * s)
                if qq is not None:
                    cord.append(qq + grad(f, qq) * 0.05)
            for a_, b_ in zip(cord[:-1], cord[1:]):
                if np.linalg.norm(b_ - a_) < 1.2:
                    f.add(Cone(a_, b_, rf(0.16)), k=0.05)
        if not hero.has("no_cloak"):
            k = s / 0.8
            top_c = hero.Pc((0, 0.6, 2.4))
            rh = (min(5.2 * k, hero.R_top - 4.5), min(4.8 * k, hero.R_top - 4.5))
            cloak = CloakShell(top_c - np.array([0, 0.3 * k, 0]), (pel[0], pel[1] + 2.2 * min(k, 1.2)), float(top_c[2]) + 0.6 * k, hero.g + 0.6,
                               (3.3 * s * gi, 1.3 * s * gi), rh, config.fdm_pick(0.95, 1.2), hero.seed + 31, fold=0.8 * min(1.0, k), n_folds=8)
            f.add(cloak, k=0.3)
            hem = [q for q in cloak.hem_points(44) if math.hypot(q[0], q[1]) < hero.R_top - 0.6]
            for a_, b_ in zip(hem[:-1], hem[1:]):
                if np.linalg.norm(b_ - a_) < 1.5:
                    f.add(Cone(a_, b_, config.fdm_pick(0.42, 0.62)), k=0.2)

    def bandolier(self, f, hero):
        """Left shoulder to right hip, ending under the belt, four leaf-bladed throwing knives."""
        J, s = hero.J, hero.s
        A, B = hero.Pc((2.3, 0.0, 1.9)), hero.Pp((-2.7, 0.0, 0.2))
        C0, Dv = 0.5 * (A + B), _n(B - A)
        fwq = _n(hero.fwd_c - Dv * (hero.fwd_c @ Dv))
        path = []
        for phi in np.linspace(math.pi * 0.9, 0.0, 36):
            r_ = surface_path(f, [(C0, math.cos(phi) * Dv + math.sin(phi) * fwq)], t_max=10.0 * s * hero.girth)
            if r_:
                path.append(r_[0])
        sw = config.fdm_min(0.4, 0.8)
        ks = max(0.8, s) / 0.8
        if len(path) <= 8:
            return
        band_panel(f, path, 0.8 * ks, sw, k=0.08)
        n_p = len(path)
        tp = config.fdm_pick(0.62, 1.0)  # knife blades: above the 0.54 mm wall limit
        hh = np.array(config.fdm_pick((0.18, 0.5, 0.15), (0.5, 0.5, 0.28))) * np.array([ks, ks, 1.0])
        for i in [int(round(x)) for x in np.linspace(0.2 * n_p, 0.8 * n_p - 1, 4)]:
            q = path[i]
            T0 = path[min(i + 1, n_p - 1)] - path[max(i - 1, 0)]
            nrm = grad(f, q)
            T = _n(T0 - nrm * (T0 @ nrm))
            u = np.cross(T, nrm)
            Mk = np.stack([u, T, nrm], 1)
            base_c = q + nrm * (sw + 0.02)
            ch = base_c - T * 0.5 * ks + nrm * hh[2] * 0.8
            f.add(Box(ch, tuple(hh), 0.08, Mk), k=0.03)
            if not config.FDM:
                f.add(Box(ch, (hh[0] + 0.22, 0.17, hh[2] + 0.12), 0.08, Mk), k=0.03)
            wb = config.fdm_pick(0.5, 0.95) * ks
            leaf = [(0, 0), (0.45 * wb, 0.25 * ks), (0.5 * wb, 0.7 * ks), (0.28 * wb, 1.1 * ks), (0, 1.4 * ks),
                    (-0.28 * wb, 1.1 * ks), (-0.5 * wb, 0.7 * ks), (-0.45 * wb, 0.25 * ks)]
            f.add(Plate(base_c + nrm * tp * 0.45, u, T, leaf, tp, rr=0.05), k=0.03)

    def headgear_under(self, f, hero, P):
        if hero.cover != "hood":
            return
        J2, P2 = fitted(hero, grow=1.02)
        self.J2 = J2
        hood, self.plane = hood_parts(J2, P2, ear_holes=hero.has("ears_through_hood"))
        for op, q, k in hood:
            f.apply(q, op, k)

    def headgear(self, f, hero, P):
        if hero.cover == "hood":
            hood_hem(f, self.J2, self.plane)

    def hands(self, f, hero):
        J, s, race = hero.J, hero.s, hero.race
        for sx in (-1, 1):
            hd_, ax = self.dhands[sx]
            back = (sx * 1.0, 0.0, 0.0)
            fb = bk.grip_ops(hd_, -ax, back, config.r_haft(0.45), s=s * 1.05 * hero.body.get("hand_mul", 1.0), thumb_end=1)
            for op, q, k in fb:
                f.apply(q, op, k)
            race.hand_detail(f, hero, hd_, -ax, back)
            grip_wrap(f, hd_, ax, 1.7 * max(0.8, s), config.r_haft(0.45), s=max(0.8, s))
        for op, q, k in self.daggers:
            f.apply(q, op, k)


KIT = Rogue()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/classes/rogue.py", "class": {"key": "rogue", "name": "Rogue"}}
# ///
