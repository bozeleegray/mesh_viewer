"""Desert Oasis Town kit (#272, #466): helpers shared by every desert building.

Consolidated from desert_bazaar.py (#275-#277) and desert_homes.py (#273, #274, #278). Two roof systems
are provided; a building uses one of them:
  lid system   lip / lid_slab / parapet / dome / hatch: a roof lid with a groove in its underside that
               locates on a vertical-sided lip on the wall ring (bazaar, caravanserai)
  deck system  ledge / deck / deck_hatch / plan_walls: a deck that drops inside the parapet onto
               45-degree ledges round each roofed room (homes)
Face dressing comes in two styles that are kept as named variants: proud brick patches
(brick_patches) or recessed render patches showing the bricks (brick_patch / patches); a row of
palm-trunk beam ends with a ring groove (vigas) or single checked beam ends (viga); a square-grid
lattice set mid-wall (lattice) or a diagonal lattice, optionally in an oriel (lattice_window).

Rounded-shell variants (moved from desert_civic.py, #279-#281, #480), for buildings on a rounded-corner
wall ring with a lid: crbox (centred rounded box, concentric offset), rring_lip (lip and groove with a
45-degree outer flank, following the rounded corners), ripple_plate (plate with two-tier wind-ripple
dashes kept off an arbitrary keep-out solid), coursing_cuts (course grooves and head joints over a whole
rounded shell), pointed_lattice (diagonal lattice in a pointed window), drum_dome / finial (drum,
moulding, dome and finial, optional blind niches), dome_cavity and star_skylights (hollow dome lids).

Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import CrossSection, JoinType, Manifold

from detailkit import config
from village.vkit_masonry import brick_patches
from detailkit.config import fdm_min, fdm_pick
from village.forest_market import _lantern
from village.vkit import (CLEAR, CYC, FLOOR, T, D, U, bevel_plate, box, cyl, cyl_x, cyl_y, opening_cut,
                          opening_dress, pointed_shape, prism, rod, stone_texture)

PH = 2.0          # sand plate top
FR = 3.0          # roof slab thickness
PT = 1.6          # parapet thickness
PAR = 3.2         # parapet height above the slab
RC = 1.5          # rounded wall-corner radius
LEDGE = 1.6       # deck ledge width (45-degree underside)
DECK = 2.4        # deck slab thickness
PZ = PH           # sand plate thickness (deck-system name); building floors sit on it


def lip_dims():
    """Lip width and height (vertical-sided lip; 0.8 mm resin, 1.0 mm FDM wide)."""
    return fdm_pick((0.8, 0.6), (1.0, 0.6))


def lip_gap():
    return fdm_pick(0.3, 0.45)


# ------------------------------------------------------------------ primitives
def rrect(hx, hy, r=RC):
    """Rounded rectangle cross-section centred on the origin."""
    r = min(r, hx - 0.1, hy - 0.1)
    return CrossSection.square((2 * (hx - r), 2 * (hy - r)), True).offset(r, JoinType.Round, 2.0, config.seg(32))


def rbox(x0, x1, y0, y1, z0, z1, r=RC):
    """Box with rounded vertical edges."""
    cs = rrect((x1 - x0) / 2, (y1 - y0) / 2, r)
    return Manifold.extrude(cs, z1 - z0).translate(((x0 + x1) / 2, (y0 + y1) / 2, z0))


def xprism(cs, x0, x1):
    """Extrude a (y, z) cross-section along X from x0 to x1."""
    m = Manifold.extrude(cs, x1 - x0).translate((0, 0, x0))
    return m.transform(np.hstack([CYC, np.zeros((3, 1))]))


def lip(ix0, ix1, iy0, iy1, z, grow=0.0):
    """Locating lip on a wall-ring top round the inner rectangle (inner face flush with it, vertical
    sides). grow > 0 gives the matching groove for a lid underside: clearance grow all round and a
    45-degree peaked roof, so the lid prints flat on its underside without supports."""
    lw, lh = lip_dims()
    if grow <= 0:
        return box(ix0 - lw, ix1 + lw, iy0 - lw, iy1 + lw, z - 0.3, z + lh) - box(ix0, ix1, iy0, iy1, z - 1, z + lh + 1)
    g = grow
    za = z + lh + g
    o, i_ = lw + g, -g                         # outer and inner extents of the groove beyond the inner rectangle
    h = (o - i_) / 2
    walls = box(ix0 - o, ix1 + o, iy0 - o, iy1 + o, z - 1, za) - box(ix0 - i_, ix1 + i_, iy0 - i_, iy1 + i_, z - 2, za + 1)
    outer = Manifold.batch_hull([box(ix0 - o, ix1 + o, iy0 - o, iy1 + o, za - 0.01, za),
                                 box(ix0 - o + h, ix1 + o - h, iy0 - o + h, iy1 + o - h, za + h - 0.01, za + h)])
    inner = Manifold.batch_hull([box(ix0 - i_, ix1 + i_, iy0 - i_, iy1 + i_, za - 0.02, za - 0.01),
                                 box(ix0 - i_ + h, ix1 + i_ - h, iy0 - i_ + h, iy1 + i_ - h, za + h, za + h + 0.01)])
    roof = outer - Manifold.batch_hull([inner, box(ix0 - i_, ix1 + i_, iy0 - i_, iy1 + i_, za - 0.02, za + h + 0.01)])
    return walls + roof


def sand_plate(x0, x1, y0, y1, rng, keep=(), rip_boxes=(), pitch=2.4):
    """Sand plate (45-degree top bevel) with wind ripples inside rip_boxes [(x0, x1, y0, y1)], kept clear
    of keep discs [(x, y, r)]."""
    plate = bevel_plate(x0, x1, y0, y1, PH, 0.6)
    s = config.seg(12)
    nub = Manifold.sphere(0.9, s).scale((1.0, 1.0, 0.45))
    rid = []
    for bx0, bx1, by0, by1 in rip_boxes:
        horiz = (bx1 - bx0) >= (by1 - by0)
        a0, a1, b0, b1 = (bx0, bx1, by0, by1) if horiz else (by0, by1, bx0, bx1)
        for b in np.arange(b0 + 1.0, b1 - 0.7, pitch):
            ph, amp = rng.uniform(0, 2 * math.pi), rng.uniform(0.3, 0.6)
            us = np.arange(a0 - 1.0, a1 + 1.01, 2.0)
            pts = []
            for u in us:
                v = b + amp * math.sin(u * 0.35 + ph)
                pts.append((u, v, PH - 0.05) if horiz else (v, u, PH - 0.05))
            seg_ = [Manifold.batch_hull([nub.translate(p), nub.translate(q)]) for p, q in zip(pts[:-1], pts[1:])
                    if all(math.hypot((p[0] + q[0]) / 2 - kx, (p[1] + q[1]) / 2 - ky) > kr + 1.2 for kx, ky, kr in keep)]
            rid.append(U(seg_) ^ box(bx0, bx1, by0, by1, 0, PH + 2))
    return U([plate, U(rid)])


def vigas(us, z, protrude, t=T, r=1.0):
    """Face-local palm-trunk beam ends: cylinders through the wall, protruding, with a ring groove."""
    out = []
    for u in us:
        b = cyl_y(u, z, r, -protrude, t - 0.3, config.seg(20))
        ring = cyl_y(u, z, r + 0.5, -protrude + 0.6, -protrude + 1.0, config.seg(20)) - cyl_y(u, z, r - 0.25, -5, 5, config.seg(20))
        out.append(b - ring if protrude > 1.6 else b)
    return U(out)


def lattice(u, z0, w, h, t=T):
    """Face-local lattice screen window: (cut, add). Square grid of bars set mid-wall, raised frame."""
    bw, pitch = fdm_pick(0.8, 1.1), fdm_pick(2.0, 2.6)
    cut = box(u - w / 2, u + w / 2, -3, t + 3, z0, z0 + h)
    bars = []
    for x in np.arange(u - w / 2 + pitch, u + w / 2 - 0.5, pitch):
        bars.append(box(x - bw / 2, x + bw / 2, t / 2 - 0.6, t / 2 + 0.6, z0, z0 + h))
    for z in np.arange(z0 + pitch, z0 + h - 0.5, pitch):
        bars.append(box(u - w / 2, u + w / 2, t / 2 - 0.6, t / 2 + 0.6, z - bw / 2, z + bw / 2))
    frame = box(u - w / 2 - 1.2, u + w / 2 + 1.2, -0.6, 0.3, z0 - 1.2, z0 + h + 1.2) - box(u - w / 2, u + w / 2, -1, 1, z0, z0 + h)
    sill = box(u - w / 2 - 1.6, u + w / 2 + 1.6, -1.1, 0.3, z0 - 1.6, z0 - 0.6)
    return cut, U([U(bars) ^ cut, frame, sill])


def arch(u, z0, w, h, kind="pointed_door"):
    return {"kind": kind, "u": u, "z0": z0, "w": w, "h": h}


def parapet(x0, x1, y0, y1, z, faces=("front", "right", "back", "left"), h=PAR, crenel=True, r=RC):
    """Parapet along the chosen edges of the lid outline, top at z + h, with rounded-edge crenels."""
    clipper = rbox(x0, x1, y0, y1, z - 0.1, z + h + 1, r)
    pt = fdm_pick(PT, 2.0)    # thicker merlons in FDM
    walls = []
    if "front" in faces:
        walls.append(box(x0, x1, y0, y0 + pt, z - 0.1, z + h))
    if "back" in faces:
        walls.append(box(x0, x1, y1 - pt, y1, z - 0.1, z + h))
    if "left" in faces:
        walls.append(box(x0, x0 + pt, y0, y1, z - 0.1, z + h))
    if "right" in faces:
        walls.append(box(x1 - pt, x1, y0, y1, z - 0.1, z + h))
    p = U(walls) ^ clipper
    if crenel:
        cw, pitch, dep = 2.2, 5.2, 1.2
        cuts = []
        for x in np.arange(x0 + 4.0, x1 - 3.5, pitch):
            cuts.append(box(x - cw / 2, x + cw / 2, y0 - 1, y1 + 1, z + h - dep, z + h + 1))
        for y in np.arange(y0 + 4.0, y1 - 3.5, pitch):
            cuts.append(box(x0 - 1, x1 + 1, y - cw / 2, y + cw / 2, z + h - dep, z + h + 1))
        p = D(p, cuts)
    return p


def lid_slab(x0, x1, y0, y1, z, inner, r=RC):
    """Flat roof slab from z to z + FR with the lip groove for the inner rectangle in its underside."""
    s = rbox(x0, x1, y0, y1, z, z + FR, r)
    return s - lip(*inner, z, grow=lip_gap())


def dome(x, y, z, r, drum=1.6, finial=True):
    """Small solid dome on a drum, with a ring moulding and a finial."""
    sg = config.seg(48)
    d = U([cyl(x, y, z - 0.1, r, drum + 0.1, sg),
           Manifold.sphere(r, sg).translate((x, y, z + drum)) ^ box(x - r - 1, x + r + 1, y - r - 1, y + r + 1, z + drum, z + drum + r + 1)])
    if not config.FDM:   # ring moulding at the springing (a 0.5 mm flange is below the FDM minimum)
        d = U([d, cyl(x, y, z + drum - 0.6, r + 0.5, 0.6, sg, r2=r + 0.5), cyl(x, y, z + drum, r + 0.5, 0.5, sg, r2=r)])
    if finial:
        zt = z + drum + r
        d = U([d, cyl(x, y, zt - 0.4, fdm_pick(0.5, 0.6), 2.6, config.seg(16)),
               Manifold.sphere(fdm_pick(0.8, 0.9), config.seg(16)).translate((x, y, zt + 1.4)),
               Manifold.sphere(fdm_pick(0.6, 0.7), config.seg(16)).translate((x, y, zt + 2.6))])
    return d


def spout(x, y, z, ang, L=2.6):
    """Canale: half-round drain spout leaving a parapet foot, pointing along angle ang (deg)."""
    r = fdm_pick(1.2, 1.45)
    body = cyl_x(0, 0, r, -1.0, L, config.seg(20)) ^ box(-2, L + 1, -2, 2, -r, 0.2)
    trough = cyl_x(0, 0.2, 0.5, -0.4, L + 1, config.seg(16))
    return D(body, [trough]).rotate((0, 0, ang)).translate((x, y, z))


def hatch(x, y, z, w=7.0, d=7.0):
    """Roof hatch: raised frame round a blind plank-lined well, lid lying open beside it."""
    fw = fdm_pick(1.2, 1.6)
    fr = box(x - w / 2 - fw, x + w / 2 + fw, y - d / 2 - fw, y + d / 2 + fw, z - 0.1, z + 1.2)
    fr = fr - box(x - w / 2, x + w / 2, y - d / 2, y + d / 2, z - 1.0, z + 2)
    lt = fdm_pick(1.2, 1.7)
    leaf = box(x + w / 2 + 1.6, x + w / 2 + 1.6 + w, y - d / 2, y + d / 2, z - 0.1, z + lt)
    gw = fdm_pick(0.15, 0.25)
    grooves = [box(x + w / 2 + 1.6 + k * w / 4 - gw, x + w / 2 + 1.6 + k * w / 4 + gw, y - d / 2 - 1, y + d / 2 + 1, z + lt - 0.3, z + lt + 1)
               for k in (1, 2, 3)]
    ring = cyl(x + w / 2 + 2.6, y, z + lt - 0.1, fdm_pick(0.9, 1.3), 0.6, config.seg(16)) - cyl(x + w / 2 + 2.6, y, z, 0.45, 3, config.seg(16))
    if config.FDM:       # plank grooves and pull ring are below the FDM minimum
        return U([fr, leaf])
    return U([fr, D(leaf, grooves), ring])


def jar(x, y, z, R, h, handle=False):
    """Revolved jar or jug (solid), after forest_market._jar but with a neck of at least 1.2 mm (1.6 mm
    FDM) diameter and a rim band 0.35 mm (0.6 mm FDM) tall above its 45-degree flare."""
    rn = max(0.5 * R, fdm_pick(0.6, 0.8))
    fl = fdm_pick(0.4, 0.35)
    rrim = rn + fl
    ft = fdm_pick(0.35, 0.9)
    R = max(R, rrim + 0.3)
    prof = [(0.0, -0.3), (0.75 * R, -0.3), (0.75 * R, 0.0), (R, 0.38 * h), (0.8 * R, 0.62 * h), (rn, 0.8 * h),
            (rn, h - ft - fl), (rrim, h - ft), (rrim, h), (0.0, h)]
    jar = Manifold.revolve(CrossSection([prof]), config.seg(32)).translate((x, y, z))
    parts = [jar]
    if handle:
        hr = config.r_haft(0.45)
        pts = [(rn - 0.2, 0.78 * h), (1.0 * R + hr, 0.76 * h), (1.1 * R + hr, 0.55 * h), (0.85 * R + hr * 0.5, 0.4 * h), (0.7 * R, 0.4 * h)]
        parts += [rod((x + a[0], y, z + a[1]), (x + b[0], y, z + b[1]), hr, config.seg(12)) for a, b in zip(pts[:-1], pts[1:])]
        parts += [Manifold.sphere(hr, config.seg(12)).translate((x + a[0], y, z + a[1])) for a in pts[1:-1]]
    return U(parts)


def heap(x, y, z, r, hh):
    """Rounded heap of spice or grain."""
    return Manifold.sphere(r, config.seg(24)).scale((1.0, 1.0, hh / r)).translate((x, y, z)) ^ box(x - r, x + r, y - r, y + r, z, z + hh + 1)


def basket(x, y, z, r=1.8, h=1.6, fill=True):
    wl = fdm_pick(0.6, 1.0)
    r, h = max(r, wl + 0.9), max(h, wl + 0.9)
    b = cyl(x, y, z, r, h, config.seg(32)) - cyl(x, y, z + wl, r - wl, h, config.seg(32))
    rim = cyl(x, y, z + h - 0.5, r + 0.25, 0.5, config.seg(32)) - cyl(x, y, z, r - wl, h + 1, config.seg(32))
    parts = [b] if config.FDM else [b, rim]   # the 0.25 mm rim roll is below the FDM minimum
    if fill:
        parts.append(U([cyl(x, y, z + wl - 0.05, r - wl + 0.05, h - wl - 0.3, config.seg(32)),
                        heap(x, y, z + h - 0.4, r - wl + 0.1, r * 0.55)]))
    return U(parts)


def open_sack(x, y, z, r=1.9, h=3.6):
    body = Manifold.sphere(1.0, config.seg(24)).scale((r, r, h * 0.55)).translate((x, y, z + h * 0.45)) ^ box(x - r - 1, x + r + 1, y - r - 1, y + r + 1, z, z + h)
    roll = cyl(x, y, z + h - 0.9, r * 0.8 + 0.4, 0.9, config.seg(24))
    return U([body, roll, heap(x, y, z + h - 0.1, r * 0.8, 1.0)])


def rug_roll(x, y, z, r=1.5, h=14.0):
    c = cyl(x, y, z, r, h, config.seg(24))
    spiral = cyl(x, y, z + h - 0.3, r - 0.4, 0.6, config.seg(24)) - cyl(x, y, z + h - 1, r - 0.4 - fdm_pick(0.35, 0.5), 2, config.seg(24))
    return D(c, [spiral])


def rug_stack(x, y, z, w=7.0, d=4.5, n=3, rng=None):
    out = []
    for k in range(n):
        ww, dd = w - 0.5 * k, d - 0.3 * k
        b = box(x - ww / 2, x + ww / 2, y - dd / 2, y + dd / 2, z + k * 1.1, z + k * 1.1 + 1.1)
        stripe = box(x - ww / 2 - 1, x + ww / 2 + 1, y - dd / 2 - 0.3, y - dd / 2 + 0.25, z + k * 1.1 + 0.45, z + k * 1.1 + 0.7)
        out.append(b - stripe if not config.FDM else b)
    return U(out)


def wall_rug(x, yface, z0, w, h, sgn=-1):
    """Rug hung on a wall whose inner face is at yface (proud toward sgn * y): border, central lozenge
    and a fringe below."""
    t = fdm_pick(0.8, 1.1)
    ya, yb = sorted((yface + 0.2 * -sgn, yface + sgn * t))
    body = box(x - w / 2, x + w / 2, ya, yb, z0, z0 + h)
    yc, yd = sorted((yface + sgn * t - 0.1 * sgn, yface + sgn * (t + 0.4)))
    border = box(x - w / 2, x + w / 2, yc, yd, z0, z0 + h) - box(x - w / 2 + 1.2, x + w / 2 - 1.2, yc - 1, yd + 1, z0 + 1.2, z0 + h - 1.2)
    lz = min(w, h) * 0.28
    loz = box(-lz, lz, -0.5, 0.5, -lz, lz).rotate((0, 45, 0)).translate((x, (yc + yd) / 2, z0 + h / 2)) ^ box(x - w, x + w, yc, yd, z0, z0 + h)
    fw, fp = fdm_pick(0.7, 1.0), fdm_pick(1.6, 2.2)
    fringe = [box(u - fw / 2, u + fw / 2, ya, yb, z0 - 1.6, z0 + 0.1) for u in np.arange(x - w / 2 + 0.8, x + w / 2 - 0.4, fp)]
    return U([body, border, loz] + fringe)


def shelf(x0, x1, yface, z, sgn=-1, d=3.0):
    """Wall shelf with a 45-degree underside, proud of the wall face at yface toward sgn * y."""
    y_out = yface + sgn * d
    poly = [(yface - sgn * 0.3, z - d), (yface - sgn * 0.3, z + 0.9), (y_out, z + 0.9), (y_out, z), (yface, z - d)]
    return prism(poly, x0, x1)


def wall_lamp(x, yface, z, sgn=-1, reach=3.4):
    """Iron bracket from a wall face at yface toward sgn * y with a hanging lantern and a 45-degree strut."""
    rr = config.r_haft(0.5)
    tip = (x, yface + sgn * reach, z)
    parts = [rod((x, yface - sgn * 0.4, z), tip, rr, config.seg(12)),
             rod((x, yface - sgn * 0.4, z - reach + 0.6), (x, yface + sgn * (reach - 0.6), z), rr, config.seg(12)),
             Manifold.sphere(rr + 0.15, config.seg(12)).translate(tip)]
    parts.append(_lantern(tip[0], tip[1], z + 0.1, r=1.1, h=3.2, cord=1.6))
    return U(parts)


def prism_yz(poly, x0, x1):
    return prism(poly, x0, x1)


# ------------------------------------------------------------------ 2D plan helpers
def cs_rect(x0, x1, y0, y1):
    return CrossSection.square((x1 - x0, y1 - y0)).translate((x0, y0))


def cs_rrect(x0, x1, y0, y1, r):
    return cs_rect(x0 + r, x1 - r, y0 + r, y1 - r).offset(r, JoinType.Round, 2.0, config.seg(48))


def ext(cs, z0, z1):
    return Manifold.extrude(cs, z1 - z0).translate((0, 0, z0))


def ledge(room, z_top, width=LEDGE):
    """Deck ledge round the inside of a convex room outline: flush with the walls at its foot,
    `width` wide at its top (z_top), on a 45-degree underside."""
    band = fdm_pick(0.0, 1.0)  # FDM: a vertical band under the top, so the ledge edge is not a knife edge
    zt = z_top - band
    ring = ext(room, zt - width, z_top)
    core = Manifold.batch_hull([ext(room.offset(0.05), zt - width - 0.02, zt - width),
                                ext(room.offset(-width), zt - 0.01, zt + 0.01)])
    if band:
        core = core + ext(room.offset(-width), zt - 0.01, z_top + 0.01)
    return ring - core


def place(m, side, c):
    """Face-local (x along the face, y into the wall from its outer surface at y = 0, z up) to world,
    for a wall whose outer surface faces `side` ('-y', '+y', '-x', '+x') and lies at coordinate c.
    World position along the face: x = u ('-y'), x = -u ('+y'), y = -u ('-x'), y = u ('+x')."""
    if side == "-y":
        return m.translate((0, c, 0))
    if side == "+y":
        return m.rotate((0, 0, 180)).translate((0, c, 0))
    if side == "-x":
        return m.rotate((0, 0, -90)).translate((c, 0, 0))
    if side == "+x":
        return m.rotate((0, 0, 90)).translate((c, 0, 0))
    raise ValueError(side)


def fu(side, world):
    """Face coordinate u for a world position along a face (inverse of place())."""
    return {"-y": world, "+y": -world, "-x": -world, "+x": world}[side]


# ------------------------------------------------------------------ base
def sand_base(half, rng, pitch=3.4):
    """Square sand plate of half-size `half` with wind ripples across X over the whole plate (homes)."""
    lim = half - 1.6
    return sand_plate(-half, half, -half, half, rng, rip_boxes=[(-lim, lim, -lim, lim)], pitch=pitch)


def pebbles(zones, rng, n):
    """Scattered flattened pebbles over (x0, x1, y0, y1, z) zones."""
    out = []
    tot = sum((z[1] - z[0]) * (z[3] - z[2]) for z in zones)
    for x0, x1, y0, y1, zg in zones:
        for _ in range(int(n * (x1 - x0) * (y1 - y0) / tot)):
            r = rng.uniform(fdm_pick(0.55, 0.8), fdm_pick(1.0, 1.3))
            st = Manifold.sphere(1.0, 10).scale((r * rng.uniform(0.8, 1.3), r, r * rng.uniform(0.45, 0.6)))
            out.append(st.rotate((0, 0, rng.uniform(0, 180))).translate((rng.uniform(x0, x1), rng.uniform(y0, y1), zg - 0.15)))
    return U(out)


def flagstones(x0, x1, y0, y1, z, rng, size=4.2):
    """Irregular flagstone path: slabs 0.4 mm proud of the packed earth with 0.5 mm joints."""
    out = []
    y = y0
    while y < y1 - 1.0:
        h = min(rng.uniform(size * 0.8, size * 1.2), y1 - y)
        x = x0 + rng.uniform(-1.5, 0)
        while x < x1 - 1.0:
            w = rng.uniform(size * 0.8, size * 1.4)
            xa, xb = max(x, x0), min(x + w, x1)
            if xb - xa > 1.5 and h > 1.5:
                out.append(Manifold.batch_hull([box(xa + 0.25, xb - 0.25, y + 0.25, y + h - 0.25, z - 0.2, z + 0.2),
                                                box(xa + 0.5, xb - 0.5, y + 0.5, y + h - 0.5, z + 0.39, z + 0.4)]))
            x += w
        y += h
    return U(out)


# ------------------------------------------------------------------ face details (face-local)
def brick_patch(u, zc, a, b, rng, depth=0.8):
    """Patch where the render has fallen away: an elliptical recess `depth` deep, with the mud
    bricks behind it 0.15 mm below the render face and 0.35 mm joints 0.65 mm deep. Returns (cut, bricks)."""
    ell = Manifold.cylinder(depth + 1.0, 1.0, 1.0, config.seg(40)).rotate((-90, 0, 0)).scale((a, 1, b))
    ell = ell.translate((u, -1.0, zc))
    course, g = 2.1, 0.35
    out = []
    for k, z in enumerate(np.arange(zc - b - rng.uniform(0, course), zc + b, course)):
        x = u - a - (k % 2) * 2.2
        while x < u + a:
            out.append(box(x + g / 2, x + 4.4 - g / 2, 0.15, depth + 0.3, z + g / 2, z + course - g / 2))
            x += 4.4
    return ell, U(out) ^ ell


def viga(u, z, rng, out=2.6):
    """Palm-trunk beam end standing out of the wall (face-local), cut square with a check in it."""
    r = rng.uniform(1.15, 1.4)
    m = cyl_y(u, z, r, -out, 1.0, seg=10)
    if not config.FDM:
        m = m - box(u - 0.15, u + 0.15, -out - 0.1, -out + 0.4, z - r * 0.7, z + r)
    return m


def palm_lintel(u, z, w, rng):
    """Palm-log lintel half sunk in the wall over an opening (face-local), z = log axis."""
    return cyl_x(-0.5, z, 1.5, u - w / 2 - 3.0, u + w / 2 + 3.0, seg=12)


def mat_roll(u, z, w):
    """Rolled reed door mat hung under the lintel (face-local), with two cord ties."""
    r = 1.3
    parts = [cyl_x(-r + 0.2, z, r, u - w / 2 - 0.6, u + w / 2 + 0.6, seg=16)]
    for s in (-1, 1):
        x = u + s * w * 0.3
        parts.append(cyl_x(-r + 0.2, z, r + 0.3, x - 0.5, x + 0.5, seg=16))
        parts.append(box(x - 0.5, x + 0.5, -0.4, 0.3, z, z + 2.6))
    return U(parts)


def adobe_door(u, w, h, rng, z0=PZ + FLOOR):
    """Rectangular doorway: returns (cut, dressing) - palm-log lintel, hanging mat roll, sill."""
    o = {"kind": "door", "u": u, "z0": z0, "w": w, "h": h}
    top = z0 + h
    dress = U([palm_lintel(u, top + 4.1, w, rng), mat_roll(u, top + 1.4, w),
               box(u - w / 2 - 1.0, u + w / 2 + 1.0, -1.6, 1.0, PZ - 0.1, z0)])
    return opening_cut(o), dress


def pointed_window(u, z0, w, h):
    o = {"kind": "pointed", "u": u, "z0": z0, "w": w, "h": h}
    return opening_cut(o), opening_dress(o, "adobe")


def pointed_arch(u, z0, w, h):
    o = {"kind": "pointed_door", "u": u, "z0": z0, "w": w, "h": h}
    return opening_cut(o), opening_dress(o, "adobe")


def lattice_window(u, z0, w, h, oriel=True):
    """Wooden lattice screen (diagonal grid) in a rectangular window. With oriel=True it stands in a
    projecting box 2.6 mm proud of the wall on a 45-degree corbel. Returns (cut, dressing)."""
    cut = box(u - w / 2, u + w / 2, -3, T + 3, z0, z0 + h)
    bw, pitch = fdm_min(0.7, 1.1), fdm_pick(2.4, 3.2)
    yf = -2.6 if oriel else 0.6
    dep = fdm_pick(0.9, 1.3)
    bars = []
    for s in (-1, 1):
        for c in np.arange(-w - h, w + h, pitch):
            bars.append(box(-0.5 * bw, 0.5 * bw, yf, yf + dep, -2 * (w + h), 2 * (w + h)).rotate((0, s * 45, 0))
                        .translate((u + c, 0, z0 + h / 2)))
    grid = U(bars) ^ box(u - w / 2, u + w / 2, yf - 1, yf + dep + 1, z0, z0 + h)
    parts = [grid]
    fw = 1.2
    if oriel:
        y0 = yf - 0.3
        frame = box(u - w / 2 - fw, u + w / 2 + fw, y0, 0.5, z0 - fw, z0 + h + fw) - box(u - w / 2, u + w / 2, y0 - 1, 1, z0, z0 + h)
        floor = box(u - w / 2 - fw, u + w / 2 + fw, y0, 0.5, z0 - fw, z0)
        corbel = Manifold.batch_hull([box(u - w / 2 - fw, u + w / 2 + fw, y0, 0.5, z0 - fw - 0.01, z0 - fw),
                                      box(u - w / 2 - fw, u + w / 2 + fw, -0.01, 0.5, z0 - fw - (0.5 - y0), z0 - fw)])
        cap = Manifold.batch_hull([box(u - w / 2 - fw - 0.6, u + w / 2 + fw + 0.6, y0 - 0.6, 0.5, z0 + h + fw, z0 + h + fw + 0.8),
                                   box(u - w / 2 - fw, u + w / 2 + fw, y0 + 0.4, 0.5, z0 + h + fw + 1.8, z0 + h + fw + 1.81)])
        parts += [frame, floor, corbel, cap]
    else:
        parts.append(box(u - w / 2 - fw, u + w / 2 + fw, -0.6, 0.4, z0 - fw, z0 + h + fw)
                     - box(u - w / 2, u + w / 2, -1, 1, z0, z0 + h))
    return cut, U(parts)


def canale(u, z):
    """Roof drain spout: a palm-log half pipe out of the parapet foot (face-local)."""
    pipe = cyl_y(u, z, 1.5, -2.8, 1.2, seg=12)
    return pipe - cyl_y(u, z + 0.9, 0.9, -4.0, 2.0, seg=12) - box(u - 2, u + 2, -4, 2, z + 0.9, z + 3)


# ------------------------------------------------------------------ walls
def plan_walls(outer, holes, z_par, low=(), z_low=None):
    """Extrude a wall plan: outer CrossSection minus room/courtyard holes, up to the parapet top with
    a softened (stepped-in) cap; `low` are extra wall CrossSections that stop at z_low (partitions
    under a deck). Includes the floor slab over the whole outer outline."""
    band = outer
    for h in holes:
        band = band - h
    parts = [ext(band, PZ - 0.1, z_par - 0.8), ext(band.offset(-0.4), z_par - 0.81, z_par),
             ext(outer, PZ - 0.1, PZ + FLOOR)]
    for cs in low:
        parts.append(ext(cs, PZ - 0.1, z_low))
    return U(parts)


def face_dress(side, c, items, rng):
    """Apply face-local items to a wall face. items: list of ('cut'|'add', Manifold). Returns (cuts, adds)."""
    cuts, adds = [], []
    for kind, m in items:
        (cuts if kind == "cut" else adds).append(place(m, side, c))
    return cuts, adds


def patches(L, z0, z1, rng, n, avoid=(), du=0.0):
    """n render patches on a face of straight length L centred at face coordinate du, kept clear of
    (u0, u1) spans in avoid (given relative to that centre)."""
    out = []
    tries = 0
    while len(out) < 2 * n and tries < 60:
        tries += 1
        a, b = min(rng.uniform(3.0, 5.5), L / 2 - 1.5), min(rng.uniform(2.2, 4.0), (z1 - z0) / 2 - 0.5)
        if a < 2.0 or b < 1.5:
            break
        u = rng.uniform(-L / 2 + a + 1, L / 2 - a - 1)
        zc = rng.uniform(z0 + b, z1 - b)
        if any(u + a > s0 and u - a < s1 for s0, s1 in avoid):
            continue
        c, bk = brick_patch(u, zc, a, b, rng)
        out += [("cut", c), ("add", bk)]
    return [(k, m.translate((du, 0, 0))) for k, m in out]


def deck_hatch(x, y, z, w=7.0, d=6.0, rng=None):
    """Roof hatch: a raised palm-wood frame round a plank lid (the grip for lifting the deck)."""
    fw, fh = 1.4, 2.2
    frame = box(x - w / 2 - fw, x + w / 2 + fw, y - d / 2 - fw, y + d / 2 + fw, z - 0.1, z + fh) - \
        box(x - w / 2, x + w / 2, y - d / 2, y + d / 2, z, z + fh + 1)
    lid = box(x - w / 2 + 0.1, x + w / 2 - 0.1, y - d / 2 + 0.1, y + d / 2 - 0.1, z - 0.1, z + 0.9)
    lid = D(lid, [box(xx - 0.17, xx + 0.17, y - d / 2, y + d / 2, z + 0.6, z + 1.0) for xx in np.arange(x - w / 2 + 2.2, x + w / 2 - 1, 2.2)])
    ring = rod((x - 1.2, y, z + 0.9), (x + 1.2, y, z + 0.9), config.r_haft(0.5), 10)
    return U([frame, lid, ring])


def deck(region, z_top, extras=(), cut=()):
    """Removable roof deck: the region shrunk by the fit clearance, DECK thick, its top at z_top."""
    m = ext(region.offset(-CLEAR), z_top - DECK, z_top)
    return D(U([m] + list(extras)), list(cut))


# ------------------------------------------------------------------ props
def cushion(x, y, z, sx=5.0, sy=4.0, h=1.8, rot=0.0):
    c = Manifold.batch_hull([Manifold.sphere(1.0, config.seg(16)).scale((h / 2, h / 2, h / 2)).translate((dx, dy, h / 2))
                             for dx in (-sx / 2 + h / 2, sx / 2 - h / 2) for dy in (-sy / 2 + h / 2, sy / 2 - h / 2)])
    return c.rotate((0, 0, rot)).translate((x, y, z - 0.15))


def rug(x0, x1, y0, y1, z):
    """Floor rug: a low mat with a grooved border and a central lozenge."""
    th = fdm_pick(0.6, 1.0)
    m = box(x0, x1, y0, y1, z - 0.1, z + th)
    g = 0.35
    m = m - (box(x0 + 1.0, x1 - 1.0, y0 + 1.0, y1 - 1.0, z + th - 0.3, z + th + 1)
             - box(x0 + 1.0 + g, x1 - 1.0 - g, y0 + 1.0 + g, y1 - 1.0 - g, z, z + th + 2))
    cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
    lz = Manifold.cylinder(0.3, 1.0, 1.0, 4).scale((min(x1 - x0, y1 - y0) * 0.25, min(x1 - x0, y1 - y0) * 0.25, 1))
    return m - lz.translate((cx, cy, z + th - 0.3))


def low_table(x, y, z, r=3.0, h=3.2):
    """Round low brass-tray table on a turned stand."""
    return U([cyl(x, y, z - 0.5, r * 0.45, h - 0.4, 20, r2=r * 0.3), cyl(x, y, z + h - 0.9, r, 0.9, config.seg(32)),
              cyl(x, y, z + h - 0.1, r - 0.2, 0.4, config.seg(32)) - cyl(x, y, z + h, r - 0.8, 1, config.seg(32))])


def hearth(x, y, z, rng, r=3.4):
    """Ring of hearth stones round an ash bed with a cooking pot."""
    parts = [cyl(x, y, z - 0.1, r - 0.4, 0.5, 24)]
    n = 9
    for k in range(n):
        a = 2 * math.pi * k / n
        s = Manifold.sphere(1.0, 12).scale((1.1, 0.9, 0.8))
        parts.append(s.rotate((0, 0, math.degrees(a))).translate((x + r * math.cos(a), y + r * math.sin(a), z + 0.3)))
    parts.append(jar(x, y, z + 0.2, 1.6, 3.0))
    return U(parts)


def quern(x, y, z):
    """Hand quern: lower and upper millstone with a peg handle."""
    return U([cyl(x, y, z - 0.1, 2.4, 1.3, 24), cyl(x, y, z + 1.2, 2.2, 1.2, 24),
              rod((x + 1.3, y, z + 2.3), (x + 1.3, y, z + 4.0), config.r_haft(0.5), 10)])


def bench(x0, x1, y0, y1, z, h=4.0):
    """Mud-brick bench (mastaba) with a rounded front edge."""
    b = Manifold.batch_hull([box(x0, x1, y0, y1, z - 0.1, z + h - 0.8), box(x0 + 0.5, x1 - 0.5, y0 + 0.5, y1 - 0.5, z + h - 0.01, z + h)])
    return b


def dates_mat(x, y, z, rng, w=9.0, d=6.0):
    """Palm-leaf mat with dates spread to dry."""
    th = fdm_pick(0.6, 1.0)
    m = box(x - w / 2, x + w / 2, y - d / 2, y + d / 2, z - 0.1, z + th)
    gw, gp = fdm_pick((0.15, 1.2), (0.3, 2.2))
    m = D(m, [box(x - w / 2 - 1, x + w / 2 + 1, yy - gw, yy + gw, z + th - 0.25, z + th + 1)
              for yy in np.arange(y - d / 2 + gp, y + d / 2 - 0.5, gp)])
    fr = []
    for _ in range(int(w * d / 3)):
        fr.append(Manifold.sphere(1.0, 10).scale((fdm_pick(0.75, 0.95), fdm_pick(0.5, 0.7), fdm_pick(0.45, 0.6))).rotate((0, 0, rng.uniform(0, 180)))
                  .translate((x + rng.uniform(-w / 2 + 1, w / 2 - 1), y + rng.uniform(-d / 2 + 1, d / 2 - 1), z + th + 0.1)))
    return U([m] + fr)


def potted_palm(x, y, z, rng):
    """Small palm in a clay pot (fronds are short flat blades)."""
    pot = jar(x, y, z, 2.0, 4.2) + cyl(x, y, z + 3.0, 1.3, 0.8, 20)
    blades = []
    th = fdm_pick(0.9, 1.3)
    for k in range(6):
        a = math.radians(60 * k + rng.uniform(-10, 10))
        p0 = np.array([x, y, z + 3.6])
        p1 = p0 + np.array([math.cos(a) * 2.6, math.sin(a) * 2.6, 3.0])
        p2 = p1 + np.array([math.cos(a) * 2.4, math.sin(a) * 2.4, -0.6])
        e = Manifold.sphere(1.0, 10)
        for q0, q1, w0, w1 in ((p0, p1, 0.6, 1.0), (p1, p2, 1.0, 0.5)):
            blades.append(Manifold.batch_hull([e.scale((w0, w0, th / 2)).translate(tuple(q0)),
                                               e.scale((w1, w1, th / 2)).translate(tuple(q1))]))
    return U([pot] + blades)


def date_palm(x, y, z, h, rng, n=9, L=11.0):
    """Date palm: a slightly leaning trunk of stacked leaf-base rings, a crown of arching fronds
    (flat midrib ribbons with paired leaflets) and two hanging clusters of dates."""
    seg = config.seg(20)
    lean = np.array([rng.uniform(-1, 1), rng.uniform(-1, 1), 0.0]) * 0.06
    parts = []
    zc = z
    k = 0
    while zc < z + h:
        f = (zc - z) / h
        cx, cy = x + lean[0] * (zc - z), y + lean[1] * (zc - z)
        r0 = 2.2 - 0.5 * f
        parts.append(cyl(cx, cy, zc, r0, 1.5, seg, r2=r0 - 0.35))
        zc += 1.3
        k += 1
    top = np.array([x + lean[0] * h, y + lean[1] * h, z + h])
    parts.append(Manifold.sphere(2.2, seg).scale((1, 1, 0.9)).translate(tuple(top)))
    th = fdm_pick(1.0, 1.4)
    e = Manifold.sphere(1.0, 10)
    for i in range(n):
        a = 2 * math.pi * i / n + rng.uniform(-0.2, 0.2)
        rise = rng.uniform(2.5, 4.5)
        ca, sa = math.cos(a), math.sin(a)
        pts = []
        for t in np.linspace(0, 1, 6):
            rr = L * t
            pts.append(top + np.array([ca * rr, sa * rr, rise * math.sin(math.pi * t * 0.7) - 7.0 * t * t]))
        for j, (p, q) in enumerate(zip(pts[:-1], pts[1:])):
            w0, w1 = max(1.2 - 0.15 * j, fdm_pick(0.45, 0.6)), max(1.2 - 0.15 * (j + 1), fdm_pick(0.45, 0.6))
            parts.append(Manifold.batch_hull([e.scale((w0, w0, th / 2)).translate(tuple(p)), e.scale((w1, w1, th / 2)).translate(tuple(q))]))
            if j >= 1:  # paired leaflets angled forward and down
                m = (p + q) / 2
                for s in (-1, 1):
                    tip = m + np.array([ca * 1.2 - s * sa * 2.8, sa * 1.2 + s * ca * 2.8, -1.4])
                    lw0, lw1 = fdm_pick((0.7, 0.45), (0.85, 0.65))
                    parts.append(Manifold.batch_hull([e.scale((lw0, lw0, th / 2)).translate(tuple(m)),
                                                      e.scale((lw1, lw1, th / 2)).translate(tuple(tip))]))
    for i in range(2):
        a = 2 * math.pi * (i + 0.25) / 2
        c = top + np.array([math.cos(a) * 2.2, math.sin(a) * 2.2, -2.8])
        cl = [rod(top - np.array([0, 0, 0.8]), c, config.r_haft(0.5), 10)]
        for _ in range(7):
            cl.append(Manifold.sphere(0.75, 10).translate(tuple(c + rng.uniform(-0.9, 0.9, 3) * np.array([1, 1, 1.3]))))
        parts.append(Manifold.batch_hull(cl[1:]) + cl[0])
    return U(parts)


# ------------------------------------------------------------------ towers (#283, #292)
def frustum_rr(h0, h1, r0, r1, z0, z1):
    """Square tower body with rounded vertical edges, tapering from half-size h0 (corner radius r0) at
    z0 to h1 (corner radius r1) at z1."""
    return Manifold.batch_hull([rbox(-h0, h0, -h0, h0, z0, z0 + 0.01, r0), rbox(-h1, h1, -h1, h1, z1 - 0.01, z1, r1)])


def batter_xf(m, h0, slope, z0=PH, turn=0.0):
    """Place a face-local part (u along the face, y = 0 on the surface and positive into the wall, z up)
    on a battered face that leans inwards by `slope` mm per mm of height and lies h0 from the tower
    axis at z0. turn: degrees about Z from the front face (-Y): 90 right, 180 back, 270 left."""
    a = math.atan(slope)
    return m.rotate((-math.degrees(a), 0, 0)).translate((0, -h0 - z0 * math.sin(a), 0)).rotate((0, 0, turn))


def ring_lip(ri, z, grow=0.0, seg=None):
    """Round counterpart of lip(): a vertical-sided locating ring on a round wall top, its inner face
    flush with the inner wall radius ri. grow > 0 gives the matching groove for the lid underside
    (clearance grow all round, 45-degree peaked roof), so the lid prints flat without supports."""
    lw, lh = lip_dims()
    sg = seg or config.seg(96)
    if grow <= 0:
        return cyl(0, 0, z - 0.3, ri + lw, lh + 0.3, sg) - cyl(0, 0, z - 1, ri, lh + 2, sg)
    a, b = ri - grow, ri + lw + grow
    za = z + lh + grow
    prof = [(a, z - 1), (b, z - 1), (b, za), ((a + b) / 2, za + (b - a) / 2), (a, za)]
    return Manifold.revolve(CrossSection([prof]), sg)


# ------------------------------------------------------------------ rounded-shell variants (#480)
def crbox(hx, hy, r, z0, z1, d=0.0):
    """Rounded box centred on the origin, half-size hx x hy and corner radius r, offset by d all round
    (concentric corners)."""
    hx, hy, r = hx + d, hy + d, r + d
    r = max(0.3, min(r, hx - 0.05, hy - 0.05))
    return Manifold.extrude(rrect(hx, hy, r), z1 - z0).translate((0, 0, z0))


def rring_lip(hx, hy, r, z, w=1.2, h=0.5, grow=0.0, below=0.0):
    """Lip on the wall line of an interior rounded rectangle (hx, hy, r): its inner face continues the
    interior wall face, its outer flank slopes at 45 degrees from offset w at z to w - h at z + h.
    grow offsets it outward all round (the matching groove in a lid underside); below extends it under z
    along the same flank."""
    hh = h + grow
    lo = crbox(hx, hy, r, z - below, z - below + 0.001, w + grow + below)
    hi = crbox(hx, hy, r, z + hh - 0.001, z + hh, w - h)
    return Manifold.batch_hull([lo, hi]) - crbox(hx, hy, r, z - below - 1, z + hh + 1, -grow)


def _dash_ripples(hp, rng, keep_out):
    """Wind ripples: wavy two-tier dashes (1.6 mm wide x 0.3 mm, then 0.8 x 0.25 on top) running across
    the plate at a slant, broken into short runs; a run that would cross keep_out (a Manifold) or the
    plate edge is left out whole, so no run is trimmed to a sliver."""
    runs = []
    pitch = 4.6
    xs = np.linspace(-hp * 1.5, hp * 1.5, 121)
    inner = box(-hp + 0.9, hp - 0.9, -hp + 0.9, hp - 0.9, -1, 10)
    for y0 in np.arange(-hp * 1.5, hp * 1.5, pitch):
        a, lam, ph = rng.uniform(0.6, 1.2), rng.uniform(14, 22), rng.uniform(0, 2 * math.pi)
        yc = y0 + a * np.sin(2 * math.pi * xs / lam + ph)
        i = int(rng.integers(0, 4))
        while i < len(xs) - 3:
            n = int(rng.integers(6, 12))
            sx, sy = xs[i:i + n], yc[i:i + n]
            i += n + int(rng.integers(1, 3))
            tiers = []
            for w, z0, h in ((fdm_min(1.6, 2.0), PH - 0.05, 0.3), (fdm_min(0.8, 1.1), PH + 0.25, 0.25)):
                poly = [(x, y - w / 2) for x, y in zip(sx, sy)] + [(x, y + w / 2) for x, y in zip(sx[::-1], sy[::-1])]
                tiers.append(Manifold.extrude(CrossSection([poly]), h).translate((0, 0, z0)))
            run = U(tiers).rotate((0, 0, 18.0))
            if (run - inner).is_empty() and (run ^ keep_out).is_empty():
                runs.append(run)
    return U(runs)


def ripple_plate(hp, rng, keep_out, pebbles=12):
    """Square sand plate (half-size hp, 45-degree top bevel) with slanting two-tier wind-ripple dashes and
    scattered pebbles, all kept off keep_out (a Manifold, e.g. the building footprints)."""
    plate = bevel_plate(-hp, hp, -hp, hp, PH, 0.6)
    parts = [plate, _dash_ripples(hp, rng, keep_out)]
    peb = []
    for _ in range(200):
        x, y = rng.uniform(-hp + 2, hp - 2, 2)
        p = Manifold.sphere(1.0, config.seg(12)).scale((rng.uniform(0.8, 1.4), rng.uniform(0.7, 1.1), 0.5)).translate((x, y, PH))
        if (p ^ keep_out).is_empty():
            peb.append(p)
        if len(peb) >= pebbles:
            break
    return U(parts + peb)


def coursing_cuts(hx, hy, r, z0, z1, rng):
    """Mud-brick coursing over the outer face of a rounded shell (crbox hx, hy, r): horizontal grooves
    every 3.2 mm and, on resin, staggered head joints on the straight runs. Returns cuts."""
    gw, gd = fdm_pick(0.4, 0.6), fdm_pick(0.3, 0.45)
    cuts = []
    zs = np.arange(z0 + 3.2, z1 - 1.5, 3.2)
    for k, z in enumerate(zs):
        cuts.append(crbox(hx, hy, r, z, z + gw, 1.0) - crbox(hx, hy, r, z - 1, z + gw + 1, -gd))
        if config.FDM:     # head joints only on resin: on FDM they leave sub-millimetre lands
            continue
        zb = z - 3.2 + gw if k else z0 + 0.6
        off = 3.0 * (k % 2)
        for sx in (-1, 1):
            for u in np.arange(-hx + r + 1.0 + off, hx - r - 1.0, 6.0):
                cuts.append(box(u - gw / 2, u + gw / 2, sx * hy - gd, sx * hy + gd, zb, z))
            for v in np.arange(-hy + r + 1.0 + off, hy - r - 1.0, 6.0):
                cuts.append(box(sx * hx - gd, sx * hx + gd, v - gw / 2, v + gw / 2, zb, z))
    return cuts


def pointed_lattice(u, z0, w, h, t=T):
    """Face-local pointed window with a diagonal lattice screen set 0.5 mm behind the wall face, a
    raised frame and a 45-degree sill. Returns (cut, add)."""
    cut = pointed_shape(u, z0, w, h, -3, t + 3)
    bw = fdm_pick(0.8, 1.1)
    sp = fdm_pick(2.6, 3.4)
    zc = z0 + h / 2
    bars = []
    for k in np.arange(-h, h + 0.1, sp):
        for ang in (45.0, -45.0):
            bars.append(box(-h, h, 0.5, 1.9, -bw / 2, bw / 2).rotate((0, ang, 0)).translate((u + k, 0, zc)))
    screen = U(bars) ^ pointed_shape(u, z0, w, h, 0.5, 1.9, grow=0.1)
    sill = Manifold.batch_hull([box(u - w / 2 - 1.0, u + w / 2 + 1.0, -1.2, 0.2, z0 - 1.2, z0),
                                box(u - w / 2 - 1.0, u + w / 2 + 1.0, -0.01, 0.2, z0 - 2.4, z0 - 2.39)])
    frame = pointed_shape(u, z0, w, h, -fdm_pick(0.6, 1.1), 0.2, grow=fdm_pick(1.0, 1.2)) - pointed_shape(u, z0 - 1, w, h + 1, -2, 1)
    return cut, U([screen, sill, frame])


def finial(x, y, z, s=1.0):
    """Stacked dome finial: collar, ball, shaft, small ball and spike (scale s)."""
    sg = config.seg(20)
    parts = [cyl(x, y, z - 0.5, 1.4 * s, 1.4 * s, sg, r2=0.9 * s),
             Manifold.sphere(1.3 * s, sg).translate((x, y, z + 1.6 * s)),
             cyl(x, y, z + 2.4 * s, config.r_haft(0.5 * s), 2.6 * s, sg),
             Manifold.sphere(fdm_pick(0.85, 0.95) * s, sg).translate((x, y, z + 5.0 * s)),
             cyl(x, y, z + 5.6 * s, fdm_pick(0.55, 0.7), 2.2 * s, sg, r2=0.3)]
    return U(parts)


def drum_dome(x, y, zb, R, drum, k=1.0, niches=0, fin=1.0):
    """Drum (radius R, height drum) with a 45-degree moulding, dome (radius R, height R*k) and a finial
    of scale fin. niches > 0 cuts that many blind pointed arches 0.6 mm into the drum.
    Returns (dome, z_top)."""
    sg = config.seg(96)
    zd = zb + drum
    body = cyl(x, y, zb - 0.01, R, drum + 0.02, sg)
    mould = U([cyl(x, y, zd - 1.4, R, 0.8, sg, r2=R + 0.8), cyl(x, y, zd - 0.6, R + 0.8, 0.8, sg)])
    cap = (Manifold.sphere(R, sg).scale((1.0, 1.0, k)) ^ box(-R - 1, R + 1, -R - 1, R + 1, 0, R * k + 1)).translate((x, y, zd))
    m = U([body, mould, cap])
    if niches and drum > 4.0:
        cuts = []
        for j in range(niches):
            a = 360.0 * j / niches
            n = pointed_shape(0, zb + 1.0, 2.6, drum - 3.0, -1.0, 0.6).translate((0, -R, 0)).rotate((0, 0, a))
            cuts.append(n.translate((x, y, 0)))
        m = D(m, cuts)
    zt = zd + R * k
    return U([m, finial(x, y, zt - 0.4, fin)]), zt


def dome_cavity(x, y, z, r):
    """45-degree conical cavity (base radius r at z) hollowing a dome lid from below."""
    return cyl(x, y, z - 0.01, r, r, config.seg(64), r2=0.0)


def _star_cs(ro, ri, n=5, rot=0.0):
    pts = []
    for k in range(2 * n):
        a = rot + math.pi * k / n + math.pi / 2
        rr = ro if k % 2 == 0 else ri
        pts.append((rr * math.cos(a), rr * math.sin(a)))
    return CrossSection([pts])


def star_skylights(x, y, zc, polar, ro, n, L, rot=0.0):
    """n star-shaped skylight shafts cut radially from the dome centre (x, y, zc) outward at polar
    degrees from vertical, so the shaft walls stand square to the dome surface. Returns cuts."""
    cuts = []
    for j in range(n):
        az = math.degrees(rot) + 360.0 * j / n
        cuts.append(Manifold.extrude(_star_cs(ro, ro * 0.45, 5), L).rotate((0, polar, az)).translate((x, y, zc)))
    return cuts
