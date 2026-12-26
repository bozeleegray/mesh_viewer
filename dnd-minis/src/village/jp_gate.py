"""Japan-Inspired Village (#230): Shrine Gate (#234, `jp_gate`, 2x1; variant `jp_gate_rope`).

A freestanding two-post shrine gate: two round, slightly battered posts stand on chamfered stone
bases with metal foot collars. A straight lower lintel and a heavier upper lintel whose underside
and top sweep upward toward the ends cap the posts; a lower tie beam passes through both posts
(wedged on the outside) and a short central strut carrying a framed name board joins it to the lower
lintel. The ground plate is raked gravel with a flagstone path through the gate. The `jp_gate_rope`
variant adds a sagging twisted straw rope slung between the posts below the tie beam, with four
zigzag paper streamers and two tassels. One piece each. Original design; not a copy of a specific
structure.
Detail pass (#50): the rope is a two-strand shimenawa, fattest in the middle; flared, bound straw tassels;
square-ended streamer tips.
Second detail pass (#50): the cap on the upper lintel is a pitched roof board with a ridge instead of a flat strip; metal
sleeves with studs on the lintel and tie-beam ends, taller banded sheaths at the post feet and flared ring capitals under
the lintel; the name board hangs under its own little roof and has battens on the back. On the ground a pair of seated
stone foxes on plinths flank the approach, two stone lanterns stand behind, and moss creeps over the footings.
"""
import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.vkit import G, D, U, bevel_plate, box, cyl, prism, rod

ZB = 1.6                               # top of the ground plate
PX = 15.0                              # post centre |x|
PR0, PR1 = 1.85, 1.6                   # post radius at the foot / top
ZN = 29.0                              # tie-beam bottom
ZS = 36.5                              # lower-lintel bottom
ZK = ZS + 2.2                          # upper-lintel bottom at the centre
KX = 24.1                              # upper-lintel half span
# (a, b, e) -> (x, y, z) = (a, -e, b): an XZ profile extruded along Y, determinant +1
XZ = [[1, 0, 0], [0, 0, -1], [0, 1, 0]]


def _xz(poly, y0, y1):
    """Profile in the XZ plane extruded over y in [y0, y1]."""
    return prism(poly, -y1, -y0, A=XZ)


def _ground(rng):
    """Bevelled plate: raked gravel lines along X, a flagstone path through the gate along Y."""
    fx, fy = G - 0.3, G / 2 - 0.3
    plate = bevel_plate(-fx, fx, -fy, fy, ZB, bev=0.6)
    gw, pitch, dep = fdm_pick((0.4, 1.1, 0.3), (0.8, 2.6, 0.3))
    cuts = []
    for y in np.arange(-fy + 2.0, fy - 1.6, pitch):
        for x0, x1 in ((-fx + 1.2, -6.4), (6.4, fx - 1.2)):
            cuts.append(box(x0, x1, y - gw / 2, y + gw / 2, ZB - dep, ZB + 0.1))
    # the straight rake stops short of the rings around the post footings
    cuts = [D(U(cuts), [cyl(sx * PX, 0, ZB - 1, 4.0 + pitch + 1.0, 2, 40) for sx in (-1, 1)])]
    # raked rings around the two post footings
    for sx in (-1, 1):
        for r in fdm_pick((4.0, 4.0 + pitch), ()):
            ring = cyl(sx * PX, 0, ZB - dep, r + gw / 2, dep + 0.2, 32) - cyl(sx * PX, 0, ZB - dep - 0.1, r - gw / 2, dep + 0.4, 32)
            cuts.append(ring)
    plate = D(plate, cuts)
    # clear the groove pattern under the footing discs
    plate = U([plate] + [cyl(sx * PX, 0, ZB - dep - 0.05, 3.4, dep + 0.05, 32) for sx in (-1, 1)])
    # flagstones: irregular slabs slightly proud of the gravel
    slabs = []
    sp, gap = fdm_pick((0.35, 0.45), (0.7, 0.8))
    y = -fy + 0.8
    while y < fy - 2.0:
        h = rng.uniform(3.0, 4.6)
        y1 = min(y + h, fy - 0.8)
        xa, xb = rng.uniform(-5.6, -4.8), rng.uniform(4.8, 5.6)
        if rng.random() < 0.5 and y1 - y > 3.2:           # split slab
            xm = rng.uniform(-1.5, 1.5)
            slabs += [box(xa, xm - gap / 2, y, y1, ZB - 0.2, ZB + sp), box(xm + gap / 2, xb, y, y1, ZB - 0.2, ZB + sp)]
        else:
            slabs.append(box(xa, xb, y, y1, ZB - 0.2, ZB + sp))
        y = y1 + gap
    return U([plate] + slabs)


def _sweep(xs, section):
    """Solid through convex (y, z) sections at the stations xs (hulls between neighbours)."""
    slabs = [prism(section(k), x - 0.01, x + 0.01) for k, x in enumerate(xs)]
    return U([Manifold.batch_hull([a, b]) for a, b in zip(slabs[:-1], slabs[1:])])


def _ball(x, y, z, a, b=None, c=None, seg=20):
    return Manifold.sphere(1.0, config.seg(seg)).scale((a, b or a, c or a)).translate((x, y, z))


def _fox(x, y, s):
    """Seated stone fox on a two-step plinth, turned a little toward the path (s = side, -1 / +1)."""
    z = ZB + 4.6
    plinth = U([box(-2.7, 2.7, -3.2, 3.2, ZB - 0.4, ZB + 1.0), box(-2.0, 2.0, -2.5, 2.5, ZB + 0.9, z - 1.2),
                Manifold.batch_hull([box(-2.0, 2.0, -2.5, 2.5, z - 1.5, z - 1.3), box(-2.5, 2.5, -3.0, 3.0, z - fdm_pick(0.7, 0.9), z)])])
    zb = z - 0.2
    leg = fdm_pick(0.55, 0.75)
    fox = [Manifold.batch_hull([_ball(0, 1.0, zb + 1.5, 1.6, 1.7, 1.6), _ball(0, -0.5, zb + 4.2, 1.15, 1.1, 1.3)]),   # trunk
           Manifold.batch_hull([_ball(0, -0.5, zb + 4.4, 1.0), _ball(0, -0.9, zb + 6.3, 0.95)]),                      # neck
           _ball(0, -1.1, zb + 6.9, 1.35, 1.3, 1.15),
           Manifold.batch_hull([_ball(0, -1.5, zb + 6.7, 0.85), _ball(0, -3.0, zb + 6.3, fdm_pick(0.42, 0.6))])]      # muzzle
    for k in (-1, 1):
        fox.append(Manifold.batch_hull([_ball(k * 0.7, -1.3, zb + 3.8, leg + 0.15), _ball(k * 0.75, -1.8, zb + 0.3, leg)]))
        fox.append(_ball(k * 0.75, -2.1, zb + 0.3, leg, leg + 0.35, 0.5))
        fox.append(_ball(k * 1.25, 0.7, zb + 1.3, 0.9, 1.6, 1.4))                                                     # haunch
        fox.append(_ball(k * 1.35, -0.6, zb + 0.35, 0.6, 1.1, 0.55))
        e = fdm_pick(0.35, 0.5)
        fox.append(Manifold.batch_hull([_ball(k * 0.75, -0.8, zb + 7.5, 0.65, 0.5, 0.6), _ball(k * 1.05, -0.7, zb + 9.1, e)]))   # ear
    # the brush: up behind the back, fat in the middle
    t = [(0, 2.3, 0.7, 0.8), (0.1, 3.0, 2.2, 1.15), (0.2, 2.8, 4.0, 1.25), (0.2, 2.2, 5.6, 1.0), (0.1, 1.7, 7.0, fdm_pick(0.45, 0.6))]
    b = [_ball(a, c, zb + d, q) for a, c, d, q in t]
    fox += [Manifold.batch_hull([p, q]) for p, q in zip(b[:-1], b[1:])]
    fox.append(box(-0.8, 0.8, 0.4, 2.6, zb, zb + 5.6) ^ Manifold.batch_hull(b + fox[:1]))      # no slot between brush and back
    # votive bib tied round the neck
    bib = Manifold.batch_hull([_ball(0, -1.35, zb + 5.2, 1.1, 0.6, 0.45), _ball(0, -1.75, zb + 3.7, 0.7, 0.45, 0.4)])
    return U([plinth, U(fox + [bib]).rotate((0, 0, s * -18.0))]).translate((x, y, 0))


def _lantern(x, y):
    """Stone lantern: hexagonal foot, waisted shaft, flared table, pierced-looking fire box, eaved cap and jewel."""
    def hexa(r0, r1, z0, z1):
        return Manifold.cylinder(z1 - z0, r0, r1, 6).translate((x, y, z0))
    z = ZB
    sr = fdm_pick(0.95, 1.2)
    parts = [hexa(3.0, 3.0, z - 0.4, z + 0.9), hexa(2.6, sr + 0.3, z + 0.89, z + 2.0),
             cyl(x, y, z + 1.8, sr, 7.0, 24), cyl(x, y, z + 4.6, sr + fdm_pick(0.3, 0.45), 1.0, 24),
             hexa(sr, 2.5, z + 7.4, z + 9.0), hexa(2.5, 2.5, z + 8.99, z + 9.9)]
    rf = fdm_pick(1.95, 2.25)
    fire = hexa(rf, rf, z + 9.8, z + 13.2)
    ww, wd = fdm_pick(1.1, 1.3), fdm_pick(0.5, 0.4)
    ap = rf * np.cos(np.pi / 6)
    wins = [box(ap - wd, ap + 1, -ww / 2, ww / 2, z + 10.5, z + 12.5).rotate((0, 0, 90 + 60 * k)).translate((x, y, 0)) for k in range(0, 6, fdm_pick(1, 3))]
    parts.append(D(fire, wins))
    parts += [hexa(rf, 3.1, z + 12.6, z + 13.75), hexa(3.1, 3.1, z + 13.74, z + 14.4), hexa(3.1, 0.9, z + 14.39, z + 16.0),
              cyl(x, y, z + 15.8, 0.95, 0.6, 24), _ball(x, y, z + 17.0, 0.95, 0.95, 1.1)]
    return U(parts)


def _moss(rng):
    """Moss cushions creeping over the plate round the footings and along the path's edge."""
    out = []
    spots = [(sx * PX + 3.6 * np.cos(a), 3.6 * np.sin(a)) for sx in (-1, 1) for a in rng.uniform(0, 2 * np.pi, 4)]
    spots += [(sx * rng.uniform(5.6, 6.6), rng.uniform(-10.0, 10.0)) for sx in (-1, 1) for _ in range(5)]
    spots += [(sx * rng.uniform(17.8, 23.0), rng.uniform(-2.8, 2.6)) for sx in (-1, 1) for _ in range(4)]
    for x, y in spots:
        for _ in range(3):
            q = rng.uniform(0.8, 1.5)
            out.append(_ball(x + rng.uniform(-0.9, 0.9), y + rng.uniform(-0.9, 0.9), ZB - 0.1, q, q * rng.uniform(0.8, 1.1), q * 0.55, seg=14))
    return U(out) ^ box(-G + 1.2, G - 1.2, -G / 2 + 1.2, G / 2 - 1.2, ZB - 0.3, ZB + 3)


def _posts():
    parts = []
    for sx in (-1, 1):
        x = sx * PX
        base = U([cyl(x, 0, ZB - 0.1, 3.2, 1.6, 40), cyl(x, 0, ZB + 1.5, 3.2, 0.9, 40, r2=2.4)])
        # metal sheath round the post foot, banded at top and bottom; a flared ring capital under the lintel
        q, rb = PR0 + fdm_pick(0.35, 0.45), fdm_pick(0.3, 0.45)
        collar = U([cyl(x, 0, ZB + 2.3, q, 4.6, 40), cyl(x, 0, ZB + 6.89, q, q - PR0 + 0.1, 40, r2=PR0 - 0.1),
                    cyl(x, 0, ZB + 2.3, q + rb, 1.0, 40), cyl(x, 0, ZB + 3.29, q + rb, rb, 40, r2=q),
                    cyl(x, 0, ZB + 5.7 - rb, q, rb, 40, r2=q + rb), cyl(x, 0, ZB + 5.69, q + rb, 0.7, 40), cyl(x, 0, ZB + 6.38, q + rb, rb, 40, r2=q),
                    cyl(x, 0, ZS - 1.6, PR1 - 0.05, 0.75, 40, r2=PR1 + 0.7), cyl(x, 0, ZS - 0.86, PR1 + 0.7, 1.0, 40)])
        post = cyl(x, 0, ZB + 2.2, PR0, ZS - ZB - 2.2 + 0.4, 40, r2=PR1)
        parts += [base, collar, post]
    return U(parts)


def _beams():
    parts = []
    # tie beam: passes through both posts, wedged outside each post
    nh, nd = 2.0, fdm_pick(1.2, 1.4)
    parts.append(box(-PX - 4.6, PX + 4.6, -nd, nd, ZN, ZN + nh))
    for sx in (-1, 1):
        xw = sx * (PX + PR1 + 0.7)
        ww = fdm_pick(0.5, 0.7)
        parts.append(box(xw - ww, xw + ww, -nd - 0.3, nd + 0.3, ZN - 0.6, ZN + nh + 0.6))
        # metal sleeve over the beam end
        e, pr = sx * (PX + 4.6), fdm_pick(0.3, 0.45)
        x0, x1 = sorted((e - sx * 1.3, e + sx * pr))
        parts.append(box(x0, x1, -nd - pr, nd + pr, ZN - pr, ZN + nh + pr))
    # lower lintel: straight, slightly bevelled ends
    sd = 1.5
    # its top follows the upper lintel's swept underside so no thin air wedge opens between them
    xt = np.linspace(KX - 2.0, -KX + 2.0, 24)
    top = [(float(x), float(ZK + 2.0 * (abs(x) / KX) ** 3 + 0.05)) for x in xt]
    prof = [(-KX + 2.6, ZS), (KX - 2.6, ZS)] + top
    parts.append(_xz(prof, -sd, sd))
    # upper lintel: underside and top sweep up toward the ends, ends cut on a slant
    n = 40
    xs = np.linspace(-KX, KX, n)
    t = np.abs(xs) / KX
    zb = ZK + 2.0 * t ** 3
    zt = zb + 2.4 + 0.5 * t ** 2
    bot = [(float(x), float(z)) for x, z in zip(xs, zb)]
    top = [(float(x), float(z)) for x, z in zip(xs, zt)]
    # slanted end cut: the top edge overhangs the underside by EO so the top corner stays obtuse
    # (a cut leaning the other way thinned it below 0.6 mm) and the bottom corner stays ~77 degrees
    eo = 0.6
    prof = bot + [(KX + eo, top[-1][1])] + top[::-1][1:-1] + [(-KX - eo, top[0][1])]
    parts.append(_xz(prof, -2.0, 2.0))
    # sleeves on the two ends of the upper lintel, each with two studs per face
    pr = fdm_pick(0.35, 0.5)
    for sx in (-1, 1):
        k = [i for i in range(n) if sx * xs[i] > KX - 3.4]
        lo = [(float(xs[i]), float(zb[i]) - pr) for i in k]
        hi = [(float(xs[i]), float(zt[i])) for i in k]
        if sx > 0:
            poly = lo + [(KX + eo + pr, hi[-1][1])] + hi[::-1]
        else:
            poly = lo + hi[::-1] + [(-KX - eo - pr, hi[0][1])]
        parts.append(_xz(poly, -2.0 - pr, 2.0 + pr))
        if not config.FDM:
            xc = sx * (KX - 1.5)
            parts += [_ball(xc, sy * (2.0 + pr), ZK + 1.6 + 1.3 * j, 0.5, 0.35, 0.5) for sy in (-1, 1) for j in (0.35, 1.25)]
    # roof board on the upper lintel: overhanging eaves with a 45-degree underside, two slopes and a ridge
    xc = np.concatenate([[-KX - eo - 0.5], xs[1:-1], [KX + eo + 0.5]])
    zc_ = np.interp(xc, xs, zt)
    ye, eh = 2.0 + fdm_pick(0.8, 1.0), fdm_pick(0.7, 1.0)

    def roof(i):
        z = float(zc_[i])
        return [(-2.0, z - 0.3), (2.0, z - 0.3), (ye, z - 0.3 + ye - 2.0), (ye, z - 0.3 + ye - 2.0 + eh), (0.8, z + 2.3), (-0.8, z + 2.3),
                (-ye, z - 0.3 + ye - 2.0 + eh), (-ye, z - 0.3 + ye - 2.0)]

    def ridge(i):
        z = float(zc_[i])
        return [(-0.8, z + 1.6), (0.8, z + 1.6), (0.8, z + 2.7), (0.4, z + 3.1), (-0.4, z + 3.1), (-0.8, z + 2.7)]
    parts += [_sweep(xc, roof), _sweep(xc, ridge)]
    # central strut with a framed name board
    parts.append(box(-1.3, 1.3, -1.0, 1.0, ZN + nh - 0.1, ZS + 0.1))
    bw, bh = 4.6, 5.0
    zc = (ZN + nh + ZS) / 2
    board = box(-bw / 2, bw / 2, -1.6, -0.6, zc - bh / 2, zc + bh / 2)
    frame_in = box(-bw / 2 + fdm_pick(0.6, 1.0), bw / 2 - fdm_pick(0.6, 1.0), -1.7, -1.3,
                   zc - bh / 2 + fdm_pick(0.6, 1.0), zc + bh / 2 - fdm_pick(0.6, 1.0))
    board = board - frame_in
    # raised crest on the recessed panel (a ring around a boss, an abstract mark rather than lettering)
    gl = fdm_min(0.5, 1.0)
    cr, rw = 1.7, fdm_pick(0.5, 0.7)
    th = np.linspace(0, 2 * np.pi, 36, endpoint=False)
    outer = [(float(cr * np.cos(t)), float(zc + cr * np.sin(t))) for t in th]
    inner = [(float((cr - rw) * np.cos(t)), float(zc + (cr - rw) * np.sin(t))) for t in th]
    boss = [(float(0.6 * np.cos(t)), float(zc + 0.6 * np.sin(t))) for t in th]
    crest = D(_xz(outer, -1.5, -1.25), [_xz(inner, -1.6, -1.1)])
    board = U([board, crest, _xz(boss, -1.5, -1.25)])
    parts.append(board)
    # the board's own little roof, against the lintel, and two battens across its back
    parts.append(prism([(-0.7, zc + bh / 2 - 0.1), (-1.6, zc + bh / 2 - 0.1), (-2.5, zc + bh / 2 + 0.6), (-2.5, zc + bh / 2 + 1.3),
                        (-1.4, zc + bh / 2 + 2.1), (-0.7, zc + bh / 2 + 2.1)], -bw / 2 - 0.9, bw / 2 + 0.9))
    parts += [box(-bw / 2 + 0.2, bw / 2 - 0.2, -0.7, 1.0 + fdm_pick(0.5, 0.8), q, q + 1.1) for q in (zc - 1.7, zc + 0.7)]
    return U(parts)


def _rope(rng):
    """Twisted rope slung between the posts below the tie beam, with zigzag streamers and tassels."""
    rr = config.r_haft(0.75)
    x0, x1 = -PX + PR0 - 0.3, PX - PR0 + 0.3
    za, sag = ZN - 1.6, 2.4
    # a shimenawa: two strands of straw twisted round each other, fattest in the middle and tapering
    # toward the posts (#50: the old helix of beads read as studs on a plain rope)
    n = 120
    us = np.linspace(0.0, 1.0, n)
    axis = [np.array([x0 + u * (x1 - x0), -0.2, za - sag * (1 - (2 * u - 1) ** 2)]) for u in us]
    R0, R1 = fdm_pick(0.85, 1.0), fdm_pick(1.45, 1.6)
    Rs = [R0 + (R1 - R0) * (1 - (2 * u - 1) ** 2) for u in us]
    parts = [rod(a, b, 0.5 * (ra + rb) * 0.55, seg=10) for a, b, ra, rb in zip(axis[:-1:4], axis[4::4], Rs[:-1:4], Rs[4::4])]
    parts += [Manifold.sphere(R * 0.55, 10).translate(tuple(q)) for q, R in zip(axis[::4], Rs[::4])]
    turns = (x1 - x0) / fdm_pick(2.6, 4.2)
    for ph0 in (0.0, np.pi):
        pts, rads = [], []
        for u, c, R in zip(us, axis, Rs):
            ph = ph0 + 2 * np.pi * turns * u
            pts.append(c + np.array([0.0, np.cos(ph), np.sin(ph)]) * R * fdm_pick(0.45, 0.38))
            rads.append(max(R * 0.6, fdm_pick(0.3, 0.7)))
        parts += [rod(a, b, 0.5 * (ra + rb), seg=10) for a, b, ra, rb in zip(pts[:-1:2], pts[2::2], rads[:-1:2], rads[2::2])]
        # a ball at every joint, so the chain of short cylinders reads as one smooth strand (no lips)
        parts += [Manifold.sphere(r, 10).translate(tuple(q)) for q, r in zip(pts[::2], rads[::2])]
    rr = R1 * 0.6
    # wrap knots where the rope meets the posts
    for x in (x0 + 0.4, x1 - 0.4):
        parts.append(cyl(x, -0.2, za - 1.2, R0 + 0.45, 2.4, 16))
    # zigzag paper streamers hanging from the rope
    th = fdm_min(0.6, 1.6)
    w = fdm_pick(1.4, 1.8)
    for xc in (-7.5, -2.5, 2.5, 7.5):
        u = (xc - x0) / (x1 - x0)
        R = R0 + (R1 - R0) * (1 - (2 * u - 1) ** 2)
        zt = za - sag * (1 - (2 * u - 1) ** 2) - R * 0.8 + 0.2
        steps, sh = 4, 2.1
        poly_l, poly_r = [], []
        for k in range(steps + 1):
            dx = (0.9 if k % 2 else -0.9) if k else 0.0
            z = zt - k * sh
            poly_l.append((xc + dx - w / 2, z))
            poly_r.append((xc + dx + w / 2, z))
        # a short vertical drop at the tip, so its corners are square, not a thin acute wedge
        poly_l.append((poly_l[-1][0], poly_l[-1][1] - 0.9))
        poly_r.append((poly_r[-1][0], poly_r[-1][1] - 0.9))
        poly = poly_r + poly_l[::-1]
        parts.append(_xz(poly, -0.2 - th / 2, -0.2 + th / 2))
    # straw tassels hanging between the streamers
    for xc in (-5.0, 0.0, 5.0):
        u = (xc - x0) / (x1 - x0)
        zt = za - sag * (1 - (2 * u - 1) ** 2)
        # a straw tassel (fusa): bound tight under the rope, then flaring into loose straw
        R = R0 + (R1 - R0) * (1 - (2 * u - 1) ** 2)
        ztop = zt - R * 0.6
        tas = cyl(xc, -0.2, ztop - 4.2, fdm_pick(1.05, 1.2), 4.2, 16, r2=config.r_haft(0.55))
        if not config.FDM:  # straw grooves down the flare
            gr = [box(-0.13, 0.13, 0.75, 1.4, ztop - 4.4, ztop - 1.0).rotate((0, 0, 60 * k + 15)).translate((xc, -0.2, 0)) for k in range(6)]
            tas = D(tas, gr)
        parts.append(tas)
        if not config.FDM:  # binding (on FDM a 0.7 mm band is a thin lip)
            parts.append(cyl(xc, -0.2, ztop - 1.3, config.r_haft(0.55) + 0.3, 0.7, 16))
    return U(parts)


def _gate(seed, rope):
    rng = np.random.default_rng(seed)
    parts = [_ground(rng), _posts(), _beams(), _moss(rng)]
    for s in (-1, 1):
        parts += [_fox(s * 21.0, -7.6, s), _lantern(s * 21.0, 8.0)]
    if rope:
        parts.append(_rope(rng))
    return {"gate": U(parts)}


def jp_gate(seed=234):
    return _gate(seed, rope=False)


def jp_gate_rope(seed=234):
    return _gate(seed, rope=True)


JP_GATE = {
    "jp_gate": ("Shrine Gate", (2, 1), jp_gate),
    "jp_gate_rope": ("Shrine Gate (rope and streamers)", (2, 1), jp_gate_rope),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/jp_gate.py",
#  "items": [
#   {"id": "village:jp_gate", "name": "Shrine Gate", "kind": "building", "grid_w": 2, "grid_h": 1, "preview": "dnd-minis/previews/village/jp_gate.jpg", "function": "jp_gate",
#    "tags": {
#     "environment": ["temple", "urban"],
#     "origin": ["japanese"],
#     "set": ["japanese"]}},
#   {"id": "village:jp_gate_rope", "name": "Shrine Gate (rope and streamers)", "kind": "building", "grid_w": 2, "grid_h": 1, "preview": "dnd-minis/previews/village/jp_gate_rope.jpg", "function": "jp_gate_rope",
#    "tags": {
#     "environment": ["temple", "urban"],
#     "origin": ["japanese"],
#     "set": ["japanese"]}}
#  ]}
# ///
