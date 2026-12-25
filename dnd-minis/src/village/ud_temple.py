"""Underdark Cavern City (#99), batch 2: Spider Temple (#103) and Sorcerers' Academy (#104).

Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.ud_homes import paving, path
from village.ud_kit import (PH, ball, bracket, cabinet, cave_plate, crescent, crystal, crystals, emblem, fungi, glow_lamp, lancet,
                            lathe, polar, portal, rock, room, seat_cut, seat_plug, spider, spire, stool, toadstool, turn, urn, web_panel)
from village.vkit import CLEAR, D, U, box, cyl, cyl_y, pointed_shape, rod


# ------------------------------------------------------------------ Spider Temple
def _oct(ap, z, h, ap2=None):
    """Regular octagonal prism or frustum about the z axis by apothem, one flat face to the front."""
    k = 1 / math.cos(math.pi / 8)
    return Manifold.cylinder(h, ap * k, (ap if ap2 is None else ap2) * k, 8).rotate((0, 0, 22.5)).translate((0, 0, z))


def _oct_loft(prof):
    """Octagonal solid through [(apothem, z), ...]."""
    return U([_oct(a, z, zb - z + 0.01, b) for (a, z), (b, zb) in zip(prof[:-1], prof[1:])])


def _leg(nodes, w=3.8):
    """Spider leg in the plane y < 0, x = 0: nodes [(radius, z, half depth), ...] joined by faceted limbs."""
    def node(r, z, d, k=1.0):
        return Manifold.batch_hull([box(-w / 2 * k, w / 2 * k, -r - d * 0.55, -r + d * 0.55, z - 0.02, z + 0.02),
                                    box(-w / 2 * k * 0.55, w / 2 * k * 0.55, -r - d, -r + d, z - 0.02, z + 0.02)])
    return U([Manifold.batch_hull([node(*a), node(*b)]) for a, b in zip(nodes[:-1], nodes[1:])])


def _idol(x, y, z):
    """Altar idol: a spider rearing on eight legs, a crescent on its back."""
    r = fdm_pick(0.6, 0.75)
    out = [ball(0, 1.6, z + 9.0, 3.4, (0.85, 0.8, 1.2)), ball(0, -1.0, z + 5.6, 2.2, (1, 1, 1.05)), ball(0, -2.4, z + 4.2, 1.3),
           cyl(0, 0.8, z - 0.2, 1.7, 6.0, 24, r2=1.4), crescent(1.9, -0.9, 0.6).translate((0, -0.9, z + 10.2))]
    out += [ball(s * q, -3.3 + 0.35 * abs(s * q), z + 4.6 + dz, 0.42, seg=10) for s in (-1, 1) for q, dz in ((0.45, 0.0), (0.8, 0.55))]
    for s in (-1, 1):
        out.append(Manifold.batch_hull([ball(s * 0.7, -3.0, z + 3.6, 0.6, seg=10), ball(s * 0.5, -3.4, z + 2.0, 0.4, seg=10)]))
        for kx, ky, kz, fx, fy in ((4.2, -3.4, 9.0, 5.2, -4.4), (5.4, -1.4, 10.0, 6.8, -1.8), (5.4, 1.2, 10.0, 6.8, 1.6), (4.2, 3.2, 9.0, 5.4, 3.6)):
            a, k, f = (s * 1.4, -0.8 + 0.25 * ky, z + 5.8), (s * kx, ky, z + kz), (s * fx, fy, z - 0.2)
            out += [Manifold.batch_hull([ball(*a, r * 1.25, seg=12), ball(*k, r * 1.1, seg=12)]), Manifold.batch_hull([ball(*k, r * 1.1, seg=12), ball(*f, r, seg=12)])]
    return U(out).translate((x, y, 0))


def spider_temple(seed=103):
    """Spider Temple (#103), 3x3. Pieces: base, roof."""
    rng = np.random.default_rng(seed)
    AO, T_, ZW = 21.0, 2.8, 42.0
    AI = AO - T_
    legs = [22.5 + 45 * k for k in range(8)]
    lim = box(-37.9, 37.9, -37.9, 37.9, 0, 200)
    plate = cave_plate(3, 3, seed, flat=[(0, 0, 25.5), (-6.5, 6.5, -38, -22)], puddles=[(-31.5, 0.5, 4.6, 6.0), (18.5, 33.0, 7.0, 3.6)],
                       spires=[(-34.5, -34.0, 15, 2.8), (-29.0, -35.5, 7, 1.7), (-35.4, -28.4, 9, 1.9), (34.6, 33.6, 17, 2.9), (35.4, 27.2, 8, 1.8), (-34, 35, 9, 2.0),
                               (35.2, -35.0, 10, 2.1), (1.5, 35.5, 8, 1.9)])
    platf = U([_oct(24.4, PH - 0.5, 1.7), _oct(24.4, PH + 1.19, 0.6, 23.8)])
    fz = PH + 1.8
    parts, cuts = [plate, platf, _oct(AO, fz - 0.2, ZW - fz + 0.2)], []
    # string course, base moulding and cornice
    parts += [_oct(AO + 0.9, fz - 0.1, 2.2), _oct(AO + 0.9, fz + 2.09, 0.9, AO), _oct(AO, ZW - 4.2, 1.0, AO + 1.0), _oct(AO + 1.0, ZW - 3.21, 3.21)]
    cuts += [_oct(AI, fz, 50), _oct(AI, ZW - 1.8, 1.81, AI + 1.8)]
    ps, pc = portal(12.0, 31.0, -AO - 2.2, -AO + 1.0, z0=fz, crest="none")
    parts.append(ps ^ box(-50, 50, -50, 50, 0, ZW))
    cuts.append(pc)
    webs = []
    for a in (45, 90, 135, 180, 225, 270, 315):          # web tracery windows with a blind order round them
        w, h, z = 8.6, 25.0, fz + 8.0
        fr = pointed_shape(0, z, w, h, -AO - 0.7, -AI, grow=1.5)
        sill = Manifold.batch_hull([box(-w / 2 - 2.2, w / 2 + 2.2, -AO - 1.5, -AI, z - 1.6, z + 0.05), box(-w / 2 - 1.4, w / 2 + 1.4, -AO + 0.3, -AI, z - 3.6, z - 3.5)])
        parts.append(turn(U([fr, sill]), 0, 0, a))
        parts.append(turn(spider(1.9, -0.8, 0.5).translate((0, -AO, z - 5.6 + 0.2)), 0, 0, a) if a % 90 else turn(crescent(1.6, -0.8, 0.5).translate((0, -AO, z - 5.2)), 0, 0, a))
        cuts.append(turn(pointed_shape(0, z, w, h, -AO - 5, -AI + 3), 0, 0, a))
        webs.append(turn(web_panel(w, h, z, -AO + 0.5, -AO + 1.9, spokes=11, rings=3, hub=z + h * 0.52), 0, 0, a))
    base = D(U(parts), cuts)
    # floor: a web inlay
    g = fdm_pick(0.35, 0.5)
    inlay = [turn(box(-g / 2, g / 2, -AI - 1, -1.8, fz - 0.4, fz + 1), 0, 0, 22.5 + 45 * k) for k in range(8)]
    inlay += [_oct(q + g / 2, fz - 0.4, 2) - _oct(q - g / 2, fz - 1, 4) for q in (2.6, 6.2, 9.8, 13.4)]
    base = D(base, [U(inlay)])
    # tibiae: lower part of the eight leg buttresses, standing on claw feet
    for a in legs:
        low = _leg([(36.2, PH - 0.4, 2.0), (35.2, 6.0, 1.5), (33.8, 22.0, 1.9), (31.2, ZW, 2.4)])
        toes = U([Manifold.batch_hull([ball(0, -35.4, PH + 2.0, 1.6, seg=14), ball(s * 2.8, -36.4, PH + 0.3, 0.9, seg=12)]) for s in (-1, 1)])
        spur = U([Manifold.batch_hull([box(-0.8, 0.8, -34.4 + dz * 0.12, -31.8 + dz * 0.12, 13 + dz, 16 + dz), box(-0.45, 0.45, -36.6 + dz * 0.12, -36.0 + dz * 0.12, 16.6 + dz, 17.2 + dz)]) for dz in (0, 8, 16)])
        tie = Manifold.batch_hull([box(-1.3, 1.3, -AO - 2.4, -AO - 0.6, 17.0, 22.0), box(-1.3, 1.3, -33.4, -31.8, 28.0, 32.6)])     # flying strut
        base = U([base, turn(U([low, toes, spur, tie]), 0, 0, a)])
        base = U([base, turn(Manifold.batch_hull([box(-1.9, 1.9, -AO - 2.6, -AO - 0.6, fz, 20.0), box(-1.3, 1.3, -AO - 2.6, -AO - 0.6, 23.0, 23.5)]), 0, 0, a)])
    # altar, idol, kneeling stones, braziers
    ax, ay = 0.0, 10.2
    inside = [_oct(6.6, fz - 0.2, 1.7).translate((ax, ay, 0)), box(-7.0, 7.0, ay - 3.0, ay + 4.4, fz + 1.3, fz + 6.4),
              Manifold.batch_hull([box(-7.0, 7.0, ay - 3.0, ay + 4.4, fz + 5.6, fz + 5.7), box(-7.8, 7.8, ay - 3.8, ay + 5.2, fz + 6.4, fz + 7.4)]),
              _idol(ax, ay + 1.2, fz + 7.4), web_panel(8.0, 7.6, fz + 1.4, ay - 3.5, ay - 2.8, spokes=8, rings=2, grow=0) ^ box(-6, 6, -50, 50, fz + 1.3, fz + 6.2)]
    for s in (-1, 1):
        for y in (-7.6, -2.0, 3.6):
            inside.append(Manifold.batch_hull([box(s * 8.4 - 3.0, s * 8.4 + 3.0, y - 1.7, y + 1.7, fz - 0.2, fz + 1.9), box(s * 8.4 - 2.4, s * 8.4 + 2.4, y - 1.1, y + 1.1, fz + 2.5, fz + 2.6)]))
            inside.append(crescent(1.0, 0, 0.9).rotate((90, 0, 0)).translate((s * 8.4, y - 0.1, fz + 2.3)))
        inside.append(glow_lamp(s * 10.4, 11.0, fz, 10.0))
        inside.append(urn(s * 13.6, 6.0, fz, 1.6, 4.6))
    grow = [fungi(-28.0, 17.5, PH + 0.2, rng, 6, 1.0), crystals(27.5, 17.0, PH, 7, 12, rng, 1.5), crystals(-15.0, 34.4, PH, 6, 9, rng, 1.3), fungi(31.0, -4.0, PH + 0.2, rng, 6, 1.0),
            glow_lamp(-10.0, -34.2, PH, 12), glow_lamp(10.0, -34.2, PH, 12), crystals(26.8, -30.4, PH, 5, 8, rng, 1.3), fungi(-21.0, -33.2, PH + 0.2, rng, 5, 0.9),
            box(-7.4, 7.4, -27.4, -23.0, PH - 0.3, PH + 0.9), path([(0, -31.0), (-1.2, -35.0), (2.4, -33.6)], rng)]
    base = U([base] + webs + inside + grow) ^ lim

    # ---- roof: vaulted abdomen, head over the door, thighs of the eight legs
    out = [(AO + 1.0, ZW), (AO + 1.0, ZW + 1.4), (AO - 0.2, ZW + 2.6), (19.6, 52), (16.8, 60), (12.0, 67.5), (6.4, 74.0), (2.0, 79.0), (1.0, 84.0)]
    inn = [(AI - 2.6, ZW - 3.1), (AI - 2.6, ZW - 0.3), (AI - 0.8, ZW + 3.4), (16.6, 52), (13.6, 60), (8.8, 66.6), (3.4, 72.4), (0.1, 75.8)]
    lip = U([_oct(AI - CLEAR, ZW - 3.0, 3.01), _oct(AI - CLEAR, ZW - 1.8, 1.81, AI - CLEAR + 1.8)])
    shell = U([_oct_loft(out), lip])
    r_at = lambda z: float(np.interp(z, [p[1] for p in out], [p[0] for p in out]))
    k8 = 1 / math.cos(math.pi / 8)
    add = []
    for a in legs:                                          # ridge ribs up the angles
        pts = [(r_at(z) * k8, z) for z in np.linspace(ZW + 3, 82, 12)]
        add.append(turn(U([Manifold.batch_hull([box(-0.9, 0.9, -r0 - 0.7, -r0 + 1.4, z0, z0 + 0.02), box(-0.9, 0.9, -r1 - 0.7, -r1 + 1.4, z1, z1 + 0.02)]) for (r0, z0), (r1, z1) in zip(pts[:-1], pts[1:])]), 0, 0, a))
        up = _leg([(31.2, ZW, 2.4), (29.0, 56.0, 2.5), (27.4, 65.0, 2.7), (25.0, 70.0, 1.6)])
        r0 = r_at(57) * k8 - 1.0
        fem = Manifold.batch_hull([box(-1.9, 1.9, -r0 - 0.4, -r0 + 1.2, 53.0, 60.0), box(-1.5, 1.5, -28.6, -26.4, 63.0, 70.0)])
        fem = fem + Manifold.batch_hull([box(-1.0, 1.0, -r0 - 0.4, -r0 + 1.2, 53.0, 61.2), box(-0.8, 0.8, -28.6, -26.4, 63.0, 71.2)])
        kn = U([ball(0, -27.0, 67.0, 3.0, (0.8, 1, 1.1)), Manifold.batch_hull([box(-0.8, 0.8, -28.6, -26.4, 68, 70), box(-0.45, 0.45, -28.6, -28.0, 73.6, 74.2)])])
        add.append(turn(U([up, fem, kn]), 0, 0, a))
    for z, d in ((49.5, 0.6), (57.0, 0.6), (64.0, 0.6)):     # abdomen bands
        r = r_at(z)
        add.append(U([_oct(r + 0.1, z - 0.8, 0.8, r + d), _oct(r + d, z - 0.01, 0.9, r_at(z + 0.9) - 0.1)]))
    for a in range(0, 360, 45):                              # chevron marks and blind crescents between the ribs
        for z, s in ((53.5, fdm_pick(1.0, 1.25)), (60.8, fdm_pick(0.85, 1.1))):
            if a == 0:
                continue
            sl = (r_at(z - 2) - r_at(z + 2)) / 4
            m = crescent(2.6 * s, -0.9, 1.2, open_ang=-90).transform(np.array([[1, 0, 0, 0], [0, 1, sl, 0], [0, 0, 1, 0]], float))
            add.append(turn(m.translate((0, -r_at(z), z)), 0, 0, a))
    head = U([lathe([(0, ZW), (5.6, ZW), (7.6, ZW + 2.4), (8.0, ZW + 6), (6.8, ZW + 10.5), (4.0, ZW + 13.6), (0, ZW + 14.6)], 0, 0, 0, 48).scale((1, 0.95, 1)).translate((0, -21.0, 0)),
              Manifold.batch_hull([ball(0, -19.0, ZW + 9, 5.0), ball(0, -10.0, ZW + 14, 5.0)])])
    eyes = []
    for q, dz, r in ((1.5, 5.2, 1.25), (4.1, 6.4, 1.0), (1.4, 9.2, 0.9), (3.6, 9.6, 0.8)):
        for s in (-1, 1):
            rr = 7.55 if dz < 8 else 6.7
            y = -21.0 - math.sqrt(max(0.1, rr * rr - q * q)) * 0.95
            eyes.append(ball(s * q, y, ZW + dz, r, seg=20))
    jaws = [Manifold.batch_hull([box(s * 2.0 - 1.4, s * 2.0 + 1.4, -27.6, -24.0, ZW, ZW + 3.4), box(s * 2.0 - 1.0, s * 2.0 + 1.0, -29.2, -24.0, ZW, ZW + 1.4)]) for s in (-1, 1)]
    roof = D(U([shell] + add + [head] + eyes + jaws), [_oct_loft([(AI - 2.6, ZW - 9)] + inn[:1] + inn[1:])])
    ribs = []                                                 # vault ribs inside
    ri = lambda z: float(np.interp(z, [p[1] for p in inn], [p[0] for p in inn]))
    for a in legs:
        pts = [(ri(z) * k8, z) for z in np.linspace(ZW - 1.0, 76.6, 11)]
        ribs.append(turn(U([Manifold.batch_hull([box(-0.8, 0.8, -r0 - 1.0, -r0 + 1.0, z0, z0 + 0.02), box(-0.8, 0.8, -r1 - 1.0, -min(r1 - 1.0, r1), z1, z1 + 0.02)]) for (r0, z0), (r1, z1) in zip(pts[:-1], pts[1:])]), 0, 0, a))
    crown = [crystal(0, 0, 83.0, 1.5, 9.0)] + [turn(crystal(0, -1.0, 81.5, 1.0, 5.5, 24), 0, 0, a) for a in (30, 150, 270)]
    roof = U([roof] + crown + [U(ribs) ^ _oct_loft(out)])
    # fangs hang on the portal below the head
    fangs = [Manifold.batch_hull([box(s * 6.4 - 1.0, s * 6.4 + 1.0, -AO - 3.4, -AO - 1.0, 36.0, 39.6), box(s * 5.2 - 0.5, s * 5.2 + 0.5, -AO - 3.4, -AO - 2.2, 30.4, 31.0)]) for s in (-1, 1)]
    base = U([base] + fangs)
    return {"base": base, "roof": roof ^ lim}


spider_temple.open_view = (("roof",),)


# ------------------------------------------------------------------ Sorcerers' Academy
def _tiers(x, y, z, r, a0, a1):
    """Three curved stone benches stepping up to the wall between the angles a0..a1."""
    out = []
    for ro, ri, h in ((r + 0.6, r - 3.6, 7.6), (r - 3.5, r - 6.9, 5.0), (r - 6.8, r - 10.0, 2.4)):
        out.append(cyl(0, 0, z - 0.3, ro, h + 0.3, 96) - cyl(0, 0, z - 1, ri, 20, 96))
        out.append(cyl(0, 0, z + h - 0.9, ri + 0.4, 0.9, 96) - cyl(0, 0, z + h - 2, ri - 0.45, 4, 96))      # nosing
    n = 10
    wedge = Manifold.extrude(CrossSection([[(0.0, 0.0)] + [polar(0, 0, 40, a0 + (a1 - a0) * k / n) for k in range(n + 1)]]), 60).translate((0, 0, -5))
    m = U(out) ^ wedge
    return m.translate((x, y, 0))


def _lectern(x, y, z, ang):
    m = [lathe([(0, -0.3), (2.0, -0.3), (2.0, 0.6), (1.0, 1.8), (0.9, 7.0), (1.7, 8.2), (0, 8.2)], 0, 0, z),
         Manifold.batch_hull([box(-1.2, 1.2, -0.8, 0.8, z + 7.6, z + 7.7), box(-2.8, 2.8, -2.0, -1.9, z + 9.2, z + 10.4), box(-2.8, 2.8, 1.9, 2.0, z + 11.6, z + 12.8)])]
    for s in (-1, 1):                                                     # open book
        a, b = sorted((s * 0.05, s * 2.2))
        m.append(Manifold.batch_hull([box(a, b, -1.5, -1.4, z + 10.4, z + 11.5 + 0.0), box(a, b, 1.4, 1.5, z + 12.2, z + 13.3)]))
    return turn(U(m), x, y, ang)


def _summon(x, y, z, r):
    """Summoning circle: grooves of two rings, a seven-pointed star and rune ticks, and seven candles."""
    g = fdm_pick(0.4, 0.55)
    ring = lambda q: cyl(x, y, z - 0.45, q + g / 2, 2, 96) - cyl(x, y, z - 1, q - g / 2, 4, 96)
    c = [ring(r), ring(r - 1.8), ring(2.0)]
    pts = [polar(x, y, r - 1.8, 360 * k / 7) for k in range(7)]
    for k in range(7):
        (ax, ay), (bx, by) = pts[k], pts[(k + 3) % 7]
        L = math.hypot(bx - ax, by - ay)
        c.append(box(0, L, -g / 2, g / 2, z - 0.45, z + 1).rotate((0, 0, math.degrees(math.atan2(by - ay, bx - ax)))).translate((ax, ay, 0)))
    c += [turn(box(-g / 2, g / 2, -r + 0.2, -r + 1.6, z - 0.45, z + 1), x, y, 360 * (k + 0.5) / 14 + 6 * (k % 2)) for k in range(14)]
    cand = []
    for k in range(7):
        px, py = polar(x, y, r + 0.2, 360 * (k + 0.5) / 7)
        cand.append(lathe([(0, -0.3), (1.2, -0.3), (1.0, 0.5), (0.65, 0.6), (0.65, 2.2 + 0.7 * (k % 3)), (0.45, 2.8 + 0.7 * (k % 3)), (0, 3.6 + 0.7 * (k % 3))], px, py, z, 16))
    return U(c), U(cand)


def academy(seed=104):
    """Sorcerers' Academy (#104), 3x2. Pieces: base, roof."""
    rng = np.random.default_rng(seed)
    ZW, cx, cy = 44.0, 17.9, 2.4
    pf = [(0, 18.4), (5, 16.2), (16, 16.2), (ZW - 6, 18.6), (ZW, 18.9)]
    R = lambda z: float(np.interp(z, *zip(*pf)))
    lim = box(-37.9, 37.9, -25.2, 25.2, 0, 300)
    drums = [("add", spire(s * cx, cy, pf, seed + 7 * (s > 0), 13, 0.75), 2.0) for s in (-1, 1)]
    body = rock(drums) ^ box(-99, 99, -99, 99, 0, ZW)
    y0, y1 = -14.4, 17.6
    hallb = box(-7.6, 7.6, y0, y1, 0, ZW)
    plate = cave_plate(3, 2, seed, flat=[(-7, 7, -26, -14)], puddles=[(-14.0, -20.8, 5.4, 2.8)],
                       spires=[(-35.6, -22.6, 12, 2.2), (-30.5, -23.2, 6, 1.5), (35.4, -22.8, 9, 1.9), (0.0, 23.0, 14, 2.2), (4.6, 23.6, 7, 1.6), (-36, 22.6, 9, 1.9), (35.8, 23, 12, 2.1)])
    r0, r1 = R(PH + 3) - 2.9, R(ZW) - 3.0
    ps, pc = portal(11.0, 31.0, y0 - 1.6, y0 + 3.0, crest="none")
    parts = [body, plate, hallb, ps]
    cuts = [room(-cx, cy, r0, PH, r1, ZW + 1, 14, 0.4), room(cx, cy, r0, PH, r1, ZW + 1, 14, 0.4), seat_cut(-cx, cy, r1, ZW), seat_cut(cx, cy, r1, ZW),
            box(-5.0, 5.0, y0 + 2.6, y1 - 2.6, PH, ZW + 1), pc]
    for s in (-1, 1):
        cuts.append(pointed_shape(cy, PH, 12.0, 34.0, -8, 8).rotate((0, 0, 90)).translate((s * 7.6, 0, 0)))
        cuts.append(Manifold.hull_points([(s * x, cy + q * w, z) for x in (4.8, 6.5) for q in (-1, 1) for z, w in ((PH, 6.8), (ZW + 1, 11.4))]))  # no feather edges where the round rooms meet the hall
    specs = [(-1, a, 20, 14) for a in (-28, -72, -118, -160)] + [(1, a, 20, 14) for a in (28, 58, 122, 152)]
    for s, a, z, h in specs:
        f, c = lancet(s * cx, cy, a, z, 3.8, h, R(z) + 0.8, R(z) - 6, slope=(R(z) - R(z + h)) / h, bar=True)
        parts.append(f)
        cuts.append(c)
    # back window of the vestibule with web tracery, blind arches on its side panels, frieze over the door
    parts.append(pointed_shape(0, 14, 7.0, 22, -y1 - 0.7, -y1 + 3, grow=1.5).rotate((0, 0, 180)))
    cuts.append(pointed_shape(0, 14, 7.0, 22, -y1 - 5, -y1 + 6).rotate((0, 0, 180)))
    web = web_panel(7.0, 22, 14, -y1 + 0.5, -y1 + 1.9, spokes=9, rings=3).rotate((0, 0, 180))
    cs, cand = _summon(cx, cy, PH, 7.4)
    cuts += [cs, paving(-cx, cy, r0, PH, rng), U([box(-5, 5, y - 0.2, y + 0.2, PH - 0.35, PH + 1) for y in np.arange(y0 + 6, y1 - 2, 4.6)])]
    base = D(U(parts), cuts)
    star = [turn(crystal(0, 0, 0, 0.9, 3.4, 90), 0, 0, 0)]
    inside = [web, cand, _tiers(-cx, cy, PH, r0, -150, -30), _lectern(-cx + 5.6, cy, PH, -90),
              cabinet(cx, cy, 90, r0 + 1.6, PH, 11.5, 27, 5.4, rows=3), cabinet(cx, cy, 180, r0 + 1.6, PH, 11.5, 27, 5.4, rows=3), cabinet(cx, cy, 0, r0 + 1.6, PH, 11.5, 27, 5.4, rows=3),
              stool(-cx + 1.0, cy + 9.6, PH, 5.0, 1.9), urn(-cx + 3.6, cy - 9.6, PH, 1.7, 4.8)]
    inside += [Manifold.batch_hull([box(x - 0.95, x + 0.95, y - 1.3, y + 1.3, PH + z, PH + z + 0.4), box(x - 0.8, x + 0.8, y - 1.1, y + 1.1, PH + z + 0.9, PH + z + 1.0)])
               for x, y, z in [(*polar(-cx, cy, r0 - 2.0, a), 7.5) for a in (-140, -100, -60)] + [(*polar(-cx, cy, r0 - 5.4, a), 4.9) for a in (-120, -45)]]          # books left on the benches
    zt = 37.6
    front = [crescent(2.6, -0.9, 0.5).translate((0, y0, zt + 2.6)), box(-7.9, 7.9, y0 - 0.5, y0 + 1, ZW - 1.4, ZW)]
    front += [crystal(0, y0 - 0.1, zt + 1.6, 0.8, 4.4)]
    grow = [glow_lamp(9.6, -21.6, PH), glow_lamp(-6.8, -22.4, PH), crystals(21.6, -20.6, PH, 7, 11, rng, 1.4), fungi(28.6, -21.6, PH + 0.2, rng, 5, 0.85), fungi(-23.6, -21.4, PH + 0.2, rng, 5, 0.8),
            crystals(-6.4, 21.6, PH, 5, 8, rng, 1.2), path([(0.4, -19.4), (-0.8, -22.6)], rng), toadstool(11.0, 22.6, PH, 5, 2.4, spots=rng)]
    grow += [bracket(*polar(s * cx, cy, R(z) + 0.3, a), z, r, a) for s, a, z, r in ((-1, -50, 30, 2.4), (-1, -45, 25.5, 1.9), (-1, -95, 14, 2.4), (-1, 170, 13, 2.2), (1, 90, 33, 2.4), (1, 94, 28, 2.0), (1, 40, 13, 2.0), (1, 170, 12, 2.2), (1, 138, 14, 1.9))]
    base = U([base] + inside + front + grow) ^ lim

    # ---- roof: two fluted spires joined by a ridge, each holding a crystal
    tops = ((-1, 80.0), (1, 92.0))
    sp = []
    prs = {}
    for s, zt in tops:
        prs[s] = [(ZW, 19.0), (ZW + 4, 18.7), (ZW + 10, 15.6), (ZW + 0.55 * (zt - ZW), 9.4), (zt - 5, 3.6), (zt, 2.6)]
        sp.append(("add", spire(s * cx, cy, prs[s], seed + 20 + s, 13, 0.75), 3.0))
    roof = [rock(sp)]
    ym = (y0 + y1) / 2
    d = y1 - y0
    ridge = Manifold.batch_hull([box(-8.0, 8.0, y0 - 0.5, y1 + 0.5, ZW, ZW + 1.4), box(-8.0, 8.0, ym - 0.6, ym + 0.6, ZW + d / 2 + 2, ZW + d / 2 + 2.1)])
    roof.append(ridge)
    for k in range(5):                                         # stone roof courses on the ridge
        q = (k + 0.5) / 5.6
        for s in (-1, 1):
            y, z = ym + s * (d / 2 + 0.5) * (1 - q), ZW + 1.4 + (d / 2 + 0.6) * q
            roof.append(Manifold.batch_hull([box(-8.2, 8.2, y - 0.6, y + 0.6, z - 0.9, z - 0.8), box(-8.2, 8.2, y + s * 0.5 - 0.3, y + s * 0.5 + 0.3, z + 0.0, z + 0.5), box(-8.2, 8.2, y - s * 1.6 - 0.3, y - s * 1.6 + 0.3, z + 1.4, z + 1.5)]))
    cu = []
    for s, zt in tops:
        rr = lambda z, p=prs[s]: float(np.interp(z, *zip(*p)))
        for a in ((-20, -65, -110, -160) if s < 0 else (20, 65, 110, 160)):
            z = ZW + 5
            f, c = lancet(s * cx, cy, a, z, 3.0, 11, rr(z) + 0.7, rr(z) - 3, slope=(rr(z) - rr(z + 11)) / 11, blind=1.4)
            roof.append(f)
            cu.append(c)
        roof.append(seat_plug(s * cx, cy, r1, ZW, bore=r1 - 2.2))
    roof = D(U(roof), cu)
    rl = fdm_pick(0.6, 0.75)
    for s, zt in tops:                                         # crystal in four claws
        add = [crystal(s * cx, cy, zt, 2.0, 15.0), crystal(s * cx + 1.2, cy - 0.6, zt - 0.4, 1.2, 8.5, 14, 60), crystal(s * cx - 1.2, cy + 0.6, zt - 0.4, 1.1, 7.0, 14, 240)]
        for k in range(4):
            p = [(*polar(s * cx, cy, q, 45 + 90 * k), zt + dz) for q, dz in ((2.2, -2.0), (4.0, 2.0), (3.2, 5.2))]
            add += [Manifold.batch_hull([ball(*p[i], rl * (1.3 - 0.25 * i), seg=12), ball(*p[i + 1], rl * (1.05 - 0.2 * i), seg=12)]) for i in range(2)]
        roof = U([roof] + add)
    return {"base": base, "roof": roof ^ lim}


academy.open_view = (("roof",),)

UD_TEMPLE = {
    "ud_spider_temple": ("Spider Temple", (3, 3), spider_temple),
    "ud_academy": ("Sorcerers' Academy", (3, 2), academy),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/ud_temple.py",
#  "items": [
#   {"id": "village:ud_academy", "name": "Sorcerers' Academy", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/ud_academy.jpg", "function": "academy",
#    "tags": {
#     "environment": ["underdark", "urban"],
#     "set": ["underdark"]}},
#   {"id": "village:ud_spider_temple", "name": "Spider Temple", "kind": "building", "grid_w": 3, "grid_h": 3, "preview": "dnd-minis/previews/village/ud_spider_temple.jpg", "function": "spider_temple",
#    "tags": {
#     "environment": ["temple", "underdark", "urban"],
#     "set": ["underdark"]}}
#  ]}
# ///
