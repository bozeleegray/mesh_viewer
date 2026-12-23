"""Parametric humanoid builder (heroes, NPCs, humanoid monsters) on the SDF kernel.

Body space: feet at z=0, figures face -Y, the character's right hand is at -X.
The rig is posed in an unscaled human space (head top ~31 mm) and every joint
is then scaled by the race's (w, w, h) factors; parts are built directly in world
space from the scaled joints, so surface textures are never stretched.

Public API (unchanged from the baseline): humanoid(race, **cfg) -> Manifold,
head_assembly(cfg, head_type) -> Manifold (head centered at origin, radius ~3),
item_part(kind, hand_pos, side, direction) -> Manifold.
"""
import math

import numpy as np

import props as PR
import quality as QL
import sdf as S
import surface as T

# ------------------------------------------------------------------ races
RACES = {
    #            w     h     head  head_type ears     tail
    "human":    (1.00, 1.00, 1.00, "human", "human", None),
    "elf":      (0.92, 1.05, 0.95, "human", "elf", None),
    "half-elf": (0.96, 1.02, 0.97, "human", "halfelf", None),
    "dwarf":    (1.22, 0.70, 1.02, "human", "human", None),
    "halfling": (0.92, 0.64, 0.92, "human", "human", None),
    "gnome":    (0.86, 0.58, 0.98, "human", "gnome", None),
    "half-orc": (1.15, 1.05, 1.04, "orc", "elf_small", None),
    "orc":      (1.22, 1.08, 1.06, "orc", "elf_small", None),
    "tiefling": (0.96, 1.02, 0.97, "human", "elf_small", "devil"),
    "dragonborn": (1.15, 1.08, 1.00, "dragon", None, "lizard"),
    "tabaxi":   (0.95, 1.04, 0.98, "cat", "cat", "cat"),
    "goblin":   (0.80, 0.58, 1.02, "goblin", "goblin", None),
    "kobold":   (0.78, 0.55, 0.92, "dragon", None, "lizard"),
    "bugbear":  (1.30, 1.18, 1.12, "bear", "bear", None),
    "ogre":     (1.75, 1.55, 1.45, "orc", "human", None),
    "child":    (0.80, 0.60, 0.92, "human", "human", None),
    "zombie":   (1.00, 0.98, 1.00, "human", "human", None),
}
FURRY = {"tabaxi", "bugbear"}
SCALY = {"dragonborn", "kobold"}

HEAD_SCALE = 1.12
BODY_Z = 1.06  # human head top ~31 mm above the base top
UPPER, FORE = 5.3, 4.7

# arm presets: (flex, abduction, elbow, twist, wrist_roll) in degrees
POSES = {
    "down": (-7, 7, 21, 0, 0),
    "fwd": (0, 3, 78, 5, 0),
    "fwd_low": (-5, -2, 60, 13, 0),
    "up": (160, 20, 30, 0, 0),
    "chest": (-19, -40, 111, 5, 0),
    "hip": (-22, 55, 88, -63, 0),
    "out": (25, 42, 100, -15, 0),
    "staff": (-40, 16, 116, 11, 0),
    "zombie": (42, -4, 52, 0, 0),
    "both_l": (-6, -37, 85, 17, 0),
}


# ------------------------------------------------------------------ rig
class Rig:
    def __init__(self, race, cfg):
        w, h, hs, htype, ears, tail = RACES[race]
        self.w = w * cfg.get("w_mul", 1.0)
        self.h = h * cfg.get("h_mul", 1.0) * BODY_Z
        self.s3 = np.array([self.w, self.w, self.h])
        self.hs = hs * HEAD_SCALE * cfg.get("head_mul", 1.0)
        self.item_s = float(np.clip(math.sqrt(self.w * self.h / BODY_Z), 0.9, 1.35))
        wt = cfg.get("weight", -1)  # leg carrying the weight: -1 right, 1 left, 0 none
        stride = cfg.get("stride", 0.0)
        st = cfg.get("stance", 1.0)
        self.weight = wt
        tilt = 0.3 * wt
        shift = 0.35 * wt
        self.pelvis = np.array([shift, 0.0, 12.9])
        self.hip = {s: np.array([s * 1.6 + shift, 0.05, 12.4 + tilt * s]) for s in (-1, 1)}
        self.ankle = {}
        for s in (-1, 1):
            free = (s != wt) and wt != 0
            fy = -stride / 2 if s == 1 else stride / 2
            self.ankle[s] = np.array([s * (1.75 * st + (0.35 if free else 0.0)), fy - (0.5 if free else 0.0), 1.45])
        self.knee = {s: _ik2(self.hip[s], self.ankle[s], 6.0, 5.4, np.array([0, -1.0, 0.05])) for s in (-1, 1)}
        self.waist = np.array([shift * 0.6, 0.05, 15.6])
        self.chest = np.array([shift * 0.2, 0.15, 19.4])
        self.neck_base = np.array([0.0, 0.35, 22.3])
        self.neck_top = np.array([0.0, 0.25, 24.1])
        self.shoulder = {s: np.array([s * 3.85, 0.3, 21.2 - 0.22 * wt * s]) for s in (-1, 1)}
        self.arm = {}
        for s, key in ((-1, "rpose"), (1, "lpose")):
            self.arm[s] = self._arm(s, cfg.get(key, "down"), cfg.get("rdir" if s < 0 else "ldir"))

    def W(self, p):
        return np.asarray(p, float) * self.s3

    def _arm(self, s, pose, dir_override):
        S0 = self.shoulder[s]
        if isinstance(pose, str):
            flex, abd, elb, tw, roll = POSES[pose]
        else:
            flex, abd, elb, tw, roll = pose
        Rup = S.rot((1, 0, 0), -flex) @ S.rot((0, 1, 0), -s * abd)
        u = Rup @ np.array([0, 0, -1.0])
        w0 = Rup @ np.array([0, -1.0, 0])
        w = S.rot(u, -s * tw) @ w0
        hinge = S.unit(np.cross(u, w))
        f = S.rot(hinge, elb) @ u
        E = S0 + UPPER * u
        Wr = E + FORE * f
        thumb = S.rot(hinge, 90) @ f
        thumb = S.rot(f, -s * roll) @ thumb
        Sw, Ew, Ww = self.W(S0), self.W(E), self.W(Wr)
        fw = S.unit(Ww - Ew)
        hand = Ww + fw * 0.85 * self.w
        # weapons are carried a little more upright than the bare thumb direction
        d = S.unit(S.unit(thumb * self.s3) + np.array([0, 0, 0.6])) if dir_override is None else S.unit(dir_override)
        return dict(S=Sw, E=Ew, W=Ww, H=hand, f=fw, d=d, side=s)


def _ik2(a, c, L1, L2, pole):
    """Knee/elbow position for a two-bone chain from a to c, bending toward pole."""
    d = c - a
    L = np.linalg.norm(d)
    L = min(L, L1 + L2 - 1e-3)
    dn = d / np.linalg.norm(d)
    x = (L1 * L1 - L2 * L2 + L * L) / (2 * L)
    hgt = math.sqrt(max(L1 * L1 - x * x, 0.0))
    p = pole - dn * (pole @ dn)
    p = S.unit(p)
    return a + dn * x + p * hgt


# ------------------------------------------------------------------ helpers
def E(rig, c, r, R=None):
    """Ellipsoid in rig space: center scaled by (w, w, h), radii by (w, w, h)."""
    return S.ellipsoid(rig.W(c), np.asarray(r, float) * rig.s3, R)


def mask_z(lo, hi, soft=0.5):
    def m(P):
        z = P[:, 2]
        return np.clip((z - lo) / soft, 0, 1) * np.clip((hi - z) / soft, 0, 1)

    return m


def slab_z(z0, z1):
    return S.box((0, 0, (z0 + z1) / 2), (40.0, 40.0, (z1 - z0) / 2))


# ------------------------------------------------------------------ torso
def torso_core(rig, cfg):
    g, h = rig.w, rig.h
    W = rig.W
    p = [E(rig, rig.pelvis + (0, 0.05, 0), (2.95, 2.0, 1.9)),
         E(rig, rig.waist, (2.7, 1.85, 2.0)),
         E(rig, rig.chest, (3.45, 2.2, 2.6)),
         E(rig, rig.chest + (0, 0.9, 1.9), (3.0, 1.35, 1.25)),  # trapezius / upper back
         ]
    p += [E(rig, rig.chest + (s * 1.45, -1.55, 0.7), (1.55, 0.8, 1.15)) for s in (-1, 1)]  # pectorals
    p += [E(rig, rig.pelvis + (s * 1.2, 1.25, -0.5), (1.45, 1.15, 1.5)) for s in (-1, 1)]  # glutes
    p.append(S.round_cone(W(rig.neck_base), W(rig.neck_top), 1.25 * g, 1.05 * g))
    if cfg.get("belly"):
        p.append(E(rig, rig.waist + (0, -0.9, 0.3), (3.3, 2.8, 3.0)))
    if cfg.get("bust"):
        p += [E(rig, rig.chest + (s * 1.15, -1.65, -0.2), (1.25, 1.05, 1.1)) for s in (-1, 1)]
    return S.union(*p, k=1.1 * g)


# ------------------------------------------------------------------ limbs
def arm_core(rig, a, bulk=1.0):
    g = rig.w * bulk
    up = S.tube([a["S"], (a["S"] + a["E"]) / 2, a["E"]],
                lambda t: g * (1.38 - 0.55 * t + 0.25 * math.exp(-((t - 0.62) / 0.16) ** 2)), n=5)
    fo = S.tube([a["E"], (a["E"] + a["W"]) / 2, a["W"]],
                lambda t: g * (0.92 + 0.22 * math.exp(-((t - 0.3) / 0.2) ** 2) - 0.25 * t), n=5)
    delt = S.ellipsoid(a["S"] + (a["E"] - a["S"]) * 0.18 + np.array([a["side"] * 0.35 * g, 0, 0.2]),
                       np.array([1.25, 1.35, 1.6]) * g, S.frame_z(a["E"] - a["S"]))
    return S.union(up, fo, delt, k=0.45 * g)


def leg_core(rig, s, boots=True, digitigrade=False):
    g = rig.w
    hip, knee, ank = rig.W(rig.hip[s]), rig.W(rig.knee[s]), rig.W(rig.ankle[s])
    thigh = S.tube([hip, (hip + knee) / 2, knee], lambda t: g * (1.75 - 0.6 * t), n=5)
    shin = S.tube([knee, (knee + ank) / 2, ank],
                  lambda t: g * (1.08 + 0.18 * math.exp(-((t - 0.3) / 0.18) ** 2) - 0.33 * t), n=5)
    calf = S.ellipsoid(knee + (ank - knee) * 0.32 + np.array([0, 0.45 * g, 0]), np.array([0.85, 0.85, 1.9]) * g,
                       S.frame_z(knee - ank))
    knee_cap = S.sphere(knee + np.array([0, -0.6 * g, 0]), 0.62 * g)
    return S.union(thigh, shin, calf, knee_cap, k=0.4 * g)


def foot(rig, s, boots=True, claws=False, barefoot_toes=True):
    g = rig.w
    a = rig.W(rig.ankle[s])
    a[2] = rig.ankle[s][2] * min(rig.h, 1.0)
    L = 2.3 * g
    toe = np.array([a[0] + s * 0.25 * g, a[1] - L, 0.55 * g])
    heel = np.array([a[0], a[1] + 0.7 * g, 0.5 * g])
    parts = []
    if boots:
        sole = S.box(((toe + heel) / 2)[:2].tolist() + [0.28 * g], (1.05 * g, (L + 0.9 * g) / 2 + 0.1, 0.28 * g),
                     R=S.rot((0, 0, 1), math.degrees(math.atan2(toe[0] - heel[0], heel[1] - toe[1]))), round=0.2 * g)
        vamp = S.round_cone(a + np.array([0, -0.1, -0.2]), toe + np.array([0, 0.3 * g, 0.35 * g]), 1.12 * g, 0.85 * g)
        heelb = S.box(heel + np.array([0, 0, 0.1]), (0.85 * g, 0.55 * g, 0.5 * g), round=0.2 * g)
        if claws:  # digitigrade hint: tall heel block and a lifted, angled boot shaft
            heelb = S.box(heel + np.array([0, 0.15, 0.45]), (0.8 * g, 0.6 * g, 0.85 * g), round=0.25 * g)
            a = a + np.array([0, 0.35 * g, 0.25])
        shaft_top = a + np.array([0, 0.05, 3.0 * min(rig.h, 1.0)])
        shaft = S.round_cone(a, shaft_top, 1.2 * g, 1.28 * g)
        cuff = S.torus(shaft_top + np.array([0, 0, -0.1]), 1.3 * g, 0.32 * g)
        parts += [sole, vamp, heelb, shaft, cuff]
        if claws:
            for dx in (-0.55, 0.0, 0.55):
                b = toe + np.array([dx * g, 0.35 * g, 0.45 * g])
                parts.append(S.tube([b, b + np.array([0, -0.75 * g, -0.1]), b + np.array([0, -1.15 * g, -0.42 * g])],
                                    [0.32 * g, 0.24 * g, 0.1], n=3))
    else:
        fb = S.round_cone(heel + np.array([0, 0, 0.15]), toe + np.array([0, 0.25, 0.05]), 0.75 * g, 0.62 * g)
        fb = S.union(fb, S.round_cone(a, heel + np.array([0, -0.2, 0.3]), 0.85 * g, 0.7 * g), k=0.3)
        parts.append(fb)
        if barefoot_toes:
            for i, dx in enumerate((-0.48, -0.16, 0.16, 0.48)):
                parts.append(S.sphere(toe + np.array([dx * g * 1.3, -0.15, -0.05]), (0.3 - 0.03 * abs(i - 1)) * g))
    return S.union(*parts, k=0.2 * g)


# ------------------------------------------------------------------ hands
def hand_local(kind="grip", rh=0.5, sc=1.0, claws=False, spread=False):
    """Hand in its local frame. Grip axis = local Z through the origin (radius rh).

    Local +Y points from the wrist toward the knuckles, +X to the outside of the
    palm (away from the grip, thumb-side up = +Z). Returns an SDF node.
    """
    rf = QL.fr(0.3 * sc, 0.3)
    parts = []
    if kind in ("grip", "fist"):
        rh = rh if kind == "grip" else 0.12
        px = rh + 0.36 * sc
        palm = S.box((px, -0.45 * sc, 0), (0.33 * sc, 0.72 * sc, 0.66 * sc), round=0.25 * sc)
        parts.append(palm)
        rho = rh + rf
        lens = [1.9, 2.1, 1.95, 1.55]
        for i, z in enumerate((0.47, 0.16, -0.16, -0.47)):
            z *= sc * 1.0
            k0 = np.array([px, 0.25 * sc, z])
            a0 = math.atan2(k0[1], k0[0])
            sweep = min(lens[i] * sc / rho, 4.4)
            pts = [k0 + np.array([0.05 * sc, 0.1 * sc, 0])]
            for t in np.linspace(0.15, 1.0, 5):
                a = a0 + sweep * t
                pts.append(np.array([rho * math.cos(a), rho * math.sin(a), z]))
            parts.append(S.tube(pts, [rf * 1.08, rf, rf * 0.95, rf * 0.9, rf * 0.85, rf * 0.8], n=3))
            parts.append(S.sphere(pts[0], rf * 1.12))  # knuckle
        # thumb wraps over the index finger
        tb = np.array([px - 0.05 * sc, -0.65 * sc, 0.62 * sc])
        rt = rho + rf * 0.9
        a1 = math.atan2(0.2, 1.0)
        tpts = [tb, np.array([rt * math.cos(a1), rt * math.sin(a1), 0.78 * sc]),
                np.array([rt * math.cos(a1 + 1.3), rt * math.sin(a1 + 1.3), 0.62 * sc])]
        parts.append(S.tube(tpts, [rf * 1.25, rf * 1.05, rf * 0.9], n=4))
    else:  # open hand, fingers spread (spread=True) or relaxed
        palm = S.box((0, 0.2 * sc, 0), (0.33 * sc, 0.72 * sc, 0.66 * sc), round=0.25 * sc)
        parts.append(palm)
        for i, z in enumerate((0.47, 0.16, -0.16, -0.47)):
            fan = (i - 1.5) * (0.28 if spread else 0.08)
            L = [1.8, 2.0, 1.9, 1.5][i] * sc
            base = np.array([0, 0.9 * sc, z * sc])
            dirv = np.array([-0.25, math.cos(fan), math.sin(fan)])
            pts = [base, base + dirv * L * 0.5 + np.array([-0.15, 0, 0]) * sc,
                   base + dirv * L + np.array([-0.45, 0, 0]) * sc]
            parts.append(S.tube(pts, [rf, rf * 0.9, rf * 0.75], n=3))
            if claws:
                tip = pts[-1]
                parts.append(S.round_cone(tip, tip + np.array([-0.45 * sc, 0.25 * sc, 0]), rf * 0.65, 0.07))
        tb = np.array([0.1 * sc, -0.2 * sc, 0.65 * sc])
        parts.append(S.tube([tb, tb + np.array([-0.2, 0.6, 0.6]) * sc, tb + np.array([-0.4, 1.0, 0.9]) * sc],
                            [rf * 1.2, rf * 1.0, rf * 0.85], n=3))
    return S.union(*parts, k=0.12 * sc)


def hand_frame(a, grip_dir=None):
    """World rotation for hand_local: local Z = grip axis, local Y ~ forearm, local X = outside."""
    s = a["side"]
    z = S.unit(a["d"] if grip_dir is None else grip_dir)
    f = a["f"] - z * (a["f"] @ z)
    if np.linalg.norm(f) < 1e-4:
        f = np.array([0, -1.0, 0]) - z * (-z[1])
    y = S.unit(f)
    x = np.cross(y, z) * (-s)
    return np.stack([x, y, z], axis=1)


# ------------------------------------------------------------------ heads
def _eye(c, r, lid=0.12, slit=False, look=(0, -1, 0)):
    ball = S.sphere(c, r)
    parts = [ball]
    up = S.intersect(S.sphere(c, r + lid), S.plane(c + np.array([0, 0, r * 0.35]), (0, 0, -1)))
    lo = S.intersect(S.sphere(c, r + lid * 0.7), S.plane(c + np.array([0, 0, -r * 0.55]), (0, 0, 1)))
    parts += [up, lo]
    eye = S.union(*parts)
    if slit:
        eye = S.subtract(eye, S.ellipsoid(c + np.array([0, -r, 0]), (0.055, 0.12, r * 0.75)))
    else:
        eye = S.subtract(eye, S.sphere(c + np.array([0, -r * 1.02, 0]), r * 0.28))  # pupil dimple
    return eye


def head_human(kind="human", cfg=None):
    cfg = cfg or {}
    orc = kind == "orc"
    gob = kind == "goblin"
    p = [S.ellipsoid((0, 0.25, 0.3), (2.75, 2.9, 3.0) if not gob else (3.0, 3.0, 2.9))]
    jaw_w = 2.15 if not orc else 2.55
    p.append(S.ellipsoid((0, -0.85 - (0.25 if orc else 0), -1.35), (jaw_w, 2.0, 1.65)))
    p += [S.ellipsoid((s * 1.4, -2.0, -0.15), (0.75, 0.62, 0.55)) for s in (-1, 1)]  # cheekbones
    p.append(S.sphere((0, -2.35 - (0.25 if orc else 0), -2.2), 0.7 if not orc else 0.85))  # chin
    brow_r = 0.3 if not orc else 0.48
    p.append(S.tube([(-1.5, -2.35, 0.82), (0, -2.75, 0.95), (1.5, -2.35, 0.82)], brow_r, n=4))
    head = S.union(*p, k=0.7)
    ey = -2.42
    head = S.subtract(head, *[S.ellipsoid((s * 0.95, -2.75, 0.22), (0.6, 0.55, 0.42)) for s in (-1, 1)], k=0.25)
    er = 0.42 if not gob else 0.5
    eyes = [_eye(np.array([s * 0.95, ey + (0.42 - er), 0.2]), er) for s in (-1, 1)]
    if gob:
        nose = S.tube([(0, -2.75, 0.4), (0, -3.6, -0.3), (0, -4.3, -0.9)], [0.35, 0.42, 0.22], n=4)
    elif orc:
        nose = S.union(S.round_cone((0, -2.8, 0.4), (0, -3.25, -0.6), 0.32, 0.5),
                       *[S.sphere((s * 0.45, -3.05, -0.75), 0.36) for s in (-1, 1)], k=0.2)
    else:
        nose = S.union(S.round_cone((0, -2.75, 0.45), (0, -3.25, -0.62), 0.25, 0.36),
                       S.sphere((0, -3.3, -0.72), 0.38),
                       *[S.sphere((s * 0.33, -3.02, -0.85), 0.27) for s in (-1, 1)], k=0.18)
    nostrils = [S.sphere((s * 0.22 * (1.4 if orc else 1), -3.25, -1.06), 0.12) for s in (-1, 1)]
    mw = 0.72 if not gob else 1.2
    lips = [S.ellipsoid((0, -2.9 - (0.2 if orc else 0), -1.55), (mw, 0.3, 0.17)),
            S.ellipsoid((0, -2.85 - (0.2 if orc else 0), -1.86), (mw * 0.85, 0.3, 0.2))]
    head = S.union(head, nose, *lips, k=0.2)
    head = S.subtract(head, S.ellipsoid((0, -3.1 - (0.2 if orc else 0), -1.7), (mw + 0.08, 0.3, 0.055)), *nostrils,
                      k=0.04)
    head = S.union(head, *eyes)
    if orc or cfg.get("tusks"):
        head = S.union(head, *[S.tube([(s * 0.75, -2.85, -2.0), (s * 0.85, -3.15, -1.3), (s * 0.95, -3.05, -0.7)],
                                      [0.32, 0.25, 0.1], n=3) for s in (-1, 1)], k=0.08)
    return head


def head_cat(cfg):
    open_mouth = cfg.get("mouth_open", False)
    p = [S.ellipsoid((0, 0.2, 0.25), (2.8, 2.7, 2.75)),
         S.ellipsoid((0, -1.8, 1.0), (1.9, 1.2, 0.9))]  # forehead
    p += [S.ellipsoid((s * 0.58, -2.55, -0.85), (0.72, 0.62, 0.58)) for s in (-1, 1)]  # whisker pads
    chin_z = -1.55 if not open_mouth else -2.15
    p.append(S.ellipsoid((0, -2.25, chin_z), (0.62, 0.62, 0.42)))
    p.append(S.ellipsoid((0, -2.25, -0.25), (0.75, 0.8, 0.55)))  # muzzle bridge
    head = S.union(*p, k=0.55)
    # split upper lip and mouth line
    head = S.subtract(head, S.box((0, -3.15, -1.0), (0.05, 0.5, 0.35)), k=0.08)
    head = S.subtract(head, S.ellipsoid((0, -2.8, -1.28), (1.05, 0.55, 0.06)), k=0.05)
    if open_mouth:
        cav = S.ellipsoid((0, -2.55, -1.65), (0.75, 0.85, 0.42))
        head = S.subtract(head, cav, k=0.1)
        fangs = [S.round_cone((s * 0.5, -2.85, -1.3), (s * 0.48, -2.9, -1.85), QL.fr(0.2, 0.2), 0.06) for s in (-1, 1)]
        fangs += [S.round_cone((s * 0.42, -2.75, -2.0), (s * 0.42, -2.82, -1.65), QL.fr(0.17, 0.17), 0.05) for s in (-1, 1)]
        tongue = S.ellipsoid((0, -2.5, -1.95), (0.45, 0.55, 0.14))
        head = S.union(head, tongue, *fangs, k=0.04)
    # sockets + slit-pupil eyes under lids
    head = S.subtract(head, *[S.ellipsoid((s * 1.05, -2.45, 0.45), (0.68, 0.55, 0.45), S.rot((0, 1, 0), s * 12))
                              for s in (-1, 1)], k=0.2)
    eyes = [_eye(np.array([s * 1.05, -2.0, 0.42]), 0.5, lid=0.11, slit=True) for s in (-1, 1)]
    nose = S.prism([(-0.42, 0.2), (0.42, 0.2), (0, -0.32)], 0.4, R=S.rot((1, 0, 0), 90) @ S.rot((1, 0, 0), -15),
                   c=(0, -3.15, -0.38), round=0.12)
    head = S.union(head, nose, *eyes, k=0.05)
    # whisker roots: 6 per side on the pads
    roots = []
    for s in (-1, 1):
        for i in range(3):
            for j in range(2):
                roots.append(S.sphere((s * (0.45 + 0.24 * i), -3.02 + 0.12 * i, -0.72 - 0.22 * j), 0.1))
    head = S.union(head, *roots)
    # cheek ruff: tufted clumps sweeping back and down
    tufts = []
    for s in (-1, 1):
        for k, (y, z) in enumerate(((-1.2, -0.6), (-0.6, -1.3), (0.1, -1.8), (-0.9, -1.6), (0.4, -0.9))):
            b = np.array([s * 2.1, y, z])
            tip = b + np.array([s * 1.0, 0.6, -0.6 - 0.15 * k])
            tufts.append(S.tube([b, (b + tip) / 2 + np.array([s * 0.15, 0, 0.1]), tip], [0.55, 0.36, 0.1], n=3))
    head = S.union(head, *tufts, k=0.25)
    # fur on the skull, cheeks and ruff (not on the eyes, nose leather or mouth)
    face_mask = lambda P: np.clip((P[:, 1] + 2.1) / 0.5, 0, 1) + np.clip((np.abs(P[:, 0]) - 1.7) / 0.4, 0, 1)
    furfn = T.masked(T.add(T.fur((0, 0.6, -0.8), 0.22, 0.45), T.spots(1.1, 0.1, 21, 0.6)),
                     lambda P: np.clip(face_mask(P), 0, 1))
    return S.displace(head, furfn, 0.34)


def head_dragon(cfg):
    p = [S.ellipsoid((0, 0.2, 0.2), (2.6, 2.9, 2.6)),
         S.round_cone((0, -1.0, -0.2), (0, -4.3, -0.8), 1.75, 1.0),
         S.round_cone((0, -1.0, -1.4), (0, -3.9, -1.65), 1.35, 0.75)]  # lower jaw
    p += [S.ellipsoid((s * 1.3, -1.7, 0.85), (0.62, 0.9, 0.42)) for s in (-1, 1)]  # brow ridges
    head = S.union(*p, k=0.6)
    head = S.subtract(head, S.ellipsoid((0, -3.0, -1.18), (1.4, 1.6, 0.07)), k=0.04)  # mouth line
    head = S.subtract(head, *[S.sphere((s * 0.55, -5.15, -0.55), 0.22) for s in (-1, 1)])
    head = S.subtract(head, *[S.ellipsoid((s * 1.3, -2.0, 0.35), (0.5, 0.5, 0.38)) for s in (-1, 1)], k=0.15)
    eyes = [_eye(np.array([s * 1.3, -1.75, 0.35]), 0.38, slit=True) for s in (-1, 1)]
    horns = []
    for s in (-1, 1):
        horns.append(S.tube([(s * 1.3, 0.9, 1.7), (s * 1.9, 2.6, 2.5), (s * 2.0, 4.3, 2.2)], [0.62, 0.42, 0.12], n=5))
        horns.append(S.tube([(s * 2.0, 0.6, 0.2), (s * 3.0, 2.4, 0.0), (s * 3.3, 3.8, -0.6)], [0.42, 0.34, 0.22], n=4))
        horns.append(S.tube([(s * 1.9, -1.6, -1.3), (s * 2.5, -0.6, -1.5), (s * 2.9, 0.3, -2.0)], [0.34, 0.28, 0.2], n=3))
    crest = S.tube([(0, -1.5, 2.15), (0, 0.5, 2.7), (0, 2.6, 1.9)], [0.5, 0.45, 0.22], n=4)
    teeth = [S.round_cone((s * 0.9, -3.5 + 0.55 * i, -1.1), (s * 0.95, -3.5 + 0.55 * i, -1.42), 0.2, 0.12)
             for s in (-1, 1) for i in range(3)]
    head = S.union(head, *eyes, *horns, crest, *teeth, k=0.08)
    sc = T.scales((0, 0, 0), (0, -1.0, 0.2), 2.2, size=0.75, amp=0.14, ref=(0, 0, 1))
    return S.displace(head, T.masked(sc, lambda P: np.clip((P[:, 2] + 0.8) / 0.4, 0, 1)), 0.14)


def head_bear(cfg):
    p = [S.ellipsoid((0, 0, 0), (3.0, 2.9, 2.9)), S.ellipsoid((0, -2.4, -0.8), (1.6, 1.4, 1.15)),
         S.ellipsoid((0, -1.8, 1.0), (2.3, 0.9, 0.5)), S.ellipsoid((0, 0.7, 0.2), (3.3, 2.8, 3.1))]
    head = S.union(*p, k=0.6)
    head = S.subtract(head, *[S.ellipsoid((s * 1.15, -2.45, 0.35), (0.55, 0.5, 0.4)) for s in (-1, 1)], k=0.2)
    eyes = [_eye(np.array([s * 1.15, -2.1, 0.33]), 0.38) for s in (-1, 1)]
    nose = S.ellipsoid((0, -3.7, -0.45), (0.62, 0.38, 0.4))
    head = S.subtract(S.union(head, nose, *eyes, k=0.08), *[S.sphere((s * 0.25, -4.05, -0.55), 0.12) for s in (-1, 1)])
    head = S.subtract(head, S.ellipsoid((0, -3.2, -1.45), (0.95, 0.5, 0.06)), k=0.04)
    fangs = [S.round_cone((s * 0.6, -3.35, -1.3), (s * 0.62, -3.4, -2.0), 0.22, 0.06) for s in (-1, 1)]
    head = S.union(head, *fangs)
    return S.displace(head, T.masked(T.fur((0, 0.5, -0.8), 0.3, 0.6),
                                     lambda P: np.clip((P[:, 1] + 2.6) / 0.5, 0, 1)), 0.32)


def head_skull(cfg):
    sk = S.union(S.ellipsoid((0, 0.1, 0.35), (2.6, 2.85, 2.8)), S.ellipsoid((0, -1.3, -1.35), (1.9, 1.7, 1.35)),
                 *[S.ellipsoid((s * 1.6, -1.8, -0.6), (0.6, 0.9, 0.5)) for s in (-1, 1)], k=0.5)
    sk = S.subtract(sk, *[S.ellipsoid((s * 1.0, -2.5, 0.15), (0.72, 0.85, 0.72)) for s in (-1, 1)], k=0.15)
    sk = S.subtract(sk, S.prism([(-0.35, 0), (0.35, 0), (0, 0.85)], 2.0, R=S.rot((1, 0, 0), 90), c=(0, -2.7, -1.35)))
    sk = S.subtract(sk, *[S.ellipsoid((s * 2.35, -0.7, -0.3), (0.35, 0.9, 0.7)) for s in (-1, 1)], k=0.2)
    jaw = S.union(S.round_cone((-1.5, -0.6, -2.0), (0, -2.1, -2.75), 0.45, 0.6),
                  S.round_cone((1.5, -0.6, -2.0), (0, -2.1, -2.75), 0.45, 0.6),
                  *[S.round_cone((s * 1.6, -0.5, -2.0), (s * 1.7, -0.3, -0.6), 0.4, 0.35) for s in (-1, 1)], k=0.2)
    teeth = []
    for i, x in enumerate(np.linspace(-0.95, 0.95, 7)):
        y = -2.35 + 0.25 * (x / 0.95) ** 2
        teeth.append(S.box((x, y, -1.95), (0.12, 0.13, 0.28), round=0.06))
        teeth.append(S.box((x, y + 0.05, -2.45), (0.12, 0.13, 0.26), round=0.06))
    return S.union(sk, jaw, *teeth, k=0.05)


def ears(kind, cfg):
    out = []
    if kind == "human":
        for s in (-1, 1):
            e = S.ellipsoid((s * 2.72, 0.35, -0.15), (0.42, 0.62, 0.88))
            e = S.subtract(e, S.ellipsoid((s * 2.95, 0.25, -0.1), (0.18, 0.4, 0.6)), k=0.1)
            out.append(e)
    elif kind in ("elf", "elf_small", "halfelf", "gnome"):
        tip = {"elf": (4.9, 1.3, 1.3), "elf_small": (3.8, 0.9, 0.7), "halfelf": (4.0, 0.9, 0.9),
               "gnome": (4.3, 1.0, 0.6)}[kind]
        for s in (-1, 1):
            out.append(S.round_cone((s * 2.6, 0.3, -0.3), (s * tip[0], tip[1], tip[2]), 0.62, 0.15))
    elif kind == "goblin":
        for s in (-1, 1):
            e = S.round_cone((s * 2.5, 0.4, 0.0), (s * 6.2, 0.9, 1.1), 0.95, 0.2)
            e = S.intersect(e, S.box((s * 4.2, 0.6, 0.5), (2.3, 0.42, 2.0), R=S.rot((0, 0, 1), s * 8)))
            out.append(e)
    elif kind == "cat":
        for s in (-1, 1):
            base = np.array([s * 1.65, 0.35, 2.0])
            tri = [(-0.95, 0.0), (0.95, 0.0), (0.12, 2.75)]
            R = S.rot((0, 0, 1), -s * 18) @ S.rot((0, 1, 0), s * 16)
            ear = S.prism(tri, 0.55, R=R @ np.array([[1, 0, 0], [0, 0, 1], [0, 1, 0]], float).T, c=base, round=0.2)
            inner = S.prism([(-0.6, 0.25), (0.6, 0.25), (0.08, 2.15)], 0.6,
                            R=R @ np.array([[1, 0, 0], [0, 0, 1], [0, 1, 0]], float).T,
                            c=base + R @ np.array([0, -0.4, 0]))
            ear = S.subtract(ear, inner, k=0.1)
            # inner-ear fur tufts
            for k, (u, v) in enumerate(((-0.2, 0.4), (0.2, 0.45), (0.0, 0.9))):
                b = base + R @ np.array([u, -0.1, v])
                tip = b + R @ np.array([u * 0.6, -0.55, 0.75])
                ear = S.union(ear, S.round_cone(b, tip, 0.22, 0.07), k=0.08)
            if s == 1:  # notch in the left ear
                ear = S.subtract(ear, S.sphere(base + R @ np.array([0.75, 0, 1.25]), 0.32))
            out.append(ear)
    elif kind == "bear":
        out += [S.subtract(S.ellipsoid((s * 2.3, 0.6, 2.5), (0.9, 0.55, 0.85)),
                           S.ellipsoid((s * 2.3, 0.2, 2.55), (0.5, 0.3, 0.5))) for s in (-1, 1)]
    return out


# ------------------------------------------------------------------ hair
def _scalp(theta, phi, r=(2.85, 3.0, 3.1), c=(0, 0.25, 0.3), lift=0.0):
    """Point on the cranium; theta = azimuth from -Y (front) toward +X, phi = elevation."""
    x = (r[0] + lift) * math.cos(phi) * math.sin(theta)
    y = -(r[1] + lift) * math.cos(phi) * math.cos(theta)
    z = (r[2] + lift) * math.sin(phi)
    return np.array([x + c[0], y + c[1], z + c[2]])


def _clump(points, r0, rt=0.08):
    rt = QL.fr(rt, 0.08) if QL.Q["fdm"] else rt
    return S.tube(points, lambda t: r0 * (1 - t) ** 0.8 + rt * t, n=4)


def hair_kit(style, cfg):
    if style in (None, "bald"):
        return []
    rng = np.random.default_rng(len(style) * 7 + 1)
    out = []
    cap = S.intersect(S.ellipsoid((0, 0.35, 0.45), (3.0, 3.12, 3.1)), S.plane((0, -2.0, 1.25), (0, -0.45, -1.0)))
    if style == "mohawk":
        for i, t in enumerate(np.linspace(-0.9, 2.4, 11)):
            b = _scalp(0.0, 1.57 - abs(t) * 0.55 if t < 0 else 1.57 - t * 0.5, lift=-0.1)
            b = _scalp(math.pi if t > 1.57 else 0.0, 1.57 - abs(t - 0.0) * 0.6, lift=-0.1) if False else b
            ang = -0.9 + i * 0.33
            b = np.array([0, 0.25 + 3.0 * math.sin(ang), 0.3 + 3.1 * math.cos(ang)])
            tip = b + np.array([0, 0.9 + 0.3 * i * 0.1, 1.2 - 0.05 * i])
            out.append(_clump([b, (b + tip) / 2 + np.array([0, 0.2, 0.15]), tip], 0.55, 0.1))
        return out
    out.append(cap)
    # clumps follow the scalp from the crown, then gravity for long styles
    n_th, n_ph = 14, 4
    for i in range(n_th):
        th = -math.pi + (i + 0.5) * 2 * math.pi / n_th
        for j in range(n_ph):
            ph = 0.35 + j * 0.3
            front = math.cos(th) > 0.55  # face side: keep clumps above the hairline
            if front and ph < 0.9:
                continue
            b = _scalp(th, ph, lift=0.05)
            if style in ("short", "wild", "bun", "ponytail", "braids") or front:
                L = 1.3 if style != "wild" else 2.6
                d = b - np.array([0, 0.25, 0.3])
                d = S.unit(d)
                if style == "wild":
                    d = S.unit(d + np.array([0, 0.8, 0.7]) + rng.normal(0, 0.25, 3))
                    tip = b + d * L
                    out.append(_clump([b, b + d * L * 0.5 + np.array([0, 0, 0.2]), tip], 0.7, 0.33))
                else:
                    flow = S.unit(np.cross(d, np.array([math.cos(th), math.sin(th), 0])) * -1 + np.array([0, 0.3, -0.5]))
                    tip = b + flow * L + d * 0.1
                    out.append(_clump([b, (b + tip) / 2 + d * 0.25, tip], 0.5, 0.1))
            elif style == "long":
                p1 = _scalp(th * 1.05, ph - 0.5, lift=0.35)
                p2 = p1 + np.array([0.15 * math.sin(th), 0.5, -2.5])
                p3 = p2 + np.array([0.25 * math.sin(th), 0.3, -2.5 + 0.3 * j])
                out.append(_clump([b, p1, p2, p3], 0.6, 0.12))
    if style == "long":
        out.append(S.ellipsoid((0, 1.8, -2.4), (2.6, 1.0, 2.6)))
    elif style == "bun":
        bun = S.union(*[S.torus((0, 2.75, 2.1 + 0.12 * k), 0.75 - 0.18 * k, 0.4, axis=(0, 1, 0.4)) for k in range(3)],
                      S.sphere((0, 2.8, 2.15), 0.75), k=0.15)
        out.append(S.displace(bun, lambda P: 0.08 * np.abs(np.sin(np.arctan2(P[:, 2] - 2.1, P[:, 0]) * 9)), 0.08))
    elif style == "ponytail":
        out.append(S.torus((0, 2.7, 1.2), 0.5, 0.22, axis=(0, 1, 0.3)))
        for k in range(5):
            a = k * 1.25
            o = np.array([0.3 * math.cos(a), 0.3 * math.sin(a), 0])
            out.append(_clump([np.array([0, 2.9, 1.2]) + o, np.array([0, 3.7, -0.5]) + o * 1.4,
                               np.array([0.1, 3.4, -3.5]) + o], 0.5, 0.12))
    elif style == "braids":
        for s in (-1, 1):
            out.append(braid([(s * 2.45, 0.6, -0.4), (s * 2.65, 0.2, -2.8), (s * 2.5, -0.4, -5.3)], 0.72))
    return out


def braid(points, r, n=9):
    """Three-strand braid along a path."""
    P = S.catmull(points, 8)
    L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
    strands = []
    for k in range(3):
        pts = []
        for i, p in enumerate(P):
            t = L[i] / L[-1]
            tang = S.unit(P[min(i + 1, len(P) - 1)] - P[max(i - 1, 0)])
            ax1 = S.unit(np.cross(tang, (0, 1, 0)))
            ax2 = np.cross(tang, ax1)
            ph = L[i] / (r * 2.2) * 2 * math.pi + k * 2 * math.pi / 3
            pts.append(p + ax1 * math.sin(ph) * r * 0.45 + ax2 * math.sin(2 * ph) * r * 0.2)
        strands.append(S.tube(pts, lambda t: r * 0.55 * (1 - 0.4 * t), n=1, smooth=False))
    tie = S.torus(P[-2], r * 0.55, r * 0.22, axis=P[-1] - P[-3])
    tuft = _clump([P[-2], P[-1] + (P[-1] - P[-2]) * 0.8], r * 0.6, 0.1)
    return S.union(*strands, tie, tuft, k=0.1)


def beard_kit(style):
    if not style:
        return []
    out = []
    jaw = [(-2.3, 0.0, -0.8), (-1.9, -1.4, -1.6), (-1.0, -2.4, -2.2), (0, -2.75, -2.4), (1.0, -2.4, -2.2),
           (1.9, -1.4, -1.6), (2.3, 0.0, -0.8)]
    L = {"short": 1.6, "long": 5.5, "braided": 2.0}[style]
    for i, b in enumerate(jaw):
        b = np.array(b)
        for dz in (0.0, 0.55):
            bb = b + np.array([0, -0.15, dz])
            d = S.unit(np.array([b[0] * 0.1, -0.35, -1.0]))
            tip = bb + d * L * (1.0 - 0.15 * abs(i - 3) / 3)
            mid = (bb + tip) / 2 + np.array([0, -0.35, 0])
            out.append(_clump([bb, mid, tip], 0.6, 0.12))
    mus = [_clump([(s * 0.2, -3.2, -1.25), (s * 0.8, -3.15, -1.45), (s * 1.25, -2.85, -1.95)], 0.32, 0.08)
           for s in (-1, 1)]
    out += mus
    if style == "braided":
        out += [braid([(s * 0.6, -2.85, -2.6), (s * 0.65, -3.0, -4.2), (s * 0.6, -2.9, -5.6)], 0.62) for s in (-1, 1)]
    return out


# ------------------------------------------------------------------ headgear
def headgear(hat, cfg):
    out = []
    cut = []  # parts to remove from the head (none for now)
    if hat in ("helm", "helm_full"):
        shell = S.intersect(S.ellipsoid((0, 0.25, 0.4), (3.25, 3.4, 3.4)),
                            S.plane((0, -3.0, 0.95), (0, -0.42, -1.0)))
        peak = S.round_cone((0, 0.35, 3.0), (0, 0.7, 3.95), 0.9, 0.15)  # slight bascinet point
        rim = S.intersect(S.ellipsoid((0, 0.25, 0.4), (3.42, 3.58, 3.55)),
                          S.intersect(S.plane((0, -3.0, 1.35), (0, -0.42, -1.0)),
                                      S.plane((0, -3.0, 0.9), (0, 0.42, 1.0))))
        nasal = S.box((0, -3.25, 0.15), (0.24, 0.16, 0.95), R=S.rot((1, 0, 0), -10), round=0.06)
        parts = [shell, peak, rim, nasal]
        parts += [PR.rivet(_scalp(th, 0.55, r=(3.42, 3.58, 3.55), c=(0, 0.25, 0.4)) - np.array([0, 0, 0.55]), 0.14)
                  for th in np.linspace(-2.6, 2.6, 9)]
        if hat == "helm_full":  # barbute with a T opening that keeps the face visible
            cheeks = S.subtract(S.intersect(S.ellipsoid((0, 0.1, -0.6), (3.3, 3.45, 3.2)),
                                            S.plane((0, 0, 1.0), (0, 0, 1))),
                                S.ellipsoid((0, 0.1, -0.6), (2.75, 2.85, 2.7)),
                                S.box((0, -3.0, -0.3), (1.7, 1.6, 1.25)), S.box((0, -3.0, -1.8), (0.85, 1.6, 1.2)))
            parts.append(cheeks)
        if cfg.get("helm_crest"):
            parts.append(S.union(S.tube([(0, -1.6, 3.5), (0, 0.6, 4.2), (0, 2.8, 3.2)], [0.42, 0.48, 0.3], n=4),
                                 S.ellipsoid((0, 0.6, 4.8), (0.36, 1.7, 0.75)), k=0.3))
        if cfg.get("helm_horns"):
            parts += [S.tube([(s * 2.6, 0.2, 1.0), (s * 4.2, 0.0, 2.2), (s * 4.6, -0.2, 4.0)], [0.75, 0.55, 0.2], n=5)
                      for s in (-1, 1)]
        out.append(S.union(*parts, k=0.08))
    elif hat in ("hood", "cowl"):
        outer = S.ellipsoid((0, 0.45, 0.35), (3.55, 3.6, 3.75))
        opening = S.ellipsoid((0, -3.4, -0.7), (2.45, 2.2, 2.9))
        hood = S.subtract(outer, opening, k=0.25)
        hood = S.subtract(hood, S.ellipsoid((0, 0.3, 0.3), (3.0, 3.1, 3.2)))
        drape = S.round_cone((0, 1.0, -1.6), (0, 1.0, -4.3), 3.2, 4.0)
        drape = S.subtract(drape, S.round_cone((0, 0.6, -1.0), (0, 0.6, -4.8), 2.2, 3.2),
                           S.box((0, -4.4, -3.5), (5, 2.2, 3.0)))
        rim = S.intersect(S.shell(opening, 0.35), S.ellipsoid((0, 0.45, 0.35), (3.7, 3.75, 3.9)))
        parts = [hood, drape, rim]
        if hat == "cowl":
            parts.append(S.tube([(0, 2.0, 2.4), (0, 3.6, 2.0), (0, 4.6, 0.9)], [1.5, 0.9, 0.25], n=4))
        h = S.union(*parts, k=0.25)
        h = S.displace(h, T.cloth_folds((0, 0, 0), (0, 0, 1), 3.5, n=7, amp=0.2, top=-1.0, length=4.0), 0.2)
        out.append(h)
    elif hat == "wizard":
        brim = S.cylinder((0, 0.2, 1.2), (0, 0.2, 1.85), 5.0, round=0.22)
        brim = S.warp(brim, lambda P: P + np.stack([0 * P[:, 0], 0 * P[:, 0],
                                                     0.035 * (P[:, 0] ** 2 + (P[:, 1] - 0.2) ** 2)], 1), 1.0)
        cone = S.tube([(0, 0.2, 1.6), (0, 0.6, 4.4), (0, 1.5, 6.9), (0.3, 3.0, 8.4), (0.6, 4.0, 8.0)],
                      [3.05, 2.15, 1.25, 0.55, 0.25], n=6)
        band = S.intersect(S.round_cone((0, 0.2, 1.6), (0, 0.4, 2.6), 3.2, 2.85), slab_z(1.75, 2.45))
        out.append(S.displace(S.union(brim, cone, band, k=0.25),
                              T.cloth_folds((0, 0.2, 0), (0, 0, 1), 2.5, n=5, amp=0.15, top=-8.0, length=6.0), 0.15))
    elif hat == "straw":
        brim = S.cylinder((0, 0.3, 1.4), (0, 0.3, 2.05), 5.8, round=0.24)
        crown = S.ellipsoid((0, 0.3, 2.0), (2.95, 2.95, 2.1))
        h = S.union(brim, crown, k=0.3)
        out.append(S.displace(h, lambda P: 0.08 * (np.sin(P[:, 0] * 9) * np.sin(P[:, 1] * 9) > 0), 0.08))
    elif hat == "cap":
        capm = S.intersect(S.ellipsoid((0, 0.55, 1.4), (3.15, 3.2, 2.2)), S.plane((0, 0, 0.9), (0, 0, -1)))
        band = S.torus((0, 0.45, 1.0), 2.95, 0.3)
        feather = S.union(S.tube([(1.8, 1.6, 2.4), (2.6, 2.8, 4.4), (2.4, 4.2, 6.0)], [0.25, 0.22, 0.12], n=4),
                          S.ellipsoid((2.5, 2.9, 4.4), (0.25, 1.0, 1.9), S.rot((1, 0, 0), -35)), k=0.15)
        feather = S.displace(feather, lambda P: 0.06 * np.abs(np.sin((P[:, 2] - P[:, 1]) * 10)), 0.06)
        out.append(S.union(capm, band, feather, k=0.1))
    elif hat == "bandana":
        b = S.intersect(S.ellipsoid((0, 0.35, 0.6), (3.05, 3.1, 2.95)), S.plane((0, -2.6, 0.75), (0, -0.25, -1)))
        tails = [S.tube([(0, 2.9, 0.7), (s * 0.6, 3.8, -0.1), (s * 0.9, 4.1, -1.5)], [0.5, 0.4, 0.2], n=4)
                 for s in (-1, 1)]
        knot = S.sphere((0, 3.0, 0.7), 0.6)
        out.append(S.displace(S.union(b, knot, *tails, k=0.2),
                              T.cloth_folds((0, 0, 0), (0, 0, 1), 3.0, n=8, amp=0.12, top=-3.5, length=4.0), 0.12))
    elif hat == "kerchief":
        k = S.intersect(S.ellipsoid((0, 0.45, 0.55), (3.15, 3.15, 3.0)), S.plane((0, -1.4, -0.6), (0, -0.6, -1)))
        tail = S.prism([(-1.3, 0), (1.3, 0), (0, -2.3)], 0.35, R=S.rot((1, 0, 0), 90) @ S.rot((1, 0, 0), 15),
                       c=(0, 2.9, -0.6), round=0.12)
        out.append(S.displace(S.union(k, tail, k=0.25),
                              T.cloth_folds((0, 0, 0), (0, 0, 1), 3.0, n=6, amp=0.12, top=-3.5, length=4.0), 0.12))
    elif hat == "crown":
        ring = S.subtract(S.cylinder((0, 0.25, 1.3), (0, 0.25, 2.8), 3.0), S.cylinder((0, 0.25, 1.0), (0, 0.25, 3.0), 2.6))
        pts = [S.round_cone((3.0 * math.cos(a), 0.25 + 3.0 * math.sin(a), 2.7),
                            (3.0 * math.cos(a), 0.25 + 3.0 * math.sin(a), 3.8), 0.35, 0.12)
               for a in np.linspace(0, 2 * math.pi, 8, endpoint=False)]
        out.append(S.union(ring, *pts))
    elif hat == "circlet":
        out.append(S.union(S.torus((0, 0.2, 1.15), 2.95, 0.25), S.sphere((0, -2.95, 1.3), 0.42)))
    elif hat == "mitre":
        out.append(S.union(S.cylinder((0, 0.2, 0.9), (0, 0.2, 1.7), 2.95),
                           S.round_cone((0, 0.2, 1.6), (0, 0.2, 5.8), 2.6, 0.4), k=0.2))
    if cfg.get("mask"):
        m = S.intersect(S.ellipsoid((0, -0.9, -1.1), (2.95, 2.25, 1.55)), S.plane((0, 0, -0.35), (0, 0, 1)))
        out.append(S.displace(m, T.cloth_folds((0, -1, 0), (0, 0, 1), 2.5, n=6, amp=0.1, top=0.0, length=2.5), 0.1))
    if cfg.get("horns"):
        for s in (-1, 1):
            hn = S.tube([(s * 1.4, -0.6, 2.2), (s * 2.5, 0.5, 3.6), (s * 3.0, 2.1, 4.0), (s * 2.8, 3.4, 3.0)],
                        [0.78, 0.62, 0.45, 0.16], n=5)
            out.append(S.displace(hn, lambda P: 0.08 * np.abs(np.sin(np.linalg.norm(P - (0, 0, 2), axis=1) * 9)), 0.08))
    return out


def head_assembly_sdf(cfg, head_type):
    """Full head in head space (center at origin, radius ~3)."""
    builders = {"human": lambda: head_human("human", cfg), "orc": lambda: head_human("orc", cfg),
                "goblin": lambda: head_human("goblin", cfg), "cat": lambda: head_cat(cfg),
                "dragon": lambda: head_dragon(cfg), "bear": lambda: head_bear(cfg), "skull": lambda: head_skull(cfg)}
    head = builders[head_type]()
    hat = cfg.get("hat")
    extra = ears(cfg.get("ears_override") or cfg.get("_ears"), cfg) if head_type != "skull" else []
    covered = hat in ("hood", "helm_full", "cowl", "helm")
    hair = cfg.get("hair", "short")
    if head_type in ("human", "orc", "goblin") and not covered:
        extra += hair_kit(hair, cfg)
    elif covered and hat == "helm" and hair == "long":
        extra += [h for h in hair_kit("long", cfg)[1:]]
    beard = cfg.get("beard")
    if beard and head_type in ("human", "orc"):
        extra += beard_kit(beard)
    extra += headgear(hat, cfg)
    return S.union(head, *extra, k=0.05)


# FDM: grow every surface by this much (mm), so a 0.6 mm resin-safe part becomes 1.0 mm. fr() only
# widens round parts; cloth edges, hair, ears and blades stayed under the 1.0 mm FDM minimum wall.
FDM_GROW = 0.2


def _fdm(node):
    return S.offset(node, FDM_GROW) if QL.Q["fdm"] else node


def head_assembly(cfg, head_type):
    """Meshed head (Manifold) for creature builders."""
    return S.mesh(_fdm(head_assembly_sdf(cfg, head_type)), QL.voxel()).translate((0.00041, 0.00023, 0.00031))


# ------------------------------------------------------------------ clothing
def torso_frame(rig):
    return np.array([0, 0.1 * rig.w, 0.0]), np.array([0, 0, 1.0])


def outfit_parts(rig, cfg, core, arms):
    """Clothing and armor layers built from the body core (offset shells + textures)."""
    out = []
    g, h = rig.w, rig.h
    W = rig.W
    outfit = cfg.get("outfit", "tunic")
    z_waist, z_chest = W(rig.waist)[2], W(rig.chest)[2]
    z_neck = W(rig.neck_base)[2]
    z_hip = W(rig.pelvis)[2]
    o, ax = torso_frame(rig)
    upper = S.intersect(S.offset(core, 0.3), slab_z(z_hip - 0.9 * h, z_neck + 0.1))
    if outfit == "armor":
        tex = cfg.get("armor_tex", "mail")
        if tex == "scale":
            ttex = T.scales(o, ax, 3.2 * g, size=1.2, amp=0.24)
        else:
            ttex = T.mail(o, ax, 3.2 * g, pitch=0.9, amp=0.14, fdm=QL.Q["fdm"])
        out.append(S.displace(upper, ttex, 0.26))
        skirt_bot = 7.8 * h
        skirt = S.cone_frustum((0, 0.05, skirt_bot), (0, 0.05, z_hip + 0.4), 3.55 * g, 3.05 * g)
        skirt = S.subtract(skirt, S.box((0, -3.2 * g, skirt_bot), (0.28, 1.2, 2.2 * h)))  # front split
        out.append(S.displace(skirt, ttex, 0.26))
        # gambeson hem peeking below the mail
        gam = S.cone_frustum((0, 0.05, skirt_bot - 0.8), (0, 0.05, skirt_bot + 0.6), 3.5 * g, 3.4 * g)
        out.append(S.displace(gam, T.quilt(o, ax, 3.4 * g, 1.0, 0.16), 0.16))
        out += pauldrons(rig, cfg)
    elif outfit in ("tunic", "rags", "gi", "leather"):
        layer = S.intersect(S.offset(core, 0.25), slab_z(z_hip - 0.4, z_neck + 0.05))
        bot = {"tunic": 9.2, "rags": 8.0, "gi": 9.0, "leather": 10.0}[outfit] * h
        skirt = S.cone_frustum((0, 0.05, bot), (0, 0.05, z_hip + 0.4), 3.5 * g, 3.05 * g)
        if outfit == "rags":
            skirt = S.subtract(skirt, S.warp(S.plane((0, 0, bot + 0.6), (0, 0, -1)),
                                             lambda P: P + np.stack([0 * P[:, 0], 0 * P[:, 0],
                                                                     1.2 * (S.vnoise(P * 0.9, 4) - 0.5)], 1), 1.0))
        folds = T.cloth_folds(o, ax, 3.3 * g, n=10, amp=0.28, top=-z_waist, length=z_waist - bot)
        top_tex = T.add(T.cloth_folds(o, ax, 3.0 * g, n=12, amp=0.08, top=-z_neck, length=z_neck - z_waist))
        if outfit == "leather":
            top_tex = T.add(top_tex, lambda P: -0.05 * (np.abs(np.sin(P[:, 2] * 3.0)) < 0.12))  # stitch lines
        out.append(S.displace(layer, top_tex, 0.12))
        out.append(S.displace(skirt, folds, 0.3))
        if outfit == "gi":
            out.append(S.tube([W((-2.4, -2.0, 21.0)), W((0.0, -2.35, 17.2)), W((1.3, -2.3, 14.6))], 0.38 * g, n=5))
        if outfit == "leather":
            strap = S.tube([W((-3.4, -1.7, 21.2)), W((-0.4, -2.45, 17.5)), W((2.6, -2.05, 13.6))], 0.36 * g, n=5)
            out.append(S.union(strap, S.box(W((-0.4, -2.55, 17.5)), (0.45, 0.22, 0.4), round=0.08)))
            out += pauldrons(rig, cfg, leather=True)
    elif outfit in ("robe", "dress"):
        layer = S.intersect(S.offset(core, 0.28), slab_z(z_waist - 1.0, z_neck + 0.05))
        hem = 0.0
        sq = lambda P: P * np.array([1.0, 1.0 / 0.82, 1.0])
        skirt = S.cone_frustum((0, 0.1, hem), (0, 0.1, z_waist + 0.6), 4.7 * g, 2.95 * g)
        skirt = S.warp(skirt, sq, 1.0)
        skirt = S.displace(skirt, T.cloth_folds(o, ax, 4.0 * g, n=11, amp=0.42, top=-z_waist, length=z_waist,
                                                wind=cfg.get("robe_wind", 0.0)), 0.42)
        # no underside cavity: the hem stands on the base, which would seal it into a resin-trapping void
        out += [S.displace(layer, T.cloth_folds(o, ax, 3.0 * g, n=10, amp=0.1, top=-z_neck, length=6.0), 0.1), skirt]
        if outfit == "robe":
            out += [S.tube([W((s * 1.6, -1.7, 21.9)), W((s * 0.9, -2.45, 18.5)), W((s * 0.2, -2.5, 15.6))],
                           0.32 * g, n=4) for s in (-1, 1)]  # lapels
            out.append(S.torus(W((0, 0.35, 22.2)), 1.5 * g, 0.38 * g))  # collar roll
    elif outfit == "loincloth":
        for y in (-1, 1):
            flap = S.box(W((0, y * 2.05, 10.2)), (1.6 * g, 0.22, 2.4 * h), round=0.1)
            out.append(S.displace(flap, T.cloth_folds((0, 0, 0), (0, 0, 1), 2.0, n=5, amp=0.2, top=-12.6 * h,
                                                      length=5.0 * h), 0.2))
    # belt with buckle
    if outfit not in ("none",):
        zb = z_hip + 0.15
        belt = S.intersect(S.offset(core, 0.5 if outfit != "armor" else 0.65), slab_z(zb - 0.5, zb + 0.5))
        out.append(belt)
        fy = -2.25 * g - (0.45 if outfit == "armor" else 0.25)
        buckle = S.subtract(S.box((0, fy - 0.12, zb), (0.6, 0.18, 0.5), round=0.1),
                            S.box((0, fy - 0.4, zb), (0.38, 0.4, 0.28)))
        out.append(S.union(buckle, S.box((0.05, fy - 0.1, zb), (0.08, 0.15, 0.3))))
        if outfit == "gi":
            out += [S.tube([(0, fy, zb), (s * 0.6, fy - 0.3, zb - 1.2), (s * 0.8, fy - 0.2, zb - 2.6)],
                           0.3, n=4) for s in (-1, 1)]
        if cfg.get("pouches") or outfit in ("armor", "leather"):
            for s in ((-1, 1) if cfg.get("pouches") else (1,)):
                pc = np.array([s * 2.35 * g, -1.45 * g, zb - 0.9])
                pouch = S.box(pc, (0.62, 0.38, 0.62), round=0.25)
                flap = S.intersect(S.offset(pouch, 0.1), S.plane(pc + (0, 0, 0.15), (0, 0, -1)))
                out += [pouch, flap, S.sphere(pc + np.array([0, -0.5, 0.1]), 0.15)]
    if cfg.get("apron"):
        ap = S.box(W((0, -2.4, 12.0)), (2.3 * g, 0.2, 5.4 * h), round=0.12)
        out.append(S.displace(ap, T.cloth_folds((0, 0, 0), (0, 0, 1), 2.5, n=6, amp=0.15, top=-17 * h,
                                                length=11 * h), 0.15))
    if cfg.get("tabard"):
        out += tabard(rig, cfg, core)
    if cfg.get("necklace"):
        out.append(S.tube([W((-1.6, -1.8, 21.4)), W((0, -2.45, 19.6)), W((1.6, -1.8, 21.4))], 0.24, n=6))
        out.append(S.ellipsoid(W((0, -2.55, 19.4)), (0.45, 0.25, 0.55)))
    if cfg.get("symbol_chest"):
        sz = cfg.get("symbol_z", 18.0)
        front = -2.45 * g - (0.75 if outfit == "armor" else 0.35) - (0.35 if cfg.get("tabard") else 0.0)
        sym = PR.holy_symbol(1.05, chain_len=0.0)
        c = np.array([0, front - 0.3, W((0, 0, sz))[2]])
        out.append(S.transform(sym, np.eye(3), c))
        if cfg.get("symbol_chain", True):
            top = c + np.array([0, 0, 1.05 + 0.45])
            for sx in (-1, 1):  # chain of alternating links up to the neck
                a0, a1 = top, W((sx * 1.55, -1.2, 22.0)) + np.array([0, front * 0.15, 0])
                n = max(3, int(np.linalg.norm(a1 - a0) / 0.62))
                for i in range(1, n + 1):
                    p = a0 + (a1 - a0) * (i / n)
                    ax = (a1 - a0) if i % 2 else np.cross(a1 - a0, (0, 1, 0))
                    out.append(S.torus(p, 0.38, QL.fr(0.3), axis=ax))
    if cfg.get("quiver"):
        a, b = W((2.2, 2.6, 10.5)), W((-1.5, 2.9, 22.5))
        q = S.subtract(S.round_cone(a, b, 1.0, 1.05), S.round_cone(b - (b - a) * 0.08, b + (b - a) * 0.2, 0.42, 0.42))  # 0.6 mm wall
        q = S.displace(q, lambda P: 0.08 * (np.abs(np.sin(P[:, 2] * 2.2)) < 0.15), 0.08)
        arrows = []
        for dx in (-0.45, 0.15, 0.6):
            s0 = b + np.array([dx, 0.05, -1.0])
            s1 = b + np.array([dx - 0.35, 0.15, 1.6])
            arrows.append(S.round_cone(s0, s1, QL.fr(0.3), QL.fr(0.3)))
            arrows.append(S.prism([(-0.4, 0), (0.4, 0), (0.15, 1.2), (-0.15, 1.2)], 2 * QL.fr(0.32),
                                  R=S.frame_z((1, 0, 0)), c=s1 - np.array([-0.15, 0, 0.6])))
        out += [q] + arrows
        out.append(S.tube([W((-3.0, -1.6, 21.0)), W((0, -2.4, 17.0)), W((2.8, -1.7, 12.0))], 0.3 * g, n=5))
    if cfg.get("backpack"):
        bp = S.box(W((0, 2.95, 17.0)), (2.3 * g, 1.1 * g, 2.8 * h), round=0.4)
        roll = S.round_cone(W((-2.5, 2.9, 20.3)), W((2.5, 2.9, 20.3)), 1.0, 1.0)
        roll = S.displace(roll, lambda P: 0.08 * np.abs(np.sin(np.arctan2(P[:, 2] - W((0, 0, 20.3))[2], P[:, 1]) * 3)),
                          0.08)
        out += [bp, roll] + [S.tube([W((s * 1.4, 2.2, 21.5)), W((s * 1.6, -1.6, 20.5)), W((s * 1.9, -1.3, 15.0))],
                                    0.25, n=4) for s in (-1, 1)]
    if cfg.get("scarf"):
        out.append(S.torus(W((0, 0.2, 22.0)), 1.4 * g, 0.5 * g))
    return out


def pauldrons(rig, cfg, leather=False):
    out = []
    g = rig.w
    for s in (-1, 1):
        a = rig.arm[s]
        c = a["S"] + np.array([s * 0.15, 0, 0.35])
        lames = []
        n = 1 if leather else 3
        for i in range(n):
            cc = c + np.array([s * 0.25 * i, 0, -0.62 * i])
            sh = S.intersect(S.ellipsoid(cc, np.array([2.05 - 0.12 * i, 1.95, 1.4]) * g),
                             S.plane(cc + np.array([0, 0, -0.25]), (0, 0, -1)))
            lames.append(S.offset(sh, -0.04))
        p = S.union(*lames)
        if not leather:
            p = S.union(p, *[PR.rivet(c + np.array([s * 1.55 * g, dy, -0.05]), 0.15) for dy in (-0.9, 0.0, 0.9)])
            if cfg.get("pauldron_bolt"):
                bolt = S.prism([(x * 0.55, y * 0.55) for x, y in PR.bolt2d(2.4, 1.6)], 1.2,
                               R=S.frame_z((s, 0, 0.55), (0, -1, 0)) @ np.array([[0, 1, 0], [0, 0, 1], [1, 0, 0]], float).T,
                               c=c + np.array([s * 1.45 * g, -0.45, -0.25]), round=0.05)
                p = S.union(p, bolt)
        out.append(p)
    return out


def tabard(rig, cfg, core):
    g, h = rig.w, rig.h
    W = rig.W
    up = cfg.get("updraft", 0.0)
    zt, zb = W(rig.neck_base)[2] - 0.6, 6.2 * h
    z_hip = W(rig.pelvis)[2]
    front_y = -2.45 * g - (0.4 if cfg.get("outfit") == "armor" else 0.15)
    out = []
    for side in (-1, 1):  # front and back panels
        y0 = front_y if side < 0 else 2.2 * g + 0.4
        top_part = S.intersect(S.offset(core, 0.72), S.box((0, side * 4.0, (zt + z_hip) / 2),
                                                           (1.55 * g, 4.0 - abs(y0) + 0.1 + 4.0, (zt - z_hip) / 2)))
        top_part = S.intersect(top_part, S.plane((0, 0.3 * side, 0), (0, -side, 0)))
        L = z_hip - zb

        def bend(P, y0=y0, side=side):
            s = np.clip((z_hip - P[:, 2]) / L, 0, 1)
            dy = side * (0.55 + up * 1.8) * s ** 2
            dz = -up * 1.2 * s ** 2
            return P - np.stack([0 * s, dy, dz], 1)

        panel = S.box((0, y0, (z_hip + zb) / 2), (1.45 * g, QL.fr(0.32, 0.32), L / 2 + 0.3), round=0.1)
        panel = S.displace(panel, lambda P: 0.15 * np.sin(P[:, 0] * 2.6 + 0.5) * np.clip((z_hip - P[:, 2]) / L, 0, 1),
                           0.15)
        # storm-cloud border: scalloped hem and edges
        scal = [S.cylinder((x, y0 - 0.2, zb + 0.2), (x, y0 + 0.2, zb + 0.2), 0.48, round=0.08)
                for x in np.linspace(-1.1 * g, 1.1 * g, 5)]
        border = [S.cylinder((sx * 1.35 * g, y0 - 0.32 * side * -1, z), (sx * 1.35 * g, y0, z), 0.32, round=0.06)
                  for sx in (-1, 1) for z in np.linspace(zb + 1.0, z_hip - 0.6, 5)]
        panel = S.union(panel, *scal, *border, k=0.15)
        if side < 0 and cfg.get("tabard") == "storm":
            bolt = S.prism_xz(PR._xz(PR.bolt2d(4.6 * h, 2.2 * g), dx=-0.1, dz=zb + 1.3), 0.3, y=y0 - 0.2, round=0.06)
            cloud = [S.cylinder((x, y0 - 0.28, z), (x, y0, z), r, round=0.06) for x, z, r in
                     ((-0.6, zb + 1.2, 0.5), (0.1, zb + 1.0, 0.6), (0.75, zb + 1.25, 0.45))]
            panel = S.union(panel, bolt, *cloud, k=0.05)
            chest_bolt = S.prism_xz(PR._xz(PR.bolt2d(3.2, 1.8), dx=-0.1, dz=W(rig.chest)[2] - 1.8), 0.9,
                                    y=front_y - 0.3, round=0.06)
            top_part = S.union(top_part, chest_bolt)
        panel = S.warp(panel, bend, 0.6 + 2.5 * up)
        out += [top_part, panel]
    return out


def cloak(rig, cfg):
    g, h = rig.w, rig.h
    W = rig.W
    wind = cfg.get("cloak_wind", 0.0)  # sideways sweep (mm at the hem, + toward -X i.e. the right)
    up = cfg.get("updraft", 0.0)
    zt = W(rig.neck_base)[2] - 0.3
    hem = 1.0 + 3.0 * up
    t = QL.fr(0.36, 0.33) * (1.15 if QL.Q["fdm"] else 1.0)  # folds thin the sheet; FDM needs >= 1.0 mm
    R_top, R_bot = 3.3 * g, 5.4 * g + 1.2 * up
    outer = S.cone_frustum((0, 0.5, hem), (0, 0.5, zt), R_bot, R_top)
    inner = S.cone_frustum((0, 0.5, hem - 0.5), (0, 0.5, zt - 0.6), R_bot - 2 * t, R_top - 2 * t - 0.3)
    sheet = S.subtract(outer, inner)
    sheet = S.intersect(sheet, S.plane((0, 0.9 * g, 0), (0, -1, 0.0)))  # back half, edges tucked behind the arms
    L = zt - hem
    fold = T.cloth_folds((0, 0.5, 0), (0, 0, 1), 4.0, n=7, amp=0.95, top=-zt, length=L, wind=0.03 * wind)

    def drape(P):
        s = np.clip((zt - P[:, 2]) / L, 0, 1)
        dx = -wind * s ** 2
        dy = -0.6 * up * s ** 2
        Q = P - np.stack([dx, dy, 0 * s], 1)
        rel = Q - np.array([0, 0.5, 0])
        rho = np.sqrt(rel[:, 0] ** 2 + rel[:, 1] ** 2) + 1e-9
        f = fold(Q)
        return Q - np.stack([rel[:, 0] / rho * f, rel[:, 1] / rho * f, 0 * f], 1)

    sheet = S.warp(sheet, drape, abs(wind) + 1.0 + 2 * up)
    if QL.Q["fdm"]:
        # The fold warp is not distance-preserving near the cloak axis: there the field dips to ~0.14 mm, which
        # the 0.2 mm FDM growth turns into specks between the legs (#508). Clear a cone of half the inner radius.
        slack = abs(wind) + 2 * up
        core_r = lambda R: max(0.05, 0.5 * (R - 2 * t - 0.3) - slack)
        sheet = S.subtract(sheet, S.cone_frustum((0, 0.5, hem - 1.0), (0, 0.5, zt + 1.0), core_r(R_bot), core_r(R_top)))
    sheet = S.intersect(sheet, S.box((0, 0, 0), (12.0, 12.0, 40.0)))
    collar = S.intersect(S.torus(W((0, 0.6, 22.2)), 1.75 * g, 0.55 * g), S.plane(W((0, -0.4, 0)), (0, -1, 0)))
    clasps = [S.cylinder(W((s * 1.75, -1.25, 21.6)), W((s * 1.75, -1.55, 21.6)), 0.48, round=0.1) for s in (-1, 1)]
    shoulders = [S.intersect(S.ellipsoid(W((s * 3.3, 0.4, 21.6)), np.array([1.9, 2.0, 1.3]) * g),
                             S.plane(W((0, 0, 21.0)), (0, 0, -1))) for s in (-1, 1)]
    return [sheet, collar] + clasps + shoulders


def tail_part(rig, cfg, kind):
    g, h = rig.w, rig.h
    W = rig.W
    if kind == "cat":
        pts = cfg.get("tail_path") or [(0, 2.0, 12.4), (0.7, 4.1, 10.6), (2.5, 5.3, 6.4), (4.4, 4.0, 2.3),
                                        (4.9, 1.2, 0.85), (3.9, -1.3, 0.62), (2.2, -2.7, 0.62)]
        pw = [W(p) for p in pts]
        for p in pw[-3:]:
            p[2] = max(p[2] * (1 / h), 0.55)
        r = QL.fr(0.75, 0.6)
        tail = S.tube(pw, lambda t: r * (1.2 - 0.25 * t) + 0.25 * math.sin(t * math.pi) * 0.5, n=6)
        return [S.displace(tail, T.add(T.fur((0, 0, -1), 0.2, 0.4, seed=5), T.spots(1.0, 0.1, 31, 0.58)), 0.3)]
    if kind == "devil":
        pts = [W(p) for p in [(0, 1.9, 12.2), (0, 4.4, 9.0), (1.4, 6.4, 3.6), (3.4, 6.2, 0.9)]]
        pts[-1][2] = 0.6
        tip = pts[-1]
        spade = S.prism([(-0.8, 0), (0, 1.6), (0.8, 0), (0, -0.4)], 0.4, R=S.frame_z((0, 0, 1)), c=tip + (0.8, 0.4, 0))
        return [S.tube(pts, [0.75, 0.6, 0.5, 0.42]), spade]
    if kind == "lizard":
        pts = [W(p) for p in [(0, 1.8, 12.0), (0, 4.4, 8.0), (0.8, 6.6, 3.0), (2.4, 7.6, 0.9)]]
        pts[-1][2] = 0.6
        tl = S.tube(pts, [1.6 * g, 1.25 * g, 0.85 * g, 0.42], n=6)
        return [S.displace(tl, T.scales((0, 0, 0), (0, 1, -0.5), 1.5, 0.8, 0.14), 0.14)]
    return []


# ------------------------------------------------------------------ items
GROUND_ITEMS = {"staff", "crook", "druid_staff", "spear", "halberd", "pitchfork", "broom"}
SHIELDS = {"shield", "heater", "storm_shield"}


def place_item(rig, a, kind, cfg):
    """Return (item_node, hand_node) for one arm."""
    s = a["side"]
    sc = rig.item_s
    hand_sc = rig.w * (1.15 if cfg.get("_ears") == "cat" else 1.0)
    claws = rig.race in FURRY
    if kind in SHIELDS:
        fist = S.transform(hand_local("fist", sc=hand_sc), hand_frame(a), a["H"])
        n = S.unit(np.array([s * 0.15, -1.0, 0.0]))
        up = np.array([0, 0, 1.0])
        x = np.cross(up, n)
        R = np.stack([x, -n, up], axis=1)
        sc = min(sc, 1.0)  # shields stay inside the base on broad races
        if kind == "shield":
            node = PR.round_shield()
        else:
            node = PR.heater_shield(storm=(kind == "storm_shield"))
        center = a["H"] + n * (1.55 * rig.w + 0.5) + np.array([0, 0, 0.4])
        back = center - n * 0.3 * sc
        grip = S.round_cone(a["H"] + n * 0.2, back, 0.5, 0.65)  # handle behind the boss
        fm = (a["E"] + a["W"]) / 2
        strap = S.union(S.round_cone(fm, fm + n * 0.4, 0.9 * rig.w, 0.9 * rig.w),
                        S.round_cone(fm + n * 0.3, back + (fm - a["H"]) * 0.8, 0.45, 0.5))  # enarme
        return S.union(S.transform(S.scale(node, sc), R, center), grip, strap), fist
    if kind in ("holy_symbol",):
        hand = S.transform(hand_local("grip", 0.15, sc=hand_sc), hand_frame(a), a["H"])
        chain_len = 1.8
        sym = PR.holy_symbol(1.35, chain_len=chain_len)
        R = np.stack([np.array([1.0, 0, 0]), np.array([0, 1.0, 0]), np.array([0, 0, 1.0])], axis=1)
        top = a["H"] + np.array([0, -0.4, -0.2])
        pos = top - np.array([0, 0, 1.35 + 0.75 + chain_len])
        return S.transform(sym, R, pos), hand
    if kind == "lightning":
        hand = S.transform(hand_local("open", sc=hand_sc, claws=claws, spread=True),
                           hand_frame(a, grip_dir=a["f"] * 0 + np.array([s * 0.3, 0.0, 1.0])), a["H"])
        bolt = PR.lightning_bolt(cfg.get("bolt_height", 10.0))
        R = S.frame_z(S.unit(np.array([0.0, -0.15, 1.0])), (1, 0, 0))
        return S.transform(bolt, R, a["H"] + np.array([0, -0.2, 0.9])), hand
    if kind in ("book", "lute"):
        hand = S.transform(hand_local("grip", 0.35, sc=hand_sc), hand_frame(a), a["H"])
        node = PR.book() if kind == "book" else PR.lute()
        if kind == "book":
            return S.translate(node, a["H"] + np.array([-0.9 * s, -1.0, 0.6])), hand
        return S.transform(node, S.rot((0, 1, 0), 35), W0(rig, (0.0, -3.6, 16.2))), hand
    # gripped items
    ground = None
    d = a["d"]
    if kind in GROUND_ITEMS:
        d = np.array([0, 0, 1.0])
        ground = (a["H"][2] - 0.25) / sc
    node, rh = PR.item(kind, ground)
    if node is None:
        return None, S.transform(hand_local("fist", sc=hand_sc), hand_frame(a), a["H"])
    R = S.frame_z(d, a["f"])
    hand = S.transform(hand_local("grip", rh * sc, sc=hand_sc, claws=claws), hand_frame(a, d), a["H"])
    return S.transform(S.scale(node, sc), R, a["H"]), hand


def W0(rig, p):
    return rig.W(p)


def item_part(kind, h, side, d=(0, 0, 1)):
    """Meshed item at hand position h (for creature builders)."""
    d = S.unit(d)
    a = dict(H=np.asarray(h, float), f=S.unit(np.array([0, -1.0, 0.1])), d=d, side=side,
             E=np.asarray(h, float) + np.array([0, 3.0, 1.0]), W=np.asarray(h, float) + np.array([0, 0.8, 0.0]))

    class _R:
        w, item_s, race = 1.0, 1.0, "human"

        def W(self, p):
            return np.asarray(p, float)

    node, _ = place_item(_R(), a, kind, {})
    if node is None:
        return None
    # sub-micron jitter keeps the meshed item's grid-aligned faces from coinciding with CSG faces
    return S.mesh(_fdm(node), QL.voxel()).translate((0.00037, 0.00053, 0.00029))


# ------------------------------------------------------------------ assembly
def humanoid_sdf(race="human", **cfg):
    w, hz, hs, htype, ear_kind, tail = RACES[race]
    cfg = dict(cfg)
    cfg["_ears"] = ear_kind
    if race == "dwarf" and "beard" not in cfg:
        cfg["beard"] = "braided"
    if race == "half-orc" and "tusks" not in cfg:
        cfg["tusks"] = True
    htype = cfg.get("head_type", htype)
    rig = Rig(race, cfg)
    rig.race = race
    g = rig.w
    outfit = cfg.get("outfit", "tunic")
    core = torso_core(rig, cfg)
    bulk = cfg.get("arm_bulk", 1.0)
    arms = [arm_core(rig, rig.arm[s], bulk) for s in (-1, 1)]
    legs_hidden = outfit in ("robe", "dress")
    boots = cfg.get("boots", True)
    legs = []
    for s in (-1, 1):
        if not legs_hidden:
            legs.append(leg_core(rig, s))
        legs.append(foot(rig, s, boots=boots, claws=cfg.get("toe_claws", False)))
    body = S.union(core, *arms, *legs, k=0.55 * g)
    skin_tex = None
    if race in FURRY:
        skin_tex = T.add(T.fur((0, 0, -1), 0.22 * cfg.get("fur_amp", 1.0), 0.5), T.spots(1.3, 0.1, 17, 0.6))
    elif race in SCALY:
        skin_tex = T.scales((0, 0, 0), (0, 0, 1), 3.0, size=0.9, amp=0.15)
    elif race == "zombie":
        skin_tex = lambda P: 0.18 * S.fbm(P * 0.9, 3, 13) - 0.06
    if skin_tex is not None:
        body = S.displace(body, skin_tex, 0.3)
    parts = [body]
    parts += outfit_parts(rig, cfg, core, arms)
    # sleeves, bracers, gauntlets, greaves
    for s in (-1, 1):
        a = rig.arm[s]
        if outfit == "armor":
            sl = S.round_cone(a["S"], a["E"] + (a["S"] - a["E"]) * 0.05, 1.5 * g * bulk, 1.12 * g * bulk)
            parts.append(S.displace(sl, T.quilt(a["S"], a["E"] - a["S"], 1.2, 0.9, 0.15) if not cfg.get("mail_sleeves")
                                    else T.mail(a["S"], a["E"] - a["S"], 1.2, 0.9, 0.13, fdm=QL.Q["fdm"]), 0.16))
            gw = a["W"] - a["f"] * 0.15
            gaunt = S.round_cone(gw - a["f"] * 1.6 * g, gw, 1.08 * g * bulk, 1.22 * g * bulk)
            parts.append(S.union(gaunt, S.torus(gw, 1.15 * g * bulk, 0.2, axis=a["f"]), k=0.08))
        elif outfit in ("tunic", "gi", "dress", "leather", "rags"):
            el = a["E"] + (a["W"] - a["E"]) * (0.1 if outfit != "leather" else 0.0)
            sl = S.round_cone(a["S"], el, 1.5 * g * bulk, 1.15 * g * bulk)
            parts.append(sl)
            parts.append(S.torus(el, 1.12 * g * bulk, 0.26, axis=a["f"]))
            if outfit == "leather":
                br = S.round_cone(a["W"] - a["f"] * 1.9 * g, a["W"] - a["f"] * 0.25, 0.98 * g * bulk, 0.86 * g * bulk)
                parts.append(S.displace(br, lambda P: 0.06 * (np.abs(np.sin(P[:, 2] * 5)) < 0.2), 0.06))
        elif outfit == "robe" and cfg.get("wide_sleeves", True):
            sl = S.round_cone(a["S"], a["E"], 1.5 * g, 1.25 * g)
            bell = S.subtract(S.round_cone(a["E"] - (a["E"] - a["S"]) * 0.1, a["W"] - a["f"] * 0.5, 1.25 * g, 1.65 * g),
                              S.round_cone(a["W"] - a["f"] * 1.4, a["W"] + a["f"] * 0.2, 0.6 * g, 0.95 * g))  # >= 0.7 mm wall
            parts += [sl, S.displace(bell, T.cloth_folds(a["E"], -a["f"], 1.4, n=6, amp=0.15, top=0, length=4), 0.15)]
    if outfit == "armor" and not legs_hidden:
        for s in (-1, 1):
            k, an = rig.W(rig.knee[s]), rig.W(rig.ankle[s])
            gr = S.intersect(S.round_cone(k + (an - k) * 0.08, an + (k - an) * 0.22, 1.32 * g, 1.1 * g),
                             S.plane(k + np.array([0, 0.25, 0]), (0, 1, 0)))
            ridge = S.round_cone(k + (an - k) * 0.12 + np.array([0, -1.25 * g, 0]),
                                 an + (k - an) * 0.3 + np.array([0, -1.05 * g, 0]), 0.24, 0.2)
            cop = S.intersect(S.sphere(k + np.array([0, -0.45, 0.1]), 1.0 * g), S.plane(k, (0, 1, 0)))
            parts += [gr, ridge, cop, PR.rivet(k + np.array([0, -1.4 * g, 0.1]), 0.15)]
    if cfg.get("cloak"):
        parts += cloak(rig, cfg)
    if race in FURRY and cfg.get("neck_ruff", True):
        nb, nt = rig.W(rig.neck_base), rig.W(rig.neck_top)
        tufts = []
        for i in range(14):
            a = i * 2 * math.pi / 14
            d = np.array([math.sin(a), -math.cos(a), 0])
            b = (nb + nt) / 2 + d * 1.05 * g
            tip = b + d * 0.9 * g + np.array([0, 0, -0.9 - 0.3 * cfg.get("updraft", 0.0) * -3])
            tufts.append(S.tube([b, (b + tip) / 2 + d * 0.2, tip], [0.62 * g, 0.42 * g, 0.12], n=3))
        parts.append(S.displace(S.union(*tufts, k=0.3), T.fur((0, 0, -1), 0.18, 0.4, seed=8), 0.2))
    tk = cfg.get("tail", tail)
    if tk:
        parts += tail_part(rig, cfg, tk)
    # hands and items
    for s, kkey in ((-1, "rhand"), (1, "lhand")):
        a = rig.arm[s]
        kind = cfg.get(kkey)
        if kind:
            it, hand = place_item(rig, a, kind, cfg)
            if it is not None:
                parts.append(it)
        else:
            open_kinds = {"zombie": "open", "down": "open", "hip": "fist"}
            pose = cfg.get("rpose" if s < 0 else "lpose", "down")
            hk = open_kinds.get(pose, "fist") if isinstance(pose, str) else "fist"
            hand = S.transform(hand_local(hk, sc=g, claws=race in FURRY), hand_frame(a), a["H"])
        parts.append(hand)
    # head
    hd = head_assembly_sdf(cfg, htype)
    R = S.rot_xyz(cfg.get("head_tilt", 0.0), 0.0, cfg.get("head_turn", 0.0))
    top = rig.W(rig.neck_top)
    pos = top + np.array([0, -cfg.get("head_fwd", 0.0), 1.7 * rig.hs])
    parts.append(S.transform(S.scale(hd, rig.hs), R, pos))
    m = S.union(*parts, k=0.04)
    if cfg.get("hunch"):
        hk = cfg["hunch"]
        z0 = 12.0 * rig.h
        m = S.warp(m, lambda P: P + np.stack([0 * P[:, 0], hk * np.maximum(0.0, P[:, 2] - z0) ** 2 / 120.0,
                                              0 * P[:, 0]], 1), hk * 4.0)
    return m


def humanoid(race="human", **cfg):
    return S.mesh(_fdm(humanoid_sdf(race, **cfg)), QL.voxel())
