"""Rustic Town Coop and Pigsty (#163, set #146). A 2x1 farmyard on a packed-earth base. The west half is a
low fieldstone pigsty: a walled pen with a hollowed log trough set in a notch in the front wall, a mud
wallow, a pig, and a stone pig house in the north-west corner (low door with a lintel, mono-pitch plank
roof). The east half is a chicken coop on four legs with a pop-hole, a cleated ramp, a row of nest boxes
under a sloped lid on the east wall and a removable plank-walled gable roof (the lid piece, with a locating
lip that drops inside the coop walls), inside a wattle fence run with a plank gate standing open and three
hens. Detail pass: two piglets, a rooster on the sty wall, a pitchfork, a water dish, a feed trough and grain in
the run, perches and straw in the coop. Builder returns {piece_name: Manifold} in assembled position and is registered in
buildings.BUILDINGS."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min
from village.carpenter import _earth, _ell
from village.vkit import D, U, box, cyl, prism, rod, stone_texture

BASE = 3.0          # packed-earth base slab
XZ = np.array([[1, 0, 0], [0, 0, 1], [0, 1, 0]], float)     # poly (x, z) extruded along y
YZ = np.array([[0, 0, 1], [1, 0, 0], [0, 1, 0]], float)     # poly (y, z) extruded along x


def _hull(*parts):
    return Manifold.batch_hull(list(parts))


def _pig(z0):
    """A pig standing in the pen, facing -x: body, head, snout, two ears and four legs."""
    rl = config.r_haft(0.6)
    parts = [_ell(-8.0, -4.0, z0 + 3.4, 4.2, 2.4, 2.4, 24), _ell(-12.2, -4.0, z0 + 3.6, 1.8, 1.6, 1.6),
             Manifold.cylinder(1.2, 0.8, 0.8, config.seg(16)).rotate((0, 90, 0)).translate((-14.2, -4.0, z0 + 3.3)),
             _ell(-11.6, -5.4, z0 + 5.0, 0.7, 0.7, 0.7, 12), _ell(-11.6, -2.6, z0 + 5.0, 0.7, 0.7, 0.7, 12)]
    for x in (-10.4, -5.8):
        for y in (-5.0, -3.0):
            parts.append(rod((x, y, z0 + 2.0), (x, y, z0 - 0.2), rl))
    return U(parts)


def _hen(x, y, z0):
    """Hen facing +x, standing on the base."""
    zc = z0 + 0.9
    return U([_ell(x, y, zc, 1.4, 1.0, 1.1, 16), _ell(x + 1.2, y, zc + 1.0, 0.65, 0.65, 0.65, 12),
              _ell(x - 1.5, y, zc + 0.7, 0.6, 0.5, 0.8, 12), _ell(x + 1.3, y, zc + 1.7, 0.5, 0.5, 0.4, 8)])


def _wattle(pts, z0, rng):
    """Wattle fence along a polyline of (x, y) points: stakes every ~3 mm with four withy courses
    alternating +-0.5 mm across the line between successive stakes."""
    parts = []
    rs, rw = config.r_haft(fdm_min(0.55, 0.65)), config.r_haft(fdm_min(0.5, 0.6))
    for (xa, ya), (xb, yb) in zip(pts[:-1], pts[1:]):
        L = math.hypot(xb - xa, yb - ya)
        n = max(2, int(math.ceil(L / 3.0)) + 1)
        d = np.array([xb - xa, yb - ya]) / L
        nrm = np.array([-d[1], d[0]])
        ps = [np.array([xa, ya]) + d * L * i / (n - 1) for i in range(n)]
        for p in ps:
            parts.append(rod((p[0], p[1], z0 - 0.3), (p[0], p[1], z0 + 7.6), rs, config.seg(12)))
        for c, zc in enumerate((1.5, 3.0, 4.5, 6.0)):
            for i in range(n - 1):
                s0 = 0.5 if (i + c) % 2 == 0 else -0.5
                a = ps[i] + nrm * s0
                b = ps[i + 1] - nrm * s0
                parts.append(rod((a[0], a[1], z0 + zc), (b[0], b[1], z0 + zc), rw, config.seg(10)))
    return parts


def _piglet(x, y, z0, ang):
    """A piglet (body 4.4 mm long) facing +x before rotation by ang degrees about its own centre: body,
    head, snout disc, ears and four short legs."""
    rl = fdm_min(0.5, 0.65)
    parts = [_ell(0, 0, 1.9, 2.2, 1.3, 1.3, 20), _ell(2.1, 0, 2.1, 1.0, 0.95, 0.95, 16),
             Manifold.cylinder(0.7, fdm_min(0.5, 0.65), fdm_min(0.5, 0.65), config.seg(12)).rotate((0, 90, 0)).translate((2.8, 0, 1.9)),
             _ell(1.8, -0.75, 2.95, fdm_min(0.45, 0.6), fdm_min(0.4, 0.6), fdm_min(0.45, 0.6), 10),
             _ell(1.8, 0.75, 2.95, fdm_min(0.45, 0.6), fdm_min(0.4, 0.6), fdm_min(0.45, 0.6), 10)]
    for lx in (-1.2, 1.1):
        for ly in (-0.6, 0.6):
            parts.append(rod((lx, ly, 1.2), (lx, ly, -0.2), rl))
    if not config.FDM:                                                          # tail nub (nostrils below)
        parts.append(_ell(-2.2, 0, 2.5, 0.35, 0.3, 0.35, 8))
    m = U(parts)
    if not config.FDM:
        m = D(m, [_ell(3.5, s, 1.95, 0.14, 0.14, 0.18, 8) for s in (-0.22, 0.22)])
    return m.rotate((0, 0, ang)).translate((x, y, z0))


def _rooster(x, y, z, ang):
    """A rooster standing on a wall top, facing +x before rotation: plump body, raised neck and head with a
    tall serrated comb and wattle, a sickle-feather tail fan and two legs."""
    rl = fdm_min(0.45, 0.6)
    tf = fdm_min(0.75, 1.25)
    parts = [_ell(0, 0, 2.0, 1.5, 0.95, 1.1, 16), _ell(1.1, 0, 3.0, 0.7, 0.65, 1.0, 14),
             _ell(1.5, 0, 4.0, 0.62, 0.58, 0.62, 12),
             _hull(_ell(1.9, 0, 4.0, 0.3, 0.3, 0.3, 8), _ell(2.45, 0, 3.85, fdm_min(0.18, 0.45), fdm_min(0.18, 0.45), fdm_min(0.18, 0.45), 6)),                                   # beak
             _ell(1.85, 0, 3.4, 0.32, fdm_min(0.32, 0.55), 0.42, 8)]                                          # wattle
    for k, (cx, cz) in enumerate(((1.1, 4.6), (1.45, 4.75), (1.8, 4.6))):                   # comb points
        parts.append(_ell(cx, 0, cz, fdm_min(0.28, 0.5), tf / 2, 0.42, 8))
    for a in (-25, 5, 35):                                                                   # tail sickles
        fe = _hull(box(-0.3, 0.3, -tf / 2, tf / 2, 0, 0.3), _ell(0, 0, 2.6, 0.5, tf / 2, fdm_min(0.3, 0.55), 8))
        parts.append(fe.rotate((0, -a - 20, 0)).translate((-1.0, 0, 2.2)))
    for ly in (-0.4, 0.4):
        parts.append(rod((0.1, ly, 1.2), (0.3, ly, -0.2), rl))
    return U(parts).rotate((0, 0, ang)).translate((x, y, z))


def _pitchfork(x, y, z0):
    """Pitchfork leaning against a wall face at -x of its foot: haft, cross piece and three tines."""
    rh = config.r_haft(0.45)
    rt = config.r_haft(0.4)
    top = (x - 3.6, y, z0 + 14.0)
    parts = [rod((x, y, z0 + 4.4), top, rh)]
    parts.append(rod((x + 0.3, y - 1.2, z0 + 4.3), (x + 0.3, y + 1.2, z0 + 4.3), rh))
    for dy in (-1.1, 0.0, 1.1):
        parts.append(rod((x + 0.3, y + dy, z0 + 4.3), (x + 0.9, y + dy, z0 - 0.1), rt))
    return U(parts)


def _run_kit(z0, rng):
    """In the coop run: a shallow water dish, a feed trough on two blocks and (resin) scattered grain."""
    w = fdm_min(0.8, 1.1)
    parts = [cyl(20.0, -5.2, z0 - 0.1, 1.9, 1.3, 32, r2=2.1) - cyl(20.0, -5.2, z0 + 0.5, 1.9 - w, 2, 32)]
    if not config.FDM:
        parts.append(cyl(20.0, -5.2, z0 + 0.5, 1.9 - w + 0.05, 0.4, 32))                   # water in the dish
    tr = box(1.8, 7.2, 3.0, 5.2, z0 + 1.0, z0 + 2.6) - box(1.8 + w, 7.2 - w, 3.0 + w, 5.2 - w, z0 + 1.6, z0 + 3)
    parts += [tr, box(2.2, 3.2, 3.0, 5.2, z0 - 0.1, z0 + 1.05), box(5.8, 6.8, 3.0, 5.2, z0 - 0.1, z0 + 1.05)]
    if not config.FDM:
        parts.append(box(1.8 + w, 7.2 - w, 3.0 + w, 5.2 - w, z0 + 1.55, z0 + 2.1))      # mash in the trough
        for _ in range(18):
            parts.append(_ell(rng.uniform(9.0, 19.0), rng.uniform(-9.0, -3.0), z0, 0.35, 0.32, 0.3, 6))
    return parts


def farmyard(seed=163):
    """Farmyard, 2x1. West half a fieldstone pigsty with pig house, trough and pig; east half a legged
    chicken coop with ramp, nest boxes and a wattle run. Two pieces: yard and lid (the coop roof)."""
    rng = np.random.default_rng(seed)
    x0, x1, y0, y1 = -24.4, 24.4, -11.7, 11.7
    z0 = BASE
    wt = 2.4
    wh = 9.0

    base = box(x0, x1, y0, y1, 0, z0)
    cuts, adds = _earth(x0 + 1, x1 - 1, y0 + 1, y1 - 1, z0, rng)
    parts = [D(base, cuts)] + adds

    # ---- pigsty walls
    notch = box(-17, -9, y0 - 1, y0 + 3.4, z0 + 5.0, z0 + 10)
    front = D(box(-24.4, -2.0, y0, y0 + wt, z0 - 0.2, z0 + wh), [notch])
    back = box(-24.4, -2.0, y1 - wt, y1, z0 - 0.2, z0 + wh)
    west = box(-24.4, -22.0, y0, y1, z0 - 0.2, z0 + wh)
    east = box(-4.4, -2.0, y0, y1, z0 - 0.2, z0 + wh)
    parts += [front, back, west, east]

    # ---- pig house
    hz = z0 + 16.0
    hut = D(box(-24.4, -12.0, -1.0, y1, z0 - 0.2, hz), [box(-22.0, -14.4, 1.4, y1 - wt, z0, z0 + 30),
                                                         box(-19.5, -15.0, -2, 2, z0, z0 + 8.0)])
    lintel = box(-20.5, -14.0, -1.6, -0.6, z0 + 8.0, z0 + 9.4)
    roof = prism([(-1.6, z0 + 15.6), (y1 + 0.8, z0 + 18.6), (y1 + 0.8, z0 + 20.6), (-1.6, z0 + 17.6)],
                 -25.0, -11.4, A=YZ)
    if not config.FDM:
        ang = math.degrees(math.atan2(3.0, y1 + 0.8 + 1.6))
        gr = [box(xg - 0.17, xg + 0.17, 0, 14.6, -0.3, 1.0).rotate((ang, 0, 0)).translate((0, -1.6, z0 + 17.6))
              for xg in np.arange(-24.2, -11.6, 2.6)]
        roof = D(roof, gr)
    parts += [hut, lintel, roof]

    # ---- stone texture on the sty walls
    def tex(L, zt):
        if config.FDM:
            return stone_texture(L, z0, zt, rng, quoins=False, proud=(0.4, 0.6), course=(3.6, 4.4), length=(5.0, 8.5), gap=0.5)
        return stone_texture(L, z0, zt, rng, quoins=False, proud=(0.3, 0.6))
    door = box(-19.5, -15.0, -3, 2, z0, z0 + 8.0)
    parts.append(D(tex(22.4, z0 + wh).translate((-13.2, y0, 0)), [notch]))
    parts.append(tex(12.4, hz).rotate((0, 0, 180)).translate((-18.2, y1, 0)))
    parts.append(tex(10.6, z0 + wh).rotate((0, 0, 180)).translate((-7.3, y1, 0)))
    parts.append(tex(10.7, z0 + wh).rotate((0, 0, -90)).translate((x0, y0 + 5.35, 0)))
    parts.append(tex(12.7, hz).rotate((0, 0, -90)).translate((x0, 5.65, 0)))
    parts.append(D(tex(10.0, hz).translate((-17.0, -1.0, 0)), [door]))
    parts.append(tex(23.4, z0 + wh).rotate((0, 0, 90)).translate((-2.0, 0, 0)))

    # ---- trough in the notch, mud wallow, pig
    trough = box(-16.6, -9.4, y0 + 0.2, y0 + 3.4, z0, z0 + 4.6) - box(-16.6 + fdm_min(0.8, 1.0), -9.4 - fdm_min(0.8, 1.0), y0 + 0.2 + fdm_min(0.8, 1.0), y0 + 3.4 - fdm_min(0.8, 1.0), z0 + 1.6, z0 + 5)
    slop = box(-16.6 + fdm_min(0.8, 1.0), -9.4 - fdm_min(0.8, 1.0), y0 + 0.2 + fdm_min(0.8, 1.0), y0 + 3.4 - fdm_min(0.8, 1.0), z0 + 1.6, z0 + 2.8)
    parts += [trough, slop, _pig(z0)]
    if not config.FDM:
        wallow = [_ell(rng.uniform(-10, -5), rng.uniform(-8, -2), z0, rng.uniform(1.4, 2.4), rng.uniform(1.0, 1.8), 0.5, 16)
                  for _ in range(5)]
        parts = [D(parts[0], wallow)] + parts[1:]

    # ---- coop on legs
    for lx, ly in ((6.0, -1.0), (6.0, 9.0), (18.0, -1.0), (18.0, 9.0)):
        parts.append(rod((lx, ly, z0 - 0.3), (lx, ly, z0 + 10.3), config.r_haft(0.9), config.seg(16)))
    parts.append(box(4.6, 19.4, -2.4, 10.4, z0 + 9.0, z0 + 10.4))
    cw = fdm_min(1.4, 1.4)
    cz1 = z0 + 20.0
    coop = D(box(4.6, 19.4, -2.4, 10.4, z0 + 10.2, cz1),
             [box(4.6 + cw, 19.4 - cw, -2.4 + cw, 10.4 - cw, z0 + 10.4, cz1 + 1),
              box(6.8, 9.2, -3, 0, z0 + 10.4, z0 + 13.6)])
    if not config.FDM:
        g = []
        for xg in np.arange(5.2, 19.0, 2.0):
            if not 6.4 < xg < 9.6:
                g.append(box(xg - 0.15, xg + 0.15, -2.5, -2.1, z0 + 10.6, cz1 - 0.2))
            g.append(box(xg - 0.15, xg + 0.15, 10.0, 10.5, z0 + 10.6, cz1 - 0.2))
        for yg in np.arange(-1.8, 10.0, 2.0):
            g.append(box(4.5, 4.9, yg - 0.15, yg + 0.15, z0 + 10.6, cz1 - 0.2))
            g.append(box(19.1, 19.5, yg - 0.15, yg + 0.15, z0 + 10.6, cz1 - 0.2))
        coop = D(coop, g)
    parts.append(coop)

    # ---- ramp with cleats
    pt = fdm_min(1.8, 2.0)
    ramp = _hull(box(6.8, 9.2, -2.9, -2.3, z0 + 10.4 - pt, z0 + 10.4),
                 box(6.8, 9.2, -10.9, -10.3, z0 - 0.1, z0 - 0.1 + pt))
    parts.append(ramp)
    phi = math.degrees(math.atan2(10.4, 8.2))
    a = np.array([-2.6, z0 + 10.4 - pt / 2])
    b = np.array([-10.6, z0 + pt / 2 - 0.1])
    for t in (0.15, 0.4, 0.65, 0.9):
        p = a + (b - a) * t
        parts.append(box(-1.2, 1.2, -fdm_min(0.3, 0.5), fdm_min(0.3, 0.5), -0.2, pt / 2 + 0.45).rotate((phi, 0, 0)).translate((8.0, p[0], p[1])))

    # ---- nest boxes on the east wall
    nest = D(box(19.2, 23.0, 0.0, 8.6, z0 + 11.0, z0 + 16.0), [box(19.4 + fdm_min(0.5, 1.0), 23.0 - fdm_min(0.8, 1.0), fdm_min(0.6, 1.0), 8.6 - fdm_min(0.6, 1.0), z0 + 12.2, z0 + 17)])
    parts += [nest, box(19.2, 22.4, 2.4, 3.4, z0 + 12.0, z0 + 15.8), box(19.2, 22.4, 5.2, 6.2, z0 + 12.0, z0 + 15.8)]
    parts.append(prism([(19.2, z0 + 15.7), (23.0, z0 + 14.6), (23.0, z0 + 15.8), (19.2, z0 + 17.0)], -0.3, 8.9, A=XZ))

    # ---- wattle run, gate, hens
    ys = y0 + 1.0
    parts += _wattle([(0.0, ys), (10.0, ys)], z0, rng)
    parts += _wattle([(14.0, ys), (23.4, ys), (23.4, -3.0)], z0, rng)
    parts += _wattle([(0.0, ys), (0.0, y1 - 1.0)], z0, rng)
    gt = fdm_min(0.9, 1.1)
    parts.append(box(0, 4.0, -gt / 2, gt / 2, -0.2, 6.0).rotate((0, 0, 60)).translate((10.0, ys, z0)))
    for hx, hy in ((13.0, -5.5), (17.0, -8.5), (4.0, -6.0)):
        parts.append(_hen(hx, hy, z0))
    # ---- detail pass: piglets, a rooster on the sty wall, a pitchfork by the pig house, run feed and water
    parts += [_piglet(-8.0, 3.6, z0, 200.0), _piglet(-6.4, 7.0, z0, 150.0),
              _rooster(-3.2, -6.0, z0 + wh - 0.15, -90.0), _pitchfork(-10.6, 0.0, z0)]
    parts += _run_kit(z0, rng)
    # coop interior (seen with the lid off): two perch bars wall to wall and a straw floor
    rp = config.r_haft(0.55)
    for py, pz in ((2.0, 14.0), (5.8, 16.0)):
        parts.append(rod((5.8, py, z0 + pz), (18.2, py, z0 + pz), rp, config.seg(12)))
    if not config.FDM:
        for _ in range(26):
            parts.append(_ell(rng.uniform(6.6, 17.4), rng.uniform(-0.4, 8.4), z0 + 10.4,
                              rng.uniform(0.8, 1.4), rng.uniform(0.5, 0.7), 0.4, 8))
    yard = U(parts)

    # ---- lid: gable roof over the coop with a locating lip and raised shingles
    s2 = math.sqrt(0.5)
    t_perp = 1.6
    oz = cz1 + 1.2                                  # outer eave corner height (clears the coop wall tops)
    O1, O2 = (-3.6, oz), (11.4, oz)
    I1 = (-3.6 + t_perp * s2, oz - t_perp * s2)
    I2 = (11.4 - t_perp * s2, oz - t_perp * s2)
    apz = oz + 7.6
    ridge_z = apz
    lid = prism([O1, (4.0, apz), O2, I2, (4.0, apz - t_perp / s2), I1], 3.8, 20.2, A=YZ)
    tri = [(-2.6, cz1), (10.6, cz1), (4.0, cz1 + 7.4)]
    ends = [prism(tri, 4.6, 5.6, A=YZ), prism(tri, 18.4, 19.4, A=YZ)]
    lw = 1.2
    lip = box(6.3, 17.7, -0.7, 8.7, z0 + 18.0, z0 + 22.5) - box(6.3 + lw, 17.7 - lw, -0.7 + lw, 8.7 - lw, z0 + 17, z0 + 23)
    lip = lip + box(6.3, 17.7, -0.7, 8.7, cz1 - 0.5, cz1 + 2.2) - box(6.3 + lw, 17.7 - lw, -0.7 + lw, 8.7 - lw, z0 + 17, z0 + 23)
    ps = fdm_min(0.4, 0.5)
    sh = []
    for k in range(5):
        sd = 0.3 + 2.0 * k
        for xc in np.arange(4.6 + (0.6 if k % 2 else 0.0), 19.6, 1.2):
            one = _hull(box(-0.5, 0.5, 2.3, 2.4, -0.3, ps), cyl(0, 0.5, -0.3, 0.5, 0.3 + ps, config.seg(12)))
            sh.append(one.rotate((45, 0, 0)).translate((xc, O1[0] + s2 * sd, oz + s2 * sd)))
    front = U(sh)
    back = front.translate((-12.0, -4.0, 0)).rotate((0, 0, 180)).translate((12.0, 4.0, 0))
    lid_parts = [lid] + ends + [lip, front, back,
                                rod((3.8, 4.0, ridge_z), (20.2, 4.0, ridge_z), 0.8, config.seg(16))]
    lidm = U(lid_parts)
    return {"yard": yard, "lid": lidm}


farmyard.open_view = (("lid",),)


FARMYARD = {
    "rustic_farmyard": ("Coop and Pigsty", (2, 1), farmyard),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/farmyard.py",
#  "items": [
#   {"id": "village:rustic_farmyard", "name": "Coop and Pigsty", "kind": "building", "grid_w": 2, "grid_h": 1, "preview": "dnd-minis/previews/village/rustic_farmyard.jpg", "function": "farmyard",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}}
#  ]}
# ///
