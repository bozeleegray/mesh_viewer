"""Barbarian: a muscular warrior in a wide, aggressive stance (left foot forward), a double-bitted greataxe
raised overhead in both hands mid-swing, the left hand low near the butt, the right hand above it, the
head poised to come down (re-authored from the Half-Orc Barbarian detail pass, #25, on the shared skeleton
so it fits any race; tusks, mohawks, fur and scales come from the race).

Bare, modelled torso: pectoral masses with a lower border and a sternal furrow, serratus fingers, obliques,
a rectus abdominis cut by three tendinous grooves and the linea alba, lats, scapulae, erector spinae and a
spinal furrow; muscled bare arms and legs with veins over the forearms and biceps; groove scars across the
chest, the right upper arm and the left thigh. A fur loincloth (front, back and side flaps of hide with
ragged hems and strand fur) on a broad belt with a skull buckle; a fur mantle over the left shoulder (a pelt
dome over the deltoid hanging fore and aft, a dangling paw with three claws on the chest) held by a strap
across the chest to the right hip; leather wraps spiralling round both forearms; hide boots with crossed
bindings and rolled cuffs. Greataxe: two crescent blades with ground bevels and nicks, an oval socket with
forged lips, riveted langets, a long spiral leather grip and an iron ferrule. Rocky base.
"""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Ellipsoid, Sphere, frame
from detailed import bandit_kit as kit
from detailed.biped import lerp, rays_points, strap, tube
from detailed.bugbear import Drape
from detailed.canine import _basis, _n, _tip
from detailed.half_orc_barbarian import double_greataxe, forearm_wrap, groove_scar, strand_fur
from detailed.orc_warrior import ShellCap, SideDrape, boot_ops as hide_boot_ops, vein
from detailed.parts import skull_ops
from detailed.human import torso_ops

from heroes.core import ClassKit

TAGS = {"role": "barbarian", "weapons": ["greataxe"], "gear": ["belt", "forearm wraps", "fur mantle"], "armor": "hide",
        "features": ["scars", "loincloth", "boots", "muscular", "bare chest"], "pose": "mid-swing"}


class Barbarian(ClassKit):
    KEY = "barbarian"
    NAME = "Barbarian"
    RUST = True
    HEADGEAR = ("none",)
    BASE = "rocky"
    TAGS = TAGS

    def stance(self, hero):
        return {"pelvis_rot": (0, 0, -8), "chest_rot": (-6, 0, -6), "head_rot": (-8, 0, -6),
                "toe": {1: (0.2, -1.0, 0), -1: (-0.4, -0.9, 0)},
                "knee_pole": {1: (0.5, -1.0, 0.0), -1: (-0.5, -1.0, 0.0)},
                "elbow_pole": {1: (1.0, -0.2, 0.3), -1: (-1.0, 0.1, 0.4)},
                "feet": {1: (4.4, -2.3), -1: (-4.4, 2.3)}, "crouch": 0.9, "pelvis_xy": (0.0, 0.1),
                "hands": {1: (-3.3, -2.6, 8.6), -1: (3.6, -2.2, 9.4)}}

    def setup(self, hero):
        J, s = hero.J, hero.s
        h1, h2 = J[("hand", 1)], J[("hand", -1)]
        self.d = _n(h2 - h1)
        if self.d[2] < 0.3:
            self.d = _n(self.d + np.array([0, 0, 0.6]))
        self.ax = min(1.0, 0.55 + 0.45 * s)  # axe scale (the kit's axe is sized for a Medium wielder)
        self.B = h1 - self.d * 1.6 * self.ax
        self.T = self.B + self.d * 10.0 * self.ax
        hero.extents += [self.T + self.d * 2.0, self.T + np.array([0, 6.0, 0]), self.T - np.array([0, 6.0, 0])]

    def body_ops(self, hero):
        J, s = hero.J, hero.s
        b = hero.body["bulk"]
        Pc, Pp, Rc, Rp = hero.Pc, hero.Pp, hero.Rc, hero.Rp
        Ec = lambda q, r, k: ("add", Ellipsoid(Pc(q), np.asarray(r, float) * s * b, Rc), k)
        Ep = lambda q, r, k: ("add", Ellipsoid(Pp(q), np.asarray(r, float) * s * b, Rp), k)
        ops = torso_ops(J, chest_mul=1.16 * hero.body["chest_mul"], belly=hero.body["belly"]) + kit.torso_extra_ops(J)
        det = []
        for sx in (-1, 1):
            ops += kit.arm_ops(J, sx, sleeve=1.18 * b, bare_forearm=True)
            ops += kit.leg_ops(J, sx, trouser=1.1 * b)
            ops.append(Ec((sx * 2.9, 0.6, -0.6), (1.2, 1.9, 2.9), 0.8))  # lats
            ops.append(Ep((sx * 2.4, -0.8, 2.0), (1.0, 1.5, 1.5), 0.7))  # obliques
            det.append(Ec((sx * 1.55, -1.5, 0.75), (1.75, 0.95, 1.3), 0.5))  # pectoral mass
            det.append(("sub", Cone(Pc((sx * 0.35, -2.6, -0.4)), Pc((sx * 3.0, -1.85, -0.25)), 0.15 * s), 0.12))  # lower pec border
            det.append(Ep((sx * 0.7, -1.75, 2.6), (0.65, 0.42, 2.1), 0.35))  # rectus abdominis
            det.append(Ec((sx * 1.9, 1.95, 1.0), (1.2, 0.45, 1.2), 0.35))  # scapulae
            det.append(Ep((sx * 0.75, 1.55, 3.0), (0.6, 0.55, 2.4), 0.4))  # erector spinae
            for z in (-0.4, -1.2, -2.0):  # serratus fingers
                det.append(("add", Ellipsoid(Pc((sx * 2.95, -1.35, z)), np.array([0.35, 0.55, 0.36]) * s * b,
                                             Rc @ _basis((sx * 0.4, -1.0, 0.3), (0, 0, 1))), 0.2))
            if not hero.race.FEET:
                bo, bd, bi = hide_boot_ops(J[("ankle", sx)], J[("toe", sx)], s=1.1 * s * hero.body.get("foot_mul", 1.0), ground=hero.g)
                ops += bo
                det += bd
        for z in (2.0, 3.0, 4.0):  # tendinous intersections
            det.append(("sub", Cone(Pp((-1.3, -2.25, z + 0.1)), Pp((1.3, -2.25, z - 0.1)), 0.13 * s), 0.1))
        det.append(("sub", Cone(Pp((0, -2.2, 1.0)), Pp((0, -2.25, 4.6)), 0.13 * s), 0.1))  # linea alba
        det.append(("sub", Cone(Pc((0, -2.65, -0.6)), Pc((0, -2.35, 2.0)), 0.16 * s), 0.12))  # sternal furrow
        det.append(("sub", Cone(Pc((0, 2.5, -3.0)), Pc((0, 2.55, 2.0)), 0.2 * s), 0.14))  # spinal furrow
        return ops, det

    def dress(self, f, hero):
        J, s, gi = hero.J, hero.s, hero.girth
        Pc, Pp = hero.Pc, hero.Pp
        b = hero.body["bulk"]
        pel = J["pelvis"]
        seed = hero.seed
        for sx in (-1, 1):  # veins, wraps
            S, E_, W = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
            vein(f, lerp(E_, W, 0.1), W - E_, 0.8 * float(np.linalg.norm(W - E_)), (math.radians(-110 if sx < 0 else 70), 0.35), seed + 3 + sx)
            vein(f, lerp(S, E_, 0.35), E_ - S, 0.5 * float(np.linalg.norm(E_ - S)), (math.radians(90), 0.25), seed + 7 + sx, r=0.12)
            forearm_wrap(f, E_, W, 1.3 + sx)
        c0 = Pc((0, -0.5, 0.0))
        groove_scar(f, [(c0, _n(hero.Rc @ np.array(v))) for v in ((-0.65, -1, 0.42), (-0.4, -1, 0.22), (-0.15, -1, 0.06), (0.1, -1, -0.1), (0.35, -1, -0.26))])
        S, E_ = J[("sh", -1)], J[("elbow", -1)]
        groove_scar(f, [(lerp(S, E_, t), _n((-1.0, -0.7, -0.2 + 0.8 * (t - 0.3)))) for t in (0.3, 0.42, 0.54, 0.66)])
        hp, kn = J[("hip", 1)], J[("knee", 1)]
        groove_scar(f, [(lerp(hp, kn, t), _n((0.6, -1.0, 0.6 - 1.4 * (t - 0.35)))) for t in (0.35, 0.45, 0.55, 0.66)])
        if not hero.race.FEET:  # crossed boot bindings and rolled cuffs
            for sx in (-1, 1):
                a = J[("ankle", sx)]
                kz = J[("knee", sx)]
                top = lerp(a, kz, 0.45)
                hgt = float(top[2] - a[2])
                for sg in (-1, 1):
                    rays = []
                    for t in np.linspace(0, 1, 13):
                        ang = math.radians(sg * 540 * t + (0 if sg > 0 else 180))
                        rays.append((a + np.array([0, 0, 0.1 + hgt * 0.85 * t]), (math.cos(ang), math.sin(ang), 0.0)))
                    strap(f, rays_points(f, rays, off=0.0, t_max=3.5 * s * b), 0.5 * max(0.8, s), 0.3)
                ring = rays_points(f, [(a + np.array([0, 0, hgt]), (math.cos(q), math.sin(q), 0.0)) for q in np.radians(np.arange(0, 360, 30))],
                                   t_max=3.5 * s * b)
                if len(ring) > 3:
                    rc = config.fdm_pick(0.42, 0.6)
                    tube(f, [p + nn * (0.4 - rc) for p, nn in ring] + [ring[0][0] + ring[0][1] * (0.4 - rc)], rc, k=0.12)
        # loincloth: front, back and side flaps of fur hide below the belt
        th = config.fdm_pick(1.4, 1.55)
        zt, zb = pel[2] + 1.4 * s, pel[2] - 6.0 * s
        yf, yb = pel[1] - 2.95 * s * gi, pel[1] + 3.1 * s * gi
        f.add(Drape(pel[0], 2.1 * s * gi, 2.6 * s * gi, yf, yf - 0.9 * s, zt, zb, th, seed + 40, lam=2.2 * s, fold=0.42 * s, phase=0.4), k=0.12)
        if not hero.has("tail"):
            f.add(Drape(pel[0], 2.4 * s * gi, 2.8 * s * gi, yb, yb + 0.85 * s, zt, zb - 0.4 * s, th, seed + 41, lam=2.5 * s, fold=0.42 * s, phase=1.7), k=0.12)
        for sx in (-1, 1):
            f.add(SideDrape(sx, pel[1], 1.5 * s, 1.9 * s, pel[0] * sx + 2.95 * s * gi, pel[0] * sx + 4.2 * s * gi, zt - 0.3 * s, pel[2] - 3.2 * s, th,
                            seed + 42 + sx, lam=2.2 * s, fold=0.3 * s, phase=0.9 * sx), k=0.12)
        caps = [((pel[0], yf - 0.45 * s, zt - 0.8 * s), (pel[0], yf - 0.85 * s, zb + 0.4 * s), 2.9 * s * gi),
                ((pel[0], yb + 0.4 * s, zt - 0.8 * s), (pel[0], yb + 0.8 * s, zb), 3.1 * s * gi),
                ((pel[0] + 3.4 * s * gi, pel[1], zt - 0.8 * s), (pel[0] + 3.6 * s * gi, pel[1], pel[2] - 2.8 * s), 2.2 * s),
                ((pel[0] - 3.4 * s * gi, pel[1], zt - 0.8 * s), (pel[0] - 3.6 * s * gi, pel[1], pel[2] - 2.8 * s), 2.2 * s)]
        caps = [(np.array(a, float), np.array(bb, float), r) for a, bb, r in caps]
        strand_fur(f, caps, (0, 0, -1.0), seed + 7, 0.7 * max(0.95, s), 1.4 * max(0.95, s), config.fdm_pick(0.1, 0.13),
                   quiet=[(np.array([pel[0] - 6.0, pel[1], zb - 0.2]), np.array([pel[0] + 6.0, pel[1], zb - 0.2]), 1.2)])
        wc = np.array([pel[0], pel[1] + 0.3 * s, pel[2] + 1.5 * s])
        belt = rays_points(f, [(wc, (math.cos(a), math.sin(a), -0.05)) for a in np.radians(np.arange(0, 360, 15))], off=0.1, t_max=8.0 * s * gi)
        strap(f, belt, 1.35 * max(0.8, s), 0.5, closed=True, rivets=0)
        q = f.surface_point(wc, hero.fwd_p, t_max=8.0 * s * gi)
        if q is not None:
            for op, p, k in skull_ops(q + hero.fwd_p * 0.35 * s, yaw=0, pitch=-5, scale=0.5 * max(0.95, s), jaw=False):
                f.apply(p, op, k)
        if not hero.has("no_cloak"):  # fur mantle over the left shoulder
            sh = J[("sh", 1)]
            Sm = sh + hero.up_c * 0.0 * s - hero.side_c * 0.9 * s
            tm = config.fdm_pick(1.0, 1.55)
            up = hero.up_c
            f.add(ShellCap(Sm, 2.9 * s * b, tm, _n(up + hero.side_c * 0.35), 62), k=0.25)
            f.add(ShellCap(Sm + (-hero.fwd_c * 0.3 - up * 0.4) * s, 3.2 * s * b, tm, _n(-hero.fwd_c * 0.85 + up * 0.45 + hero.side_c * 0.15), 48), k=0.3)
            f.add(ShellCap(Sm + (hero.fwd_c * 0.2 - up * 0.4) * s, 3.2 * s * b, tm, _n(hero.fwd_c * 0.9 + up * 0.35 + hero.side_c * 0.1), 42), k=0.3)
            paw0 = Pc((2.4 * gi, -3.35 * gi, 1.4))
            paw1 = Pc((2.2 * gi, -3.55 * gi, -0.6))
            ps = max(0.8, s)
            f.add(Cone(paw0 + np.array([0.2, 0.3, 0.9]) * ps, paw1, 0.75 * ps, 0.62 * ps), k=0.25)
            f.add(Ellipsoid(paw1 + np.array([0, -0.05, -0.35]) * ps, np.array([0.85, 0.55, 0.6]) * ps), k=0.2)
            for j in (-1, 0, 1):
                c1 = paw1 + np.array([0.42 * j, -0.25, -0.75]) * ps
                f.add(Cone(c1, c1 + np.array([0.05 * j, 0.25, -0.6]) * ps, config.r_feature(0.32), config.r_feature(0.2)), k=0.06)
            caps_m = [(Sm + up * 1.2 * s, Sm + hero.side_c * 1.4 * s + up * 0.6 * s, 3.4 * s),
                      (Sm - hero.fwd_c * 1.8 * s - up * 1.2 * s, Sm - hero.fwd_c * 2.4 * s - up * 3.0 * s, 2.4 * s),
                      (paw0, paw1, 1.0 * ps)]
            strand_fur(f, caps_m, (0.25, 0, -1.0), seed + 9, 0.65 * ps, 1.25 * ps, config.fdm_pick(0.11, 0.13),
                       quiet=[(J["head"], J["head"], 2.8 * hero.hs)])
            rays = [(lerp(Pc((2.2, -0.6, 1.2)), Pp((-3.0, -0.2, 2.2)), t), _n(hero.fwd_c * -1.0 + np.array([0, 0, 0.25]))) for t in np.linspace(0, 1, 9)]
            rays += [(lerp(Pp((-3.0, -0.2, 2.2)), Pc((2.4, 0.4, 1.4)), t), _n(-hero.fwd_c * -1.0 + np.array([0, 0, 0.25]))) for t in np.linspace(0.08, 1, 9)]
            strap(f, rays_points(f, rays, off=0.05, t_max=8.0 * s * gi), 0.95 * ps, 0.4, rivets=0)

    def hands(self, f, hero):
        J, s, race = hero.J, hero.s, hero.race
        d = self.d
        rh = config.r_haft(0.55)
        if self.ax >= 0.99:
            double_greataxe(f, self.B, self.T, (0, -1.0, 0), hero.seed + 50)
        else:
            small_greataxe(f, self.B, self.T, d, self.ax, hero.seed + 50)
        for sx in (1, -1):
            hc = J[("hand", sx)]
            out = _n(np.array([sx * 0.35, -1.0, 0.25]) - d * (np.array([sx * 0.35, -1.0, 0.25]) @ d))
            fb, fd = race.fist(hero, hc, d, out, rh=rh)
            for op, q, k in fb + fd:
                f.apply(q, op, k)
            race.hand_detail(f, hero, hc, d, out)


def small_greataxe(f, B, T, d, k, seed):
    """The double greataxe scaled by k for a Small wielder: haft, ferrule, spiral grip, socket and two
    crescent blades with nicks."""
    from detailed.half_orc_barbarian import CRESCENT
    from detailed.orc_warrior import AxeBlade
    e = _n(np.array([0, -1.0, 0]) - d * (np.array([0, -1.0, 0]) @ d))
    nrm = np.cross(d, e)
    rh = config.r_haft(0.55 * k)
    rf = config.r_feature
    tube(f, [B, T + d * 1.45 * k], [rh * 1.06, rh], k=0.05)
    f.add(Cone(B - d * 0.15 * k, B + d * 0.9 * k, rh + 0.18, rh + 0.14), k=0.05)
    f.add(Sphere(B - d * 0.25 * k, rh + 0.1), k=0.1)
    u_, v_, _w = frame(d)
    L = float(np.linalg.norm(T - B))
    n_turn = 0.45 * L / 0.42
    ts = np.linspace(0.1, 0.55, int(n_turn * 10) + 2)
    pts = [B + (T - B) * t + (rh + 0.02) * (math.cos(2 * math.pi * n_turn * (t - 0.1) / 0.45) * u_ +
                                             math.sin(2 * math.pi * n_turn * (t - 0.1) / 0.45) * v_) for t in ts]
    tube(f, pts, rf(0.17), k=0.04)
    from detailkit.sdf import Box
    Mh = np.stack([e, nrm, d], 1)
    f.add(Box(T, (0.9 * k, 0.8 * k, 1.45 * k), 0.3 * k, Mh), k=0.12)
    V = [(a * k, b * k) for a, b in CRESCENT]
    te = config.fdm_pick(0.62, 1.02)
    for sg in (-1, 1):
        es = e * sg
        f.add(AxeBlade(T, d, es, np.cross(d, es), V, config.fdm_pick(1.6, 1.75) * k, config.fdm_pick(1.05, 1.25) * max(k, 0.8),
                       3.0 * k, te, 0.22, seed + (sg > 0)), k=0.18)
        f.sub(Sphere(T + d * (-0.5 * sg) * k + es * (5.47 + 0.12) * k, 0.26 * k), k=0.04)


KIT = Barbarian()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/classes/barbarian.py", "class": {"key": "barbarian", "name": "Barbarian"}}
# ///
