"""Avian species builders (#1320): a parametric bird head, folded feathered wings and taloned feet."""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Ellipsoid, Sphere
from detailed.biped import lerp, tube
from detailed.canine import FurRegion, _basis, _n, _tip, fur_pass
from detailed.human import Blade

from heroes.core import RaceKit


def bird_head(hero, beak_len=1.6, hook=0.5, beak_depth=0.75, disc=0.0, tufts=0.0, crest=0.0, round_=1.0):
    """Bird head in the head frame (units of hs). beak_len: length of the upper mandible; hook: droop of its
    tip; disc: owl facial disc (0-1); tufts: ear-tuft length; crest: crest feathers. Returns (body, det, P)."""
    J, hs, Rh = hero.J, hero.hs, hero.Rh
    rf = config.r_feature
    C = J["head"] + Rh @ np.array([0, 0.2, -0.1]) * hs
    P = lambda q: C + Rh @ (np.asarray(q, float) * hs)
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)
    body = [("add", E((0, 0.2, 0.3), (1.75 * round_, 1.95, 1.8)), 0.0),
            ("add", E((0, -0.9, -0.2), (1.35, 1.3, 1.3)), 0.6)]
    det = []
    b0 = P((0, -1.8, 0.0))
    b1 = P((0, -1.8 - beak_len * 0.6, -0.15 * hook))
    b2 = P((0, -1.8 - beak_len, -0.9 * hook))
    body.append(("add", Cone(b0, b1, beak_depth * 0.62 * hs, beak_depth * 0.42 * hs), 0.25))  # upper mandible
    body.append(("add", Cone(b1, b2, beak_depth * 0.42 * hs, rf(0.15 * hs)), 0.12))  # hooked tip
    l0, l1 = P((0, -1.7, -0.45)), P((0, -1.7 - beak_len * 0.75, -0.6 - 0.1 * hook))
    body.append(("add", Cone(l0, l1, beak_depth * 0.45 * hs, rf(0.16 * hs)), 0.15))  # lower mandible
    det.append(("sub", Cone(P((0, -1.75, -0.32)), P((0, -1.75 - beak_len * 0.72, -0.48)), 0.06 * hs), 0.02))  # gape line
    for sx in (-1, 1):
        det.append(("add", Ellipsoid(P((sx * 0.22, -1.85 - beak_len * 0.25, 0.15)), np.array([0.12, 0.2, 0.1]) * hs, Rh), 0.04))  # nostril cere
        if disc > 0:
            det.append(("add", E((sx * 0.75, -1.25, 0.35), (0.85 * disc, 0.35, 0.95 * disc)), 0.3))  # facial disc
            det.append(("sub", Sphere(P((sx * 0.68, -1.75, 0.38)), 0.45 * hs), 0.1))
            det.append(("add", Sphere(P((sx * 0.68, -1.5, 0.38)), 0.4 * hs), 0.04))  # big forward eyes
        else:
            det.append(("sub", Sphere(P((sx * 1.05, -0.95, 0.45)), 0.36 * hs), 0.1))
            det.append(("add", Sphere(P((sx * 1.0, -0.82, 0.43)), 0.3 * hs), 0.04))  # side eyes
            det.append(("add", E((sx * 0.95, -1.0, 0.75), (0.45, 0.4, 0.18)), 0.1))  # brow over the eye
        if tufts > 0:
            root = P((sx * 1.0, -0.2, 1.6))
            det.append(("add", Cone(root, root + Rh @ np.array([sx * 0.45, 0.25, 1.0]) * tufts * hs, rf(0.32 * hs), rf(0.12)), 0.08))
    if crest > 0:
        for j in range(4):
            a = P((0, -0.6 + 0.7 * j, 1.75 - 0.15 * j))
            det.append(("add", Cone(a, a + Rh @ np.array([0, 0.9, 0.55]) * crest * hs, rf(0.24 * hs), rf(0.1)), 0.06))
    return body, det, P, C


def feather_head(f, hero, C, seed):
    hs = hero.hs
    fur_pass(f, [FurRegion([(C + hero.Rh @ np.array([0, 0.6, 0.5]) * hs, C + hero.Rh @ np.array([0, -1.0, -0.2]) * hs, 1.85 * hs)],
                           hero.Rh @ np.array([0, 1.0, -0.3]), 0.62, 1.5, 0.09, seed)],  # broad feather locks
             FurRegion([], (0, 0.3, -1.0), 0.4, 2.4, 0.0, seed + 1), band=0.8)


def folded_wings(f, hero, span=1.0, drop=1.0, seed=0):
    """A pair of folded wings on the back: a wing arm rising from the shoulder blade to a wrist above and
    behind the shoulder, coverts over it and long primary feathers falling to the calf."""
    J, s = hero.J, hero.s
    rf = config.r_feature
    up, back, side = hero.up_c, -hero.fwd_c, hero.side_c
    rng = np.random.default_rng(seed)
    t = config.fdm_pick(0.85, 1.05)  # primaries: printable thickness at the tips
    for sx in (-1, 1):
        root = hero.Pc((sx * 1.6, 2.2, 1.4))
        wrist = root + (up * 2.4 + back * 1.8 + side * sx * 1.7 * span) * s
        tube(f, [root, lerp(root, wrist, 0.5) + up * 0.4 * s, wrist], [0.9 * s, 0.75 * s, 0.6 * s], k=0.4)
        f.add(Ellipsoid(lerp(root, wrist, 0.5) + back * 0.3 * s, np.array([1.6, 0.8, 2.1]) * s, _basis(_n(wrist - root), back)), k=0.5)  # coverts
        z_end = max(hero.H + 1.2, J[("knee", 1)][2] - 4.0 * s * drop)
        n = 7
        for j in range(n):
            u = j / (n - 1)
            a = wrist + (root - wrist) * u * 0.75 + side * sx * (0.3 - 0.4 * u) * s
            tip = np.array([a[0] + side[0] * sx * (0.6 * span) * s, a[1] + back[1] * (0.8 + 0.6 * u) * s, z_end + 3.5 * u * s * drop])
            tip[:2] += back[:2] * 0.6 * s
            rr = math.hypot(tip[0], tip[1])
            if rr > hero.R_top - 1.0:
                tip[:2] *= (hero.R_top - 1.0) / rr
            nrm = _n(np.cross(tip - a, up))
            if nrm @ (side * sx) < 0:
                nrm = -nrm
            mid = lerp(a, tip, 0.55)
            w = (0.8 - 0.2 * u) * s
            f.add(Blade([a, mid, tip], np.array([w * 0.7, w, max(w * 0.35, 0.3)]), t, nrm), k=0.08)
            if not config.FDM:  # raised shaft (a groove would thin the vane)
                f.add(Cone(lerp(a, tip, 0.1) + nrm * t * 0.45, lerp(a, tip, 0.85) + nrm * t * 0.45, 0.12, 0.08), k=0.03)


def talon_feet(f, hero, sf=1.0):
    """Bird feet: a scaly shank from the ankle, three long forward toes and a back toe, each with a hooked
    talon, standing on the base."""
    J, g, s = hero.J, hero.g, hero.s * sf
    rf = config.r_feature
    for sx in (-1, 1):
        an = J[("ankle", sx)]
        fw = _n(np.array([J[("toe", sx)][0], J[("toe", sx)][1], 0.0]))
        side = np.cross(fw, (0, 0, 1.0))
        foot = np.array([an[0], an[1], g + 0.45 * s])
        f.add(Cone(an + np.array([0, 0, 0.6 * s]), foot, 0.55 * s, 0.5 * s), k=0.3)
        if not config.FDM:
            for z in np.linspace(0.2, 0.9, 4):
                c = lerp(foot, an, z)
                from detailed.folk import Torus
                f.add(Torus(c, (0, 0, 1.0), 0.52 * s, 0.07), k=0.03)  # scutes
        for ang in (-30, 0, 30, 180):
            d = _n(fw * math.cos(math.radians(ang)) + side * math.sin(math.radians(ang)))
            L = (1.6 if ang != 180 else 0.9) * s
            t0, t1 = foot, foot + d * L - np.array([0, 0, 0.2 * s])
            f.add(Cone(t0, t1, rf(0.32 * s), rf(0.24 * s)), k=0.15)
            f.add(Cone(t1, t1 + d * 0.5 * s - np.array([0, 0, 0.3 * s]), rf(0.26), rf(0.2)), k=0.04)  # talon, blunt-tipped for print


class AvianKit(RaceKit):
    FEET = "talon"
    FLAGS = ("muzzle", "wings", "no_cloak", "no_raven")
    HEADGEAR = ("circlet", "goggles", "none")
    BEAK = dict(beak_len=1.6, hook=0.5)
    WINGS = True
    WING_SPAN = 1.0

    def head(self, hero, cover):
        body, det, P, C = bird_head(hero, **self.BEAK)
        self.C = C
        return body, det, P

    def head_detail(self, f, hero, P, cover):
        feather_head(f, hero, self.C, hero.seed + 31)

    def extras(self, f, hero):
        if self.WINGS:
            folded_wings(f, hero, span=self.WING_SPAN, seed=hero.seed)

    def feet(self, f, hero):
        talon_feet(f, hero, sf=1.05)

    def skull(self, hero):
        return (0.0, 0.4, 0.2), (1.75, 1.95, 1.8)
