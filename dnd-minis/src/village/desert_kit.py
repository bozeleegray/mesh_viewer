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
import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village.vkit import CYC, U, box, cyl, rod, stone_texture


def lip_dims():
    """Lip width and height (vertical-sided lip; 0.8 mm resin, 1.0 mm FDM wide)."""
    return fdm_pick((0.8, 0.6), (1.0, 0.6))


def lip_gap():
    return fdm_pick(0.3, 0.45)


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


def rug_stack(x, y, z, w=7.0, d=4.5, n=3, rng=None):
    out = []
    for k in range(n):
        ww, dd = w - 0.5 * k, d - 0.3 * k
        b = box(x - ww / 2, x + ww / 2, y - dd / 2, y + dd / 2, z + k * 1.1, z + k * 1.1 + 1.1)
        stripe = box(x - ww / 2 - 1, x + ww / 2 + 1, y - dd / 2 - 0.3, y - dd / 2 + 0.25, z + k * 1.1 + 0.45, z + k * 1.1 + 0.7)
        out.append(b - stripe if not config.FDM else b)
    return U(out)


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


# ------------------------------------------------------------------ props
def cushion(x, y, z, sx=5.0, sy=4.0, h=1.8, rot=0.0):
    c = Manifold.batch_hull([Manifold.sphere(1.0, config.seg(16)).scale((h / 2, h / 2, h / 2)).translate((dx, dy, h / 2))
                             for dx in (-sx / 2 + h / 2, sx / 2 - h / 2) for dy in (-sy / 2 + h / 2, sy / 2 - h / 2)])
    return c.rotate((0, 0, rot)).translate((x, y, z - 0.15))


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


def dome_cavity(x, y, z, r):
    """45-degree conical cavity (base radius r at z) hollowing a dome lid from below."""
    return cyl(x, y, z - 0.01, r, r, config.seg(64), r2=0.0)
