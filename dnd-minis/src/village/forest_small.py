"""Forest Treetop Village (#314): the three 1x1 pieces.

- Mushroom House (#331, `forest_mushroom_house`): a fey house in the hollow stalk of a giant mushroom.
  Base: moss plate, flared hollow stalk with a round-topped door, two round windows with raised frames,
  a stool and a bedroll on a rug inside, a sleeping loft with a chest and a ladder, two bracket-fungus
  shelves with jars and a book, a glow-mushroom lamp, a stepping-stone path and a cluster of small
  mushrooms. Cap: separate
  print; a plug drops into the stalk mouth; flat seat ring, 45-degree gill skirt with radial gills, domed
  top with raised spots.
- Hanging Pod Dwelling (#317, `forest_pod_dwelling`): a woven pod hung from a branch. Stand: moss plate,
  a barked trunk in the back-right corner with buttress roots and a branch arm sweeping over the plate,
  knots on the branch either side of the hanger seat, leaf sprays. Pod: separate print; egg-shaped hollow
  shell wrapped in crossing woven strands, a round door with a rim and a twig perch, a 45-degree cone
  underneath ending in a bound tassel knob, and a rope hanger that ends in a hook laid over the branch.
- Ranger's Lookout (#322, `forest_ranger_lookout`): a slender trunk that forks into four limbs under a
  square plank deck. Base: moss plate, buttress roots, trunk with bark ridges and snapped branch stubs,
  four limbs with locating pins on their tips, a cross bar under the deck front and a rope ladder hung
  from it. Lookout: separate print, 25.0 mm square deck (one 25 mm base stands on it), corner posts with
  splayed rails kept outside the 25 mm circle, and a lantern on a bracket.

Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village.vkit import CLEAR, G, T, D, U, bevel_plate, box, cyl, cyl_y, rod
from village.stilts import _pin, ladder, lashing
from village.swamp_tower import socket
from village.swamp_walks import _deck

PH = 2.0                 # moss plate height (top surface)
HP = G / 2 - 0.2         # plate half-width


# ------------------------------------------------------------------ shared helpers
def moss_plate(rng, keep_out=()):
    """1x1 plate with a 45-degree top bevel, moss tufts and (resin) fallen leaves. keep_out: [(x, y, r)]
    discs left clear for stalks, trunks and paths."""
    plate = bevel_plate(-HP, HP, -HP, HP, PH, 0.6)

    def free(x, y, r):
        return all(math.hypot(x - a, y - b) > c + r for a, b, c in keep_out) and abs(x) < HP - r - 0.8 \
            and abs(y) < HP - r - 0.8

    tufts = []
    for _ in range(60):
        x, y = rng.uniform(-HP, HP, 2)
        r = float(rng.uniform(1.0, 2.0))
        if not free(x, y, r):
            continue
        tufts.append(Manifold.sphere(r, config.seg(16)).scale((1.0, 1.0, 0.45)).translate((x, y, PH - 0.1)))
        if len(tufts) >= 16:
            break
    leaves = []
    if not config.FDM:
        for _ in range(40):
            x, y = rng.uniform(-HP, HP, 2)
            if not free(x, y, 1.6):
                continue
            a = float(rng.uniform(0, 180))
            leaves.append(Manifold.sphere(1.0, config.seg(16)).scale((1.6, 0.8, 0.35))
                          .rotate((0, 0, a)).translate((x, y, PH - 0.05)))
            if len(leaves) >= 10:
                break
    return U([plate] + tufts + leaves)


def toadstool(x, y, z, h, rc, rs=None):
    """Small mushroom standing at z: stalk radius rs, cap radius rc whose underside rises at 45 degrees
    from the stalk to the rim (prints without supports), domed on top."""
    rs = rs if rs is not None else config.r_haft(max(0.5, rc * 0.35))
    rc = max(rc, rs + 0.6)
    rim = h + (rc - rs)
    prof = [(0.0, -0.3), (rs * 1.15, -0.3), (rs, h * 0.5), (rs, h), (rc, rim), (rc, rim + 0.5),
            (rc * 0.8, rim + rc * 0.45), (rc * 0.4, rim + rc * 0.68), (0.0, rim + rc * 0.72)]
    return Manifold.revolve(CrossSection([prof]), config.seg(24)).translate((x, y, z))


def _chain(pts, r, seg=None):
    """Rods through a polyline with spheres at the joints. r: one radius or one per point."""
    rs = [r] * len(pts) if np.isscalar(r) else list(r)
    s = seg or config.seg(20)
    parts = []
    for (p, q, ra, rb) in zip(pts[:-1], pts[1:], rs[:-1], rs[1:]):
        parts.append(Manifold.batch_hull([Manifold.sphere(ra, s).translate(tuple(p)),
                                          Manifold.sphere(rb, s).translate(tuple(q))]))
    return U(parts)


def _bark_trunk(x, y, z0, z1, r_of_z, rng, n_ridge=12, z_ridge=None):
    """Revolved trunk at (x, y) from z0 to z1 with radius r_of_z(z) and (resin and FDM) lengthwise bark
    ridges standing 0.4 mm proud."""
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
        ridges.append(_chain(pts, rr, config.seg(12)))
    return U([body] + ridges)


def _roots(x, y, r0, angles, rng, z_top=7.0, reach=6.0):
    """Buttress roots: each a hull from a bulge on the trunk foot down to a flattened tip on the plate."""
    out = []
    for a in angles:
        c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
        L = r0 + reach * rng.uniform(0.85, 1.1)
        inner = Manifold.sphere(1.7, config.seg(16)).translate((x + (r0 - 0.6) * c, y + (r0 - 0.6) * s, z_top))
        mid = Manifold.sphere(1.0, config.seg(16)).scale((1.9, 1.9, 1.3)).translate(
            (x + (r0 + 0.45 * (L - r0)) * c, y + (r0 + 0.45 * (L - r0)) * s, PH + 1.0))
        tip = Manifold.sphere(1.0, config.seg(16)).scale((1.3, 1.3, 0.8)).translate((x + L * c, y + L * s, PH - 0.1))
        out += [Manifold.batch_hull([inner, mid]), Manifold.batch_hull([mid, tip])]
    return U(out)


def _leaf_spray(p, d, rng, n=5, size=1.9):
    """Leaves round a branch point p: flattened ellipsoids 1.0 mm (resin) / 1.2 mm (FDM) thick, tilted so
    no face looks straight down."""
    t = fdm_pick(1.0, 1.2)
    out = []
    for k in range(n):
        a = float(d + rng.uniform(-70, 70))
        tilt = float(rng.uniform(25, 40))
        off = np.array([math.cos(math.radians(a)), math.sin(math.radians(a)), 0.0]) * size * 0.9
        leaf = Manifold.sphere(1.0, config.seg(16)).scale((size, size * 0.5, t / 2))
        out.append(leaf.rotate((0, -tilt, a)).translate(tuple(np.asarray(p, float) + off + (0, 0, rng.uniform(-0.5, 0.8)))))
    return U(out)


# ------------------------------------------------------------------ Mushroom House (#331)
def _wall_pt(a, r, t):
    """Point at polar angle a (degrees from +x) and radius r, moved t mm along the tangent."""
    ar = math.radians(a)
    return (r * math.cos(ar) - t * math.sin(ar), r * math.sin(ar) + t * math.cos(ar))


def _fungus_shelf(a, z, r_in, R=3.2):
    """Bracket-fungus shelf growing from the inner stalk wall at polar angle a: a half-disc top at z
    with a 45-degree conical underside, trimmed to the hollow."""
    cx, cy = r_in * math.cos(math.radians(a)), r_in * math.sin(math.radians(a))
    body = U([cyl(cx, cy, z - 1.0, R, 1.0, config.seg(32)), cyl(cx, cy, z - 1.0 - R + 0.4, 0.4, R - 0.4 + 0.01, config.seg(32), r2=R)])
    return body ^ cyl(0, 0, z - 10, r_in + 0.6, 20, config.seg(64))


def _jar_small(x, y, z):
    """Small lidded jar standing on z."""
    r = fdm_pick(0.7, 0.8)
    return U([cyl(x, y, z - 0.05, r, 1.4, config.seg(16)), cyl(x, y, z + 1.3, r * 0.6, 0.5, config.seg(12)),
              Manifold.sphere(r * 0.5, config.seg(12)).translate((x, y, z + 1.9))])


def _hull_lid(x0, x1, y0, y1, z):
    """Rounded chest lid: a hull of the chest top and a narrower ridge."""
    return Manifold.batch_hull([box(x0, x1, y0, y1, z, z + 0.01), box(x0, x1, y0 + 0.6, y1 - 0.6, z + 0.9, z + 0.91)])


def mushroom_house(seed=331):
    """Mushroom House (1x1). Pieces: base, cap."""
    rng = np.random.default_rng(seed)
    z_top = 40.0                       # stalk mouth = cap seat
    r_in = 7.0                         # hollow radius

    def r_out(z):
        return 9.6 + 1.6 * math.exp(-(z - PH) / 3.0)

    zs = np.linspace(PH - 0.3, z_top, 20)
    outer = Manifold.revolve(CrossSection([[(0.0, zs[0])] + [(r_out(z), z) for z in zs] + [(0.0, z_top)]]),
                             config.seg(72))
    hollow = cyl(0, 0, PH, r_in, z_top, config.seg(64))
    stalk = outer - hollow

    # round-topped front door (width 11, 31 tall) with a raised frame, two round windows
    dw, dh = 11.0, 31.0
    zc = PH + dh - dw / 2

    def arch(w, h, z0, y0, y1):
        r = w / 2
        return U([box(-r, r, y0, y1, z0, z0 + h - r), cyl_y(0, z0 + h - r, r, y0, y1, config.seg(40))])

    grown = Manifold.revolve(CrossSection([[(0.0, PH)] + [(r_out(z) + 1.0, z) for z in zs[1:]] + [(0.0, z_top)]]),
                             config.seg(72)) - cyl(0, 0, PH - 1.0, r_in + 0.01, 60.0, config.seg(64))
    frame = arch(dw + 4.0, dh + 2.0, PH, -20, 0) ^ grown
    # door and window cuts splay radially, so the jambs meet the curved stalk square-on (no thin wedges)
    rs = r_out(PH + 15.0)
    door_cut = Manifold.batch_hull([arch(dw * 5.0 / rs, dh + 0.5, PH - 0.5, -5.01, -5.0),
                                    arch(dw * 16.0 / rs, dh + 0.5, PH - 0.5, -16.0, -15.99)])

    def ray_cone(r, zw, a):
        return Manifold.cylinder(16.0, 0.05, r * 16.0 / rs, config.seg(32)).rotate((90, 0, 0)).translate((0, 0, zw)) \
            .rotate((0, 0, a))
    wins, win_cuts = [], []
    for a in (75.0, -75.0):               # left and right sides, a little forward of centre
        zw = PH + 21.0
        ring = ray_cone(3.9, zw, a) ^ grown
        cut = ray_cone(2.7, zw, a)
        bar = box(-0.45, 0.45, -20, 0, zw - 3.6, zw + 3.6).rotate((0, 0, a)) ^ \
            (cyl(0, 0, PH, r_out(zw) - 0.3, 40.0, config.seg(64)) - cyl(0, 0, PH, r_in + 0.3, 40.0, config.seg(64)))
        wins.append(ring)
        win_cuts.append(cut)
        wins.append(bar)                   # cross mullion left after the cut
    stalk = D(U([stalk, frame] + [w for w in wins[0::2]]), [door_cut] + win_cuts)
    stalk = U([stalk] + wins[1::2])
    # furnishings: stool and bedroll on the floor
    stool = U([cyl(2.6, 2.4, PH + 3.0, 0.8, 1.2, config.seg(24), r2=2.0),     # 45-degree seat underside
               cyl(2.6, 2.4, PH + 4.2, 2.0, 0.7, config.seg(24)),
               cyl(2.6, 2.4, PH - 0.1, config.r_haft(0.8), 3.3, config.seg(12))])
    bed = Manifold.sphere(1.0, config.seg(24)).scale((4.2, 2.2, 1.3)).rotate((0, 0, 20.0)).translate((-1.8, 3.8, PH + 0.6))
    # a round rug, a sleeping loft over the back half on a 45-degree conical bracket with a ladder and a
    # chest, two bracket-fungus shelves with jars and a book, a glow-mushroom lamp by the wall
    rt = fdm_pick(0.5, 0.8)
    rug = cyl(0.6, 1.2, PH - 0.1, 4.2, rt + 0.1, config.seg(40))
    if not config.FDM:
        rug = D(rug, [cyl(0.6, 1.2, PH + rt - 0.25, 3.6, 1, config.seg(40)) - cyl(0.6, 1.2, PH, 3.2, 2, config.seg(40))])
    zl = PH + 27.0
    half = box(-r_in - 1, r_in + 1, 0.5, r_in + 1, zl - 9.0, zl + 0.01)
    loft = U([cyl(0, 0, zl - 1.4, r_in + 0.3, 1.4, config.seg(64)),
              cyl(0, 0, zl - 7.4, 0.6, 6.01, config.seg(64), r2=r_in + 0.3)]) ^ half
    loft_items = [box(-4.0, 0.0, 2.6, 5.4, zl - 0.01, zl + 2.4),                                  # chest
                  _hull_lid(-4.0, 0.0, 2.6, 5.4, zl + 2.39)]
    lad = ladder((3.6, -4.0, PH - 0.1), (3.6, 0.7, zl), 3.0, rungs=7, r_rail=0.55, r_rung=0.45, extend=2.0)
    shelves = [_fungus_shelf(a, zz, r_in) for a, zz in ((180.0, PH + 11.0), (130.0, PH + 17.0))]
    sh_items = [_jar_small(*_wall_pt(180.0, r_in - 1.4, -0.9), PH + 11.0), _jar_small(*_wall_pt(180.0, r_in - 1.4, 0.9), PH + 11.0),
                box(-0.8, 0.8, -0.6, 0.6, 0, 1.0).rotate((0, 0, 40)).translate((*_wall_pt(130.0, r_in - 1.3, 0.0), PH + 16.99))]
    lamp = toadstool(*_wall_pt(250.0, r_in - 1.6, 0.0), PH - 0.2, 3.4, 1.4)
    # stepping stones and a little cluster of toadstools
    stones = [cyl(x, y, PH - 0.4, r, 0.9, config.seg(16), r2=r - 0.4) for x, y, r in
              ((-0.5, -11.0, 1.6), (2.6, -11.6, 1.2))]
    shrooms = [toadstool(-9.8, -9.4, PH - 0.2, 3.0, 1.8), toadstool(-11.0, -7.4, PH - 0.2, 1.8, 1.2),
               toadstool(10.1, -9.0, PH - 0.2, 2.4, 1.5), toadstool(9.6, 10.0, PH - 0.2, 3.4, 2.0),
               toadstool(-10.0, 9.8, PH - 0.2, 2.2, 1.4)]
    plate = moss_plate(rng, keep_out=[(0, 0, 11.5), (0, -11.3, 2.6)])
    base = U([plate, stalk, stool, bed, rug, loft, lad, lamp] + loft_items + shelves + sh_items + stones + shrooms) ^ \
        box(-HP, HP, -HP, HP, -1, 200)

    # ---- cap: plug, seat disc, 45-degree gill skirt, domed top with raised spots
    rc = 12.45
    r_seat = 9.6
    z_rim = z_top + (rc - r_seat)
    plug = cyl(0, 0, z_top - 2.0, r_in - CLEAR, 2.05, config.seg(64))
    t_dome = np.linspace(0.0, math.pi / 2, 14)
    dome = [(rc * math.cos(t), z_rim + 0.8 + 11.5 * math.sin(t)) for t in t_dome]
    prof = [(0.0, z_top), (r_seat, z_top), (rc, z_rim), (rc, z_rim + 0.8)] + dome[1:-1] + [(0.0, z_rim + 12.3)]
    cap = Manifold.revolve(CrossSection([prof]), config.seg(96))
    # gills: radial ribs standing 0.6 mm proud of the 45-degree skirt
    gr = config.r_haft(0.45)
    nrm = np.array([1.0, -1.0]) / math.sqrt(2.0)
    gills = []
    for k in range(36):
        a = 2 * math.pi * k / 36
        (ra, za), (rb_, zb_) = [np.array(p) + nrm * (0.6 - gr) for p in ((r_seat + 0.5, z_top + 0.5), (rc - 0.4, z_rim - 0.4))]
        gills.append(rod((ra * math.cos(a), ra * math.sin(a), za), (rb_ * math.cos(a), rb_ * math.sin(a), zb_), gr,
                         config.seg(12)))
    spots = []
    for k in range(11):
        t = float(rng.uniform(0.25, 1.25)) if k else 1.5
        a = float(rng.uniform(0, 2 * math.pi))
        r_s = float(rng.uniform(1.1, 2.0)) if k else 1.8
        rr = rc * math.cos(t)
        z = z_rim + 0.8 + 11.5 * math.sin(t)
        spots.append(Manifold.sphere(r_s, config.seg(20)).scale((1.0, 1.0, 0.45))
                     .rotate((0, math.degrees(math.pi / 2 - t), math.degrees(a)) if k else (0, 0, 0))
                     .translate((rr * math.cos(a) * 0.985, rr * math.sin(a) * 0.985, z - 0.1)))
    cap = U([cap, plug] + spots + gills) ^ box(-HP, HP, -HP, HP, 0, 200)
    return {"base": base, "cap": cap}


mushroom_house.open_view = (("cap",),)
mushroom_house.open_el = 75.0


# ------------------------------------------------------------------ Hanging Pod Dwelling (#317)
def pod_dwelling(seed=317):
    """Hanging Pod Dwelling (1x1). Pieces: stand, pod."""
    rng = np.random.default_rng(seed)
    TX, TY = 8.6, 8.8                  # trunk axis (back-right corner)
    XP, YP = -1.8, -1.6                # pod axis
    zb = 47.0                          # branch axis height over the pod
    rb = 1.9                           # branch radius at the hanger seat

    def tr(z):
        return 2.9 + 1.8 * math.exp(-(z - PH) / 3.0) - 0.012 * max(0.0, z - 10.0)

    z_tt = zb + 6.0
    trunk = _bark_trunk(TX, TY, PH - 0.3, z_tt, tr, rng, n_ridge=9, z_ridge=(PH + 1.0, z_tt - 2.0))
    crown = Manifold.sphere(tr(z_tt), config.seg(32)).scale((1, 1, 0.8)).translate((TX, TY, z_tt))
    roots = _roots(TX, TY, 3.6, (150.0, 215.0, 260.0, 95.0), rng, z_top=5.5, reach=4.2)
    # branch arm: leaves the trunk, rises over the plate and runs level along X over the pod
    path = [(TX - 1.0, TY - 1.0, zb - 9.0), (5.0, 3.6, zb - 3.4), (2.2, YP, zb - 0.3),
            (XP, YP, zb), (-7.6, YP, zb + 0.4), (-10.6, YP + 0.6, zb + 1.5)]
    radii = [2.5, 2.2, 2.0, rb, 1.6, config.r_haft(0.9)]
    branch = _chain(path, radii, config.seg(24))
    knots = [Manifold.sphere(1.0, config.seg(16)).scale((0.9, 1.15, 1.0)).translate((XP + s * 3.0, YP, zb + rb - 0.2))
             for s in (-1, 1)]
    twig = _chain([(5.0, 3.6, zb - 3.4), (4.0, 1.2, zb + 3.5), (3.4, 0.0, zb + 6.0)], [1.2, 0.8, config.r_haft(0.55)])
    sprays = [_leaf_spray((-10.4, YP + 0.6, zb + 2.0), 180.0, rng, n=6),
              _leaf_spray((3.4, 0.0, zb + 6.2), 120.0, rng, n=5),
              _leaf_spray((TX - 0.5, TY - 0.5, z_tt + 1.5), 200.0, rng, n=6)]
    shrooms = [toadstool(-9.6, 9.6, PH - 0.2, 2.6, 1.6), toadstool(-11.0, 7.6, PH - 0.2, 1.6, 1.1),
               toadstool(10.4, -9.6, PH - 0.2, 2.0, 1.3)]
    plate = moss_plate(rng, keep_out=[(TX, TY, 7.0), (XP, YP, 3.0)])
    stand = U([plate, trunk, crown, roots, branch, twig] + knots + sprays + shrooms) ^ box(-HP, HP, -HP, HP, -1, 200)

    # ---- pod: revolved egg shell, 45-degree cone below, woven strands, round door, rope hanger
    z0 = PH + 5.0                      # pod knob bottom (hangs 5 mm above the moss)
    rk = 1.3
    rmax = 8.6
    z_cone = z0 + 1.6 + (rmax - rk)    # top of the 45-degree under-cone
    z_belly = z_cone + 6.5
    z_top = z_belly + 11.5
    r_top = 2.3

    def pod_r(z):
        if z <= z0 + 1.6:
            return rk
        if z <= z_cone:
            return rk + (z - z0 - 1.6)
        if z <= z_belly:
            return rmax
        u = (z - z_belly) / (z_top - z_belly)
        return r_top + (rmax - r_top) * math.cos(u * math.pi / 2) ** 0.8

    zs = sorted(set([z0, z0 + 1.6] + list(np.linspace(z0 + 1.6, z_cone, 6)) + list(np.linspace(z_cone, z_top, 18))))
    shell = Manifold.revolve(CrossSection([[(0.0, z0)] + [(pod_r(z), z) for z in zs] + [(0.0, z_top)]]),
                             config.seg(64))
    zf = z_cone + 1.0                  # inside floor
    zi = np.linspace(zf, z_top - 2.6, 14)
    inner = Manifold.revolve(CrossSection([[(0.0, zf)] + [(max(0.6, pod_r(z) - T), z) for z in zi] + [(0.0, zi[-1])]]),
                             config.seg(64))
    # inner roof must stay at 45 degrees or steeper: cone it off above the last ring
    rl = max(0.6, pod_r(zi[-1]) - T)
    inner = U([inner, cyl(0, 0, zi[-1] - 0.01, rl, rl, config.seg(64), r2=0.05)])
    # woven strands: two families of helices crossing at about 70 degrees
    sr = config.r_haft(0.5)
    strands = []
    nh = 10
    for fam in (1, -1):
        for k in range(nh):
            a0 = 2 * math.pi * k / nh
            pts = []
            for z in np.linspace(z0 + 1.8, z_top - 0.6, 22):
                a = a0 + fam * (z - z0) * 0.16
                r = pod_r(z) + sr * 0.55
                pts.append((r * math.cos(a), r * math.sin(a), z))
            strands.append(_chain(pts, sr, config.seg(12)))
    bands = [lashing(0, 0, z_top - 1.4, r_top + 0.2, turns=2), lashing(0, 0, z0 + 0.3, rk + 0.1, turns=1)]
    # round door at the front with a rim and a twig perch under it
    zd = z_belly - 0.5
    rd = 3.6
    rim = (cyl_y(0, zd, rd + 1.2, -12, 0, config.seg(32)) - cyl_y(0, zd, rd, -12, 0, config.seg(32))) ^ \
        (Manifold.revolve(CrossSection([[(0.0, z0)] + [(pod_r(z) + 1.0, z) for z in zs] + [(0.0, z_top)]]),
                          config.seg(64)) - cyl(0, 0, zd - 10, rmax - 1.0, 20, config.seg(64)))
    door = cyl_y(0, zd, rd, -12, 0, config.seg(32))
    perch = _chain([(-2.4, -(rmax - 0.4), zd - rd - 1.6), (0.0, -(rmax + 1.0), zd - rd - 1.4),
                    (2.6, -(rmax - 0.3), zd - rd - 1.7)], config.r_haft(0.55))
    pod = D(U([shell] + strands + bands + [rim, perch]), [inner, door])
    # rope hanger: up from the crown knot, round behind the branch (+Y) and hooked over it
    hr = config.r_haft(0.6)
    off = rb + 0.45 + hr               # hook leg offset from the branch axis
    z_hk = zb + rb + 0.45 + hr         # hook bar height
    rel_b = YP                         # pod hangs from the branch it is under
    knot = Manifold.sphere(1.5, config.seg(20)).scale((1, 1, 0.8)).translate((0, 0, z_top + 0.4))
    hook = _chain([(0, 0, z_top), (0, 0.6, z_top + 4.0), (0, off, zb - rb - 1.0), (0, off, z_hk),
                   (0, -off, z_hk), (0, -off, zb - 0.6)], hr, config.seg(16))
    pod = U([pod, knot, hook]).translate((XP, rel_b, 0))
    return {"stand": stand, "pod": pod}


# ------------------------------------------------------------------ Ranger's Lookout (#322)
def ranger_lookout(seed=322):
    """Ranger's Lookout (1x1). Pieces: base, lookout."""
    rng = np.random.default_rng(seed)
    z_p = 48.0                         # limb tips = deck underside
    z_fork = 32.0
    q = 7.0                            # limb tip offset
    tips = [(sx * q, sy * q) for sy in (-1, 1) for sx in (-1, 1)]

    def tr(z):
        return 2.6 + 2.0 * math.exp(-(z - PH) / 3.0) - 0.006 * max(0.0, z - 8.0)

    trunk = _bark_trunk(0.0, 0.0, PH - 0.3, z_fork + 1.5, tr, rng, n_ridge=9, z_ridge=(PH + 1.0, z_fork))
    roots = _roots(0.0, 0.0, 3.6, (20.0, 110.0, 200.0, 300.0, 160.0), rng, z_top=5.0, reach=5.5)
    limbs, pins = [], []
    for (x, y) in tips:
        r_f = tr(z_fork)
        p0 = (0.25 * x / q, 0.25 * y / q, z_fork - 1.0)
        p1 = (x * 0.55, y * 0.55, z_fork + 7.5)
        p2 = (x, y, z_p - 3.5)
        limbs.append(_chain([p0, p1, p2], [r_f * 0.75, 1.75, 1.6], config.seg(24)))
        limbs.append(cyl(x, y, z_p - 3.6, 1.6, 3.6, config.seg(24)))
        pins.append(_pin(x, y, z_p))
    # snapped branch stubs and one living twig with leaves on the trunk
    stubs = []
    for a, z, L in ((40.0, 14.0, 3.6), (215.0, 22.0, 3.0), (300.0, 27.0, 2.6)):
        c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
        r0 = tr(z)
        stubs.append(_chain([(r0 * 0.5 * c, r0 * 0.5 * s, z - 0.6), ((r0 + L) * c, (r0 + L) * s, z + L * 1.0)],
                            [1.2, config.r_haft(0.8)], config.seg(16)))
    twig = _chain([(1.0, -1.0, 18.0), (6.5, -4.8, 23.5), (9.4, -6.4, 27.0)], [1.2, 0.9, config.r_haft(0.55)])
    leaves = _leaf_spray((9.4, -6.4, 27.4), -40.0, rng, n=6)
    # cross bar under the deck front, tied to the two front limbs; the rope ladder hangs from it
    zbar = z_p - 3.0
    bar = U([rod((-q - 0.6, -q, zbar), (q + 0.6, -q, zbar), 0.95, config.seg(20)),
             lashing(-q, -q, zbar - 0.7, 1.7, turns=1), lashing(q, -q, zbar - 0.7, 1.7, turns=1)])
    lad = ladder((0.0, -10.6, PH - 0.2), (0.0, -q - 1.05, zbar - 0.2), 5.0, rungs=13, r_rail=0.5, r_rung=0.45,
                 extend=0.0)
    knots = [Manifold.sphere(config.r_haft(0.5) + 0.4, config.seg(16)).translate((sx * 2.5, -10.6, PH + 0.2))
             for sx in (-1, 1)]
    shrooms = [toadstool(9.6, 9.0, PH - 0.2, 2.4, 1.5), toadstool(-9.8, 8.4, PH - 0.2, 3.0, 1.8),
               toadstool(-10.8, 10.4, PH - 0.2, 1.6, 1.0)]
    plate = moss_plate(rng, keep_out=[(0, 0, 9.0), (0, -10.6, 3.6)])
    base = U([plate, trunk, roots, twig, leaves, bar, lad] + limbs + pins + stubs + knots + shrooms) ^ \
        box(-HP, HP, -HP, HP, -1, 200)

    # ---- lookout: square plank deck on the four limb pins, corner posts, splayed rails, lantern
    A = 12.5
    deck, zt = _deck([(-A, A, -A, A, "x", {"x0", "x1", "y0", "y1"})], rng, z=z_p, sockets=tips)
    c = 10.6
    cp = fdm_pick(0.95, 1.0)
    h_post = 13.0
    posts = [U([cyl(sx * c, sy * c, zt - 0.3, cp, h_post + 0.3, config.seg(20)),
                Manifold.sphere(cp * 1.25, config.seg(16)).translate((sx * c, sy * c, zt + h_post))])
             for sx in (-1, 1) for sy in (-1, 1)]
    e, s_end = 11.6, 7.4
    rr = config.r_haft(0.55)
    sr = config.r_haft(0.75)
    rail = []
    for sx in (-1, 1):
        for sy in (-1, 1):
            pc = (sx * c, sy * c)
            for (x, y) in ((sx * s_end, sy * e), (sx * e, sy * s_end)):
                if sy < 0 and abs(x) < 8.0:
                    continue       # front opening over the ladder
                rail.append(cyl(x, y, zt - 0.3, sr, 9.8, config.seg(16)))
                rail.append(Manifold.sphere(sr * 1.15, config.seg(16)).translate((x, y, zt + 9.6)))
                for zr in (zt + 4.6, zt + 9.0):
                    rail.append(rod((pc[0], pc[1], zr), (x, y, zr), rr))
            for zr in (zt + 4.6, zt + 9.0):
                rail.append(lashing(pc[0], pc[1], zr - 0.5, cp, turns=1))
    # lantern on a short bracket on the outer side of the back-left post, outside the 25 mm circle
    lz = zt + h_post - 1.0
    lx, ly = -11.45, 11.45
    lr = 1.0
    lantern = U([rod((-c, c, lz), (lx, ly, lz), config.r_haft(0.5)),
                 rod((lx, ly, lz), (lx, ly, lz - 2.0), config.r_haft(0.4)),
                 cyl(lx, ly, lz - 5.6, lr, 3.6, config.seg(16)),
                 cyl(lx, ly, lz - 2.1, lr, 0.9, config.seg(16), r2=0.45),
                 cyl(lx, ly, lz - 6.2, 0.45, 0.65, config.seg(16), r2=lr)])
    lookout = U([deck] + posts + rail + [lantern]) ^ box(-HP - 0.1, HP + 0.1, -HP - 0.1, HP + 0.1, -1, 200)
    return {"base": base, "lookout": lookout}


ranger_lookout.open_view = (("lookout",),)

FOREST_SMALL = {
    "forest_mushroom_house": ("Mushroom House", (1, 1), mushroom_house),
    "forest_pod_dwelling": ("Hanging Pod Dwelling", (1, 1), pod_dwelling),
    "forest_ranger_lookout": ("Ranger's Lookout", (1, 1), ranger_lookout),
}
