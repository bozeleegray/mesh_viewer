"""Royal Capital (#209): Triumphal Arch (`capital_city_arch`, #226).

A monumental city arch, 3x1 squares, one print. The road runs along Y through the central arch
(front = -Y). Dressed limestone throughout:

    - a 27 mm wide, 39.5 mm tall central arch and two 9 x 21.5 mm side arches, each with a proud
      voussoir ring, keystone and impost blocks; transverse ribs under the central vault;
    - four engaged columns on each face (on pedestals, fluted shafts on resin, flared capitals
      with abaci) carrying an entablature: architrave, frieze with triglyph blocks and a cornice
      with a 45-degree bed mould;
    - relief panels (original designs) over the side arches on both faces: a trophy (round shield
      with a boss over two crossed spears and a crested helm) and a laurel wreath with ribbon ends
      round a five-point star; the royal crest (capital_kit.crest) on the central keystone;
    - an attic storey with a moulded tablet on each face carrying an incised inscription
      (front "PAX ET GLORIA", back "REX ET POPVLVS"), framed by pilaster blocks;
    - a flat, paved roof 74 x 22 mm (the attic stands out over the cornice) with low corner plinths, so figures (25 mm bases) can stand
      on it;
    - a flagstone plate with a cobbled road through the central arch.

Frame: x across the road, y along it; everything stays inside 76.2 x 25.4 mm.
"""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village.capital_trim import ashlar, crest, relief
from village.mtn_gatehouse import face_xf, flag_joints
from village.vkit import D, U, box, cyl, cyl_y, prism

G = 25.4
HX, HY = 1.5 * G, G / 2
ZG = 2.0
BX, BY = HX - 0.6, 8.4             # arch block half-sizes (body)
AP = 2.6                            # attic stands proud of the body faces, over the cornice
CW_, CS = 13.5, 26.0                # central arch half-width, springing
SX, SW, SS = 27.0, 4.5, 17.0        # side arch centre, half-width, springing
COLS = (-34.4, -18.0, 18.0, 34.4)   # engaged column centres
CR = 2.0                            # column radius
ZPED, ZCAP, ZENT = 9.0, 42.0, 44.6  # pedestal top, capital base, entablature base
ZFR, ZCOR, ZATT = 47.0, 49.6, 51.8  # frieze, cornice, attic base
ZTOP = 65.0                         # roof
VD = 3.0


# ------------------------------------------------------------------ lettering
_FONT = {
    "A": [[(0, 0), (1, 4), (2, 0)], [(0.5, 2), (1.5, 2)]],
    "E": [[(2, 0), (0, 0), (0, 4), (2, 4)], [(0, 2), (1.5, 2)]],
    "G": [[(2, 3.4), (2, 4), (0, 4), (0, 0), (2, 0), (2, 2), (1.1, 2)]],
    "I": [[(1, 0), (1, 4)]],
    "L": [[(0, 4), (0, 0), (2, 0)]],
    "O": [[(0, 0), (2, 0), (2, 4), (0, 4), (0, 0)]],
    "P": [[(0, 0), (0, 4), (2, 4), (2, 2), (0, 2)]],
    "R": [[(0, 0), (0, 4), (2, 4), (2, 2), (0, 2)], [(0.8, 2), (2, 0)]],
    "S": [[(2, 4), (0, 4), (0, 2), (2, 2), (2, 0), (0, 0)]],
    "T": [[(0, 4), (2, 4)], [(1, 4), (1, 0)]],
    "V": [[(0, 4), (1, 0), (2, 4)]],
    "X": [[(0, 0), (2, 4)], [(0, 4), (2, 0)]],
}


def inscription(text, uc, zc, h=4.4, depth=0.35):
    """Incised capitals (a simple stroke alphabet) centred at (uc, zc), face-local. Returns the
    cutter. Stroke width 0.55 mm resin, 0.75 mm FDM."""
    s = h / 4.0
    cw, gap_ = 2.0 * s, 0.9 * s
    sw = fdm_pick(0.55, 0.75)
    n = len(text)
    total = n * cw + (n - 1) * gap_
    x = uc - total / 2
    cuts = []
    for ch in text:
        for line in _FONT.get(ch, []):
            for (a, b), (c, d) in zip(line[:-1], line[1:]):
                p0 = (x + a * s, zc - h / 2 + b * s)
                p1 = (x + c * s, zc - h / 2 + d * s)
                cuts.append(Manifold.batch_hull([box(p[0] - sw / 2, p[0] + sw / 2, -1.0, depth, p[1] - sw / 2, p[1] + sw / 2)
                                                 for p in (p0, p1)]))
        x += cw + gap_
    return U(cuts)


# ------------------------------------------------------------------ reliefs (face-local)
def panel_frame(u, z0, z1, w):
    """Raised moulded frame round a recessed panel field. Returns (frame, field_cut)."""
    fw = fdm_pick(1.0, 1.2)
    outer = box(u - w / 2, u + w / 2, -0.7, 0.3, z0, z1)
    inner = box(u - w / 2 + fw, u + w / 2 - fw, -2, 0.31, z0 + fw, z1 - fw)
    field = box(u - w / 2 + fw, u + w / 2 - fw, -1, 0.35, z0 + fw, z1 - fw)      # 0.35 recess into the wall
    return outer - inner, field


def trophy(u, zc):
    """Round shield with a boss over two crossed spears, a crested helm above it."""
    sr = fdm_pick(0.45, 0.55)
    parts = []
    for s in (-1, 1):
        a = (u - s * 3.0, zc - 5.2)
        b = (u + s * 3.0, zc + 5.2)
        L = math.hypot(b[0] - a[0], b[1] - a[1])
        ang = math.degrees(math.atan2(b[1] - a[1], b[0] - a[0]))
        shaft = box(0, L, -0.35 - sr, 0.3, -sr, sr).rotate((0, -ang, 0)).translate((a[0], 0, a[1]))
        dx, dz = (b[0] - a[0]) / L, (b[1] - a[1]) / L
        tip = relief([(b[0] - dz * 0.9, b[1] + dx * 0.9), (b[0] + dx * 2.2, b[1] + dz * 2.2),
                      (b[0] + dz * 0.9, b[1] - dx * 0.9)], 0.7)
        parts += [shaft, tip]
    shield = cyl_y(u, zc - 0.5, 3.3, -0.9, 0.3, 48)
    rim = cyl_y(u, zc - 0.5, 3.3, -1.25, -0.5, 48) - cyl_y(u, zc - 0.5, 3.3 - fdm_pick(0.6, 0.9), -2, 0, 48)
    boss = Manifold.sphere(1.1, 24).scale((1, 0.7, 1)).translate((u, -0.9, zc - 0.5))
    helm = U([cyl_y(u, zc + 4.6, 1.6, -0.9, 0.3, 32) ^ box(u - 2, u + 2, -2, 1, zc + 4.6, zc + 7),
              box(u - 1.6, u + 1.6, -0.9, 0.3, zc + 3.4, zc + 4.61)])
    crest_ = relief([(u - 0.5, zc + 6.1), (u + 0.5, zc + 6.1), (u + 2.0, zc + 7.4), (u - 0.6, zc + 7.0)], 1.1)
    return U(parts + [shield, rim, boss, helm, crest_])


def wreath(u, zc, r=3.6):
    """Laurel wreath of paired leaves round a five-point star, with two ribbon ends."""
    leaves = []
    n = 16
    for i in range(n):
        a = math.pi * 2 * i / n
        if abs(math.cos(a) + 1) < 0.15:      # opening at the bottom where the ribbon ties
            continue
        for side in (-1, 1):
            rr = r + side * 0.55
            x, z = u + rr * math.cos(a), zc + rr * math.sin(a)
            lf = Manifold.sphere(1.0, 16).scale(fdm_pick((0.55, 0.45, 1.0), (0.7, 0.6, 1.1))).rotate((0, math.degrees(-a) + side * 25, 0)).translate((x, -0.25, z))
            leaves.append(lf)
    ribbon = [relief([(u - 0.3, zc - r - 0.3), (u + 0.3, zc - r - 0.3), (u + s * 2.4, zc - r - 3.0),
                      (u + s * 1.4, zc - r - 3.2)] if s > 0 else
                     [(u - 0.3, zc - r - 0.3), (u + 0.3, zc - r - 0.3), (u + s * 1.4, zc - r - 3.2),
                      (u + s * 2.4, zc - r - 3.0)], 0.6) for s in (-1, 1)]
    knot = Manifold.sphere(0.8, 16).scale((1, 0.6, 1)).translate((u, -0.3, zc - r))
    pts = []
    for i in range(10):
        a = math.pi / 2 + i * math.pi / 5
        rr = 2.0 if i % 2 == 0 else 0.85
        pts.append((u + rr * math.cos(a), zc + rr * math.sin(a)))
    star = relief(pts, 0.8)
    return U(leaves + ribbon + [knot, star])


# ------------------------------------------------------------------ facade (face-local, y = 0 on the face)
def arch_void(u, hw, zs, y0, y1, grow=0.0):
    head = cyl_y(u, zs, hw + grow, y0, y1, config.seg(128)) ^ box(u - hw - grow - 1, u + hw + grow + 1, y0, y1, zs, 200)
    return head + box(u - hw - grow, u + hw + grow, y0, y1, -1, zs + 0.01)


def ring(u, hw, zs, vd, n):
    """Face-local voussoir ring with keystone and impost blocks; joints on resin."""
    seg = config.seg(128)
    r = (cyl_y(u, zs, hw + vd, -0.6, 0.3, seg) - cyl_y(u, zs, hw, -1, 1, seg)) ^ box(u - 40, u + 40, -1, 1, zs, 200)
    key = Manifold.batch_hull([box(u - 1.3, u + 1.3, -1.0, 0.3, zs + hw - 0.2, zs + hw + 0.01),
                               box(u - 2.0, u + 2.0, -1.0, 0.3, zs + hw + vd + 0.3, zs + hw + vd + 0.31)])
    imp = [box(u - hw - vd - 0.4, u - hw, -0.9, 0.3, zs - 1.8, zs), box(u + hw, u + hw + vd + 0.4, -0.9, 0.3, zs - 1.8, zs)]
    m = U([r, key] + imp)
    if not config.FDM:
        cuts = []
        for i in range(1, n):
            a = math.pi * i / n
            if abs(a - math.pi / 2) < 0.25:
                continue
            j = box(-0.17, 0.17, -2, 2, hw - 1, hw + vd + 1).rotate((0, math.degrees(math.pi / 2 - a), 0))
            cuts.append(j.translate((u, 0, zs)) ^ box(u - 40, u + 40, -2, 2, zs + 0.5, 200))
        m = D(m, cuts)
    return m


def column(u):
    """Engaged column: pedestal with base and cap mouldings, fluted half-shaft, capital, abacus."""
    parts = [box(u - CR - 1.2, u + CR + 1.2, -2.0, 0.3, ZG - 0.01, ZPED - 1.0),
             Manifold.batch_hull([box(u - CR - 1.2, u + CR + 1.2, -2.0, 0.3, ZPED - 1.01, ZPED - 1.0),
                                  box(u - CR - 0.6, u + CR + 0.6, -1.4, 0.3, ZPED, ZPED + 0.01)])]
    seg = config.seg(64)
    base = cyl(u, 0, ZPED - 0.01, CR + 0.6, 0.7, seg) + Manifold.cylinder(0.6, CR + 0.6, CR, seg).translate((u, 0, ZPED + 0.68))
    shaft = cyl(u, 0, ZPED + 1.2, CR, ZCAP - ZPED - 1.2, seg)
    cap = Manifold.cylinder(1.2, CR, CR + 0.9, seg).translate((u, 0, ZCAP - 0.01))
    aba = box(u - CR - 1.1, u + CR + 1.1, -CR - 1.1, 0.3, ZCAP + 1.19, ZENT)
    col = U([base, shaft, cap]) ^ box(u - 10, u + 10, -10, 0.3, 0, 200)
    if not config.FDM:
        fl = []
        for k in range(1, 4):                      # three broad flutes: the arrises stay ~1 mm wide
            a = math.pi * k / 4
            f = cyl(u + (CR + 0.05) * math.cos(a), -(CR + 0.05) * math.sin(a), ZPED + 2.0, 0.35, ZCAP - ZPED - 3.0, 16)
            fl.append(f)
        col = D(col, fl)
    return U(parts + [col, aba])


def facade(text, rng, mirror_panels=False):
    """All the relief on one long face, face-local (u along the face, 0 at the centre)."""
    L = 2 * BX
    # wall ashlar between the columns, the arches cleared
    t = ashlar(L, ZG + 0.01, ZENT - 0.2, rng, course=3.2)
    clear = [arch_void(0, CW_, CS, -3, 3, VD + 0.5), arch_void(-SX, SW, SS, -3, 3, VD + 0.5),
             arch_void(SX, SW, SS, -3, 3, VD + 0.5)]
    clear += [box(u - CR - 1.4, u + CR + 1.4, -3, 3, 0, 200) for u in COLS]
    clear += [box(s * SX - 4.6, s * SX + 4.6, -3, 3, 24.6, 41.4) for s in (-1, 1)]
    clear += [box(-6.0, 6.0, -3, 3, CS + CW_ - 1, ZENT)]
    t = D(t, clear)
    parts = [t, ring(0, CW_, CS, VD, 15), ring(-SX, SW, SS, 2.4, 7), ring(SX, SW, SS, 2.4, 7)]
    parts += [column(u) for u in COLS]
    # relief panels over the side arches
    cuts = []
    for s in (-1, 1):
        fr, field = panel_frame(s * SX, 25.0, 41.0, 9.0)
        parts.append(fr)
        cuts.append(field)
    left, right = (trophy, wreath) if not mirror_panels else (wreath, trophy)
    late = [left(-SX, 33.0).translate((0, 0.35, 0)), right(SX, 33.0).translate((0, 0.35, 0))]
    # crest above the keystone
    if not config.FDM:                          # too small to hold a 1 mm minimum feature
        parts.append(crest(0.0, CS + CW_ + VD + 4.0, s=0.55, p=0.6))
    # entablature: architrave (two fasciae), frieze with triglyph blocks, cornice with bed mould
    ent = [box(-L / 2, L / 2, -2.7, 0.3, ZENT, ZENT + 1.2), box(-L / 2, L / 2, -3.0, 0.3, ZENT + 1.2, ZFR),
           box(-L / 2, L / 2, -2.6, 0.3, ZFR, ZCOR)]
    for u in np.arange(-L / 2 + 2.0, L / 2 - 1.0, 4.2):
        ent.append(box(u - 0.8, u + 0.8, -3.0, 0.3, ZFR + 0.3, ZCOR - 0.3))
    ent.append(Manifold.batch_hull([box(-L / 2, L / 2, -2.6, 0.3, ZCOR, ZCOR + 0.01),
                                    box(-L / 2, L / 2, -4.0, 0.3, ZCOR + 1.4, ZCOR + 1.41)]))
    ent.append(box(-L / 2, L / 2, -4.0, 0.3, ZCOR + 1.4, ZATT))
    parts += ent
    # attic (its face AP proud of the body): pilaster blocks over the columns, tablet with a
    # moulded border and the inscription, crowned by a 45-degree moulding
    att = [box(-L / 2, L / 2, -AP, 0.3, ZATT - 0.01, ZTOP)]
    for u in COLS:
        att.append(box(u - 2.6, u + 2.6, -0.8, 0.3, ZATT, ZTOP - 1.6).translate((0, -AP, 0)))
    att.append(box(-26.0, 26.0, -0.9, 0.3, ZATT + 2.2, ZTOP - 3.6).translate((0, -AP, 0)))
    att.append(box(-27.0, 27.0, -0.5, 0.3, ZATT + 1.2, ZTOP - 2.6).translate((0, -AP, 0)))
    att.append(Manifold.batch_hull([box(-L / 2, L / 2, -AP - 0.01, 0.3, ZTOP - 2.4, ZTOP - 2.39),
                                    box(-L / 2, L / 2, -AP - 1.4, 0.3, ZTOP - 1.0, ZTOP - 0.99)]))
    att.append(box(-L / 2, L / 2, -AP - 1.4, 0.3, ZTOP - 1.0, ZTOP))
    parts += att
    zc = (ZATT + 2.2 + ZTOP - 3.6) / 2
    cuts.append(inscription(text, 0.0, zc).translate((0, -0.9 - AP, 0)))
    return U(parts), U(cuts), U(late)


def plate(rng):
    base = Manifold.batch_hull([box(-HX, HX, -HY, HY, 0, ZG - 0.6), box(-HX + 0.6, HX - 0.6, -HY + 0.6, HY - 0.6, ZG - 0.01, ZG)])
    parts = [base]
    sw, sl, g = 2.9, 2.2, 0.45
    xs = np.arange(-CW_ + 0.6, CW_ - sw * 0.5, sw + g)
    row = 0
    for y in np.arange(-HY + 0.9, HY - 0.9 - sl, sl + g):
        off = (sw + g) / 2 if row % 2 else 0.0
        for x in xs:
            xa, xb = max(x + off - 0.3, -CW_ + 0.5), min(x + off + sw - 0.3, CW_ - 0.5)
            if xb - xa > 1.2:
                parts.append(Manifold.batch_hull([box(xa, xb, y, y + sl, ZG - 0.1, ZG + 0.15),
                                                  box(xa + 0.2, xb - 0.2, y + 0.2, y + sl - 0.2, ZG + 0.38, ZG + 0.4)]))
        row += 1
    m = U(parts)
    return D(m, flag_joints(-HX + 0.8, HX - 0.8, -HY + 0.8, HY - 0.8, ZG, rng, size=5.4,
                            skip=[box(-CW_ - 0.6, CW_ + 0.6, -HY, HY, -1, 10), box(-BX, BX, -BY, BY, -1, 10)]))


# ------------------------------------------------------------------ detail pass: end-face niches
NW, NZ0, NZS = 3.6, ZG + 8.0, ZG + 29.0       # niche half-width, sill, springing of its round head


def niche_shape(grow=0.0, y0=-1.0, y1=2.8):
    """Face-local round-headed niche (x along the face, -y proud), grown by `grow`."""
    hw = NW + grow
    return U([box(-hw, hw, y0, y1, NZ0 - grow, NZS), cyl_y(0.0, NZS, hw, y0, y1, config.seg(48))])


def niche_frame():
    """Raised moulded frame round the niche and a projecting sill block, face-local."""
    frame = niche_shape(0.9, -0.45, 0.2) - niche_shape(0.0, -2, 2)
    sill = box(-NW - 1.2, NW + 1.2, -0.55, 0.2, NZ0 - 1.4, NZ0)
    return U([frame, sill])


def niche_statue(kind):
    """Robed statue of original design standing in the niche on a round pedestal, face-local (its back
    in the niche wall at y = 2.8). kind 'sword': both hands on the pommel of a sword held point down;
    kind 'scroll': an unrolled scroll held across the chest."""
    yb = 2.8
    yc = 2.0                                       # set back so nothing stands > 0.6 mm proud (footprint)
    seg = config.seg(32)
    parts = []
    ped = Manifold.cylinder(1.4, 2.3, 2.0, seg).translate((0, yc, NZ0 - 0.01))
    zf = NZ0 + 1.4
    robe = Manifold.cylinder(11.0, 2.2, 1.35, seg).translate((0, yc, zf - 0.01))
    folds = [Manifold.cylinder(11.0, fdm_pick(0.4, 0.55), fdm_pick(0.3, 0.5), 12)
             .translate((1.9 * math.cos(a), yc + 1.9 * math.sin(a), zf)) for a in np.radians([200, 240, 270, 300, 340])]
    torso = Manifold.sphere(1.0, seg).scale((1.45, 1.05, 2.1)).translate((0, yc, zf + 12.0))
    head = Manifold.sphere(1.15, seg).translate((0, yc - 0.1, zf + 15.3))
    hair = Manifold.sphere(1.2, seg).translate((0, yc + 0.25, zf + 15.5)) - box(-3, 3, -3, yc - 0.15, zf + 13, zf + 18)
    neck = cyl(0, yc, zf + 13.6, 0.55, 1.0, 16)
    back = box(-2.0, 2.0, yc, yb + 0.1, zf, zf + 14.0) ^ Manifold.cylinder(15.0, 2.2, 1.5, seg).translate((0, yc, zf))
    parts += [ped, robe, torso, head, hair, neck, back] + folds
    ra = fdm_pick(0.5, 0.6)
    sh = [(-1.3, yc - 0.1, zf + 12.6), (1.3, yc - 0.1, zf + 12.6)]
    if kind == "sword":
        hand = (0.0, yc - 1.6, zf + 9.0)
        for p in sh:
            el = (p[0] * 1.15, yc - 1.0, zf + 10.4)
            parts += [_rod(p, el, ra), _rod(el, hand, ra), Manifold.sphere(ra + 0.1, 12).translate(el)]
        parts.append(Manifold.sphere(0.75, 16).translate(hand))
        bw = fdm_pick(0.45, 0.6)
        parts.append(box(-bw, bw, yc - 1.6 - bw, yc - 1.6 + bw, NZ0 + 1.0, hand[2] - 1.0))          # blade
        parts.append(box(-1.5, 1.5, yc - 2.0, yc - 1.2, hand[2] - 1.3, hand[2] - 0.6))              # guard
        parts.append(Manifold.sphere(0.5, 12).translate((0, yc - 1.6, hand[2] + 0.8)))              # pommel
    else:
        zs = zf + 10.2
        for p, s_ in zip(sh, (-1, 1)):
            hand = (s_ * 1.7, yc - 1.5, zs)
            el = (s_ * 1.9, yc - 0.6, zf + 10.0)
            parts += [_rod(p, el, ra), _rod(el, hand, ra), Manifold.sphere(ra + 0.1, 12).translate(el)]
        st = fdm_pick(0.6, 0.9)
        parts.append(box(-1.7, 1.7, yc - 1.9, yc - 1.9 + st, zs - 1.6, zs + 1.4))                  # sheet
        for s_ in (-1, 1):
            parts.append(cyl(s_ * 1.9, yc - 1.6, zs - 1.9, 0.55, 3.8, 16))                         # rollers
    return U(parts)


def _rod(a, b, r):
    a, b = np.array(a, float), np.array(b, float)
    d = b - a
    L = float(np.linalg.norm(d))
    c = Manifold.cylinder(L, r, r, config.seg(12))
    tilt = math.degrees(math.acos(max(-1.0, min(1.0, d[2] / L))))
    az = math.degrees(math.atan2(d[1], d[0]))
    return c.rotate((0, tilt, 0)).rotate((0, 0, az)).translate(tuple(a))


def city_arch(seed=226):
    rng = np.random.default_rng(seed)
    blk = box(-BX, BX, -BY, BY, 0, ZTOP)
    fr, fcut, flate = facade("PAX ET GLORIA", rng)
    bk, bcut, blate = facade("REX ET POPVLVS", rng, mirror_panels=True)
    m = U([blk, face_xf(fr, "front", -BX, BX, -BY, BY), face_xf(bk, "back", -BX, BX, -BY, BY)])
    # end faces: plain ashlar with a pilaster strip
    for f in ("left", "right"):
        t = ashlar(2 * BY, ZG + 0.01, ZENT - 0.2, rng, course=3.2)
        m = U([m, face_xf(t, f, -BX, BX, -BY, BY)])
    cuts = [face_xf(fcut, "front", -BX, BX, -BY, BY), face_xf(bcut, "back", -BX, BX, -BY, BY)]
    cuts += [arch_void(0, CW_, CS, -BY - 5, BY + 5).rotate((0, 0, 0)), arch_void(-SX, SW, SS, -BY - 5, BY + 5),
             arch_void(SX, SW, SS, -BY - 5, BY + 5)]
    if not config.FDM:                               # end-face niches are resin only (see detail pass below)
        cuts += [face_xf(niche_shape(), f, -BX, BX, -BY, BY) for f in ("left", "right")]
    m = D(m, cuts)
    # panel reliefs go in after the panel fields are sunk
    m = U([m, face_xf(flate, "front", -BX, BX, -BY, BY), face_xf(blate, "back", -BX, BX, -BY, BY)])
    # detail pass: framed niches with statues of original design on the two end faces. Resin only: the
    # FDM-sized figure sampled thin and main's FDM arch already sits at the 1% thin limit
    if not config.FDM:
        m = U([m] + [face_xf(U([niche_frame(), niche_statue(k)]), f, -BX, BX, -BY, BY)
                     for f, k in (("left", "sword"), ("right", "scroll"))])
    # transverse ribs under the central vault
    seg = config.seg(128)
    ribs = [(cyl_y(0, CS, CW_ + 0.01, y - 0.8, y + 0.8, seg) - cyl_y(0, CS, CW_ - 0.7, y - 1, y + 1, seg)) ^ box(-30, 30, -20, 20, CS, 100)
            for y in (-5.0, 0.0, 5.0)]
    m = U([m] + ribs)
    # roof: paving joints and four corner plinths for statues
    rj = [] if config.FDM else flag_joints(-BX + 1.6, BX - 1.6, -BY - AP + 1.6, BY + AP - 1.6, ZTOP, rng, size=5.0)
    m = D(m, rj)
    plinths = []
    for sx in (-1, 1):
        for sy in (-1, 1):
            cx, cy = sx * (BX - 2.2), sy * (BY + AP - 2.2)
            plinths.append(Manifold.batch_hull([box(cx - 1.8, cx + 1.8, cy - 1.8, cy + 1.8, ZTOP - 0.01, ZTOP + 1.4),
                                                box(cx - 1.4, cx + 1.4, cy - 1.4, cy + 1.4, ZTOP + 1.8, ZTOP + 1.81)]))
    m = U([plate(rng), m] + plinths)
    return {"arch": m ^ box(-HX, HX, -HY, HY, -1, 200)}


CAPITAL_ARCH = {
    "capital_city_arch": ("Triumphal Arch", (3, 1), city_arch),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/capital_arch.py",
#  "items": [
#   {"id": "village:capital_city_arch", "name": "Triumphal Arch", "kind": "building", "grid_w": 3, "grid_h": 1, "preview": "dnd-minis/previews/village/capital_city_arch.jpg", "function": "city_arch",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["capital"]}}
#  ]}
# ///
