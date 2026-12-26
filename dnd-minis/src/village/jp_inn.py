"""Japan-Inspired Village (#230): Inn (#239, `jp_inn`, 3x2).

A two-storey timber-and-plaster travellers' inn on a stone footing over a packed-earth plate, under a
removable round-tile hip-and-gable roof with lifted corners (curved roof kit, vkit_hip.hip_roof,
#136). Ground storey: a curtained entrance (three-panel split curtain, `jp_shop._curtain`) under a
heavy lintel, two paper lanterns hanging from bracket arms either side of it, a standing box lantern
on legs and a stepping stone in the street, lattice windows. Inside: an earth-floor entry with a shoe
stone, a raised plank floor with an edge beam, a reception counter with a ledger and a bell, a chest
staircase up the back wall, a low table with cushions and a floor lamp. Upper storey (removable, lip):
the front opens across lattice screens slid aside onto a cantilevered balcony with a railing (posts,
three rails, capped end posts; 45-degree underside), lattice windows on the other faces, tatami floor
divided into two guest rooms by a partition, bedding rolls, low tables and a lamp. Detail pass (#566):
the counter, a shelf and the lamp moved to the back wall where the open view shows them; a nine-step
staircase rising to a railed hatch in the upper floor; balusters and 45-degree brackets on the balcony;
raised abstract marks on the lanterns and a vertical sign board beside the entrance; a pent roof on
brackets along the back over stacked firewood; a street bench with a bundle, a travel chest and a straw
hat. Three pieces:
walls, upper and roof. Original design; not a copy of a specific building."""
import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.jp_farmhouse import _pits
from village.jp_shop import _curtain
from village.vkit import FLOOR, T, D, U, box, cyl, cyl_x, cyl_y, floorboards, lip_frame, on_face, prism, rod, shell
from village.vkit_fit import make_room
from village.vkit_hip import gable_outline, hip_roof
from village.vkit_masonry import lattice_screen, plaster_timber_texture, shoji_panel

W_, D_ = 54.0, 30.0                    # storey footprint
H1, H2 = 38.0, 19.0                    # ground and upper storey wall heights
CX, CY = 0.0, 4.0                      # house centre (street to the front, -Y)
HX, HY = 38.1 - 0.3, 25.4 - 0.3
OE = 5.0
DU, DW = -9.0, 12.0                    # entrance: face-local centre, width
BAL = 4.0                              # balcony depth
Z_R = FLOOR + 3.0                      # raised floor inside


def _za():
    return fdm_pick(1.2, 1.8)


def _glyphs(u0, u1, z0, z1, y_face, n=3):
    """Face-local raised abstract brush marks (not real characters) in a column of n cells on a
    surface at depth y_face facing -y: each cell a short vertical stroke and two offset bars. The
    strokes reach 1 mm into the surface behind them."""
    sw = fdm_min(0.45, 1.0)
    rel = fdm_pick(0.3, 0.5)
    hc = (z1 - z0) / n
    uc = (u0 + u1) / 2
    wu = u1 - u0
    out = []
    for i in range(n):
        zc = z1 - (i + 0.5) * hc
        du = 0.12 * wu * (-1) ** i
        out.append(box(uc + du - sw / 2, uc + du + sw / 2, y_face - rel, y_face + 1.0, zc - 0.38 * hc, zc + 0.38 * hc))
        out.append(box(u0 + 0.15 * wu, u1 - 0.25 * wu, y_face - rel, y_face + 1.0, zc + 0.15 * hc, zc + 0.15 * hc + sw))
        out.append(box(u0 + 0.3 * wu, u1 - 0.12 * wu, y_face - rel, y_face + 1.0, zc - 0.25 * hc, zc - 0.25 * hc + sw))
    return U(out)


def _paper_lantern(x, z_arm):
    """Face-local hanging paper lantern on a bracket arm: a barrel with rib rings and dark caps, the
    bottom cap a 45-degree cone so it prints without support."""
    yl = -4.2
    arm = box(x - 0.5, x + 0.5, yl - 0.6, 0.05, z_arm, z_arm + fdm_min(1.0, 1.2))
    brace = rod((x, -0.2, z_arm - 3.0), (x, yl + 1.0, z_arm + 0.3), config.r_haft(0.45), 10)
    cord = cyl(x, yl, z_arm - 1.4, config.r_haft(0.4), 1.5, 10)
    zt = z_arm - 1.3
    top = cyl(x, yl, zt - 0.9, 1.3, 0.9, config.seg(32))
    body = Manifold.sphere(1.0, config.seg(40)).scale((2.0, 2.0, 3.0)).translate((x, yl, zt - 3.8)) ^ \
        box(x - 3, x + 3, yl - 3, yl + 3, zt - 6.4, zt - 0.8)
    ribs = [cyl(x, yl, z, 2.0 * np.sqrt(max(0.0, 1 - ((z - (zt - 3.8)) / 3.0) ** 2)) + fdm_pick(0.15, 0.35),
                fdm_min(0.4, 1.0), config.seg(40)) for z in (zt - 2.2, zt - 3.8, zt - 5.4)]
    bot = cyl(x, yl, zt - 7.6, 0.3, 1.3, config.seg(32), r2=1.5)
    marks = [] if config.FDM else [_glyphs(x - 0.9, x + 0.9, zt - 5.0, zt - 2.6, yl - 1.95, n=2)]
    return U([arm, brace, cord, top, body, bot] + ribs + marks)


def _box_lantern(x, y, za):
    """Standing box lantern on four legs: a paper box with a lattice face, a roof cap and a foot board."""
    legs = [box(x + sx * 1.6 - 0.45, x + sx * 1.6 + 0.45, y + sy * 1.6 - 0.45, y + sy * 1.6 + 0.45, 0, za + 4.0)
            for sx in (-1, 1) for sy in (-1, 1)]
    foot = box(x - 2.1, x + 2.1, y - 2.1, y + 2.1, za + 1.2, za + 2.0)
    body = box(x - 2.0, x + 2.0, y - 2.0, y + 2.0, za + 3.9, za + 10.0)
    dep = fdm_pick(0.35, 0.5)
    panes = []
    for z0 in (za + 4.6, za + 7.4):
        panes.append(box(x - 1.4, x - 0.15, y - 2.1, y - 2.0 + dep, z0, z0 + 2.3))
        panes.append(box(x + 0.15, x + 1.4, y - 2.1, y - 2.0 + dep, z0, z0 + 2.3))
    cap = box(x - 2.5, x + 2.5, y - 2.5, y + 2.5, za + 10.0, za + 10.8) + \
        Manifold.batch_hull([box(x - 2.5, x + 2.5, y - 2.5, y + 2.5, za + 10.8, za + 10.81), box(x - 0.6, x + 0.6, y - 0.6, y + 0.6, za + 12.4, za + 12.6)])
    return U(legs + [foot, D(body, panes), cap])


def _interior(rng):
    w, d = W_, D_
    ix0, ix1, iy0, iy1 = -w / 2 + T, w / 2 - T, -d / 2 + T, d / 2 - T
    ye = iy0 + 8.0                                              # edge of the earth-floor entry
    raised = box(ix0 - 0.1, ix1 + 0.1, ye, iy1 + 0.1, FLOOR - 0.2, Z_R)
    g = fdm_pick(0.34, 0.6)
    raised = D(raised, [box(x - g / 2, x + g / 2, ye - 1, iy1 + 1, Z_R - 0.3, Z_R + 1) for x in np.arange(ix0 + 2.6, ix1, 2.6)])
    beam = box(ix0 - 0.1, ix1 + 0.1, ye - 0.3, ye + fdm_min(1.0, 1.2), FLOOR, Z_R + 0.3)
    shoe = box(DU - 4.0, DU + 4.0, ye - 3.0, ye, FLOOR - 0.1, FLOOR + 1.6)
    parts = [raised, beam, shoe]
    # chest staircase along the back wall rising to the left; the top tread stays 0.5 mm under the
    # upper storey's locating lip
    sx1, n, sw = -2.0, 9, 2.4
    rise = (35.0 - Z_R) / n
    for k in range(n):
        x0 = sx1 - (k + 1) * sw
        parts.append(box(x0, sx1 - k * sw if k == 0 else x0 + sw, iy1 - 6.0, iy1 + 0.1, Z_R - 0.1, Z_R + rise * (k + 1)))
    pulls = [Manifold.cylinder(0.7, 0.55, 0.55, config.seg(16)).rotate((90, 0, 0)).translate((sx1 - (k + 0.5) * sw, iy1 - 5.95, Z_R + rise * (k + 0.5)))
             for k in range(n)]
    parts += pulls
    # reception counter against the back wall right of the stairs, with a ledger, a hand bell and a
    # shelf above it
    cx0, cx1 = 4.0, 16.0
    cy0, cy1 = iy1 - 4.5, iy1 - 1.5
    counter = box(cx0, cx1, cy0, cy1, Z_R - 0.1, Z_R + 6.0)
    counter = D(counter, [box(x - g / 2, x + g / 2, cy0 - 0.3, cy0 + 0.3, Z_R + 0.6, Z_R + 5.4) for x in np.arange(cx0 + 2.0, cx1 - 1.0, 2.0)])
    top = box(cx0 - 0.5, cx1 + 0.5, cy0 - 0.5, cy1 + 0.5, Z_R + 6.0, Z_R + 6.0 + fdm_min(0.8, 1.2))
    ledger = box(cx0 + 2.0, cx0 + 5.0, cy0 + 0.4, cy0 + 2.6, Z_R + 6.7, Z_R + 7.4)
    bell = cyl(cx1 - 2.0, cy0 + 1.5, Z_R + 6.7, 0.9, 1.2, config.seg(24), r2=0.5) + Manifold.sphere(0.45, 12).translate((cx1 - 2.0, cy0 + 1.5, Z_R + 8.0))
    shelf = box(cx0, cx1, iy1 - 1.2, iy1 + 0.01, Z_R + 13.0, Z_R + 13.0 + fdm_min(0.8, 1.2))
    jars = [box(x - 0.8, x + 0.8, iy1 - 1.1, iy1 - 0.1, Z_R + 13.0 + fdm_min(0.8, 1.2) - 0.05, Z_R + 14.8 + fdm_min(0.8, 1.2)) for x in (cx0 + 2.0, cx0 + 5.5, cx1 - 2.5)]
    parts += [counter, top, ledger, bell, shelf] + jars
    # low table with a cushion, and a floor lamp in the back corner
    tx, ty = 14.0, ye + 6.5
    parts.append(box(tx - 3.5, tx + 3.5, ty - 2.5, ty + 2.5, Z_R + 2.2, Z_R + 2.2 + fdm_min(0.8, 1.2)))
    parts += [box(tx + sx * 3.0 - 0.5, tx + sx * 3.0 + 0.5, ty - 2.0, ty + 2.0, Z_R - 0.1, Z_R + 2.3) for sx in (-1, 1)]
    parts.append(box(tx - 1.6, tx + 1.6, ty - 6.1, ty - 2.9, Z_R - 0.1, Z_R + 0.9))
    lx, ly = ix1 - 2.5, iy1 - 2.5
    parts.append(box(lx - 1.4, lx + 1.4, ly - 1.4, ly + 1.4, Z_R - 0.1, Z_R + 6.0) + box(lx - 1.7, lx + 1.7, ly - 1.7, ly + 1.7, Z_R + 6.0, Z_R + 6.6))
    return U(parts)


def _walls(rng):
    w, d = W_, D_
    za = _za()
    plate = box(-HX, HX, -HY, HY, 0, za) - _pits(-HX + 0.5, HX - 0.5, -HY + 0.5, HY - 0.5, za, rng, density=0.12)
    zf0 = za + 2.0 - FLOOR
    footing = box(-w / 2 - 0.7, w / 2 + 0.7, -d / 2 - 0.7, d / 2 + 0.7, 0.4, za + 2.0).translate((CX, CY, 0))
    body = shell(w, d, H1, floor=FLOOR)
    door = box(DU - DW / 2, DU + DW / 2, -0.1, T + 0.1, FLOOR, FLOOR + 30.5)
    wins = {"front": [(13.0, 14.0)], "back": [(-15.0, 8.0), (15.0, 8.0)], "left": [(0.0, 8.0)], "right": [(0.0, 8.0)]}
    adds = []
    for face in ("front", "right", "back", "left"):
        L = w if face in ("front", "back") else d
        cuts = [box(u - ww / 2, u + ww / 2, -0.1, T + 0.1, 16.0, 25.0) for u, ww in wins[face]]
        if face == "front":
            cuts.append(door)
        for c in cuts:
            body = body - on_face(c, face, w, d)
        adds.append(on_face(plaster_timber_texture(L, FLOOR, H1, cuts=cuts, post_pitch=9.0, tie=0.62), face, w, d))
        for u, ww in wins[face]:
            fr = box(u - ww / 2 - 1.0, u + ww / 2 + 1.0, -fdm_min(0.8, 1.2), 0.05, 15.0, 26.0) - box(u - ww / 2, u + ww / 2, -2, 1, 16.0, 25.0)
            adds += [on_face(lattice_screen(u, 16.0, ww, 9.0), face, w, d), on_face(fr, face, w, d)]
    bw = fdm_pick(1.6, 1.8)
    front = [box(DU - DW / 2 - 1.2, DU + DW / 2 + 1.2, -0.9, T, FLOOR + 30.5, FLOOR + 33.0)]
    front += [box(DU + s * (DW / 2 + bw / 2) - bw / 2 - 0.2, DU + s * (DW / 2 + bw / 2) + bw / 2 + 0.2, -0.9, T, FLOOR, FLOOR + 30.6) for s in (-1, 1)]
    front.append(_curtain(DU - DW / 2 + 0.2, DU + DW / 2 - 0.2, FLOOR + 29.0, drop=12.0, panels=3))
    front += [_paper_lantern(DU + s * (DW / 2 + 4.0), FLOOR + 30.0) for s in (-1, 1)]
    # vertical sign board left of the entrance (the balcony leaves no room over the lintel)
    su_, sz0, sz1 = -23.5, FLOOR + 12.0, FLOOR + 28.0
    bf = -fdm_pick(1.0, 1.4)
    fr_w = fdm_min(0.6, 1.0)
    front.append(box(su_ - 2.2, su_ + 2.2, bf, 0.05, sz0, sz1))
    front.append(box(su_ - 2.2, su_ + 2.2, bf - 0.4, bf + 0.05, sz0, sz1) - box(su_ - 2.2 + fr_w, su_ + 2.2 - fr_w, bf - 1, bf + 1, sz0 + fr_w, sz1 - fr_w))
    front.append(box(su_ - 2.8, su_ + 2.8, bf - 0.9, 0.05, sz1, sz1 + 0.8))
    front.append(_glyphs(su_ - 1.3, su_ + 1.3, sz0 + 1.2, sz1 - 1.2, bf, n=fdm_pick(4, 3)))
    adds.append(on_face(U(front), "front", w, d))
    # pent roof along the back of the ground storey under the upper storey, on three brackets
    tk = fdm_pick(1.3, 1.7)
    sl = 3.0 / 5.05

    def zp(y):
        return 37.6 + sl * (y - 0.05)

    pent = prism([(0.05, 37.6), (-5.0, 34.6), (-5.0, 34.6 - tk), (0.05, 37.6 - tk)], -w / 2 + 0.6, w / 2 - 0.6)
    gg = fdm_pick(0.4, 0.7)
    pent = D(pent, [prism([(0.3, zp(0.3) + 0.3), (-5.3, zp(-5.3) + 0.3), (-5.3, zp(-5.3) - 0.3), (0.3, zp(0.3) - 0.3)], u - gg / 2, u + gg / 2)
                    for u in np.arange(-w / 2 + 2.0, w / 2 - 1.0, 1.6)])
    brk = [rod((u, -0.2, 29.6), (u, -4.4, 33.8), fdm_pick(0.55, 0.7), 10) for u in (-20.0, 0.0, 20.0)]
    adds.append(on_face(U([pent] + brk), "back", w, d))
    body = U([body] + adds)
    body = D(body, [floorboards(w, d, FLOOR)])
    body = U([body, _interior(rng)])
    body = body - _pits(-w / 2 + T, w / 2 - T, -d / 2 + T, -d / 2 + T + 7.6, FLOOR, rng, density=0.3)
    house = body.translate((CX, CY, zf0))
    yf = CY - d / 2
    stone = box(CX + DU - 4.5, CX + DU + 4.5, yf - 4.0, yf + 0.1, 0, za + 1.3)
    lantern = _box_lantern(CX + DU + DW / 2 + 9.5, yf - 5.5, za)
    # firewood stacked on the plate behind the house, under the pent roof
    yb0, yb1 = CY + d / 2 + 0.8, CY + d / 2 + 4.8
    logs = [cyl_y(2.0 + 0.85 * row + 1.7 * k, za + 0.85 + 1.45 * row, 0.9, yb0, yb1, config.seg(20))
            for row, nlog in enumerate((4, 3, 2)) for k in range(nlog)]
    # street bench under the front window with a cloth bundle, a travel chest and a straw hat
    bx0, bx1, by0, by1 = 14.0, 26.0, yf - 5.2, yf - 2.2
    st = fdm_min(1.0, 1.2)
    zs = za + 3.0 + st
    ym = (by0 + by1) / 2
    bench = [box(bx0, bx1, by0, by1, za + 3.0, zs)]
    bench += [box(x - 0.5, x + 0.5, by0 + 0.2, by1 - 0.2, za - 0.1, za + 3.05) for x in (bx0 + 1.0, bx1 - 1.0)]
    bundle = Manifold.sphere(1.0, config.seg(32)).scale((2.2, 1.3, 1.1)).translate((bx0 + 3.5, ym, zs + 0.6))
    knot = Manifold.sphere(0.7, 16).translate((bx0 + 3.5, ym, zs + 1.6))
    chest = box(bx1 - 5.5, bx1 - 2.5, by0 + 0.5, by1 - 0.5, zs - 0.05, zs + 2.2) + box(bx1 - 5.7, bx1 - 2.3, by0 + 0.3, by1 - 0.3, zs + 2.2, zs + 2.2 + fdm_min(0.6, 1.0))
    hr = fdm_min(0.6, 1.0)
    hat = cyl(bx0 + 7.8, ym, zs - 0.05, 1.3, hr + 0.05, config.seg(32)) + cyl(bx0 + 7.8, ym, zs + hr - 0.05, 1.2, 0.9, config.seg(32), r2=0.3)
    return U([plate, footing, house, stone, lantern, bundle, knot, chest, hat] + logs + bench)


def _balcony(w):
    """Face-local cantilevered balcony across the front of the upper storey: plank deck at the floor
    level with a 45-degree underside that ends on the lip plane 0.3 mm clear of the storey below,
    a railing of posts and three rails, capped end posts."""
    th = fdm_pick(1.4, 1.8)
    y_out = -BAL
    zl = -2.5                                                   # lip bottom (print plane)
    prof = [(0.05, FLOOR), (y_out, FLOOR), (y_out, FLOOR - th), (y_out + (FLOOR - th - zl), zl), (-0.3, zl), (-0.3, 0.0), (0.05, 0.0)]
    x0, x1 = -w / 2 + 0.5, w / 2 - 0.5
    deck = prism(prof, x0, x1)
    g = fdm_pick(0.34, 0.6)
    if not config.FDM:
        deck = D(deck, [box(x0 - 1, x1 + 1, y - g / 2, y + g / 2, FLOOR - 0.3, FLOOR + 1) for y in (-1.3, -2.6)])
    pw = fdm_min(0.9, 1.1)
    yp = y_out + 0.7
    n = int(round((x1 - x0) / 4.4))
    posts = [box(x - pw / 2, x + pw / 2, yp - pw / 2, yp + pw / 2, FLOOR - 0.1, FLOOR + 6.5)
             for x in np.linspace(x0 + 0.6, x1 - 0.6, n + 1)]
    rails = [box(x0, x1, yp - pw / 2, yp + pw / 2, z - rh, z) for z, rh in ((FLOOR + 6.5, fdm_min(0.9, 1.1)), (FLOOR + 4.2, fdm_min(0.6, 1.0)), (FLOOR + 1.6, fdm_min(0.6, 1.0)))]
    ends = [box(x - pw / 2, x + pw / 2, yp, -0.05, FLOOR + 6.5 - fdm_min(0.9, 1.1), FLOOR + 6.5) for x in (x0 + 0.6, x1 - 0.6)]
    caps = [box(x - 0.8, x + 0.8, yp - 0.8, yp + 0.8, FLOOR + 6.5, FLOOR + 7.3) for x in (x0 + 0.6, x1 - 0.6)]
    # balusters between the bottom and middle rails
    bw = fdm_min(0.6, 1.0)
    bp = fdm_pick(1.5, 2.4)
    post_x = list(np.linspace(x0 + 0.6, x1 - 0.6, n + 1))
    bal = [box(x - bw / 2, x + bw / 2, yp - bw / 2, yp + bw / 2, FLOOR + 1.5, FLOOR + 4.2 - fdm_min(0.6, 1.0) + 0.1)
           for x in np.arange(x0 + 0.6 + bp, x1 - 0.6, bp)
           if min(abs(x - px) for px in post_x) >= pw / 2 + bw / 2 + 0.4]
    # brackets: a 45-degree rib under the deck below each post
    bk = fdm_pick(0.6, 0.9)
    dz = FLOOR - th - zl
    brackets = [prism([(y_out, FLOOR - th), (y_out - bk, FLOOR - th), (y_out - bk + dz, zl), (y_out + dz, zl)], x - pw / 2, x + pw / 2)
                for x in post_x]
    return U([deck] + posts + rails + ends + caps + bal + brackets)


def _upper():
    w, d = W_, D_
    body = shell(w, d, H2, floor=FLOOR)
    fw = 30.0
    front_cut = box(-fw / 2, fw / 2, -0.1, T + 0.1, FLOOR, FLOOR + 14.0)
    side = lambda u, ww: box(u - ww / 2, u + ww / 2, -0.1, T + 0.1, FLOOR + 4.0, FLOOR + 11.0)
    cuts = {"front": [front_cut], "back": [side(-14.0, 8.0), side(14.0, 8.0)], "left": [side(0.0, 7.0)], "right": [side(0.0, 7.0)]}
    adds = []
    for face, cs in cuts.items():
        L = w if face in ("front", "back") else d
        for c in cs:
            body = body - on_face(c, face, w, d)
        adds.append(on_face(plaster_timber_texture(L, 0.0, H2, cuts=cs, post_pitch=9.0, tie=0.3), face, w, d))
        if face != "front":
            for c in cs:
                bx0, _, bz0, bx1, _, bz1 = c.bounding_box()
                u, ww, hh = (bx0 + bx1) / 2, bx1 - bx0, bz1 - bz0
                fr = box(bx0 - 1.0, bx1 + 1.0, -fdm_min(0.8, 1.2), 0.05, bz0 - 1.0, bz1 + 1.0) - box(bx0, bx1, -2, 1, bz0, bz1)
                adds += [on_face(lattice_screen(u, bz0, ww, hh), face, w, d), on_face(fr, face, w, d)]
    pw = fw / 2 + 0.5
    pr = shoji_panel(fw / 2 + 1.2, fw / 2 + 1.2 + 5.0, FLOOR + 0.2, FLOOR + 14.0, rail=7.0)
    front = [pr, pr.mirror((1, 0, 0)),
             box(-fw / 2 - 1.0, fw / 2 + 1.0, -0.8, T, FLOOR + 14.0, FLOOR + 15.6),
             _balcony(w)]
    adds.append(on_face(U(front), "front", w, d))
    up = U([body] + adds)
    ix0, ix1, iy0, iy1 = -w / 2 + T, w / 2 - T, -d / 2 + T, d / 2 - T
    g = fdm_pick(0.4, 0.6)
    seams = [box(x - g / 2, x + g / 2, iy0 - 1, iy1 + 1, FLOOR - 0.3, FLOOR + 1) for x in np.arange(ix0 + 8.0, ix1, 8.0)]
    seams += [box(ix0 - 1, ix1 + 1, y - g / 2, y + g / 2, FLOOR - 0.3, FLOOR + 1) for y in (iy0 + 8.0, iy0 + 16.0)]
    gx0, gx1, gy0, gy1 = -24.5, -15.0, iy1 - 6.0, iy1 - 2.2          # stair hatch over the top of the stairs
    up = D(up, seams + [box(gx0, gx1, gy0, gy1, -1.0, FLOOR + 1.0)])
    # partition between the two guest rooms, with a wide opening and a lattice transom
    pt = fdm_min(1.4, 1.6)
    part = box(-pt / 2, pt / 2, iy0 - 0.1, iy1 + 0.1, FLOOR - 0.1, H2)
    part = part - box(-2, 2, iy0 + 6.0, iy1 - 4.0, FLOOR - 0.5, FLOOR + 12.0)
    tran = box(-pt / 2, pt / 2, iy0 + 6.0, iy1 - 4.0, FLOOR + 12.0, FLOOR + 15.0)
    tcut = [box(-2, 2, y, y + 1.6, FLOOR + 12.6, FLOOR + 14.4) for y in np.arange(iy0 + 6.8, iy1 - 5.0, 2.6)]
    parts = [part, D(tran, tcut)]
    for s in (-1, 1):
        cx = s * (w / 4)
        rx0, rx1 = (-13.0, -3.0) if s < 0 else (cx - 6.0, cx + 4.0)
        tx_ = (-10.5, -5.5) if s < 0 else (cx - 3.5, cx + 1.5)
        rolls = [cyl_x(iy1 - 2.2 - 3.4 * k, FLOOR + 1.6, 1.8, rx0, rx1, config.seg(40)) for k in range(2)]
        ties = [cyl_x(iy1 - 2.2 - 3.4 * k, FLOOR + 1.6, 2.0, x - 0.4, x + 0.4, config.seg(40)) for k in range(2) for x in tx_]
        table = box(cx - 3.0, cx + 3.0, -2.0, 2.0, FLOOR + 2.2, FLOOR + 2.2 + fdm_min(0.8, 1.2))
        tlegs = [box(cx + sx * 2.5 - 0.5, cx + sx * 2.5 + 0.5, -1.6, 1.6, FLOOR - 0.1, FLOOR + 2.3) for sx in (-1, 1)]
        cush = box(cx - 1.6, cx + 1.6, -6.4, -3.2, FLOOR - 0.1, FLOOR + 0.9)
        parts += rolls + ties + tlegs + [table, cush]
    lx, ly = ix1 - 2.5, iy1 - 10.0
    parts.append(box(lx - 1.4, lx + 1.4, ly - 1.4, ly + 1.4, FLOOR - 0.1, FLOOR + 6.0) + box(lx - 1.7, lx + 1.7, ly - 1.7, ly + 1.7, FLOOR + 6.0, FLOOR + 6.6))
    # guard rail round the two open sides of the stair hatch
    pw = fdm_min(0.9, 1.1)
    rh = fdm_min(0.8, 1.1)
    parts += [box(gx0, gx1 + pw, gy0 - pw, gy0, FLOOR + 5.0 - rh, FLOOR + 5.0),
              box(gx1, gx1 + pw, gy0 - pw, iy1 + 0.01, FLOOR + 5.0 - rh, FLOOR + 5.0)]
    parts += [box(x, x + pw, gy0 - pw, gy0, FLOOR - 0.1, FLOOR + 5.0) for x in (gx0 + 0.3, (gx0 + gx1) / 2 - pw / 2, gx1)]
    parts.append(box(gx1, gx1 + pw, (gy0 + gy1) / 2 - pw / 2, (gy0 + gy1) / 2 + pw / 2, FLOOR - 0.1, FLOOR + 5.0))
    parts.append(box(gx1 - 0.3, gx1 + pw + 0.3, gy0 - pw - 0.3, gy0 + 0.3, FLOOR + 5.0, FLOOR + 5.6))
    lip = lip_frame(w, d, 0.01, 2.5)
    return U([up, lip] + parts)


def _roof(seed):
    rng = np.random.default_rng(seed + 1)
    roof, info = hip_roof(W_, D_, H2, rng, kind="tile", gable=8.0, oe=OE, s0=0.5, s1=1.5, p=1.6,
                          lift=1.8, ridge_rise=2.0)
    Xg, B = info["gable_x"], info["B"]
    outline = gable_outline(info)
    zg = outline[0][1]
    tri = [(float(np.sign(y)) * max(0.0, abs(y) - 1.0), z - 1.0) for y, z in outline]
    gw = fdm_pick(0.34, 0.6)
    cuts = []
    for s in (-1, 1):
        xo = s * Xg
        gp = prism(tri, xo - 1.0, xo + 1.0)
        for y in np.arange(-B + 2.4, B - 1.0, 2.4):
            gx0, gx1 = sorted((xo, xo - s * 0.3))
            cuts.append(box(gx0 - 0.01, gx1 + 0.01, y - gw / 2, y + gw / 2, zg - 1, zg + 40) ^ gp)
    return D(roof, cuts)


@make_room(("walls", "upper"), ("upper", "roof"))
def jp_inn(seed=239):
    rng = np.random.default_rng(seed)
    z1 = _za() + 2.0 - FLOOR + H1
    return {"walls": _walls(rng), "upper": _upper().translate((CX, CY, z1)), "roof": _roof(seed).translate((CX, CY, z1))}


jp_inn.open_view = (("roof",), ("roof", "upper"))

JP_INN = {
    "jp_inn": ("Inn", (3, 2), jp_inn),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/jp_inn.py",
#  "items": [
#   {"id": "village:jp_inn", "name": "Inn", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/jp_inn.jpg", "function": "jp_inn",
#    "tags": {
#     "environment": ["urban"],
#     "origin": ["japanese"],
#     "set": ["japanese"]}}
#  ]}
# ///
