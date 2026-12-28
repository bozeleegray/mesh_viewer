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
from village.vkit import CYC, U, box, cyl, stone_texture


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
