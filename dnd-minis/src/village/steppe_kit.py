"""Shared kit for the Steppe Nomad Camp set (#162).

Helpers:
  grass_plate      short-grass plate with grass tufts, trampled earth patches, hoof prints and stones
  tent_wall        round felt tent wall: felt skirt and upper felt layer, panel seams with stitching,
                   rope bands, inner lattice wall (crossing helical laths), a painted door frame with
                   double door leaves opened inward, and a locating ring lip on the wall top
  felt_roof        removable roof shell revolved from an inner profile (every underside 45 degrees or
                   steeper), with an eave band, roof poles inside, radial ropes outside and an open
                   crown ring (or a closed crown for a decorated finial)
  cloud_scroll, horse_relief, eagle_relief   original relief motifs on a planar face
  cart2, cart4     two-wheeled and four-wheeled carts
  standard         standard pole with a spear tip and a horsehair tassel
  saddle, rope_coil, saddle_blanket, bedroll, chest, bed, low_table, pot_tripod   tack and furniture

Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.vkit import U, box, cyl, cyl_x, cyl_y, rod


# ------------------------------------------------------------------ carts
def wheel(x, y, z, r, axis_y=False, spokes=8, w=None):
    """Spoked wheel standing on z (bottom at z) centred at (x, y); axis along X (default) or Y."""
    w = w or fdm_pick(0.9, 1.2)
    rim = fdm_pick(0.7, 1.0)
    sg = config.seg(40)
    m = cyl(0, 0, -w / 2, r, w, sg) - cyl(0, 0, -w, r - rim, 2 * w, sg)
    m = m + cyl(0, 0, -w * 0.9, r * 0.22, w * 1.8, 16)
    sr = fdm_pick(0.35, 0.5)
    for k in range(spokes):
        a = 2 * math.pi * k / spokes
        m = m + rod((0, 0, 0), ((r - rim * 0.5) * math.cos(a), (r - rim * 0.5) * math.sin(a), 0), sr, 8)
    m = m.rotate((0, 90, 0)) if not axis_y else m.rotate((90, 0, 0))
    return m.translate((x, y, z + r))


def _cart_bed(L, W, zb, hb):
    """Plank bed L x W (along Y x X) at zb with slatted side rails hb high."""
    bt = fdm_pick(0.9, 1.2)
    parts = [box(-W / 2, W / 2, -L / 2, L / 2, zb, zb + bt)]
    pw = fdm_pick(0.6, 1.0)
    for sx in (-1, 1):
        x = sx * (W / 2 - pw / 2)
        parts.append(box(x - pw / 2, x + pw / 2, -L / 2, L / 2, zb + hb - pw, zb + hb))
        for yk in np.linspace(-L / 2 + pw / 2, L / 2 - pw / 2, max(3, int(L / 3.0))):
            parts.append(box(x - pw / 2, x + pw / 2, yk - pw / 2, yk + pw / 2, zb, zb + hb))
    for yk in np.linspace(-L / 2 + 1.0, L / 2 - 1.0, max(2, int(L / 2.2))):    # plank joints
        parts.append(box(-W / 2 + 0.3, W / 2 - 0.3, yk - 0.15, yk + 0.15, zb + bt - 0.1, zb + bt + 0.2))
    return parts


def cart4(x, y, z, ang, L=16.0, W=7.0, r=2.8, load=None):
    """Four-wheeled cart with a tongue resting on the ground ahead (+Y before rotation by ang)."""
    zb = 2 * r - 0.6
    parts = _cart_bed(L, W, z + zb, 2.4)
    ar = fdm_pick(0.5, 0.65)
    for yy in (-L / 2 + r + 0.5, L / 2 - r - 0.5):
        parts.append(cyl_x(yy, z + r, ar, -W / 2 - 1.3, W / 2 + 1.3, 12))
        parts.append(box(-W / 2 + 0.5, W / 2 - 0.5, yy - 0.6, yy + 0.6, z + r, z + zb + 0.1))
        for sx in (-1, 1):
            parts.append(wheel(sx * (W / 2 + 0.8), yy, z - 0.3, r))
    parts.append(rod((0, L / 2 - r, z + r), (0, L / 2 + 7.0, z + fdm_pick(0.6, 0.7) - 0.25), fdm_pick(0.6, 0.7), 10))
    if load is not None:
        parts.append(load.translate((0, 0, z + zb + 0.9)))
    return U(parts).rotate((0, 0, ang)).translate((x, y, 0))


def rope_coil(x, y, z, r=1.6, n=3):
    cr = fdm_pick(0.4, 0.55)
    return U([Manifold.revolve(CrossSection.circle(cr, 10).translate((r - i * 0.15, 0)), 24).translate((x, y, z + cr + i * cr * 1.6))
              for i in range(n)])
