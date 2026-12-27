"""Organic-structure kit for the village sets (#11): bark trunks, buttress roots, branches that cradle a
platform, woven living-wood walls, leaves and overlapping leaf-shingle roofs.

All parts are CSG solids meant to be unioned into one body with the trunk, wall or roof they grow from.
Nothing hangs lower than 45 degrees without support, and every strand, leaf and ridge is at least the print
minimum in resin and FDM mode.

Trunks and roots   chain, bark_trunk, buttress_roots, cradle
Walls              woven_wall (reed or withy weave), living_wall (crossing living branches)
Leaves and roofs   leaf, leaf_plate, leaf_spray, leaf_shingle, leaf_shingle_cone

Units mm, Z up."""
import math

import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village.vkit import U, box, cyl


# ------------------------------------------------------------------ trunks, roots, branches
def chain(pts, r, seg=None):
    """Rods through a polyline with spheres at the joints. r: one radius or one per point."""
    rs = [r] * len(pts) if np.isscalar(r) else list(r)
    s = seg or config.seg(20)
    parts = []
    for (p, q, ra, rb) in zip(pts[:-1], pts[1:], rs[:-1], rs[1:]):
        parts.append(Manifold.batch_hull([Manifold.sphere(ra, s).translate(tuple(p)),
                                          Manifold.sphere(rb, s).translate(tuple(q))]))
    return U(parts)


def bark_trunk(x, y, z0, z1, r_of_z, rng, n_ridge=12, z_ridge=None):
    """Revolved trunk at (x, y) from z0 to z1 with radius r_of_z(z) and (resin and FDM) lengthwise bark
    ridges standing 0.4 mm proud. z_ridge: height range of the ridges, if not the whole trunk."""
    zs = np.linspace(z0, z1, 24)
    prof = [(0.0, z0)] + [(float(r_of_z(z)), float(z)) for z in zs] + [(0.0, z1)]
    body = Manifold.revolve(CrossSection([prof]), config.seg(48)).translate((x, y, 0))
    rr = config.r_haft(0.55)
    zr0, zr1 = z_ridge if z_ridge else (z0 + 0.5, z1 - 1.0)
    ridges = []
    for k in range(n_ridge):
        a = 2 * math.pi * (k + rng.uniform(-0.25, 0.25)) / n_ridge
        za = zr0 + rng.uniform(0.0, 2.0)
        zb = zr1 - rng.uniform(0.0, 4.0)
        if zb - za < 4.0:
            continue
        pts = []
        for z in np.linspace(za, zb, 10):
            r = r_of_z(z) + 0.4 - rr
            aa = a + 0.05 * math.sin(z * 0.2 + k)
            pts.append((x + r * math.cos(aa), y + r * math.sin(aa), z))
        ridges.append(chain(pts, rr, config.seg(12)))
    return U([body] + ridges)


def buttress_roots(x, y, r0, angles, rng, z_top=7.0, reach=6.0, z_plate=2.0):
    """Buttress roots of a trunk of radius r0 at (x, y), one per angle (degrees): each a hull from a bulge on
    the trunk foot at z_top down to a flattened tip `reach` mm out on the plate, whose top is z_plate."""
    out = []
    for a in angles:
        c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
        L = r0 + reach * rng.uniform(0.85, 1.1)
        inner = Manifold.sphere(1.7, config.seg(16)).translate((x + (r0 - 0.6) * c, y + (r0 - 0.6) * s, z_top))
        mid = Manifold.sphere(1.0, config.seg(16)).scale((1.9, 1.9, 1.3)).translate(
            (x + (r0 + 0.45 * (L - r0)) * c, y + (r0 + 0.45 * (L - r0)) * s, z_plate + 1.0))
        tip = Manifold.sphere(1.0, config.seg(16)).scale((1.3, 1.3, 0.8)).translate((x + L * c, y + L * s, z_plate - 0.1))
        out += [Manifold.batch_hull([inner, mid]), Manifold.batch_hull([mid, tip])]
    return U(out)


def cradle(x, y, r_of_z, z_top, angles, reach, rng, r=1.9, fork=26.0, gap=0.1):
    """Branches that cradle a platform whose flat underside is at z_top. Each limb leaves the trunk at (x, y)
    (radius r_of_z(z)), sweeps up and out no flatter than 45 degrees, and forks into two arms, spread `fork`
    degrees either side, that end in flat pads `reach` mm from the trunk axis. The pads stop `gap` below
    z_top, so piles or a joint carry the platform and set its height. angles in degrees; r: limb radius."""
    out = []
    for a in angles:
        def at(rad, ang, z):
            t = math.radians(ang)
            return np.array([x + rad * math.cos(t), y + rad * math.sin(t), z])
        z_pad = z_top - gap
        rt = float(r_of_z(z_pad))
        rf = rt + 0.45 * (reach - rt)                     # fork radius
        tip = [at(reach, a + s * fork * rng.uniform(0.9, 1.1), z_pad) for s in (-1, 1)]
        arm = max(math.hypot(*(p - at(rf, a, z_pad))[:2]) for p in tip)
        zf = z_pad - 1.08 * arm                           # arms rise just over 45 degrees
        z0 = zf - 1.15 * (rf - rt) - 1.0
        root = at(float(r_of_z(z0)) - 0.8, a, z0)
        out.append(chain([root, at((rt + rf) / 2, a, (z0 + zf) / 2 - 0.3), at(rf, a, zf)], [r * 1.25, r, r * 0.9]))
        for p in tip:
            pad = cyl(p[0], p[1], z_pad - 1.2, 0.7 * r, 1.2, config.seg(20), r2=r)
            out += [chain([at(rf, a, zf), p - (0, 0, 1.2)], [r * 0.9, r * 0.68]), pad]
    m = U(out)
    b = m.bounding_box()
    return m ^ box(b[0] - 1, b[3] + 1, b[1] - 1, b[4] + 1, b[2] - 1, z_top - gap)


# ------------------------------------------------------------------ woven walls
def _sector(r, a0, a1, z0, z1):
    """Wedge (pie slice) of radius r between angles a0 and a1 (radians), centred on the wall axis."""
    n = max(2, int(math.ceil((a1 - a0) / 0.2)))
    pts = [(0.0, 0.0)] + [(r * math.cos(a), r * math.sin(a)) for a in np.linspace(a0, a1, n + 1)]
    return Manifold.extrude(CrossSection([pts]), z1 - z0).translate((0, 0, z0))


def woven_wall(R, z0, z1, n_stakes):
    """Woven-reed texture round a round wall of outer radius R: vertical stakes, and horizontal withies
    passing alternately in front of and behind them, rows offset by one stake."""
    seg = config.seg(128)
    h = fdm_pick(1.0, 1.2)
    pitch = h + 0.14
    rows = list(np.arange(z0 + 0.1, z1 - h, pitch))
    ann = lambda ro, za, zb: cyl(0, 0, za, ro, zb - za, seg) - cyl(0, 0, za - 1, R - 0.6, zb - za + 2, seg)
    lo = U([ann(R + 0.15, z, z + h) for z in rows])
    hi = [U([ann(R + 0.45, z, z + h) for z in rows[p::2]]) for p in (0, 1)]
    da = 2 * math.pi / n_stakes
    wedges = [U([_sector(R + 2, j * da, (j + 1) * da, z0 - 1, z1 + 1) for j in range(p, n_stakes, 2)]) for p in (0, 1)]
    weave = U([lo, hi[0] ^ wedges[0], hi[1] ^ wedges[1]])
    sr = fdm_pick(0.55, 0.65)
    stakes = [cyl((R + 0.2) * math.cos(j * da), (R + 0.2) * math.sin(j * da), z0, sr, z1 - z0, config.seg(12))
              for j in range(n_stakes)]
    return U([weave] + stakes)
