"""Royal Capital (#209): Playhouse (`capital_playhouse`, #222).

An open-air theatre on a ten-sided plan, 3x3 squares (76.2 x 76.2 mm), two prints:

    theatre - square flagstone plate carrying the decagonal galleried house: a dressed-ashlar outer
              wall (36.6 mm circumradius, 40 mm to the wall top) with an arched entrance (10 x 30 mm) on
              the street face under a carved crest, framed playbills on the faces either side and small arched
              windows lighting the upper gallery. Inside the wall, two tiers of galleries round
              an open yard for the groundlings: ten timber posts on the inner ring carry a ring
              beam; the upper gallery floor is carried on a 45-degree raked soffit (no supports),
              has two stepped bench rows and a turned-baluster balustrade between the posts. The
              entrance passes under the upper gallery. Opposite, the stage thrusts into the yard:
              a panelled platform with a trapdoor and side steps, four columns carrying the
              canopy (the "heavens", a 45-degree gable roof with a sun disc in its pediment), and
              behind it the tiring-house screen with two arched doors and a curtained centre
              opening. A throne and a property table under the heavens; two barrels, an orange-
              seller's handcart and two benches in the yard.
    roof    - the removable gallery roof ring: a ten-sided ring of slate roof pitched outward and
              into the yard over 45-degree undersides, coursed in slate rows with hip rolls at every
              angle and a ridge roll, a locating lip that
              drops inside the outer wall, and over the stage a small gabled hut with a flagpole
              and a swallow-tailed flag.

Frame: front = -Y, z up; everything inside 76.2 x 76.2 mm. The plan is a regular decagon with
vertices at 0, 36, ... degrees, so the street (-Y) and stage (+Y) faces are flat. Radii below are
circumradii (to the vertices); a face's apothem is r * cos(18 degrees).
"""
import math

import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village.capital_houses import plate
from village.capital_kit import ZG
from village.capital_trim import crest
from village.vkit import CLEAR, T, D, U, box, cyl, cyl_y, opening_cut, opening_dress, prism, rod
from village.vkit_arch import column

G = 25.4
HX = HY = 1.5 * G
N = 10
C18 = math.cos(math.radians(18.0))
R_OUT = 36.6                          # outer wall
R_WI = R_OUT - T / C18                # inner face of the outer wall
R_IN = 26.0                           # gallery post ring
L_IN = 2 * R_IN * math.sin(math.radians(18.0))
HG = ZG + 40.0                        # wall top / ring beam top
Z2 = ZG + 22.0                        # upper gallery floor
ZS = ZG + 5.0                         # stage top
FACE_DEG = [18.0 + 36.0 * k for k in range(N)]
FRONT, BACK = 270.0, 90.0


def ring(profile):
    """Revolve an (r, z) profile into a decagonal ring (vertices at 0, 36, ... degrees)."""
    return Manifold.revolve(CrossSection([profile]), N)


def on_face(m, theta, ap):
    """Face-local part (x along the face, y = 0 on the surface, proud toward -y) -> the decagon
    face whose outward normal is at angle theta, with its surface at apothem ap."""
    t = math.radians(theta)
    return m.rotate((0, 0, theta + 90.0)).translate((ap * math.cos(t), ap * math.sin(t), 0))


def win(kind, u, z0, w, h, **kw):
    o = {"kind": kind, "u": u, "z0": z0, "w": w, "h": h}
    o.update(kw)
    return o


def face_ops(theta):
    if abs(theta - FRONT) < 1:
        return [win("arch_door", 0.0, ZG, 10.0, 30.0, leaf="both")]
    if abs(theta - BACK) < 1:
        return []
    return [win("arch", 0.0, Z2 + 4.0, 4.0, 8.0)]


# ------------------------------------------------------------------ outer wall
def outer_wall(rng):
    """Detail pass #605: the faces are a scored-stucco skin (V-scored courses 3.4 mm high, joints
    staggered every 6.6 mm, cut 0.35 mm deep; FDM 0.6 mm wide, 0.4 mm deep) fitted to the whole face
    round the openings, and the angle pilasters are the dressed stone: long and short blocks 0.4 mm
    proud of the pilaster in alternate courses (resin; in FDM the overhanging block ends measured thin). The previous ashlar dropped every whole stone that
    touched an opening's clear zone, which left several faces plain."""
    wall = ring([(R_WI, ZG - 0.4), (R_OUT, ZG - 0.4), (R_OUT, HG), (R_WI, HG)])
    ap = R_OUT * C18
    L = 2 * R_OUT * math.sin(math.radians(18.0))
    gw, gd = fdm_pick((0.3, 0.35), (0.6, 0.4))
    course, blk = 3.4, 6.6
    cuts, dress, scores = [], [], []
    for i, th in enumerate(FACE_DEG):
        ops = face_ops(th)
        g = []
        z0s = np.arange(ZG + 2.1 + course, HG - 2.2, course)
        for z in z0s:
            g.append(box(-L / 2, L / 2, -1.0, gd, z - gw / 2, z + gw / 2))
        zc_ = [ZG + 2.1] + list(z0s) + [HG - 2.2]
        for k in range(len(zc_) - 1):
            off = (blk / 2) * (k % 2) + (i % 2) * 1.7
            for u in np.arange(-L / 2 + off, L / 2, blk):
                if abs(u) < L / 2 - 3.0:                    # no joint within 1 mm of a pilaster
                    g.append(box(u - gw / 2, u + gw / 2, -1.0, gd, zc_[k], zc_[k + 1]))
        # keep the scoring 1.2 mm clear of each opening's dressing, so no sliver lands are left
        clr = [box(o["u"] - o["w"] / 2 - 2.4, o["u"] + o["w"] / 2 + 2.4, -2, 2, o["z0"] - 2.4, o["z0"] + o["h"] + 2.4) for o in ops]
        if abs(th - FRONT) < 1:
            clr.append(box(-5.6, 5.6, -2, 2, ZG + 30.0, HG))          # the crest
        if min(abs(th - FRONT + 36), abs(th - FRONT - 36)) < 1:
            clr.append(box(-4.2, 4.2, -2, 2, ZG + 5.4, ZG + 20.6))    # the playbills
        scores.append(on_face(D(U(g), clr), th, ap))
        for o in ops:
            cuts.append(on_face(opening_cut(o), th, ap))
            dress.append(on_face(opening_dress(o, "stone"), th, ap))
    # coping band at the wall top: a string course proud by 0.8 over a 45-degree chamfer
    cop = ring([(R_WI, HG - 2.2), (R_OUT - 0.1, HG - 2.2), (R_OUT + 0.8, HG - 1.3), (R_OUT + 0.8, HG - 0.4),
                (R_WI, HG - 0.4)])
    base = ring([(R_WI, ZG - 0.4), (R_OUT + 0.6, ZG - 0.4), (R_OUT + 0.6, ZG + 1.4), (R_OUT - 0.1, ZG + 2.1),
                 (R_WI, ZG + 2.1)])
    # angle pilasters with block quoins in alternate long and short courses
    pil = []
    bp = fdm_pick(0.4, 0.5)
    for k in range(N):
        pk = [box(R_OUT - 1.5, R_OUT + 0.5, -2.0, 2.0, ZG - 0.4, HG - 2.1)]
        for j, z in enumerate([] if config.FDM else np.arange(ZG + 2.1, HG - 2.6, course)):   # FDM: plain pilasters
            hwid = 2.0 + (0.9 if j % 2 else 0.3)
            pk.append(box(R_OUT - 1.5, R_OUT + 0.5 + bp, -hwid, hwid, z + gw / 2, z + course - gw / 2))   # rooted in the wall
        pil.append(U(pk).rotate((0, 0, 36.0 * k)))
    shell = D(U([D(wall, scores), base] + pil), cuts)
    return U([shell, cop] + dress)


def playbill(u, zc):
    """Face-local framed playbill: a board in a moulded frame with three raised text lines and a
    mask roundel."""
    t = fdm_pick(0.6, 1.0)
    fw = fdm_pick(0.8, 1.1)
    frame = box(u - 3.0, u + 3.0, -1.0, 0.3, zc - 6.0, zc + 6.0) - box(u - 3.0 + fw, u + 3.0 - fw, -2, -0.4, zc - 6.0 + fw, zc + 6.0 - fw)
    lines = [box(u - 1.6, u + 1.6, -0.7, -0.3, z, z + t * 0.8) for z in (zc - 4.2, zc - 2.6, zc - 1.0)]
    mask = cyl_y(u, zc + 2.6, 1.5, -1.0, -0.3, config.seg(24))
    eyes = [cyl_y(u + s * 0.6, zc + 2.9, 0.3, -1.2, -0.8, config.seg(12)) for s in (-1, 1)]
    return U([D(frame + mask, eyes)] + lines)


# ------------------------------------------------------------------ galleries
def galleries():
    """Posts on the inner ring, a ring beam, the upper gallery floor on a 45-degree soffit with two
    bench rows, and a balustrade between the posts."""
    parts = []
    pw = fdm_pick(1.6, 1.8)
    for k in range(N):
        a = math.radians(36.0 * k)
        x, y = R_IN * math.cos(a), R_IN * math.sin(a)
        parts.append(box(-pw / 2, pw / 2, -pw / 2, pw / 2, ZG - 0.4, HG).rotate((0, 0, 36.0 * k)).translate((x, y, 0)))
    parts.append(ring([(R_IN - 0.9, HG - 2.0), (R_IN + 1.2, HG - 2.0), (R_IN + 1.2, HG), (R_IN - 0.9, HG)]))
    # upper gallery floor: raked soffit from the wall to the front edge
    parts.append(ring([(R_WI + 0.1, ZG + 12.0), (R_IN + 1.0, Z2 - 1.6), (R_IN - 0.6, Z2 - 1.6), (R_IN - 0.6, Z2),
                       (R_WI + 0.1, Z2)]))
    parts.append(ring([(R_IN + 3.2, Z2 - 0.01), (R_WI + 0.1, Z2 - 0.01), (R_WI + 0.1, Z2 + 2.4),
                       (R_IN + 5.8, Z2 + 2.4), (R_IN + 5.8, Z2 + 1.2), (R_IN + 3.2, Z2 + 1.2)]))
    # #605: a carved frieze under the ring beam on the yard side (a band with lozenges between
    # rosettes), and a standing rail with intermediate posts at the yard edge of the ground tier
    api = (R_IN - 0.9) * C18
    Li = 2 * (R_IN - 0.9) * math.sin(math.radians(18.0))
    fp = fdm_pick(0.5, 0.7)
    for th in FACE_DEG:
        fr = [box(-Li / 2 + 1.0, Li / 2 - 1.0, -fp, 0.3, HG - 4.6, HG - 1.99)]
        for k, u in enumerate(np.arange(-Li / 2 + 2.6, Li / 2 - 2.0, 2.6)):
            zc_ = HG - 3.3
            if k % 2 and not config.FDM:                    # FDM: rosettes only
                fr.append(prism([(u - 0.9, zc_), (u, zc_ + 0.9), (u + 0.9, zc_), (u, zc_ - 0.9)], -0.3, fp + fdm_pick(0.35, 0.45),
                                A=[[1, 0, 0], [0, 0, -1], [0, 1, 0]]))
            elif k % 2 == 0:
                fr.append(cyl_y(u, zc_, fdm_pick(0.6, 0.85), -fp - fdm_pick(0.35, 0.45), 0.0, config.seg(16)))
        parts.append(on_face(U(fr), th + 180.0, -api))
    rt = fdm_pick(0.8, 1.0)
    for th in FACE_DEG:
        if abs(th - FRONT) < 1 or abs(th - BACK) < 1:
            continue
        rl = [box(-L_IN / 2, L_IN / 2, -rt / 2, rt / 2, ZG + 5.4, ZG + 5.4 + rt), box(-L_IN / 2, L_IN / 2, -rt / 2, rt / 2, ZG + 2.6, ZG + 2.6 + rt)]
        for u in (-L_IN / 6, L_IN / 6):
            rl.append(box(u - 0.6, u + 0.6, -0.6, 0.6, ZG - 0.4, ZG + 6.4))
        parts.append(on_face(U(rl), th, R_IN * C18))
    # balustrade between the posts, on every face but the street face
    ap = (R_IN - 0.2) * C18
    L = 2 * (R_IN - 0.2) * math.sin(math.radians(18.0))
    br = fdm_pick(0.45, 0.55)
    rail = fdm_pick(0.9, 1.1)
    for th in FACE_DEG:
        if abs(th - FRONT) < 1:
            continue
        seg = [box(-L / 2, L / 2, -0.6, 0.6, Z2 + 5.0 - rail, Z2 + 5.0),
               box(-L / 2, L / 2, -0.6, 0.6, Z2 - 0.01, Z2 + fdm_pick(0.8, 1.1))]
        for x in np.linspace(-L / 2 + 1.6, L / 2 - 1.6, 8):
            seg.append(cyl(x, 0.0, Z2 + 0.79, br, 5.0 - rail - 0.78, config.seg(12)))
            seg.append(Manifold.sphere(br + 0.25, config.seg(12)).translate((x, 0.0, Z2 + 2.4)))
        parts.append(on_face(U(seg), th, ap))
    return U(parts)


def entrance_passage():
    """Cut through the upper gallery over the entrance, so the door opens into the yard."""
    return box(-5.0, 5.0, -(R_WI * C18 + 0.3), -(R_IN - 2.0) * C18, ZG + 0.01, ZG + 31.0)


# ------------------------------------------------------------------ stage
SY0, SY1 = 4.0, R_WI * C18 + 0.01


def stage(rng):
    parts = []
    hw = 13.0
    plat = box(-hw, hw, SY0, SY1, ZG - 0.4, ZS)
    pg = [box(x - 0.2, x + 0.2, SY0 - 0.4, SY0 + 0.3, ZG + 0.8, ZS - 0.8) for x in np.arange(-hw + 3.2, hw - 1.0, 3.2)]
    trap = box(-2.5, 2.5, 11.0, 15.0, ZS - 0.3, ZS + 1) - box(-2.1, 2.1, 11.4, 14.6, ZS - 1, ZS + 2)
    plat = D(plat, pg + [trap])
    parts.append(plat)
    rim = fdm_pick(0.6, 1.0)                                         # nosing round the stage edge
    parts.append(box(-hw - 0.4, hw + 0.4, SY0 - 0.4, SY1, ZS - 0.01, ZS + rim) - box(-hw - 0.4 + rim, hw + 0.4 - rim, SY0 - 0.4 + rim, SY1 + 1, ZS - 1, ZS + 2))
    # side steps
    for s in (-1, 1):
        x0 = s * hw
        xa, xb = sorted((x0, x0 + s * 3.6))
        parts.append(box(xa, xb, SY0 + 1.0, SY0 + 5.0, ZG - 0.4, ZG + 1.7))
        xa, xb = sorted((x0, x0 + s * 1.8))
        parts.append(box(xa, xb, SY0 + 1.0, SY0 + 5.0, ZG - 0.4, ZG + 3.4))
    # four columns and the heavens
    zc = ZG + 28.0
    cx = 8.0
    ys = (SY0 + 2.0, 22.4)
    for x in (-cx, cx):
        for y in ys:
            parts.append(column(x, y, ZS - 0.01, zc + 0.01, 1.1, cap_out=0.5))
    hw_c = 9.4
    y0, y1 = SY0 + 0.4, 23.6
    XZ = [[1, 0, 0], [0, 0, -1], [0, 1, 0]]
    under = [(-hw_c - 0.5, zc - 0.5), (hw_c + 0.5, zc - 0.5), (0.0, zc + hw_c)]
    top = [(-hw_c - 0.8, zc - 0.01), (hw_c + 0.8, zc - 0.01), (hw_c + 0.8, zc + 1.2), (0.0, zc + hw_c + 2.0), (-hw_c - 0.8, zc + 1.2)]
    canopy = prism(top, -y1, -y0, A=XZ) - prism(under, -y1 + 1.2, -y0 - 1.2, A=XZ)
    bh = fdm_pick(0.8, 1.3)
    beams = [box(-hw_c - 0.4, hw_c + 0.4, y - 1.0, y + 1.0, zc - bh, zc + 0.01) for y in ys]
    beams += [box(s * cx - 1.0, s * cx + 1.0, ys[0], ys[1], zc - bh, zc + 0.01) for s in (-1, 1)]
    sun = cyl_y(0.0, zc + 3.6, 2.0, y0 - 0.5, y0 + 1.21, config.seg(32))
    rays = [box(-0.4, 0.4, 0, 1, -2.8, 2.8).rotate((0, 45 * k, 0)).translate((0, y0 - 0.4, zc + 3.6)) for k in range(4)]
    # #605: painted-star reliefs on the canopy's 45-degree undersides, a ball cresting along its ridge
    # and triglyph grooves in the front beam
    st = fdm_pick(0.5, 1.0)
    star_r = fdm_pick(1.0, 1.2)
    star = [(star_r * (1 if k % 2 == 0 else 0.45) * math.cos(math.pi / 2 + k * math.pi / 5),
             star_r * (1 if k % 2 == 0 else 0.45) * math.sin(math.pi / 2 + k * math.pi / 5)) for k in range(10)]
    stars = []
    for sx in (-1, 1):
        for xs_, ys_ in ((3.0, 9.0), (5.6, 13.6), (3.4, 18.0), (6.0, 20.6), (2.6, 14.2) if not config.FDM else (6.2, 9.4)):
            prof = CrossSection.circle(1.1, 20) if config.FDM else CrossSection([star])   # FDM: roundels (star points read thin)
            sm = Manifold.extrude(prof, st + 0.1).translate((0, 0, -st))
            sm = sm.rotate((0, 45.0 * sx, 0)).translate((sx * xs_, ys_, zc + hw_c - xs_ - 0.05))
            stars.append(sm)
    crest_ = [Manifold.sphere(fdm_pick(0.6, 0.75), config.seg(16)).translate((0.0, y, zc + hw_c + 2.3)) for y in np.arange(y0 + 1.6, y1 - 1.0, 2.0)]
    cutg = [] if config.FDM else [box(x - 0.15, x + 0.15, ys[0] - 1.2, ys[0] - 0.8, zc - bh + 0.1, zc - 0.1) for x in np.arange(-hw_c + 1.0, hw_c, 1.4)]
    beams[0] = D(beams[0], cutg)
    parts += [canopy, sun] + beams + rays + stars + crest_
    # tiring-house screen on the post line, from the stage to the gallery soffit
    yf = R_IN * C18 - 0.6
    zt = Z2 - 1.6
    scr = box(-12.0, 12.0, yf, yf + 1.6, ZS - 0.01, zt + 0.01)
    ops = [win("arch", -7.0, ZS, 4.6, 11.0), win("arch", 7.0, ZS, 4.6, 11.0), win("door", 0.0, ZS, 6.0, 9.0)]
    cuts = [opening_cut(o, 1.6).translate((0, yf, 0)) for o in ops]
    scr = D(scr, cuts)
    # curtain in the centre opening: folds hanging from a rod
    folds = [box(x, x + fdm_pick(1.0, 1.3), yf - (0.2 if k % 2 else -0.2), yf + 1.6, ZS - 0.01, ZS + 9.0)
             for k, x in enumerate(np.arange(-3.0, 3.0, 1.0))]
    pil = [box(x - 1.0, x + 1.0, yf - 0.8, yf + 1.6, ZS - 0.01, zt) for x in (-12.0, 12.0)]
    # #605: engaged columns flank the centre opening, and a musicians' balcony over it on a 45-degree
    # cove with a turned-baluster front
    cols = [column(x, yf - 0.2, ZS - 0.01, ZS + 10.6, 0.9, cap_out=0.4) for x in (-3.8, 3.8)]
    zb_ = ZS + 10.6
    bal = [box(-4.8, 4.8, yf - 2.6, yf + 0.5, zb_, zb_ + 1.0),
           Manifold.batch_hull([box(-4.8, 4.8, yf - 2.6, yf + 0.5, zb_ - 0.01, zb_), box(-4.8, 4.8, yf - 0.01, yf + 0.5, zb_ - 3.1, zb_ - 3.09)])]
    rr_ = fdm_pick(0.8, 1.0)
    bal += [box(-4.8, 4.8, yf - 2.6, yf - 2.6 + rr_, zb_ + 3.6, zb_ + 3.6 + rr_)]
    for x in np.linspace(-4.2, 4.2, 7):
        bal.append(cyl(x, yf - 2.6 + rr_ / 2, zb_ + 0.99, fdm_pick(0.4, 0.5), 2.65, config.seg(12)))
    for x in (-4.8 + rr_ / 2, 4.8 - rr_ / 2):
        bal.append(box(x - rr_ / 2, x + rr_ / 2, yf - 2.6, yf + 0.01, zb_ + 0.99, zb_ + 3.6 + rr_))
    parts += [scr] + folds + pil + cols + bal
    return U(parts)


def bench(x, y, yaw):
    """#605: groundling bench: a plank seat on two trestle legs."""
    lw = fdm_pick(0.5, 0.65)
    b = U([box(-4.0, 4.0, -0.9, 0.9, ZG + 2.4, ZG + 2.4 + fdm_pick(1.0, 1.3))] + [box(u - lw, u + lw, -0.8, 0.8, ZG - 0.4, ZG + 2.41) for u in (-3.0, 3.0)])
    return b.rotate((0, 0, yaw)).translate((x, y, 0))


# ------------------------------------------------------------------ stage properties and yard fittings
def _throne(x, y, z):
    """Stage throne facing the yard (-y): a stepped dais, a seat block, arms, a tall back with a
    pointed crest and two ball finials."""
    parts = [box(x - 3.0, x + 3.0, y - 2.6, y + 2.6, z - 0.4, z + 0.8)]                       # dais
    parts.append(box(x - 2.0, x + 2.0, y - 1.6, y + 1.8, z + 0.79, z + 4.0))                  # seat
    bt = fdm_pick(1.0, 1.2)
    parts.append(box(x - 2.0, x + 2.0, y + 1.8 - bt, y + 1.8, z + 3.99, z + 10.0))           # back
    parts.append(Manifold.batch_hull([box(x - 1.2, x + 1.2, y + 1.8 - bt, y + 1.8, z + 9.99, z + 10.0),
                                      box(x - 0.2, x + 0.2, y + 1.8 - bt, y + 1.8, z + 11.6, z + 11.61)]))  # crest
    parts += [box(xa, xa + bt, y - 1.6, y + 1.8, z + 3.99, z + 6.0) for xa in (x - 2.0, x + 2.0 - bt)]   # arms
    parts += [Manifold.sphere(0.7, config.seg(16)).translate((xa, y + 1.8 - bt / 2, z + 10.4)) for xa in (x - 1.8, x + 1.8)]
    return U(parts)


def _prop_table(x, y, z):
    """Property table: a top on four legs carrying a crown, a goblet and a property chest."""
    lg = fdm_pick(0.9, 1.1)
    w, d, h = 5.0, 3.0, 5.0
    parts = [box(x - w / 2, x + w / 2, y - d / 2, y + d / 2, z + h - 1.0, z + h)]
    parts += [box(x + sx * (w / 2 - 0.7) - lg / 2, x + sx * (w / 2 - 0.7) + lg / 2, y + sy * (d / 2 - 0.7) - lg / 2,
                  y + sy * (d / 2 - 0.7) + lg / 2, z - 0.4, z + h - 0.99) for sx in (-1, 1) for sy in (-1, 1)]
    zt = z + h
    cw = fdm_pick(0.5, 0.9)
    crown = cyl(x - 1.2, y, zt - 0.05, 1.1, 1.0, config.seg(24)) - cyl(x - 1.2, y, zt + 0.3, 1.1 - cw, 1.0, config.seg(24))
    if not config.FDM:                                                    # five points round the band
        crown = crown + U([Manifold.batch_hull([box(-0.3, 0.3, -0.25, 0.25, 0, 0.01), box(-0.05, 0.05, -0.25, 0.25, 0.8, 0.81)])
                           .translate((1.1 - 0.25, 0, zt + 0.94)).rotate((0, 0, 72 * k)).translate((x - 1.2, y, 0)) for k in range(5)])
    goblet = U([cyl(x + 1.4, y - 0.5, zt - 0.05, 0.6, 0.4, config.seg(16)), cyl(x + 1.4, y - 0.5, zt, fdm_pick(0.25, 0.45), 1.0, config.seg(12)),
                cyl(x + 1.4, y - 0.5, zt + 0.95, 0.4, 0.9, config.seg(16), r2=0.65)])
    return U(parts + [crown, goblet])


def _handcart(x, y, z):
    """Orange-seller's handcart in the yard: a plank bed with low sides on two spoked wheels, two
    shafts resting on the ground, heaped with oranges."""
    L, Wd = 7.0, 4.4
    zb = z + 2.6
    wt = fdm_pick(0.7, 1.0)
    bed = box(x - L / 2, x + L / 2, y - Wd / 2, y + Wd / 2, zb, zb + 1.8) - box(x - L / 2 + wt, x + L / 2 - wt, y - Wd / 2 + wt, y + Wd / 2 - wt, zb + 0.8, zb + 3)
    r, ww = 2.6, fdm_pick(0.7, 1.0)
    wheels = []
    for s in (-1, 1):
        ya = y + s * (Wd / 2 + 0.1)
        rim = cyl_y(x + 0.8, z + r - 0.4, r, ya - ww / 2 * (1 - s), ya + ww / 2 * (1 + s), config.seg(32))
        hub = cyl_y(x + 0.8, z + r - 0.4, 0.8, ya - ww * (1 - s) / 2 - 0.3, ya + ww * (1 + s) / 2 + 0.3, config.seg(16))
        if not config.FDM:  # spokes: cut the wheel disc into a rim and six spokes
            disc_cut = cyl_y(x + 0.8, z + r - 0.4, r - 0.7, ya - 2, ya + 2, config.seg(32))
            spokes = U([box(-0.25, 0.25, -2, 2, -r, r).rotate((0, 30 * k, 0)).translate((x + 0.8, ya, z + r - 0.4)) for k in range(6)])
            rim = rim - (disc_cut - spokes)
        wheels += [rim, hub]
    axle = cyl_y(x + 0.8, z + r - 0.4, fdm_pick(0.45, 0.6), y - Wd / 2 - 0.2, y + Wd / 2 + 0.2, config.seg(12))
    rs = config.r_haft(0.5)
    shafts = [rod((x - L / 2 + 0.6, y + sy, zb + 0.4), (x - L / 2 - 4.6, y + sy * 1.2, z + 0.1), rs) for sy in (-1.6, 1.6)]
    legs = [box(x - L / 2 + 0.4, x - L / 2 + 1.4, y + sy - 0.5, y + sy + 0.5, z - 0.4, zb + 0.01) for sy in (-1.6, 1.6)]
    oranges = [Manifold.sphere(0.75, config.seg(16)).translate((x + dx, y + dy, zb + 1.2 + dz))
               for dx, dy, dz in ((-2.0, -0.8, 0), (-0.6, -0.9, 0), (0.8, -0.8, 0), (2.0, -0.8, 0), (-2.0, 0.7, 0), (-0.6, 0.8, 0),
                                  (0.8, 0.7, 0), (2.0, 0.8, 0), (-1.3, 0.0, 0.9), (0.1, -0.1, 0.9), (1.4, 0.0, 0.9), (-0.6, 0.0, 1.7), (0.8, 0.0, 1.7))]
    return U([bed, axle] + wheels + shafts + legs + oranges)


def _yard_bench(x, y, z, L=8.0):
    """Plank bench for the groundlings, along x."""
    st = fdm_pick(0.9, 1.1)
    et = fdm_pick(0.9, 1.2)
    return U([box(x - L / 2, x + L / 2, y - 1.2, y + 1.2, z + 3.6 - st, z + 3.6)] +
             [box(xa, xa + et, y - 0.9, y + 0.9, z - 0.4, z + 3.6 - st + 0.01) for xa in (x - L / 2 + 0.6, x + L / 2 - 0.6 - et)])


def barrel(x, y):
    r, h = 2.2, 5.0
    body = cyl(x, y, ZG - 0.4, r, h + 0.4, config.seg(32))
    belly = cyl(x, y, ZG + 1.5, r + 0.3, 1.4, config.seg(32))
    hoops = [cyl(x, y, z, r + 0.2, fdm_pick(0.5, 0.8), config.seg(32)) for z in (ZG + 0.4, ZG + h - 1.2)]
    return U([body, belly] + hoops)


def theatre(rng):
    parts = [plate(HX, HY, rng, size=4.2), outer_wall(rng), galleries(), stage(rng),
             barrel(-12.0, -12.0), barrel(-8.4, -14.6),
             bench(-15.0, -3.0, -75.0), bench(16.0, -1.0, 75.0),                   # #605, moved clear of the handcart
             _throne(0.0, 18.4, ZS), _prop_table(-6.0, 16.0, ZS),                  # stage; throne clear of the balcony
             _handcart(11.0, -10.0, ZG), _yard_bench(0.0, -4.0, ZG), _yard_bench(-3.0, 0.4, ZG, L=6.0)]
    m = D(U(parts), [entrance_passage()])
    ap = R_OUT * C18
    extra = [on_face(playbill(0.0, ZG + 13.0), FRONT - 36, ap), on_face(playbill(0.0, ZG + 13.0), FRONT + 36, ap),
             on_face(crest(0.0, ZG + 35.0, s=0.42, p=0.6), FRONT, ap)]
    return U([m] + extra)


# ------------------------------------------------------------------ roof ring
def roof(rng):
    """Removable decagonal roof ring: 45-degree undersides between flat bearings on the wall top
    and the ring beam, slate courses on the top, a locating lip, and the hut with its flag."""
    r_o, r_i = R_OUT + 1.3, R_IN - 2.0
    r_wb = R_WI - 0.2                     # outer bearing (wall top) inner edge
    r_bb = R_IN + 1.2                     # inner bearing (ring beam) outer edge
    r_a = (r_wb + r_bb) / 2
    za = HG + (r_wb - r_bb) / 2           # underside apex
    th = 2.4                              # vertical thickness at the eaves
    zt_a = HG + th + (r_o - r_a)          # top apex (45 degrees from the outer eave)
    # top surface coursed in slate rows: a 0.35 mm step every 2.4 mm along each slope
    top = []
    row = 2.4 / math.sqrt(2)
    rr = np.arange(r_o, r_a, -row)
    for r in rr:                          # outer slope, eave -> apex
        z = HG + th + (r_o - r)
        top += [(r, z - 0.35), (r, z)] if r != r_o else [(r, z)]
    top.append((r_a, zt_a))
    rr = np.arange(r_a - row, r_i, -row)
    for r in rr:                          # inner slope, apex -> eave
        z = zt_a - (r_a - r)
        top += [(r, z + 0.35 * 0), (r, z - 0.35)]
    z_ie = zt_a - (r_a - r_i)
    top.append((r_i, z_ie))
    prof = [(r_i, HG), (r_bb, HG), (r_a, za), (r_wb, HG), (r_o, HG)] + top
    # profile must be counter-clockwise in (r, z): underside left->right, then the top right->left
    roof_ = ring(prof)
    # locating lip inside the outer wall
    lip = ring([(R_WI - CLEAR - 1.6, HG - 3.0), (R_WI - CLEAR, HG - 3.0), (R_WI - CLEAR, HG + 3.0),
                (R_WI - CLEAR - 1.6, HG + 3.0)])     # rises into the sloped underside
    # hut over the stage with a flagpole and a swallow-tailed flag
    hx0, hx1 = -4.0, 4.0
    hy0, hy1 = 25.0, 32.0
    zb = HG + 3.6
    zh = HG + 12.0
    hut = box(hx0, hx1, hy0, hy1, zb, zh)
    XZ = [[1, 0, 0], [0, 0, -1], [0, 1, 0]]
    hroof = prism([(hx0 - 0.8, zh - 0.01), (hx1 + 0.8, zh - 0.01), (0.0, zh + 4.8)], -hy1 - 0.8, -hy0 + 0.8, A=XZ)
    door = box(-1.4, 1.4, hy0 - 1, hy0 + 0.6, zb + 2.0, zb + 7.0)
    pole = cyl(0.0, (hy0 + hy1) / 2, zh, fdm_pick(0.5, 0.6), 16.0, config.seg(16))
    knob = Manifold.sphere(0.9, config.seg(16)).translate((0.0, (hy0 + hy1) / 2, zh + 16.2))
    ft = fdm_pick(0.7, 1.0)
    yc = (hy0 + hy1) / 2
    flag = prism([(0.4, zh + 15.4), (8.0, zh + 15.4), (6.0, zh + 13.2), (8.0, zh + 11.0), (0.4, zh + 11.0)],
                 -yc - ft / 2, -yc + ft / 2, A=XZ)
    # hip rolls along every vertex line and ridge rolls round the apex
    hr = fdm_pick(0.7, 0.8)
    rolls = []
    for k in range(N):
        a = math.radians(36.0 * k)
        P = lambda r, z: (r * math.cos(a), r * math.sin(a), z)
        rolls.append(rod(P(r_o - 0.4, HG + th - 0.1), P(r_a, zt_a), hr, config.seg(12)))
        rolls.append(rod(P(r_a, zt_a), P(r_i + 0.4, z_ie - 0.1), hr, config.seg(12)))
        rolls.append(Manifold.sphere(hr * 1.4, config.seg(16)).translate(P(r_a, zt_a)))
    ridge = ring([(r_a + 0.9 * math.cos(t), zt_a - 0.2 + 0.9 * math.sin(t)) for t in np.linspace(0, 2 * np.pi, 16, endpoint=False)])
    return U([roof_, lip, D(hut, [door]), hroof, pole, knob, flag, ridge] + rolls)


def playhouse(seed=222):
    rng = np.random.default_rng(seed)
    return {"theatre": theatre(rng), "roof": roof(rng)}


playhouse.open_view = (("roof",),)
playhouse.open_el = 60.0

CAPITAL_PLAYHOUSE = {
    "capital_playhouse": ("Playhouse", (3, 3), playhouse),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/capital_playhouse.py",
#  "items": [
#   {"id": "village:capital_playhouse", "name": "Playhouse", "kind": "building", "grid_w": 3, "grid_h": 3, "preview": "dnd-minis/previews/village/capital_playhouse.jpg", "function": "playhouse",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["capital"]}}
#  ]}
# ///
