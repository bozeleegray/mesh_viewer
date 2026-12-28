"""Artificer: an inventor standing easy, a heavy adjustable wrench hanging in the right hand, the left hand
held out palm up beneath a hovering clockwork drone tethered to it by three arcing arcane threads, the head
turned to watch it (original design for #1320, built on the shared skeleton).

Outfit: a tunic with a short skirt under a leather work apron (a bib over the chest on a neck strap, waist
ties, a stitched border, two front pockets holding a screwdriver, a pencil and a pair of tongs); sleeves
rolled to the elbow over bare forearms; a heavy work glove on the right hand; on the left forearm a
mechanical gauntlet (a riveted bracer with two toothed gears, a coiled feed pipe and a pressure dial). A
belt with a buckle and two pouches; a bandolier of five corked vials across the chest. On the back a
riveted pack carrying a small boiler tank with domed ends, a valve wheel and a pipe curving forward over the
left shoulder. Trousers and soft boots. Headgear: brass goggles pushed up on the brow (a strap round the
head, two lens cups with rims and glass). Drone: a sphere with an equatorial toothed ring, a lens eye, two
rotor blades on posts and three dangling claw legs. Base: a dropped cog and two bolts on the cobbles.
"""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Sphere
from detailed import bandit_kit as kit
from detailed.arms import Plate
from detailed.biped import grad, lerp, tube
from detailed.canine import _basis, _n
from detailed.folk import Torus, cloth_noise
from detailed.goblin_boss import Disc
from detailed.human import Skirt, add_strap, open_hand_ops, surface_ring, torso_ops
from detailed.tailor import groove_line, shell_panel

from heroes.core import ClassKit
from heroes.headgear import fitted
from heroes import parts

UP = np.array([0, 0, 1.0])
TAGS = {"role": "artificer", "weapons": ["wrench"], "gear": ["clockwork drone", "vials", "boiler pack", "tools", "pouches"],
        "armor": "leather", "features": ["goggles", "work apron", "mechanical gauntlet", "glove", "boots", "magic effect"],
        "pose": "standing"}


def gear(f, c, n, r, t, teeth=10, up=(0, 0, 1.0), hole=True):
    """Toothed gear: a disc of radius r and thickness t facing n, `teeth` square teeth round the rim, a hub
    boss and (resin) an axle hole and lightening holes."""
    n = _n(n)
    M = _basis(n, up)
    a_, b_ = M[:, 0], M[:, 1]
    rf = config.r_feature
    t = max(t, config.min_feature() + 0.05)
    f.add(Disc(c, n, r, t, rr=min(0.1, t * 0.3)), k=0.02)
    tw = max(0.55 * 2 * math.pi * r / teeth / 2, config.min_feature() * 0.55)
    for i in range(teeth):
        th = 2 * math.pi * i / teeth
        d = a_ * math.cos(th) + b_ * math.sin(th)
        Mt = np.stack([np.cross(n, d), d, n], 1)
        f.add(Box(c + d * (r + 0.12), (tw, 0.3, t / 2), 0.04, Mt), k=0.02)
    f.add(Disc(c + n * t * 0.3, n, r * 0.35, t * 1.5, rr=0.08), k=0.02)
    if hole and not config.FDM:
        f.sub(Cone(c - n * t, c + n * t, rf(0.12)), k=0.01)
        if r > 1.0:
            for i in range(4):
                th = 2 * math.pi * i / 4 + 0.4
                q = c + (a_ * math.cos(th) + b_ * math.sin(th)) * r * 0.62
                f.sub(Cone(q - n * t, q + n * t, r * 0.16), k=0.02)


class Artificer(ClassKit):
    KEY = "artificer"
    NAME = "Artificer"
    RUST = True
    HEADGEAR = ("goggles", "none")
    BASE = "cobblestone"
    TAGS = TAGS

    def stance(self, hero):
        return {"pelvis_rot": (0, 0, -6), "chest_rot": (-3, 0, 10), "head_rot": (6, 0, 14),
                "toe": {1: (0.35, -1.0, 0), -1: (-0.3, -1.0, 0)},
                "knee_pole": {1: (0.2, -1.0, 0.0), -1: (-0.2, -1.0, 0.0)},
                "elbow_pole": {1: (1.0, 0.4, -1.0), -1: (-0.8, 0.5, -0.6)},
                "feet": {1: (1.9, -1.6), -1: (-1.9, 1.0)}, "crouch": 0.985, "pelvis_xy": (0.0, 0.3),
                "hands": {1: (-0.4, -7.6, -3.4), -1: (-0.7, -1.0, -9.6)}}

    def setup(self, hero):
        J, s, gi = hero.J, hero.s, hero.girth
        pel = J["pelvis"]
        self.waist = hero.Pp((0, 0, 1.55))
        self.skirt = Skirt((pel[0], pel[1] - 0.1 * s, 0), 3.1 * s * gi, 2.5 * s * gi, self.waist[2] + 0.4 * s,
                           0.5 * (J[("hip", 1)][2] + J[("knee", 1)][2]), config.fdm_pick(0.7, 1.1), flare=0.2, open0=0.08,
                           open1=0.25, folds=(0.12, 10), hem_amp=0.1, vent=0.2, yaw=-6)
        lh = J[("hand", 1)]
        self.palm = lh + np.array([0, 0, -0.15 * s])
        self.drone_r = 1.35 * min(1.0, 0.55 + 0.45 * s)
        self.drone_c = self.palm + np.array([0.15, -0.2, 3.1 * max(0.8, s)])
        hero.extents.append(self.drone_c + np.array([0, 0, self.drone_r + 2.5]))
        self.pack = not (hero.has("shell") or hero.has("wings"))
        if self.pack:
            hero.extents.append(hero.Pc((0, 5.5, 4.5)))

    def body_ops(self, hero):
        J = hero.J
        b = hero.body["bulk"]
        ops = torso_ops(J, belly=0.2 + hero.body["belly"], chest_mul=1.0 * hero.body["chest_mul"]) + kit.torso_extra_ops(J)
        det = []
        for sx in (-1, 1):
            ops += kit.arm_ops(J, sx, sleeve=1.06 * b, bare_forearm=True)
            ops += kit.leg_ops(J, sx, trouser=1.06 * b)
            bo, de = parts.footwear(hero, sx, "softboots", top=0.55, cuff=True)
            ops += bo
            det += de
        return ops, det

    def prims(self, hero):
        return [("add", self.skirt, 0)]

    def dress(self, f, hero):
        J, s, gi = hero.J, hero.s, hero.girth
        Rp, Rc, up_c, fwd_c, side_c = hero.Rp, hero.Rc, hero.up_c, hero.fwd_c, hero.side_c
        rf = config.r_feature
        b = hero.body["bulk"]
        pel, cc = J["pelvis"], J["chest"]
        f.apply(self.skirt, "add", 0.2)
        rh, lh = J[("hand", -1)], J[("hand", 1)]
        cloth_noise(f, J, hero.seed, amp=0.03, cell=1.2, keep_clear=[(J["head"], 3.2 * hero.hs), (lh, 2.0), (rh, 2.0)])
        for sx in (-1, 1):  # rolled sleeves at the elbow, laid on the arm's surface
            el, wr = J[("elbow", sx)], J[("wrist", sx)]
            ax = _n(wr - el)
            for j in range(2):
                ring = surface_ring(f, el + ax * (0.15 + 0.4 * j) * s, ax, up_c, 0.0, n=24, out=0.05, t_max=3.0 * s * b)
                if len(ring) > 8:
                    tube(f, ring + ring[:1], rf(0.26 * max(0.8, s)), k=0.12)
        # leather work apron: bib from the chest to above the knee, in front only
        z_top = cc[2] + 1.6 * s
        z_hem = J[("knee", 1)][2] + 1.2 * s
        hw = lambda Z: (1.6 * s + 0.9 * s * np.clip((z_top - 2.5 * s - Z) / (3.0 * s), 0.0, 1.0)) * gi
        t_ap = config.fdm_pick(0.68, 0.9)

        def apron(X, Y, Z):
            X, Y, Z = np.broadcast_arrays(X, Y, Z)
            q = np.stack([X - cc[0], Y - cc[1], Z - cc[2]], -1)
            fw, sd = q @ _n(fwd_c * np.array([1, 1, 0])), q @ side_c
            return np.maximum.reduce([z_hem - Z, Z - z_top, -(fw - 0.6 * s), np.abs(sd) - hw(Z)])
        R = 9.0 * s * gi
        shell_panel(f, t_ap, apron, np.array([cc[0] - R, cc[1] - R, z_hem - 1]), np.array([cc[0] + R, cc[1] + R, z_top + 1]), k=0.05)
        dxy = _n(fwd_c * np.array([1, 1, 0]))
        if not config.FDM:  # stitched border
            for sg in (-1, 1):
                pts = []
                for z in np.linspace(z_top - 0.3 * s, z_hem + 0.3 * s, 14):
                    q = f.surface_point(np.array([cc[0], cc[1], z]) + side_c * sg * (float(hw(np.array(z))) - 0.3 * s), dxy, t_max=R)
                    if q is not None:
                        pts.append(q)
                for q in pts[::1]:
                    f.sub(Sphere(q, 0.09), k=0.02)
        hem = []
        for u in np.linspace(-1, 1, 11):
            q = f.surface_point(np.array([cc[0], cc[1], z_hem + 0.2]) + side_c * u * (float(hw(np.array(z_hem))) - 0.15), dxy, t_max=R)
            if q is not None:
                hem.append(q)
        if len(hem) > 3:
            tube(f, hem, rf(config.fdm_pick(0.22, 0.4)), k=0.05)
        for sx in (-1, 1):  # neck strap
            a0 = f.surface_point(np.array([cc[0], cc[1], z_top - 0.2 * s]) + side_c * sx * (float(hw(np.array(z_top))) - 0.4 * s), dxy, t_max=R)
            if a0 is None:
                continue
            nk = J["neck"] + side_c * sx * 1.0 * s * gi + up_c * 0.2 * s
            path = [a0]
            for t in np.linspace(0.25, 1.0, 4):
                o = lerp(a0, nk, t)
                q = f.surface_point(o - dxy * 2.0 * s, dxy + up_c * 0.3, t_max=4.0 * s)
                if q is not None:
                    path.append(q + grad(f, q) * 0.1)
            add_strap(f, path, cc, config.fdm_min(0.5 * s, 1.0), config.fdm_min(0.3, 0.8), closed=False, k=0.08)
        pk = []  # two front pockets with tools
        for sx in (-1, 1):
            zc = self.waist[2] - 1.6 * s
            q = f.surface_point(np.array([cc[0], cc[1], zc]) + side_c * sx * 1.25 * s * gi, dxy, t_max=R)
            if q is None:
                continue
            nq = grad(f, q)
            M = _basis(nq, UP)
            pkt = config.fdm_pick(0.3, 0.6)
            ps = max(0.8, s)
            f.add(Plate(q + nq * pkt * 0.4, M[:, 0], M[:, 1], [(-0.9 * ps, -0.9 * ps), (0.9 * ps, -0.9 * ps), (0.9 * ps, 0.7 * ps), (-0.9 * ps, 0.7 * ps)],
                        pkt, rr=0.1), k=0.04)
            pk.append((q, nq, M))
        rng = np.random.default_rng(hero.seed)
        ps = max(0.8, s)
        for i, (q, nq, M) in enumerate(pk):  # tools standing in the pockets
            for j, (dx, ln, r) in enumerate(((-0.45, 2.0, 0.28), (0.2, 1.6, 0.22), (0.55, 1.9, 0.2))[: 2 + i]):
                base = q + nq * 0.55 * ps + M[:, 0] * dx * ps + M[:, 1] * 0.2 * ps
                top = base + (UP * 0.95 + M[:, 0] * rng.uniform(-0.2, 0.2)) * ln * ps
                f.add(Cone(base, top, config.r_haft(r * ps), config.r_haft(r * 0.85 * ps)), k=0.04)
                f.add(Sphere(top, config.r_haft(r * 1.1 * ps)), k=0.03)
        belt_pts = parts.sword_belt(f, hero, scabbard=False, pouch_on=True, width=0.75)
        if belt_pts:
            parts.pouch(f, parts.side_point(f, hero, belt_pts, (1.0, 0.6, 0)), s)
        # bandolier of five corked vials, right shoulder to left hip, over the apron bib
        A, B_ = hero.Pc((-2.4, 0.0, 2.0)), hero.Pp((2.7, 0.0, 1.0))
        C0, Dv = 0.5 * (A + B_), _n(B_ - A)
        fwq = _n(fwd_c - Dv * (fwd_c @ Dv))
        path = []
        for phi in np.linspace(math.pi * 0.92, 0.0, 34):
            q = f.surface_point(C0, math.cos(phi) * Dv + math.sin(phi) * fwq, t_max=10.0 * s * gi)
            if q is not None:
                path.append(q)
        if len(path) > 8:
            add_strap(f, path, C0, config.fdm_min(0.7 * s, 1.1), config.fdm_min(0.35, 0.8), closed=False, k=0.08)
            n_p = len(path)
            for i in [int(round(x)) for x in np.linspace(0.3 * n_p, 0.62 * n_p, 5)]:
                q = path[i]
                nq = grad(f, q)
                vr = 0.38 * ps
                c = q + nq * (vr + 0.25)
                f.add(Cone(c - UP * 0.7 * ps, c + UP * 0.55 * ps, vr, vr * 0.95), k=0.05)  # vial
                f.add(Sphere(c - UP * 0.7 * ps, vr), k=0.05)
                f.add(Cone(c + UP * 0.55 * ps, c + UP * 0.95 * ps, vr * 0.55, vr * 0.5), k=0.04)  # cork
                f.add(Torus(c + UP * 0.1 * ps, UP, vr + 0.05, rf(0.12)), k=0.03)  # loop
        if self.pack:
            self.backpack(f, hero)
        self.gauntlet(f, hero)

    def backpack(self, f, hero):
        J, s, gi = hero.J, hero.s, hero.girth
        Rc, up_c, side_c = hero.Rc, hero.up_c, hero.side_c
        rf = config.r_feature
        back = -hero.fwd_c
        q = f.surface_point(hero.Pc((0, 0, 0.4)), back, t_max=8.0 * s * gi)
        if q is None:
            return
        M = np.stack([side_c, back, up_c], 1)
        pc = q + back * 1.0 * s
        f.add(Box(pc, np.array([2.0, 1.0, 2.3]) * s * gi, 0.35 * s, M), k=0.15)
        if not config.FDM:
            for x in (-1.6, 1.6):
                for z in (-1.9, 1.9):
                    f.add(Sphere(pc + back * 1.0 * s * gi + side_c * x * s * gi + up_c * z * s, rf(0.16)), k=0.02)
        for sx in (-1, 1):  # shoulder straps
            pts = [pc + side_c * sx * 1.3 * s + up_c * 2.0 * s]
            for t in np.linspace(0.2, 1.0, 5):
                o = lerp(pts[0], J[("sh", sx)] - side_c * sx * 0.9 * s + hero.fwd_c * 0.8 * s, t)
                qq = f.surface_point(o + up_c * 2.0 * s, -up_c + hero.fwd_c * 0.3, t_max=5.0 * s)
                if qq is not None:
                    pts.append(qq + grad(f, qq) * 0.08)
            add_strap(f, pts, J["chest"], config.fdm_min(0.6 * s, 1.0), config.fdm_min(0.3, 0.8), closed=False, k=0.08)
        tc = pc + up_c * 3.2 * s + back * 0.3 * s  # boiler tank across the top
        tr = 0.95 * s
        f.add(Cone(tc - side_c * 1.8 * s, tc + side_c * 1.8 * s, tr), k=0.1)
        for sg in (-1, 1):
            f.add(Ellipsoid(tc + side_c * sg * 1.8 * s, np.array([0.45, 1.0, 1.0]) * tr, M), k=0.1)  # domed ends
            f.add(Torus(tc + side_c * sg * 1.3 * s, side_c, tr + 0.05, rf(0.14)), k=0.03)  # bands
        for j in range(2):  # straps holding the tank
            f.add(Torus(tc + side_c * (j - 0.5) * 1.6 * s, side_c, tr + 0.08, rf(0.16)), k=0.03)
        vw = tc + up_c * (tr + 0.5 * s) - side_c * 0.9 * s  # valve wheel
        f.add(Cone(tc + up_c * tr * 0.8 - side_c * 0.9 * s, vw, rf(0.2)), k=0.04)
        f.add(Torus(vw, up_c, 0.5 * max(0.8, s), rf(0.13)), k=0.03)
        for i in range(4):
            th = math.pi * i / 2
            d = side_c * math.cos(th) + back * math.sin(th)
            f.add(Cone(vw, vw + d * 0.5 * max(0.8, s), rf(0.1)), k=0.02)
        p0 = tc + side_c * 1.5 * s + up_c * tr * 0.6
        sh = J[("sh", 1)]
        p1 = sh + up_c * 1.6 * s + back * 0.6 * s
        p2 = sh + up_c * 1.4 * s + hero.fwd_c * 1.2 * s
        tube(f, [p0, lerp(p0, p1, 0.5) + up_c * 0.6 * s, p1, p2], config.r_haft(0.32 * max(0.8, s)), k=0.06)  # pipe over the shoulder
        f.add(Sphere(p2, config.r_haft(0.45 * max(0.8, s))), k=0.05)

    def gauntlet(self, f, hero):
        J, s = hero.J, hero.s
        rf = config.r_feature
        b = hero.body["bulk"]
        el, wr = J[("elbow", 1)], J[("wrist", 1)]
        ax = _n(wr - el)
        a, bb = lerp(el, wr, 0.3), lerp(el, wr, 1.02)
        r0, r1 = 0.95 * s * b, 0.85 * s * b
        f.add(Cone(a, bb, r0, r1), k=0.06)  # bracer
        for t in (0.0, 1.0):
            f.add(Torus(lerp(a, bb, t), ax, (r0 if t == 0 else r1) - 0.02, rf(0.16)), k=0.03)
        out = _n(np.cross(ax, (0, 0, 1.0)))
        if out @ hero.side_c < 0:
            out = -out
        upv = _n(np.cross(out, ax))
        if not config.FDM:
            for t in np.linspace(0.1, 0.9, 5):
                for d in (out, -out, upv):
                    q = f.surface_point(lerp(a, bb, t), d, t_max=2.5 * b)
                    if q is not None:
                        f.add(Sphere(q, rf(0.12)), k=0.02)
        gs = max(0.8, s)
        for t, r_g, n_t in ((0.35, 0.75, 10), (0.7, 0.55, 8)):  # two gears on the outer face
            q = f.surface_point(lerp(a, bb, t), out, t_max=2.5 * b)
            if q is not None:
                gear(f, q + out * 0.2, out, r_g * gs, config.fdm_pick(0.3, 0.55), teeth=n_t, up=ax)
        q = f.surface_point(lerp(a, bb, 0.55), upv, t_max=2.5 * b)
        if q is not None:  # pressure dial
            f.add(Disc(q + upv * 0.2, upv, 0.5 * gs, config.fdm_pick(0.65, 0.8), rr=0.1), k=0.04)
            f.add(Torus(q + upv * 0.42, upv, 0.48 * gs, rf(0.1)), k=0.02)
            if not config.FDM:
                f.add(Cone(q + upv * 0.48, q + upv * 0.48 + _n(ax + out) * 0.35 * gs, 0.06), k=0.01)
        coil = []
        for t in np.linspace(0, 1, 40):  # coiled feed pipe from the elbow round the bracer
            th = 2 * math.pi * 2.2 * t
            coil.append(lerp(a, bb, 0.05 + 0.85 * t) + (out * math.cos(th) - upv * math.sin(th)) * (r0 + 0.25))
        tube(f, coil, config.r_haft(0.2), k=0.05)

    def headgear(self, f, hero, P):
        if hero.cover != "goggles":
            return
        J2, P2 = fitted(hero)
        hs = J2["hs"]
        rf = config.r_feature
        Rh = hero.Rh
        band_c = P2((0, 0.25, 0.9))
        band_n = _n(Rh @ np.array([0, -0.25, 1.0]))
        pts = surface_ring(f, band_c, band_n, Rh @ np.array([0, -1.0, 0]), 0.3, n=36, out=0.0, t_max=5.0 * hs)
        add_strap(f, pts, band_c, 0.7 * hs, config.fdm_min(0.35, 0.9), k=0.1)
        cups = []
        for sx in (-1, 1):
            o = P2((sx * 0.75, -0.5, 1.35))
            d = _n(Rh @ np.array([sx * 0.25, -1.0, 0.55]))
            q = f.surface_point(o, d, t_max=4.0 * hs)
            if q is None:
                continue
            nq = _n(grad(f, q) * 0.5 + d * 0.5)
            cup = 0.62 * hs
            f.add(Cone(q - nq * 0.1, q + nq * 0.55 * hs, cup, cup * 0.92), k=0.06)
            f.add(Torus(q + nq * 0.55 * hs, nq, cup * 0.92, rf(0.14)), k=0.03)
            f.add(Ellipsoid(q + nq * 0.5 * hs, np.array([cup * 0.78, cup * 0.78, 0.18]), _basis(nq, Rh @ np.array([0, 0, 1.0]))), k=0.02)
            cups.append(q + nq * 0.25 * hs)
        if len(cups) == 2:  # bridge between the cups
            f.add(Cone(cups[0], cups[1], rf(0.16 * hs)), k=0.04)

    def hands(self, f, hero):
        J, s, race = hero.J, hero.s, hero.race
        rf = config.r_feature
        hm = hero.body.get("hand_mul", 1.0)
        rh, lh = J[("hand", -1)], J[("hand", 1)]
        for op, q, k in open_hand_ops(self.palm, (0.1, -1.0, 0.15), (0, 0, 1.0), s=s * hm, spread=1.5):
            f.apply(q, op, k)
        dc, dr = self.drone_c, self.drone_r
        f.add(Sphere(dc, dr), k=0.0)
        gear(f, dc, UP, dr + 0.15, config.fdm_pick(0.35, 0.6), teeth=14, up=(0, -1.0, 0), hole=False)
        eye = dc + np.array([0, -1.0, 0]) * dr
        f.add(Disc(eye, (0, -1.0, 0), dr * 0.42, config.fdm_pick(0.65, 0.8), rr=0.1), k=0.04)
        f.add(Torus(eye + np.array([0, -0.2, 0]), (0, -1.0, 0), dr * 0.42, rf(0.12)), k=0.02)
        if not config.FDM:
            f.sub(Sphere(eye + np.array([0, -0.45, 0]), dr * 0.22), k=0.03)
        for sx in (-1, 1):  # rotor posts and blades
            post = dc + np.array([sx * dr * 0.55, 0, dr * 0.85])
            top = post + np.array([sx * 0.4, 0, 0.9]) * max(0.8, s)
            f.add(Cone(post, top, config.r_haft(0.2)), k=0.04)
            f.add(Sphere(top, config.r_haft(0.28)), k=0.03)
            for j in range(2):
                th = math.radians(30 + 90 * j + sx * 20)
                d = np.array([math.cos(th), math.sin(th), 0.0])
                L = 1.2 * max(0.8, s)
                f.add(Box(top + d * L * 0.5, (L * 0.5, config.fdm_pick(0.3, 0.5), config.fdm_pick(0.33, 0.55)), 0.05,
                          np.stack([d, np.cross(UP, d), UP], 1)), k=0.03)
        for j in range(3):  # dangling claw legs
            th = 2 * math.pi * j / 3 + 0.5
            d = np.array([math.cos(th), math.sin(th), 0.0])
            a0 = dc + d * dr * 0.6 - UP * dr * 0.7
            a1 = a0 + d * 0.4 - UP * 0.6 * max(0.8, s)
            a2 = a1 - d * 0.15 - UP * 0.45 * max(0.8, s)
            tube(f, [a0, a1, a2], [config.r_haft(0.2), config.r_haft(0.18), rf(0.15)], k=0.04)
        p0, p1 = self.palm + UP * 0.25 * s, dc - UP * dr * 0.55
        for j in range(3):  # arcane threads tethering the drone to the palm
            pts = []
            for t in np.linspace(0, 1, 12):
                a = 2 * math.pi * (1.2 * t + j / 3)
                rr = (0.6 * math.sin(math.pi * t) + 0.12) * max(0.8, s)
                pts.append(lerp(p0, p1, t) + np.array([rr * math.cos(a), rr * math.sin(a), 0]))
            tube(f, pts, [config.fdm_pick(0.3, 0.5)] * len(pts), k=0.08)
        # wrench hanging in the gloved right hand
        wd = _n(np.array([0.05, -0.15, -1.0]))
        ws = min(1.0, 0.6 + 0.4 * s)
        hr = config.r_haft(0.42)
        handle0, head = rh + wd * -1.6 * ws, rh + wd * 4.2 * ws
        f.add(Cone(handle0, head, hr, hr * 0.92), k=0.05)
        f.add(Sphere(handle0, hr * 1.1), k=0.04)
        side = _n(np.cross(wd, (0, -1.0, 0)))
        t = config.fdm_pick(0.55, 0.9)
        Mh = np.stack([side, np.cross(wd, side), wd], 1)
        f.add(Box(head + wd * 0.6 * ws, (1.15 * ws, t / 2, 0.75 * ws), 0.15, Mh), k=0.08)  # head
        for sg in (-1, 1):  # open jaws
            f.add(Box(head + wd * 1.65 * ws + side * sg * 0.75 * ws, (0.32 * ws, t / 2, 0.55 * ws), 0.1, Mh), k=0.05)
        f.add(Cone(head + wd * 0.2 * ws - side * 0.9 * ws, head + wd * 0.2 * ws + side * 0.9 * ws, config.r_haft(0.3)), k=0.04)  # adjusting screw
        back = (-0.8, 0.3, 0.2)
        fb, fd = race.fist(hero, rh, -wd, back, rh=hr)
        for op, q, k in fb + fd:
            f.apply(q, op, k)
        race.hand_detail(f, hero, rh, -wd, back)
        el, wr = J[("elbow", -1)], J[("wrist", -1)]
        axf = _n(wr - el)
        f.add(Cone(wr - axf * 1.0 * s, wr + axf * 0.25 * s, 0.95 * s * hero.body["bulk"], 0.78 * s * hero.body["bulk"]), k=0.08)  # glove cuff
        f.add(Torus(wr - axf * 0.95 * s, axf, 0.93 * s * hero.body["bulk"], rf(0.16)), k=0.03)

    def base_props(self, hero):
        H = hero.H
        R = hero.R_top
        f = Field(np.array([-R, -R, H - 1.0]), np.array([R, R, H + 2.0]), config.vox(0.1))
        c = np.array([R * 0.55, -R * 0.45, H + 0.2])
        gear(f, c, (0, 0, 1.0), 1.3, config.fdm_pick(0.45, 0.7), teeth=12, up=(1, 0, 0))
        for (x, y, yaw) in ((-R * 0.5, -R * 0.55, 20), (-R * 0.35, -R * 0.7, 75)):
            d = np.array([math.cos(math.radians(yaw)), math.sin(math.radians(yaw)), 0.0])
            p = np.array([x, y, H + 0.3])
            f.add(Cone(p - d * 0.7, p + d * 0.5, config.r_haft(0.26)), k=0.03)  # shank
            hx = Box(p - d * 0.85, (0.3, 0.42, 0.36), 0.08, np.stack([d, np.cross(UP, d), UP], 1))
            f.add(hx, k=0.03)  # head
        return f.to_manifold()


KIT = Artificer()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/classes/artificer.py", "class": {"key": "artificer", "name": "Artificer"}}
# ///
