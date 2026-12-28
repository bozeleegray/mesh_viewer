"""Wizard: robed spellcaster with a crystal-headed staff and an orb conjured over the open palm (port of the
Elf Wizard detail pass onto any race; the race supplies the head, ears and hair).

Standing easy, the weight on the back foot, the right hand gripping a knotted staff (bark grooves, ringed
knot scars, a carved spiral band, leather binding below the hand, five twisting roots cradling a quartz
crystal), the left hand open and palm up under a swirl-grooved orb fed by three spiralling wisps. A long
robe pooling at the feet with irregular folds, cloth eased over the forward knee and the chest, folds down
the bodice and gathers under a wide sash knotted at the left hip with two fringed tails; an embroidered band
above the hem (two raised borders, lozenges and dots between them); a flap pouch with a toggle; a strapped
spell book on the right hip. Bell sleeves with hanging drapes and rolled, stitched hems; a shoulder mantle
open at the throat over a high rolled neckline. Headgear: a wide soft-brimmed hat whose tall crown bends back
and to the side (creases, a band, a crescent pin), fitted to the race's cranium. Pointed slippers peep from
under the hem (unless the race has its own feet). Base: a quartz cluster and two fallen leaves on flagstones.
"""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Box, Cone, Ellipsoid, Sphere
from detailed.biped import grad, lerp, tube
from detailed.canine import _basis, _n
from detailed.elf_wizard import base_props as crystal_props, hat_ops, mantle, pouch
from detailed.folk import Torus, cloth_noise
from detailed.human import add_strap, arm_ops, open_hand_ops, surface_ring, torso_ops
from detailed.tailor import band_panel, groove_line, streak_texture, surface_path
from detailed.wizard_mentor import Crystal, Robe, book, make_sleeves, mantle_details

from heroes.core import ClassKit
from heroes.headgear import fitted

UP = np.array([0, 0, 1.0])
TAGS = {"role": "wizard", "weapons": ["staff"], "gear": ["orb", "crystal", "sash", "pouch", "spell book"],
        "armor": "none", "features": ["wizard hat", "robe", "mantle", "bell sleeves", "magic effect"],
        "pose": "standing"}


class Wizard(ClassKit):
    KEY = "wizard"
    NAME = "Wizard"
    RUST = True
    HEADGEAR = ("hat", "none")
    BASE = "flagstone"
    TAGS = TAGS

    def stance(self, hero):
        return {"pelvis_rot": (0, 0, 6), "chest_rot": (-3, 0, -6), "head_rot": (1, 0, 16),
                "toe": {1: (0.35, -1.0, 0), -1: (-0.3, -1.0, 0)},
                "elbow_pole": {1: (1.0, 0.4, -1.0), -1: (-0.6, 0.8, -0.6)},
                "feet": {1: (1.42, -1.51), -1: (-1.51, 0.85)}, "crouch": 0.994, "pelvis_xy": (0.0, 0.38),
                "hands": {1: (-0.94, -5.55, -4.81), -1: (-0.38, -3.23, -7.52)}}

    def setup(self, hero):
        J, s, gi = hero.J, hero.s, hero.girth
        pel = J["pelvis"]
        rng = np.random.default_rng(hero.seed)
        self.waist = pel + hero.Rp @ (np.array([0, 0, 1.35]) * s)
        folds = []
        for i in range(14):
            th = -math.pi + 2 * math.pi * (i + rng.uniform(-0.3, 0.3)) / 14
            if i % 2:
                folds.append((th, rng.uniform(0.1, 0.16), -rng.uniform(0.45, 0.7), rng.uniform(0.0, 4.0)))
            else:
                folds.append((th, rng.uniform(0.17, 0.28), rng.uniform(0.45, 0.8), rng.uniform(0.0, 5.0)))
        folds += [(math.radians(a), 0.13, -0.7, 1.0) for a in (-150, 160, 100, -100)]
        self.robe = Robe((pel[0], pel[1] - 0.05 * s, 0), 2.9 * s * gi, 2.4 * s * gi, self.waist[2] + 0.6 * s, hero.g,
                         flare=0.17, folds=folds, pool=0.6 * s, lift=config.fdm_pick(0.9, 1.05), back=0.55)
        self.mantle = mantle(J)
        rh = J[("hand", -1)]
        self.B = np.array([rh[0] - 1.0 * s, rh[1] + 0.4 * s, hero.H - 0.2])
        self.sd = _n(rh - self.B)
        self.T = self.B + self.sd * ((J["crown"][2] + 2.5 * s - self.B[2]) / self.sd[2])
        hero.extents.append(self.T + self.sd * 4.0)
        lh = J[("hand", 1)]
        self.fin = _n(np.array([0.2, -1.0, 0.0]))
        self.hand_c = lh + np.array([0, 0, -0.15 * s])
        self.R_o = 1.55 * min(1.0, 0.5 + 0.5 * s)
        self.orb_c = self.hand_c + np.array([0, 0, 2.9 * s]) + self.fin * 0.3 * s
        hero.extents.append(self.orb_c + np.array([0, 0, 2.0]))
        if hero.cover == "hat":
            J2, P2 = fitted(hero)
            self.hat, tip = hat_ops(J2, P2)
            hero.extents.append(tip + UP * 1.0)

    def body_ops(self, hero):
        J = hero.J
        b = hero.body["bulk"]
        ops = [o for o in torso_ops(J, belly=hero.body["belly"], chest_mul=0.88 * hero.body["chest_mul"])
               if not (isinstance(o[1], Sphere) and any(np.allclose(o[1].c, J[("sh", sx)]) for sx in (-1, 1)))]
        for sx in (-1, 1):
            ops += arm_ops(J, sx, sleeve=0.78 * b)
        return ops, []

    def prims(self, hero):
        return [("add", self.robe, 0), ("add", self.mantle[0], 0)]

    def dress(self, f, hero):
        J, s = hero.J, hero.s
        Rp, Rc, up_c, fwd_c = hero.Rp, hero.Rc, hero.up_c, hero.fwd_c
        pel, g, rf = J["pelvis"], hero.g, config.r_feature
        lh, rh = J[("hand", 1)], J[("hand", -1)]
        waist = self.waist
        f.apply(self.robe, "add", 0.8)
        kn = J[("knee", 1)]
        f.add(Ellipsoid(kn + np.array([0, -0.8, 0.2]) * s, np.array([1.4, 1.1, 2.4]) * s * hero.girth), k=1.4)
        f.add(Ellipsoid(hero.Pc((0, 0.1, -2.0)), np.array([2.85, 2.15, 2.6]) * s * hero.girth, Rc), k=0.9)  # bodice
        if not config.FDM:
            for x in (-1.5, -0.6, 0.5, 1.4):
                fp = surface_path(f, [(hero.Pc((x * 0.4, 0.1, z)), Rc @ _n(np.array([x * 0.35, -1.0, 0])))
                                      for z in np.linspace(-0.6, -3.6, 6)], t_max=6.0 * s)
                groove_line(f, fp, r=0.11, k=0.08, sink=0.04, max_gap=1.6)
        cloth_noise(f, J, hero.seed, amp=0.05, cell=1.4, keep_clear=[(J["head"], 3.2 * hero.hs), (lh, 2.0), (rh, 2.0)])
        if not config.FDM:  # gathers under the sash
            for x in np.linspace(-2.6, 2.6, 13):
                for side in (-1, 1):
                    q = f.surface_point(waist - UP * 0.9 * s + Rp @ np.array([x * s, 0, 0]), Rp @ np.array([0, side * 1.0, 0]), t_max=6.0 * s)
                    if q is not None:
                        f.sub(Cone(q + UP * 0.45 * s, q - UP * (0.9 + 0.3 * abs(math.sin(x * 3))) * s, 0.08, 0.04), k=0.04)
        # embroidered band above the hem
        z0, z1 = g + 2.1 * s, g + 3.4 * s
        o = (pel[0], pel[1] - 0.05 * s)
        tm = 9.0 * s * hero.girth
        for z in (z0, z1):
            ring = [f.surface_point((o[0], o[1], z), (math.sin(th), -math.cos(th), 0.0), t_max=tm)
                    for th in np.linspace(0, 2 * math.pi, 96, endpoint=False)]
            for a_, b_ in zip(ring, ring[1:] + ring[:1]):
                if a_ is not None and b_ is not None and np.linalg.norm(b_ - a_) < 0.9:
                    f.add(Cone(a_, b_, rf(config.fdm_pick(0.2, 0.42))), k=0.08)
        if not config.FDM:
            zm = (z0 + z1) / 2
            for i, th in enumerate(np.linspace(0, 2 * math.pi, 40, endpoint=False)):
                q = f.surface_point((o[0], o[1], zm), np.array([math.sin(th), -math.cos(th), 0.0]), t_max=tm)
                if q is None:
                    continue
                nq = grad(f, q)
                if abs(nq[2]) > 0.6:
                    continue
                tg = _n(np.cross(UP, nq))
                hsz = 0.4 * min(1.0, s)
                if i % 2 == 0:
                    groove_line(f, [q + UP * hsz, q + tg * 0.9 * hsz, q - UP * hsz, q - tg * 0.9 * hsz, q + UP * hsz],
                                r=0.06, k=0.03, sink=0.02)
                else:
                    f.sub(Sphere(q, 0.13), k=0.02)
        # sash knotted at the left hip with two fringed tails
        belt = surface_ring(f, waist, Rp @ np.array([0, 0, 1.0]), Rp @ np.array([0, -1.0, 0]), 0.3, n=44, out=0.05,
                            t_max=8.0 * s * hero.girth)
        add_strap(f, belt, waist, 1.25 * s, config.fdm_min(0.5, 1.0), k=0.14)
        kd = Rp @ _n((0.65, -1.0, 0))
        kq = f.surface_point(waist, kd, t_max=8.0 * s * hero.girth)
        if kq is not None:
            f.add(Ellipsoid(kq + kd * 0.3 * s, np.array([0.6, 0.45, 0.55]) * s, _basis(kd, (0, 0, 1))), k=0.12)
            for ox, ln in ((-0.3, 5.6), (0.35, 4.6)):
                o0 = waist + Rp @ np.array([ox * s, 0, 0])
                pts = [kq + kd * 0.25 * s] + surface_path(f, [(o0 - np.array([0, 0, dz * s]), _n(kd + Rp @ np.array([ox * 0.4, 0, 0])))
                                                              for dz in np.linspace(0.8, ln, 7)], t_max=10.0 * s)
                if len(pts) > 2:
                    band_panel(f, pts, 1.15 * s, config.fdm_pick(0.62, 0.8), k=0.05)
                    e = pts[-1]
                    nq = grad(f, e)
                    tg = _n(np.cross(nq, UP))
                    if not config.FDM:
                        for t_ in np.linspace(-0.4, 0.4, 5):
                            f.sub(Box(e + tg * t_ * s + nq * 0.4 - UP * 0.05, (0.045, 0.6 * s, 0.25), 0.02, _basis(UP, tg)), k=0.01)
        pd = Rp @ _n((-0.8, -0.6, 0))
        pq = f.surface_point(waist, pd, t_max=8.0 * s * hero.girth)
        if pq is not None:
            pouch(f, pq, grad(f, pq), UP, s)
        bd = Rp @ _n((-0.75, 0.66, 0))
        bq = f.surface_point(waist - UP * 3.2 * s, bd, t_max=9.0 * s * hero.girth)
        if bq is not None and s > 0.75:  # strapped spell book on the right hip (Small casters carry it in hand)
            nb = _n(grad(f, bq) * np.array([1, 1, 0.3]))
            bR = np.stack([_n(np.cross(UP, nb)), nb, UP], 1)
            bR[:, 0] = np.cross(bR[:, 1], bR[:, 2])
            bc = bq + nb * (0.55 + config.fdm_pick(0.4, 0.64) - 0.15)
            if config.FDM:
                f.add(Box(bc + bR[:, 0] * 0.1, (2.05, 1.05, 1.62), 0.2, bR), k=0.05)
                f.add(Cone(bc - bR[:, 0] * 1.9 - bR[:, 2] * 1.6, bc - bR[:, 0] * 1.9 + bR[:, 2] * 1.6, 1.0), k=0.15)
            else:
                book(f, bc, bR)
            tq = f.surface_point(waist, _n(bd), t_max=8.0 * s * hero.girth)
            if tq is not None:
                add_strap(f, [tq + grad(f, tq) * 0.1, lerp(tq, bc + UP * 1.7, 0.5) + nb * 0.5, bc + UP * 1.75 - bR[:, 0] * 1.4],
                          bc, config.fdm_min(0.6, 1.0), config.fdm_pick(0.62, 0.75), closed=False, k=0.08)
        # bell sleeves, mantle, neckline
        self.cuffs = make_sleeves(f, J, hero.seed)
        man, Pm, up_m, fwd_m = self.mantle
        f.apply(man, "add", 0.3)
        mantle_details(f, J, Pm, up_m, fwd_m)
        f.add(Cone(J["neck"] - up_c * 1.6 * s + fwd_c * 0.2 * s, J["neck"] + up_c * 0.35 * s, 1.25 * s, 0.85 * s), k=0.5)
        nl = surface_ring(f, J["neck"] + up_c * 0.25 * s, up_c, fwd_c, 0.0, n=28, t_max=5.0 * s)
        for a_, b_ in zip(nl, nl[1:] + nl[:1]):
            if np.linalg.norm(b_ - a_) < 1.2:
                f.add(Cone(a_, b_, rf(config.fdm_pick(0.22, 0.4))), k=0.08)
        if not hero.race.FEET:  # pointed slippers peeping from under the hem
            for sx in (-1, 1):
                an = J[("ankle", sx)]
                fw = _n(np.array([J[("toe", sx)][0], J[("toe", sx)][1], 0.0]))
                q = f.surface_point(np.array([an[0], pel[1], hero.H + 0.55 * s]), fw, t_max=8.0 * s)
                c0 = (q - fw * 0.5 * s) if q is not None else an
                c0 = np.array([c0[0], c0[1], hero.H + 0.5 * s])
                f.add(Ellipsoid(c0, np.array([0.8, 1.25, 0.58]) * s, _basis((0, 0, 1), fw)), k=0.3)
                tube(f, [c0 + fw * 0.8 * s, c0 + fw * 1.7 * s + np.array([0, 0, 0.1 * s]), c0 + fw * 2.2 * s + np.array([0, 0, 0.5 * s])],
                     [0.58 * s, 0.42 * s, config.r_feature(0.3)], k=0.2)

    def headgear(self, f, hero, P):
        if hero.cover == "hat":
            for op, q, k in self.hat:
                f.apply(q, op, k)

    def hands(self, f, hero):
        J, s, race = hero.J, hero.s, hero.race
        rh = J[("hand", -1)]
        rf = config.r_feature
        # orb over the open left palm
        oh = open_hand_ops(self.hand_c, self.fin, (0, 0, 1.0), s=s * 0.95 * hero.body.get("hand_mul", 1.0), spread=1.8)
        for op, q, k in oh:
            f.apply(q, op, k)
        f.add(Cone(J[("wrist", 1)] - self.cuffs[1][1] * 0.9 * s, self.hand_c, 0.5 * s, 0.6 * s), k=0.2)
        orb_c, R_o = self.orb_c, self.R_o
        f.add(Sphere(orb_c, R_o), k=0.0)
        if not config.FDM:
            for j in range(3):
                pts = []
                for t in np.linspace(0, 1, 16):
                    a = 2 * math.pi * (t * 1.2 + j / 3)
                    z = (-0.85 + 1.7 * t) * R_o / 1.55
                    rr = math.sqrt(max(R_o * R_o - z * z, 0.05))
                    pts.append(orb_c + np.array([rr * math.cos(a), rr * math.sin(a), z]))
                groove_line(f, pts, r=0.07, k=0.03, sink=0.01, max_gap=1.2)
        p0 = self.hand_c + np.array([0, 0, 0.25 * s])
        p1 = orb_c - np.array([0, 0, R_o * 0.6])
        for j in range(3):
            pts = []
            for t in np.linspace(0, 1, 12):
                a = 2 * math.pi * (1.1 * t + j / 3)
                rr = (0.55 * math.sin(math.pi * t) + 0.15) * s
                pts.append(lerp(p0, p1, t) + np.array([rr * math.cos(a), rr * math.sin(a), 0]))
            tube(f, pts, [config.fdm_pick(0.32, 0.52)] * len(pts), k=0.08)
        # knotted staff
        B, T, sd = self.B, self.T, self.sd
        rs = config.r_haft(0.56 * min(1.0, 0.6 + 0.4 * s))
        L = float(np.linalg.norm(T - B))
        pts = [B + sd * t + np.array([0.14 * math.sin(t * 0.55), 0.1 * math.cos(t * 0.41), 0]) for t in np.linspace(0, L, 15)]
        tube(f, pts, [rs * 1.15] + [rs] * 13 + [rs * 1.1], k=0.05)
        Mb = _basis(sd, _n(np.cross(sd, (1, 0, 0))))
        for t_, a in ((0.15, 0.3), (0.36, 2.2), (0.56, 4.0), (0.88, 1.1)):
            q = lerp(B, T, t_)
            if np.linalg.norm(q - rh) < 1.6:
                continue
            dvec = Mb @ np.array([math.cos(a), math.sin(a), 0])
            f.add(Ellipsoid(q + dvec * rs * 0.55, (rs * 0.85, rs * 0.85, rs * 1.25), _basis(sd, dvec)), k=0.15)
            f.add(Torus(q + dvec * (rs * 1.35), dvec, 0.3, rf(0.12)), k=0.04)
            if not config.FDM:
                f.sub(Sphere(q + dvec * (rs * 1.42), 0.17), k=0.04)
        if not config.FDM:
            c0 = rh - sd * 3.6 * s
            sp = [c0 + sd * (1.6 * t) + (Mb[:, 0] * math.cos(10 * t) + Mb[:, 1] * math.sin(10 * t)) * (rs + 0.02) for t in np.linspace(0, 1, 20)]
            groove_line(f, sp, r=0.08, k=0.03, sink=0.03, max_gap=0.8)
            for z in (0.0, 1.6):
                f.add(Torus(c0 + sd * z, sd, rs + 0.02, rf(0.11)), k=0.03)
            for j in range(3):
                gp = [lerp(B, T, t) + (Mb[:, 0] * math.cos(j * 2.1 + t * 6) + Mb[:, 1] * math.sin(j * 2.1 + t * 6)) * rs
                      for t in np.linspace(0.62, 0.95, 12)]
                gp = [q for q in gp if np.linalg.norm(q - rh) > 1.5]
                groove_line(f, gp, r=0.06, k=0.03, sink=0.02, max_gap=2.5)
        streak_texture(f, B, T, rs * 1.6, config.fdm_pick(0.04, 0.0), hero.seed + 3, cell=0.25, stretch=0.15, t0=0.05, t1=0.95)
        out = _n(np.array([-1.0, -0.3, 0.15]))
        for k_ in range(4):  # leather binding below the hand
            f.add(Torus(rh - sd * (1.3 + 0.4 * k_) * s, sd + out * 0.12 * (-1) ** k_, rs - 0.05, rf(0.17)), k=0.04)
        cr = T + sd * 2.1
        f.add(Crystal(cr, sd, 0.8, 1.3, 1.75, alpha=58, spin=15), k=0.03)
        u_ = _n(np.cross(sd, (0.3, 0.6, 0.1)))
        v_ = np.cross(sd, u_)
        for k_ in range(5):
            a = k_ * 2 * math.pi / 5 + 0.3
            dr = u_ * math.cos(a) + v_ * math.sin(a)
            dt = u_ * math.cos(a + 0.6) + v_ * math.sin(a + 0.6)
            claw = [T - sd * 0.6, T + dr * 0.8 + sd * 0.5, cr + dt * 1.05 - sd * 0.4, cr + dt * 0.85 + sd * 0.9,
                    cr + (u_ * math.cos(a + 1.1) + v_ * math.sin(a + 1.1)) * 0.55 + sd * 1.55]
            tube(f, claw, [rs * 0.8, rs * 0.68, rf(0.36), rf(0.32), rf(0.3)], k=0.15)
        f.add(Ellipsoid(T, (rs * 1.55, rs * 1.55, rs * 1.3), _basis(sd, (1, 0, 0))), k=0.2)
        f.add(Cone(J[("wrist", -1)] - self.cuffs[-1][1] * 1.0 * s, rh + out * 0.7 * s + self.cuffs[-1][1] * 0.1, 0.54 * s, 0.5 * s), k=0.2)
        back = (-0.8, 0.45, 0.2)
        fb, fd = race.fist(hero, rh, sd, back, rh=rs)
        for op, q, k in fb + fd:
            f.apply(q, op, k)
        race.hand_detail(f, hero, rh, sd, back)
        crystal_props(f, hero.H, hero.seed)


KIT = Wizard()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/classes/wizard.py", "class": {"key": "wizard", "name": "Wizard"}}
# ///
