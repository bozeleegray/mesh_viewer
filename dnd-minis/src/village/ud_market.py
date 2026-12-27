"""Underdark Cavern City (#99), batch 3: Cavern Bazaar (#105), Spider-Silk Weaver (#106), Glowcap Tavern (#107).

Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from detailkit.sdf import Cone, Displace, Noise3
from village.ud_homes import paving, path
from village.ud_kit import (PH, ball, basket, bracket, cabinet, cave_plate, chest, crescent, crystal, crystals, foot, fungi, glow_lamp,
                            hearth, lancet, lathe, polar, portal, puffball, rock, room, seat_cut, seat_plug, spider, spire, stool, table,
                            toadstool, trumpet, turn, urn, web_panel)
from village.vkit import D, U, box, cyl, cyl_x, cyl_y, pointed_shape, prism, rod
from village.vkit_fit import make_room


# ------------------------------------------------------------------ goods and props
def lump(x, y, z, r, rng, flat=0.8):
    """Angular lump of ore or rock resting at z."""
    p = rng.normal(size=(14, 3))
    p = p / np.linalg.norm(p, axis=1)[:, None] * r * rng.uniform(0.85, 1.1, (14, 1)) * (1, 1, flat)
    return Manifold.hull_points([tuple(map(float, q)) for q in p + np.array([x, y, z + r * flat * 0.6])])


def heap(x, y, z, r, rng, n=9, s=1.3):
    """Pile of lumps on a low cone."""
    out = [cyl(x, y, z - 0.2, r, r * 0.55, config.seg(24), r2=r * 0.3)]
    for k in range(n):
        q = r * (0.75 if k % 3 else 0.3)
        px, py = polar(x, y, q, 360 * k / n * 2.4)
        out.append(lump(px, py, z + (r - q) * 0.45, s * rng.uniform(0.8, 1.15), rng))
    return U(out)


def cask(x, y, z, r=2.6, h=6.6, ang=0.0, lying=False, tap=False):
    """Hooped cask, standing on z, or lying along local Y (head to local -Y) in a cradle with its lowest stave at z."""
    prof = [(0, 0), (r * 0.84, 0), (r, h * 0.35), (r, h * 0.65), (r * 0.84, h), (0, h)]
    hw = fdm_min(0.8, 1.1)
    rh = r * 0.84 - max(r * 0.18, fdm_pick(0.0, 0.8))            # sunk heads inside the chime
    m = [lathe(prof, seg=32)]
    for q in (0.12, 0.38, 0.62, 0.88):
        rr = float(np.interp(q, [0, .35, .65, 1], [r * .84, r, r, r * .84]))
        m.append(cyl(0, 0, q * h - hw / 2, rr + 0.3, hw, config.seg(32)))
    m = D(U(m), [cyl(0, 0, h - 0.5, rh, 2, config.seg(32))] + ([cyl(0, 0, -1, rh, 1.5, config.seg(32))] if lying else []))
    if not lying:
        return turn(m.translate((0, 0, z - 0.05)), x, y, ang)
    m = [m.translate((0, 0, -h / 2)).rotate((90, 0, 0)).translate((0, 0, z + r))]
    m += [Manifold.batch_hull([box(-r * 0.95, r * 0.95, q - 0.7, q + 0.7, z - 0.3, z + 0.3), box(-r * 0.8, r * 0.8, q - 0.7, q + 0.7, z + 0.6, z + 0.9)]) for q in (-h * 0.3, h * 0.3)]
    if tap:
        m += [cyl_y(0, z + r * 0.62, 0.6, -h / 2 - 1.5, -h / 2 + 1, 12), cyl(0, -h / 2 - 1.1, z + r * 0.62, 0.5, 1.4, 12)]
    return turn(U(m), x, y, ang)


def _bolt(x, y, z, r, L):
    """Rolled bolt of cloth along local Y with a spiral end."""
    m = cyl_y(x, z + r, r, y - L / 2, y + L / 2, config.seg(28))
    c = [cyl_y(x, z + r, r * 0.62, y - L / 2 - 1, y - L / 2 + 0.35, 24) - cyl_y(x, z + r, r * 0.36, y - L / 2 - 2, y - L / 2 + 2, 24)] if r > 1.2 and not config.FDM else []
    return D(m, c)


def _skull(x, y, z, r=1.7, ang=0.0):
    m = U([ball(0, 0, z + r * 1.15, r, (0.88, 1.1, 0.95)), Manifold.batch_hull([box(-r * 0.5, r * 0.5, -r * 1.05, 0, z - 0.1, z + 0.1), box(-r * 0.6, r * 0.6, -r * 0.95, 0, z + r * 0.8, z + r * 0.9)])])
    m = D(m, [ball(s * r * 0.4, -r * 1.0, z + r * 1.05, r * 0.3, seg=12) for s in (-1, 1)] + [ball(0, -r * 1.1, z + r * 0.55, r * 0.16 + 0.08, seg=10)])
    return turn(m, x, y, ang)


# ------------------------------------------------------------------ Cavern Bazaar
def _stall(w, style, motif):
    """Market stall, local frame: aisle side at y = 0, back screen at y = 11.4; the awning grows out of the
    back screen at 45 degrees, so it prints without supports. Counter top at PH + 10."""
    t = 1.4
    d = 11.4
    zb, zf = PH + 20.0, PH + 29.8
    back = box(-w / 2, w / 2, d - t, d, PH - 0.5, zb + 1.0)
    g = [box(x - 0.2, x + 0.2, d - 0.4, d + 1, PH - 1, zb + 3) for x in np.arange(-w / 2 + 3, w / 2 - 1, 3.2)]
    g += [box(x - 0.2, x + 0.2, 0, d - t + 0.35, PH - 1, zb + 3) for x in np.arange(-w / 2 + 3, w / 2 - 1, 3.2)]
    back = D(back, g if not config.FDM else [])
    rails = [box(-w / 2 - 0.3, w / 2 + 0.3, d - t - 0.3, d + 0.25, z, z + 1.4) for z in (PH + 3.0, PH + 16.6)]
    # awning: scalloped cloth, ridged along the slope
    aw = prism([(d, zb - 0.9), (d, zb + 1.0), (0.4, zf + 1.0), (-0.5, zf + 1.0), (-0.5, zf - 0.6), (0.4, zf - 0.6)][::-1], -w / 2 - 0.8, w / 2 + 0.8)
    m = [back, aw] + rails
    n = int(round(w / 3.6))
    p = (w + 1.6) / n
    for k in range(n):
        u = -w / 2 - 0.8 + (k + 0.5) * p
        m.append(prism([(d + 0.2, zb + 0.6), (d + 0.2, zb + 1.7), (0.4, zf + 1.6), (0.4, zf + 0.6)][::-1], u - p * 0.25, u + p * 0.25) if style != "plain" else box(u, u + 0.01, 0, 0.01, zf, zf + 0.01))
        m.append(Manifold.batch_hull([box(u - p / 2, u + p / 2, -0.5, 0.8, zf + 0.2, zf + 0.9), box(u - p / 2 + 0.05, u + p / 2 - 0.05, -0.5, 0.8, zf - 0.8, zf - 0.7), box(u - 0.6, u + 0.6, -0.5, 0.8, zf - 2.8, zf - 2.7)]))
    r = fdm_pick(0.85, 0.95)
    for s in (-1, 1):
        x = s * (w / 2 - 0.6)
        m += [cyl(x, 1.3, PH - 0.4, r, zf - PH + 0.4, 16), lathe([(0, 0), (r + 0.9, 0), (r + 0.9, 0.9), (r, 1.8), (0, 1.8)], x, 1.3, PH - 0.2, 16)]
        m.append(rod((x, 1.3, zf - 7.5), (x, 6.0, zf - 3.9), r * 0.8, 12))
    # counter
    c = [box(-w / 2 + 2.6, w / 2 - 2.6, 3.0, 7.2, PH - 0.4, PH + 8.8), box(-w / 2 + 1.9, w / 2 - 1.9, 2.3, 7.9, PH + 8.7, PH + 10.0)]
    pn = [pointed_shape(u, PH + 1.4, 3.0, 6.4, 2, 3.5, seg=48) for u in np.arange(-w / 2 + 5.4, w / 2 - 4.4, 4.4)]
    m += [D(U(c), pn)]
    if motif == "spider":
        m.append(spider(3.6, -0.8, 0.3).rotate((0, 0, 180)).translate((0, d, PH + 10)))
    elif motif == "crescent":
        m.append(crescent(3.4, -0.8, 0.3).rotate((0, 0, 180)).translate((0, d, PH + 10)))
    elif motif == "web":
        m.append(web_panel(w * 0.42, 12.4, PH + 4.2, d - 0.3, d + 0.7, spokes=9, rings=2, grow=0))
    else:
        m += [crystal(x, d + 0.1, PH + 4.6, 1.0, h, 0, 0, 0) for x, h in ((0, 11), (-2.8, 7.5), (2.8, 6.5))]
    return U(m)


def _lantern(x, y, z_top, z):
    """Lantern under a rib: chain, cap, crystal cage, pointed drop."""
    r = fdm_pick(0.5, 0.6)
    out = [cyl(x, y, z + 7.4, r, z_top - z - 7.0, 12)]
    out += [ball(x, y, q, r + 0.4, seg=12) for q in np.arange(z + 9.2, z_top - 0.5, 1.9)]
    out.append(lathe([(0, -1.8), (0.4, -1.8), (2.1, 0), (2.1, 0.9), (0, 0.9)], x, y, z, 24))
    out.append(lathe([(0, 5.2), (1.2, 4.9), (2.3, 5.8), (2.3, 6.4), (0.7, 7.8), (0, 7.8)], x, y, z, 24))
    out.append(cyl(x, y, z + 0.5, 1.2, 5.0, 6))
    out += [cyl(*polar(x, y, 1.75, 60 * k), z + 0.5, fdm_pick(0.35, 0.5), 5.6, 10) for k in range(6)] if not config.FDM else []
    return U(out)


def bazaar(seed=105):
    """Cavern Bazaar (#105), 3x2. One piece."""
    rng = np.random.default_rng(seed)
    n1, n2 = Noise3(2.6, seed), Noise3(1.1, seed + 1)
    disp = lambda X, Y, Z: 0.55 * n1(X, Y, Z * 0.6) + 0.2 * n2(X, Y, Z)
    ops = []
    ribs = ((-35.0, 47.0), (0.0, 51.0), (35.0, 45.0))
    for x, za in ribs:
        for s in (-1, 1):
            pts = [((x, s * 22.6, 0.0), 3.3), ((x, s * 21.8, 9.0), 2.5), ((x + 0.4, s * 20.0, 23.0), 2.2), ((x, s * 13.6, 34.5), 2.2), ((x, 0.0, za), 2.6)]
            ops += [("add", Displace(Cone(a, b, ra, rb), disp, 0.8), 1.0) for (a, ra), (b, rb) in zip(pts[:-1], pts[1:])]
        ops += [("add", spire(x + 0.3, -1.4, [(za - 1, 2.4), (za + 3, 1.5), (za + 7.5, 0.6)], seed, 5, 0.3), 1.0)]
    plate = cave_plate(3, 2, seed, flat=[(-38, 38, -12.4, 12.4)], ops=ops, puddles=[(33.0, -17.5, 2.8, 3.4)], spires=[(-34.6, 14.8, 7, 1.6), (-34.6, -16.0, 9, 1.8), (34.6, 15.4, 8, 1.6)])
    flags = []
    g = fdm_pick(0.35, 0.5)
    for i, y in enumerate(np.arange(-12.6, 13, 6.3)):
        flags.append(box(-37, 37, y - g / 2, y + g / 2, PH - 0.35, PH + 0.6))
        if y < 12:
            flags += [box(x - g / 2, x + g / 2, y, y + 6.3, PH - 0.35, PH + 0.6) for x in np.arange(-34 + 3.4 * (i % 2), 36, 6.8)]
    out = [D(plate, [U(flags) ^ box(-31.5, 31.5, -12.7, 12.7, 0, 9)])]
    zc = PH + 10.0
    back = lambda m, x: m.translate((x, 13.1, 0))
    front = lambda m, x: m.rotate((0, 0, 180)).translate((x, -13.1, 0))
    # 1 ore: lumps, ingots, crystals, a pick
    a = [_stall(26, "ribbed", "crystal"), heap(-6.6, 5.0, zc, 2.7, rng), heap(-0.8, 5.2, zc, 2.3, rng, 7, 1.1), crystals(4.0, 5.2, zc, 5, 5.5, rng, 0.9, 1.7)]
    for x, z in ((7.2, 0), (9.2, 0), (8.2, 1.25)):
        a.append(Manifold.batch_hull([box(x - 0.95, x + 0.95, 3.4, 6.8, zc - 0.1 + z, zc + z), box(x - 0.6, x + 0.6, 3.8, 6.4, zc + 1.2 + z, zc + 1.25 + z)]))
    a += [heap(-9.0, 0.6, PH, 2.2, rng, 7, 1.2), rod((10.6, 9.4, PH), (10.6, 9.4, PH + 14), fdm_pick(0.55, 0.65), 12),
          Manifold.batch_hull([box(8.0, 8.4, 9.1, 9.7, PH + 12.0, PH + 12.4), box(10.2, 11.0, 9.0, 10.0, PH + 13, PH + 14.4)]), Manifold.batch_hull([box(12.4, 12.8, 9.1, 9.7, PH + 12.0, PH + 12.4), box(10.2, 11.0, 9.0, 10.0, PH + 13, PH + 14.4)])]
    out.append(back(U(a), -17.4))
    # 2 fungus: baskets, pots, puffballs, bracket shelf
    b = [_stall(26, "ribbed", "web"), toadstool(-8.2, 5.2, zc, 3.4, 2.4, spots=rng), toadstool(-4.6, 4.4, zc, 2.2, 1.6), puffball(-1.4, 5.4, zc, 1.7), puffball(1.6, 4.4, zc, 1.2), trumpet(4.8, 5.2, zc, 4.6, 2.2), trumpet(8.4, 5.0, zc, 3.4, 1.8),
         basket(-9.4, 0.2, PH, 2.2, 3.6, "fungi"), basket(9.6, 0.4, PH, 2.4, 3.8, "fungi"), basket(-4.6, -0.2, PH, 1.9, 3.0, "fungi")]
    out.append(back(U(b), 17.4))
    # 3 cloth: bolts, folded stacks, a length draped over the counter
    c = [_stall(26, "ribbed", "spider")]
    for x, z in ((-8.6, 0), (-5.8, 0), (-3.0, 0), (-7.2, 2.35), (-4.4, 2.35), (-5.8, 4.7)):
        c.append(_bolt(x, 5.1, zc + z - 0.1, 1.42, 5.6))
    for k in range(4):
        c.append(Manifold.batch_hull([box(6.2, 10.4, 3.4, 6.8, zc - 0.1 + 1.25 * k, zc + 1.25 * k), box(6.0, 10.6, 3.2, 7.0, zc + 0.3 + 1.25 * k, zc + 0.8 + 1.25 * k), box(6.2, 10.4, 3.4, 6.8, zc + 1.1 + 1.25 * k, zc + 1.2 + 1.25 * k)]))
    c.append(U([box(-0.4, 4.8, 1.5, 7.0, zc - 0.1, zc + 0.8), box(-0.4, 4.8, 1.5, 2.6, PH + 2.2, zc + 0.8)] + [cyl(x, 1.6, PH + 2.2, 0.62, zc - PH - 1.9, 12) for x in (0.2, 1.7, 3.0, 4.2)]))
    out.append(front(U(c), -17.4))
    # 4 curiosities (narrower stall) and 5 the money changer's desk
    d = [_stall(17, "ribbed", "crescent"), _skull(-4.6, 4.6, zc, 1.5, 0), crystal(5.0, 4.8, zc, 1.1, 5.0, 8, 30), cyl(5.0, 4.8, zc - 0.1, 1.8, 0.8, 6),
         lathe([(0, 0), (1.3, 0), (1.3, 3.0), (0.8, 3.7), (0.95, 4.4), (0, 4.4)], -1.4, 5.2, zc - 0.05, 20), ball(1.9, 5.0, zc + 2.6, 1.55), lathe([(0, 0), (1.3, 0), (0.7, 0.8), (0.7, 1.4), (0, 1.4)], 1.9, 5.0, zc - 0.05, 20),
         urn(-6.6, 0.6, PH, 1.7, 5.0), chest(4.8, 0.6, PH, 0, 5.4, 3.4, 2.8)]
    out.append(front(U(d), 11.6))
    ex, ey = 27.0, -17.6
    r = fdm_pick(0.5, 0.65)
    e = [Manifold.batch_hull([box(ex - 4.6, ex + 4.6, ey - 2.4, ey + 2.4, PH + 8.0, PH + 9.4)]), box(ex - 4.0, ex - 2.0, ey - 2.0, ey + 2.0, PH - 0.4, PH + 8.2), box(ex + 2.0, ex + 4.0, ey - 2.0, ey + 2.0, PH - 0.4, PH + 8.2),
         box(ex - 3, ex + 3, ey - 1.8, ey - 0.6, PH - 0.4, PH + 8.2)]
    zt = PH + 9.4
    e += [lathe([(0, -0.1), (1.4, -0.1), (r + 0.1, 1.0), (r, 7.0), (0, 7.4)], ex - 1.6, ey + 0.3, zt, 20), box(ex - 4.6, ex + 1.4, ey + 0.3 - r, ey + 0.3 + r, zt + 6.0, zt + 7.1), ball(ex - 1.6, ey + 0.3, zt + 7.6, 0.8)]
    for q in (-2.6, 2.6):
        px = ex - 1.6 + q
        e += [lathe([(0, 1.2), (0.5, 1.2), (1.6, 2.2), (1.6, 2.7), (0, 2.7)], px, ey + 0.3, zt, 20), cyl(px, ey + 0.3, zt - 0.1, 0.6, 1.5, 12), cyl(px, ey + 0.3, zt + 2.5, r, 3.8, 12)]
    e += [cyl(ex + x, ey + y, zt - 0.05, 0.85, h, 20) for x, y, h in ((2.4, 1.3, 1.6), (3.6, 0.4, 2.6), (2.3, -0.9, 1.0), (3.7, -1.4, 1.8))]
    e += [stool(ex, ey - 4.8, PH, 5.0, 1.8), chest(ex + 5.6, ey + 6.4, PH, -90, 5.0, 3.2, 2.8)]
    out += e
    lan = [_lantern(x, 0.0, za - 1, z) for (x, za), z in zip(ribs, (31.5, 35.0, 31.0))]
    for x, za in ribs:
        lan += [_lantern(x, s * 11.8, 36.5, 24.5) for s in (-1, 1)] if x else [_lantern(x, s * 11.4, 38.0, 26.0) for s in (-1, 1)]
    out += lan + [fungi(-30.8, 22.0, PH + 0.2, rng, 4, 0.7)]
    return {"market": U(out) ^ box(-37.9, 37.9, -25.2, 25.2, 0, 200)}


# ------------------------------------------------------------------ Spider-Silk Weaver
def _loom(x, y, z, ang):
    """Upright loom: posts on sled feet, warp and cloth beams, warp strands, part-woven cloth with a web motif, shuttle."""
    w, h = 11.0, 18.0
    p = 1.5
    m = []
    for s in (-1, 1):
        a, b = sorted((s * w / 2, s * (w / 2 + p)))
        m += [box(a, b, -0.75, 0.75, z - 0.3, z + h), Manifold.batch_hull([box(a, b, -3.0, 3.0, z - 0.3, z + 0.9), box(a, b, -0.75, 0.75, z + 3.8, z + 3.9)]),
              Manifold.batch_hull([box(a, b, -0.75, 0.75, z + h - 0.1, z + h), box((a + b) / 2 - 0.4, (a + b) / 2 + 0.4, -0.3, 0.3, z + h + 1.8, z + h + 1.9)])]
    m += [cyl_x(0, z + 3.4, 1.25, -w / 2 - 0.1, w / 2 + 0.1, 24), cyl_x(0, z + h - 1.8, 1.35, -w / 2 - 0.1, w / 2 + 0.1, 24), box(-w / 2, w / 2, -0.7, 0.7, z + 10.6, z + 11.8)]
    t = fdm_pick(0.45, 0.6)
    cloth = box(-w / 2 + 0.9, w / 2 - 0.9, -t, t, z + 3.0, z + 10.8)
    if not config.FDM:
        cloth = D(cloth, [box(-w, w, s * t - 0.12, s * t + 0.12, q, q + 0.25) for s in (-1, 1) for q in np.arange(z + 5.0, z + 10.4, 0.9)])
    m += [cloth, spider(2.0, -t - 0.45, 0).translate((0, 0, z + 7.6))]
    sw, pitch = fdm_pick((0.8, 1.75), (1.1, 2.3))
    n = int((w - 1.8) / pitch)
    m += [box(-n * pitch / 2 + k * pitch - sw / 2, -n * pitch / 2 + k * pitch + sw / 2, -0.45, 0.45, z + 10.5, z + h - 1.6) for k in range(n + 1)]
    m.append(Manifold.batch_hull([box(-1.4, 1.4, -1.6, -0.6, z + fdm_pick(10.9, 10.5), z + 11.7), box(-2.6, 2.6, -1.2, -0.8, z + 11.0, z + 11.5)]))
    return turn(U(m), x, y, ang)


def spool(x, y, z, r=1.3, h=3.0, lying=False):
    e = fdm_pick(0.6, 1.2)
    m = lathe([(0, 0), (r, 0), (r, e), (r * 0.72, e + 0.2), (r * 0.86, h / 2), (r * 0.72, h - e - 0.2), (r, h - e), (r, h), (0, h)], 0, 0, 0, 24)
    return (m.rotate((90, 0, 0)).translate((x, y + h / 2, z + r)) if lying else m.translate((x, y, z - 0.05)))


def cocoon(x, y, z, r=1.5, h=5.0, ang=0.0, tilt=0.0):
    """Silk-wrapped bundle, spiral bands round a spindle."""
    m = [lathe([(0, 0), (r * 0.55, 0.0), (r * 0.95, h * 0.3), (r, h * 0.55), (r * 0.7, h * 0.85), (r * 0.25, h), (0, h)], 0, 0, 0, 24)]
    for k, q in enumerate((0.25, 0.45, 0.65)):
        rr = r * float(np.interp(q, [0, .3, .55, .85], [.55, .95, 1.0, .7]))
        m.append((cyl(0, 0, -0.45, rr + 0.22, 0.9, 24)).rotate((14 * (-1) ** k, 0, 0)).translate((0, 0, q * h)))
    return U(m).rotate((tilt, 0, 0)).rotate((0, 0, ang)).translate((x, y, z))


def giant_spider(x, y, z, s=1.0, ang=0.0):
    """Crouching giant spider (scenery), body radius about 3 s."""
    r = fdm_pick(0.6, 0.72)
    m = [ball(0, 2.8 * s, z + 3.3 * s, 2.9 * s, (0.9, 1.1, 0.9)), ball(0, -1.2 * s, z + 2.6 * s, 1.8 * s, (1, 1.1, 0.8)), ball(0, 1.0 * s, z + 1.0 * s, 1.5 * s, (1, 1.6, 1))]
    m += [ball(q * s, -2.9 * s, z + 3.1 * s, 0.42 * s + 0.1, seg=10) for q in (-0.75, 0.75)]
    m += [Manifold.batch_hull([ball(q * s * 0.6, -2.6 * s, z + 2.0 * s, 0.6, seg=10), ball(q * s * 0.5, -3.3 * s, z + 0.5, 0.45, seg=10)]) for q in (-1, 1)]
    for sx in (-1, 1):
        for ky, fy in ((-3.4, -5.2), (-1.4, -2.2), (0.8, 1.4), (3.0, 5.0)):
            a, k, f = (sx * 1.2 * s, (-1.2 + 0.3 * ky) * s, z + 2.6 * s), (sx * 3.6 * s, ky * s, z + 5.0 * s), (sx * 5.0 * s, fy * s, z + 0.1)
            m += [Manifold.batch_hull([ball(*a, r * 1.15, seg=12), ball(*k, r, seg=12)]), Manifold.batch_hull([ball(*k, r, seg=12), ball(*f, r * 0.85, seg=12)])]
    return turn(U(m), x, y, ang)


def _silk_rack(r_in, z, ang, cx, cy):
    """Open rack against a round wall: uprights and three shelves of spools and cocoons."""
    w, dep = 12.5, 4.4
    ya = -math.sqrt(r_in ** 2 - (w / 2) ** 2) + dep
    m = [box(s * (w / 2 - 0.7) - 0.7, s * (w / 2 - 0.7) + 0.7, -r_in - 0.5, ya, z - 0.3, z + 22) for s in (-1, 1)]
    b = fdm_pick(1.2, 1.4)
    for k, q in enumerate((3.0, 9.6, 16.2)):
        m.append(box(-w / 2, w / 2, -r_in - 0.5, ya, z + q, z + q + b))
        m.append(Manifold.batch_hull([box(-w / 2, w / 2, -r_in - 0.5, -r_in + 1.4, z + q - 2.4, z + q - 2.3), box(-w / 2, w / 2, -r_in - 0.5, ya - 0.6, z + q, z + q + 0.1)]))
    yy = ya - 1.7
    zz = z + 3.0 + b
    m += [spool(u, yy, zz, 1.35, 3.6) for u in (-3.9, -0.9, 2.1)] + [spool(4.4, yy, zz, 0.95, 2.6)]
    zz += 6.6
    m += [cocoon(u, yy, zz - 0.1, 1.35, 4.4) for u in (-3.6, 0.0, 3.6)]
    zz += 6.6
    m += [spool(u, yy + 0.1, zz - 0.1, 1.2, 3.0, True) for u in (-3.8, -1.3, 1.2)] + [spool(-2.55, yy + 0.1, zz + 1.8, 1.2, 3.0, True), cocoon(4.0, yy, zz - 0.1, 1.2, 3.8)]
    return turn(U(m) ^ cyl(0, 0, z - 2, r_in + 0.7, 40, 96), cx, cy, ang)


@make_room(("base", "roof"))
def silk_weaver(seed=106):
    """Spider-Silk Weaver (#106), 2x2. Pieces: base, roof."""
    rng = np.random.default_rng(seed)
    cx, cy, ZW = 0.0, 3.4, 40.0
    pf = [(0, 21.3), (5, 20.4), (ZW, 19.6)]
    R = lambda z: float(np.interp(z, *zip(*pf)))
    plate = cave_plate(2, 2, seed, flat=[(0, -20, 6)], spires=[(-22, -21.5, 11, 2.1), (-17.5, -23.0, 6, 1.4), (22.6, -20.8, 8, 1.8), (22.0, 22.4, 10, 2.0), (-22.4, 22.6, 7, 1.7)], puddles=[(15.4, -20.8, 3.8, 2.4)])
    body = rock([("add", spire(cx, cy, pf, seed, 17, 0.8), 0.0)])
    r0, r1 = R(PH) - 3.4, R(ZW) - 3.0
    ps, pc = portal(12.0, 31.0, cy - R(2) - 1.3, cy - 12.0, crest="none")
    fr, cu = [ps], [pc]
    webs = []
    for a in (55, 125, 180, -125, -55):
        w, h, z = 6.4, 19.0, 14.0
        fr.append(turn(pointed_shape(0, z, w, h, -R(z) - 0.9, -R(z) + 5, grow=1.5), cx, cy, a))
        fr.append(turn(Manifold.batch_hull([box(-w / 2 - 2.2, w / 2 + 2.2, -R(z) - 1.6, -R(z) + 3, z - 1.7, z + 0.05), box(-w / 2 - 1.4, w / 2 + 1.4, -R(z) + 1.2, -R(z) + 3, z - 4.4, z - 4.3)]), cx, cy, a))
        cu.append(turn(pointed_shape(0, z, w, h, -R(z) - 5, -R(z) + 8), cx, cy, a))
        webs.append(turn(web_panel(w, h, z, -R(z) + 0.6, -R(z) + 1.9, spokes=9, rings=3), cx, cy, a))
    base = D(U([body, plate] + fr), [room(cx, cy, r0, PH, r1, ZW + 1, 16, 0.5), seat_cut(cx, cy, r1, ZW), paving(cx, cy, r0, PH, rng)] + cu)
    sg = [cyl_y(0, 38.0 - 0.6, 3.4, cy - R(38) - 0.6, cy - R(38) + 2, 48) ^ box(-9, 9, -40, 0, 0, ZW), spider(2.2, cy - R(38) - 1.4, cy - R(38)).translate((0, 0, 37.0)) ^ box(-9, 9, -40, 0, 0, ZW)]
    # pen: low walls, a barred grating with a web across it, the spinner and an egg sac
    px0, px1, py0, py1, hp = 2.4, 15.0, 5.6, 18.4, 10.0
    pen = [box(px0 - 1.6, px0, py0 - 1.6, cy + r0 + 1, PH - 0.3, PH + hp), box(px0 - 1.6, cx + r0 + 1, py0 - 1.6, py0, PH - 0.3, PH + hp), box(px0 - 1.9, cx + r0 + 1, py0 - 1.9, py0 + 0.3, PH + hp - 0.1, PH + hp + 1.0), box(px0 - 1.9, px0 + 0.3, py0 - 1.9, cy + r0 + 1, PH + hp - 0.1, PH + hp + 1.0)]
    u, gw, gh = (px0 + 13.4) / 2, 9.0, 8.4
    op = pointed_shape(u, PH + 1.0, gw, gh, py0 - 4, py0 + 2)
    pen = [D(U(pen), [op]) ^ cyl(cx, cy, 0, r0 + 0.8, 60, 96)]
    pen += [box(q - 0.55, q + 0.55, py0 - 0.9, py0 - 0.1, PH + 0.5, PH + 9.4) ^ pointed_shape(u, PH + 0.5, gw, gh + 0.5, py0 - 4, py0 + 2, grow=0.4) for q in np.linspace(u - 3.2, u + 3.2, 3)]
    pen.append(web_panel(gw, gh, PH + 1.0, py0 - fdm_pick(1.9, 2.2), py0 - 0.8, u=u, spokes=8, rings=2, hub=PH + 4.4))
    pen += [giant_spider(8.0, 10.6, PH, 0.85, 20), ball(13.0, 8.0, PH + 1.5, 1.9), cocoon(4.4, 16.6, PH - 0.1, 1.3, 4.6)]
    inside = pen + webs + [_loom(-6.4, 6.4, PH, -30), stool(-8.6, 1.0, PH, 5.0, 1.9), _silk_rack(r0 + 0.2, PH, -90, cx, cy),
                           basket(9.8, -3.4, PH, 2.4, 3.6), spool(-3.6, 15.6, PH, 1.7, 4.2), spool(-0.4, 17.0, PH, 1.4, 3.4), cocoon(12.8, 0.4, PH - 0.1, 1.5, 5.2)]
    grow = [glow_lamp(-9.8, -22.2, PH), crystals(22.4, -8.0, PH, 5, 7, rng, 1.1), fungi(-21.6, -12.2, PH + 0.2, rng, 4, 0.9), path([(0, -21.0), (1.4, -23.4)], rng), cocoon(9.2, -21.4, PH - 0.1, 1.6, 5.4), cocoon(11.0, -23.0, PH - 0.1, 1.2, 4.0)]
    grow += [bracket(*polar(cx, cy, R(z) + 0.4, a), z, r, a) for a, z, r in ((90, 16, 2.4), (95, 11, 1.9), (-90, 24, 2.4), (-84, 19.5, 1.9), (152, 12, 2.2), (-152, 28, 2.2), (30, 27, 2.0))]
    lim = box(-25.2, 25.2, -25.2, 25.2, 0, 200)
    base = U([base] + sg + inside + grow) ^ lim

    # ---- roof: fluted cone, its vent closed by a conical web
    zr = ZW + 17.0
    prof = [(ZW, 19.6), (ZW + 4, 19.2), (zr - 2, 9.6), (zr, 9.2)]
    r = rock([("add", spire(cx, cy, prof, seed + 3, 17, 0.8), 0.0)])
    b = r1 - 2.2
    r = D(U([r, seat_plug(cx, cy, r1, ZW), lathe([(0, 0), (9.6, 0), (9.6, 1.5), (0, 1.5)], cx, cy, zr - 0.8, 64)]), [lathe([(0, 0), (b, 0), (b, 4.0), (6.8, 4.0 + (b - 6.8) * 1.62), (6.8, 40), (0, 40)], cx, cy, ZW - 3.1, 64)])
    s = fdm_pick(0.55, 0.65)
    zv, H = zr + 0.2, 7.6
    pt = lambda q, a: (*polar(cx, cy, 8.0 * (1 - q) + 0.2, a), zv + H * q)
    vent = [ball(cx, cy, zv + H, 1.5), crescent(1.9, -0.8, 0.8).translate((cx, cy, zv + H + 2.4))]
    n = 9
    for k in range(n):
        a0, a1 = 360 * k / n, 360 * (k + 1) / n
        vent.append(rod(pt(0, a0), pt(1, a0), s, 10))
        for q in (0.3, 0.62):
            mid = tuple((np.array(pt(q, a0)) + np.array(pt(q, a1))) / 2 + np.array([0, 0, 0.7]))
            vent += [Manifold.batch_hull([ball(*pt(q, a), s, seg=10), ball(*mid, s, seg=10)]) for a in (a0, a1)]
    dress = []
    rr = lambda z: float(np.interp(z, *zip(*prof)))
    for a in range(36, 360, 72):                                 # carved web straps down the slope
        pts = [(rr(z) + 0.6, z) for z in np.linspace(ZW + 4.4, zr - 1, 6)]
        dress.append(turn(U([Manifold.batch_hull([box(-0.9, 0.9, -r0_ - 0.6, -r0_ + 1.4, z0, z0 + 0.02), box(-0.9, 0.9, -r1_ - 0.6, -r1_ + 1.4, z1, z1 + 0.02)]) for (r0_, z0), (r1_, z1) in zip(pts[:-1], pts[1:])]), cx, cy, a))
    roof = foot(U([r] + vent + dress), cx, cy, R(ZW), ZW)
    return {"base": base, "roof": roof ^ lim}


silk_weaver.open_view = (("roof",),)


# ------------------------------------------------------------------ Glowcap Tavern
def _sign(x, y, z):
    """Post with a braced arm and a hanging board: a glowcap over a crescent, rays round it, on both faces."""
    r = fdm_pick(0.95, 1.05)
    m = [cyl(0, 0, z - 0.5, r + 0.2, 27.5, 16), lathe([(0, -0.4), (2.4, -0.4), (1.6, 1.8), (r, 3.6), (0, 3.6)], 0, 0, z, 20), lathe([(0, 0), (1.5, 0), (0.3, 2.6), (0, 2.6)], 0, 0, z + 26.6, 16),
         box(0, 10.6, -0.7, 0.7, z + 23.0, z + 24.4), rod((0, 0, z + 17.0), (6.2, 0, z + 23.4), 0.75, 12)]
    b = Manifold.batch_hull([box(2.6, 10.2, -0.6, 0.6, z + 20.0, z + 20.6), box(2.6, 10.2, -0.6, 0.6, z + 14.0, z + 14.1), box(5.8, 7.0, -0.6, 0.6, z + 10.4, z + 10.5)])
    m += [b] + [box(q - 0.5, q + 0.5, -0.5, 0.5, z + 20.4, z + 23.2) for q in (3.8, 9.0)]
    for s in (-1, 1):
        ya, yb = sorted((s * 0.4, s * 1.15))
        m += [(cyl_y(6.4, z + 15.8, 2.5, ya, yb, 32) ^ box(0, 12, -3, 3, z + 15.8, z + 30)), box(5.8, 7.0, ya, yb, z + 12.6, z + 16.0)]
        m += [cyl_y(6.4 + q, z + 15.0 - 0.2 * abs(q), 0.45, ya, yb, 10) for q in (-2.1, 2.1)]
    return turn(U(m), x, y, 0)


def tavern(seed=107):
    """Glowcap Tavern (#107), 3x2. Pieces: base, cap."""
    rng = np.random.default_rng(seed)
    cx, cy, ZW = -12.6, 1.0, 40.0
    pf = [(0, 21.8), (5, 20.2), (20, 18.9), (ZW, 18.4)]
    R = lambda z: float(np.interp(z, *zip(*pf)))
    # beer garden: a low rock wall round the east side
    nz = Noise3(2.4, seed + 4)
    disp = lambda X, Y, Z: 0.5 * nz(X, Y, Z)
    wall = []
    pts = [(9.0, 21.5), (20.0, 22.6), (31.0, 22.0), (35.2, 14.0), (35.6, 2.0), (35.0, -10.0)]
    for (xa, ya), (xb, yb) in zip(pts[:-1], pts[1:]):
        for z in (2.0, 5.6):
            wall.append(("add", Displace(Cone((xa, ya, z), (xb, yb, z), 2.0, 1.9), disp, 0.5), 1.2))
    wall += [("add", spire(x, y, [(0, 3.4), (3, 2.6), (h * 0.6, 1.5), (h, 0.6)], seed + i, 5, 0.4), 1.0) for i, (x, y, h) in enumerate([(31.6, 21.6, 17), (35.0, -11.0, 13), (35.4, 8.0, 12), (20.5, 22.4, 12)])]
    plate = cave_plate(3, 2, seed, flat=[(cx, -20, 7), (23, 6, 11)], ops=wall, spires=[(-35.6, -22.8, 12, 2.2), (-30.4, -23.4, 6, 1.5), (-35.6, 22.8, 9, 2.0)], puddles=[(28.0, -19.6, 6.0, 3.4)])
    body = rock([("add", spire(cx, cy, pf, seed, 21, 0.8), 0.0)])
    r0, r1 = R(PH) - 3.6, R(ZW) - 3.0
    ps, pc = portal(12.0, 31.0, cy - R(2) - 1.0, cy - 12.0, u=cx, crest="crescent")
    fr, cu = [ps], [pc]
    pdoor, pdc = portal(10.5, 30.0, -R(2) - 0.6, -12.0, crest="none")                                 # side door to the garden
    fr.append(turn(pdoor, cx, cy, 90))
    cu.append(turn(pdc, cx, cy, 90))
    for a, z in ((48, 15), (-48, 15), (-95, 15), (135, 18), (-140, 18)):
        f, c = lancet(cx, cy, a, z, 5.0, 15.0, R(z) + 0.8, R(z) - 6, bar=True, slope=0.02)
        fr.append(f)
        cu.append(c)
    base = D(U([body, plate] + fr), [room(cx, cy, r0, PH, r1, ZW + 1, 18, 0.5), seat_cut(cx, cy, r1, ZW), paving(cx, cy, r0, PH, rng)] + cu)
    # bar along the back with casks behind it
    def arc(ri, ro, z0, z1, a0, a1):
        ring = cyl(0, 0, z0, ro, z1 - z0, 96) - cyl(0, 0, z0 - 1, ri, z1 - z0 + 2, 96)
        k = [polar(0, 0, 40, a0 + (a1 - a0) * i / 10) for i in range(11)]
        return (ring ^ prism([(0, 0)] + k, z0 - 1, z1 + 1, A=np.eye(3))).translate((cx, cy, 0))
    bar = [arc(6.6, 9.0, PH - 0.3, PH + 8.6, 148, 252), arc(5.9, 9.4, PH + 8.5, PH + 9.9, 146, 254)]
    bar = [D(U(bar), [turn(pointed_shape(0, PH + 1.4, 1.9, 6.0, -7.2, -4), cx, cy, a) for a in range(161, 245, 26)])]
    zb = PH + 9.9
    bar += [lathe([(0, -0.1), (0.8, -0.1), (0.95, 1.9), (0, 1.9)], *polar(cx, cy, 7.6, a), zb, 16) for a in (160, 172, 236)] + [lathe([(0, -0.1), (1.0, -0.1), (1.0, 2.0), (0.5, 3.0), (0.5, 4.0), (0, 4.0)], *polar(cx, cy, 7.8, a), zb, 16) for a in (200, 215)]
    for a in (172, 200, 228):
        x, y = polar(cx, cy, r0 - 2.6, a)
        bar.append(turn(Manifold.batch_hull([box(-3.0, 3.0, -2.6, 3.2, PH - 0.3, PH + 7.0)]), x, y, a))
        bar += [cask(x, y, PH + 6.9, 2.6, 6.4, a + 180, True, True)]
    x, y = polar(cx, cy, r0 - 2.6, 146)
    bar += [cask(x, y, PH, 2.5, 7.0)]
    inside = bar + [table(cx - 7.6, cy - 6.0, PH, 3.9, 8.4), table(cx + 6.6, cy - 6.4, PH, 3.9, 8.4)]
    inside += [stool(cx + a, cy + b, PH, 5.0, 1.8) for a, b in ((-12.6, -3.6), (-2.6, -3.4), (-6.6, 0.4), (1.6, -3.8), (10.2, -1.6), (6.6, -12.0), (-7.8, -11.8))]
    # garden: third table under a tall glowcap, casks, lamp
    gx, gy = 22.0, 5.0
    garden = [table(gx, gy, PH, 4.6, 8.4)] + [stool(*polar(gx, gy, 8.0, a), PH, 5.0, 1.9) for a in (15, 130, 250)]
    garden += [toadstool(30.0, 15.4, PH, 27.0, 7.4, 1.9, spots=rng, seg=64), toadstool(25.0, 18.0, PH, 12.0, 4.0, 1.2, spots=rng, seg=48), cask(13.8, 17.4, PH, 2.7, 7.2), cask(19.0, 18.2, PH, 2.4, 6.4), cask(14.4, 11.6, PH, 2.2, 5.6, 40)]
    garden += [_sign(8.6, -21.4, PH), glow_lamp(-25.6, -21.6, PH), fungi(18.4, -21.0, PH + 0.2, rng, 3, 1.1), crystals(-35.0, 14.6, PH, 5, 8, rng, 1.2), fungi(-19.6, 22.0, PH + 0.2, rng, 3, 0.95), path([(cx, -20.8), (cx + 1.4, -23.4), (13.0, -8.0), (17.6, -5.0), (22.8, -7.6)], rng), glow_lamp(27.8, -9.4, PH)]
    garden += [bracket(*polar(cx, cy, R(z) + 0.4, a), z, r, a) for a, z, r in ((-70, 26, 2.6), (-66, 21, 2.0), (180, 24, 2.8), (174, 18.5, 2.2), (186, 14, 1.8), (-118, 30, 2.4), (110, 33, 2.2), (28, 29, 2.0))]
    lim = box(-37.9, 37.9, -25.2, 25.2, 0, 200)
    base = U([base] + inside + garden) ^ lim

    # ---- cap
    rc = 23.8
    ra = R(ZW) + 0.5
    zr = ZW + rc - ra
    dome = [(0, zr + 21.0), (rc * 0.14, zr + 20.8), (rc * 0.36, zr + 19.0), (rc * 0.6, zr + 15.6), (rc * 0.8, zr + 10.8), (rc * 0.93, zr + 5.6), (rc, zr + 1.6), (rc, zr)]
    b = r1 - 2.4
    cap = lathe([(0, ZW)] + [(ra, ZW)] + dome[::-1], cx, cy, 0, 160)
    cap = U([cap, seat_plug(cx, cy, r1, ZW)])
    n = 56
    if not config.FDM:                                             # gills
        g = lathe([(ra + 0.6, ZW - 1), (rc + 1, zr - 1.4), (rc + 1, zr + 0.55), (ra + 0.6, ZW + 0.95)], cx, cy, 0, 96)
        cap = D(cap, [U([turn(box(-0.32, 0.32, -rc - 2, -ra, ZW - 2, zr + 2), cx, cy, 360 * k / n) for k in range(n)]) ^ g])
    cap = D(cap, [lathe([(0, 0), (b, 0), (b, 5.0), (0.1, 5.0 + b * 1.15), (0, 5.0 + b * 1.15)], cx, cy, ZW - 3.1, 96)])
    dq, dz = [q for q, _ in dome[::-1]], [z for _, z in dome[::-1]]
    zat = lambda q: float(np.interp(q, dq[::-1], dz[::-1]))
    spots = []
    for ring, m, s in ((0.94, 11, 1.7), (0.74, 9, 2.3), (0.46, 6, 2.6), (0.12, 1, 2.6)):
        for k in range(m):
            q = rc * ring * rng.uniform(0.97, 1.01)
            px, py = polar(cx, cy, q, 360 * k / m + 25 * ring * 10 + rng.uniform(-6, 6))
            spots.append(ball(px, py, zat(q) - 0.3, s * rng.uniform(0.75, 1.15), (1, 1, 0.7)))
    chim = [lathe([(0, 0), (2.4, 0), (1.9, 6.0), (3.0, 7.1), (3.0, 8.4), (1.7, 8.4), (1.7, 5.4), (0, 5.4)], cx + 8.6, cy + 6.0, zat(12.6) + 1.0, 32), cyl(cx + 8.6, cy + 6.0, zat(12.6) - 4, 2.4, 5.2, 32)]
    return {"base": base, "cap": U([cap] + spots + chim) ^ lim}


tavern.open_view = (("cap",),)

UD_MARKET = {
    "ud_bazaar": ("Cavern Bazaar", (3, 2), bazaar),
    "ud_silk_weaver": ("Spider-Silk Weaver", (2, 2), silk_weaver),
    "ud_inn": ("Glowcap Tavern", (3, 2), tavern),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/ud_market.py",
#  "items": [
#   {"id": "village:ud_bazaar", "name": "Cavern Bazaar", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/ud_bazaar.jpg", "function": "bazaar",
#    "tags": {
#     "environment": ["caves", "underdark", "urban"],
#     "set": ["underdark"]}},
#   {"id": "village:ud_inn", "name": "Glowcap Tavern", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/ud_inn.jpg", "function": "tavern",
#    "tags": {
#     "environment": ["underdark", "urban"],
#     "set": ["underdark"]}},
#   {"id": "village:ud_silk_weaver", "name": "Spider-Silk Weaver", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/ud_silk_weaver.jpg", "function": "silk_weaver",
#    "tags": {
#     "environment": ["underdark", "urban"],
#     "set": ["underdark"]}}
#  ]}
# ///
