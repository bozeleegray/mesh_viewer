"""Swamp Stilt Village (#293): Cypress Tree Hut (#303, `swamp_tree_hut`, 2x2).

A round wattle hut built round the trunk of a great swamp cypress. The base print carries the water plate,
the trunk (flared foot, buttress roots, fibrous bark ridges), cypress knees standing out of the water, five
braced log piles, and a spiral ladder of pegs driven into the trunk and tied by a hand rope, winding up to a
trapdoor in the hut floor. The hut (round plank platform with a woven round wall, doorway, two barred
windows and furnishings) is a separate print that slides down over the trunk onto the pile-top pins. The
conical reed-thatch roof slides over the trunk onto the wall top (locating lip ring) and has a bound
collar round the trunk. The trunk carries a pin on its top for the flat-topped crown, a fourth print.

The trunk stands off-centre, near the back wall, so the floor in front of it holds one 25 mm base.
Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village.vkit import CLEAR, G, T, D, U, box, cyl, rod
from village.stilts import _pin, cross_brace, footing, round_pile
from village.swamp import WATER, _jar, _reed_mat, _sack, lily_pad, reeds, water_plate
from village.swamp_tower import socket
from village.swamp_walks import _deck, _rope

TC = (-7.8, 8.8)          # trunk axis
Z_T = 84.0                # trunk top (crown seat)
RIDGE = 0.5               # bark ridges stand this far proud of r(z)


def trunk_r(z):
    """Trunk radius at height z: a flared foot easing to 5.2 mm, then a gentle taper above the hut floor."""
    return 5.2 + 7.3 * math.exp(-(z - WATER) / 5.0) - 0.02 * max(0.0, z - 24.0)


def _trunk(rng):
    zs = list(np.linspace(0.6, 12.0, 12)) + list(np.linspace(14.0, Z_T, 16))
    prof = [(0.0, zs[0])] + [(trunk_r(z), z) for z in zs] + [(0.0, zs[-1])]
    body = Manifold.revolve(CrossSection([prof]), config.seg(72)).translate((TC[0], TC[1], 0))
    ridges = []
    rr = config.r_haft(0.7)
    n = 18
    for k in range(n):
        a = 2 * math.pi * (k + rng.uniform(-0.25, 0.25)) / n
        z0 = WATER + rng.uniform(0.0, 3.0)
        z1 = Z_T - rng.uniform(1.0, 6.0)
        pts = []
        for z in np.linspace(z0, z1, 14):
            r = trunk_r(z) + RIDGE - rr
            aa = a + 0.04 * math.sin(z * 0.15 + k)
            pts.append((TC[0] + r * math.cos(aa), TC[1] + r * math.sin(aa), z))
        s = config.seg(12)
        ridges += [rod(p, q, rr, s) for p, q in zip(pts[:-1], pts[1:])]
        ridges += [Manifold.sphere(rr, s).translate(p) for p in pts[1:-1]]
    return U([body] + ridges)


def _roots(rng, angles):
    out = []
    for a in angles:
        c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
        L = rng.uniform(13.5, 15.5)
        inner = Manifold.sphere(2.4, config.seg(20)).translate((TC[0] + 6.5 * c, TC[1] + 6.5 * s, 8.5))
        mid = Manifold.sphere(1.0, config.seg(20)).scale((2.4, 2.4, 1.6)).translate((TC[0] + 10.5 * c, TC[1] + 10.5 * s, WATER + 1.2))
        tip = Manifold.sphere(1.0, config.seg(20)).scale((1.6, 1.6, 1.0)).translate((TC[0] + L * c, TC[1] + L * s, WATER - 0.2))
        out += [Manifold.batch_hull([inner, mid]), Manifold.batch_hull([mid, tip])]
    return U(out)


def _knee(x, y, h, r, rng):
    """Cypress knee: a lumpy cone standing out of the water with a rounded top."""
    k = cyl(x, y, WATER - 0.6, r, h + 0.6, config.seg(24), r2=r * 0.45)
    top = Manifold.sphere(r * 0.55, config.seg(20)).scale((1.0, 1.0, 0.8)).translate((x, y, WATER + h))
    bump = Manifold.sphere(r * 0.5, config.seg(16)).translate((x + r * 0.5 * rng.uniform(-1, 1), y + r * 0.5 * rng.uniform(-1, 1), WATER + h * 0.35))
    return U([k, top, bump])


def _sector(r, a0, a1, z0, z1):
    """Wedge (pie slice) of radius r between angles a0 and a1 (radians), centred on the hut axis."""
    n = max(2, int(math.ceil((a1 - a0) / 0.2)))
    pts = [(0.0, 0.0)] + [(r * math.cos(a), r * math.sin(a)) for a in np.linspace(a0, a1, n + 1)]
    return Manifold.extrude(CrossSection([pts]), z1 - z0).translate((0, 0, z0))


def round_wattle(R, z0, z1, n_stakes):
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


def tree_hut(seed=303):
    """Cypress Tree Hut (2x2). Pieces: base, hut, roof, crown."""
    rng = np.random.default_rng(seed)
    z_p = 20.0
    pr = 1.8
    pile_xy = [(-14.7, -8.5), (0.0, -17.0), (14.7, -8.5), (14.7, 8.5), (6.0, 16.5)]
    Rw, Ri = 22.4, 22.4 - T              # hut wall outer / inner radius
    Rp = 24.6                            # platform radius
    hw = 33.0
    hole = trunk_r(z_p) + RIDGE + 0.4    # clearance hole round the trunk

    # ---- base
    plate = water_plate(2, 2, rng, piles=[(x, y, pr) for x, y in pile_xy] + [(TC[0], TC[1], 12.0)])
    piles = [round_pile(x, y, 0.6, z_p, pr, rng) for x, y in pile_xy]
    feet = [footing(x, y, WATER, pr, rng) for x, y in pile_xy]
    braces = [cross_brace(pile_xy[0], pile_xy[1], 5.0, 16.0, pr), cross_brace(pile_xy[1], pile_xy[2], 5.0, 16.0, pr),
              cross_brace(pile_xy[2], pile_xy[3], 5.0, 16.0, pr, lash=False)]
    trunk = _trunk(rng)
    roots = _roots(rng, (20.0, 85.0, 150.0, 205.0, 260.0, 320.0))
    knees = []
    for (x, y, h, r) in ((-20.0, -14.0, 5.5, 1.9), (-12.0, -20.0, 4.0, 1.6), (8.0, -8.0, 6.5, 2.1), (19.5, 1.0, 4.5, 1.7),
                         (-21.0, 19.0, 6.0, 1.8), (-1.0, 21.5, 4.2, 1.6), (21.0, 20.0, 5.0, 1.8), (-4.0, -8.0, 3.6, 1.5)):
        knees.append(_knee(x, y, h, r, rng))
    # spiral ladder: pegs driven into the trunk, winding up to the trapdoor, tied by a hand rope
    a_top = 40.0
    zs = np.arange(z_p - 1.6, 4.5, -2.6)[::-1]
    pegs, tips = [], []
    prr = config.r_haft(0.7)
    for k, z in enumerate(zs):
        a = math.radians(a_top - 55.0 * (len(zs) - 1 - k))
        c, s = math.cos(a), math.sin(a)
        r0, r1 = trunk_r(z) - 1.0, trunk_r(z) + 5.2
        p0 = (TC[0] + r0 * c, TC[1] + r0 * s, z)
        p1 = (TC[0] + r1 * c, TC[1] + r1 * s, z)
        pegs.append(rod(p0, p1, prr))
        pegs.append(Manifold.sphere(prr * 1.3, config.seg(16)).translate(p1))
        tips.append((p1[0], p1[1], z + prr * 1.1))
    rope = [_rope(a_, b_, 0.4, config.r_haft(0.45)) for a_, b_ in zip(tips[:-1], tips[1:])]
    deco = [reeds(-21.0, -2.0, 6, rng, spread=1.5, h=(6.0, 10.0)), reeds(20.0, -20.0, 6, rng, spread=1.5, h=(6.0, 10.0)),
            reeds(12.0, 21.0, 5, rng, spread=1.2, h=(6.0, 9.0)),
            lily_pad(-9.0, -14.0, 2.4, rng), lily_pad(10.0, -20.5, 2.0, rng), lily_pad(20.5, 12.0, 2.0, rng),
            lily_pad(-21.5, 7.0, 1.8, rng)]
    hx_ = G - 0.05
    base = U([plate] + piles + feet + braces + [trunk, roots] + knees + pegs + rope + deco) ^ \
        box(-hx_, hx_, -hx_, hx_, -1, Z_T + 5)
    base = U([base, _pin(TC[0], TC[1], Z_T)])

    # ---- hut: round platform, round woven wall, doorway, windows, trapdoor, furnishings
    deck, zt = _deck([(-Rp, Rp, -Rp, Rp, "y", {"x0", "x1", "y0", "y1"})], rng, z=z_p, sockets=pile_xy)
    deck = deck ^ cyl(0, 0, z_p - 1, Rp, 10, config.seg(128))
    if not config.FDM:
        deck = D(deck, [cyl(0, 0, zt - 0.3, Rp - 1.2 + 0.17, 1, config.seg(128)) - cyl(0, 0, zt - 1, Rp - 1.2 - 0.17, 3, config.seg(128))])
    td_r = trunk_r(z_p) + 5.0                         # trapdoor centre, over the top peg
    ta = math.radians(a_top)
    tdx, tdy = TC[0] + td_r * math.cos(ta), TC[1] + td_r * math.sin(ta)
    tds = 5.4
    trap = box(-tds / 2, tds / 2, -tds / 2, tds / 2, z_p - 1, zt + 1).rotate((0, 0, a_top)).translate((tdx, tdy, 0))
    deck = D(deck, [cyl(TC[0], TC[1], z_p - 1, hole, 10, config.seg(64)), trap])
    # trapdoor rim and the plank lid standing open on its outer edge
    fr = fdm_pick(0.9, 1.1)
    rim = (box(-tds / 2 - fr, tds / 2 + fr, -tds / 2 - fr, tds / 2 + fr, zt - 0.1, zt + 0.5) -
           box(-tds / 2, tds / 2, -tds / 2, tds / 2, zt - 1, zt + 1)).rotate((0, 0, a_top)).translate((tdx, tdy, 0))
    lt = fdm_pick(0.9, 1.1)
    lid = box(tds / 2 + fr - lt, tds / 2 + fr, -tds / 2, tds / 2, zt, zt + tds).rotate((0, 0, a_top)).translate((tdx, tdy, 0))
    # wall (hut-local z from 0 at the floor)
    seg = config.seg(128)
    wall = cyl(0, 0, 0, Rw, hw, seg) - cyl(0, 0, -1, Ri, hw + 2, seg)
    tex = round_wattle(Rw, 0.0, hw - 0.4, 28)
    door_w, door_h = 14.0, 30.5
    cuts = [box(-door_w / 2, door_w / 2, -Rw - 3, -Ri + 1.5, -0.5, door_h)]
    win_a = (10.0, 200.0)
    for a in win_a:
        cuts.append(box(-3.6, 3.6, Ri - 1.5, Rw + 3, 14.0, 22.0).rotate((0, 0, a - 90.0)))
    posts = []
    for a in (-55.0, 45.0, 80.0, 120.0, 165.0, 235.0, 300.0):
        posts.append(cyl((Rw + 0.2) * math.cos(math.radians(a)), (Rw + 0.2) * math.sin(math.radians(a)), 0.0, 1.4, hw - 0.6,
                         config.seg(20)))
    dress = []
    xp = door_w / 2 + 1.1
    yp = -math.sqrt(Rw ** 2 - xp ** 2) + 0.2
    dress += [cyl(s * xp, yp, 0.0, 1.2, door_h + 2.2, config.seg(20)) for s in (-1, 1)]
    dress.append(rod((-xp - 1.6, -Rw + 1.0, door_h + 1.2), (xp + 1.6, -Rw + 1.0, door_h + 1.2), 1.2))
    br = config.r_haft(0.5)
    for a in win_a:
        f = lambda m: m.rotate((0, 0, a - 90.0))
        yc = Ri + T / 2
        dress.append(f(U([rod((-5.4, Rw + 0.4, 13.2), (5.4, Rw + 0.4, 13.2), 0.9),
                          rod((-5.4, Rw + 0.4, 22.8), (5.4, Rw + 0.4, 22.8), 0.9),
                          rod((0.0, yc, 13.6), (0.0, yc, 22.4), br), rod((-4.0, yc, 18.0), (4.0, yc, 18.0), br)])))
    walls = D(U([wall, tex] + posts), cuts)
    walls = U([walls] + dress)
    # furnishings: sleeping mat with pillow, jars, sacks, a stump stool, a bundle of herbs on the wall
    inner = [_reed_mat(-16.0, -10.0, -9.0, 0.0),
             Manifold.sphere(1.0, config.seg(24)).scale((2.6, 1.6, 1.0)).translate((-13.0, -1.8, 0.9)),
             _jar(12.5, 9.0, -0.1, 1.9, 5.2), _jar(15.0, 5.8, -0.1, 1.6, 4.4), _jar(9.8, 12.0, -0.1, 1.4, 3.8),
             _sack(-16.5, 4.0, -0.1, 1.9, rng), _sack(-15.0, 7.4, -0.1, 1.7, rng),
             cyl(-11.0, -12.5, -0.1, 1.9, 4.6, config.seg(24), r2=1.7)]
    hut = U([walls] + inner).translate((0, 0, zt))
    hut = U([deck, hut, rim, lid])

    # ---- roof: conical thatch shell with a 45-degree underside, locating lip ring, collar round the trunk
    z_e = zt + hw
    Re, P = Rp, 45.0
    tp = math.tan(math.radians(P))
    th = 3.5
    Rin = Re - th / math.sin(math.radians(P))
    a_tip = 2.4
    z_ap = z_e + (Re - a_tip) * tp
    courses = []
    z, k = z_e, 0
    while z < z_ap - 1e-6:
        z1 = min(z + 2.4, z_ap)
        lo = Re - (z - z_e) / tp + (0.45 if k else 0.0)
        hi = Re - (z1 - z_e) / tp
        lip = min(fdm_pick(0.8, 1.2), (z1 - z) * 0.5)
        courses.append(U([cyl(0, 0, z, lo, lip, seg), cyl(0, 0, z + lip - 0.01, lo, z1 - z - lip + 0.01, seg, r2=hi)]))
        z, k = z1, k + 1
    shell = U(courses)
    shell = D(shell, [cyl(0, 0, z_e - 0.01, Rin, Rin * tp, seg, r2=0.01)])
    lip = cyl(0, 0, z_e - 3.0, Ri - CLEAR, 3.5, seg) - cyl(0, 0, z_e - 4, Ri - CLEAR - 1.6, 6, seg)
    rh = trunk_r(z_e) + RIDGE + 0.5
    cone_out = cyl(0, 0, z_e, Re + 1.5, (Re + 1.5) * tp, seg, r2=0.01)
    collar = (cyl(TC[0], TC[1], z_e, rh + 1.8, 40, config.seg(48)) ^ cone_out)
    finial = U([cyl(0, 0, z_ap - 1.6, a_tip + 1.0, 2.6, config.seg(32), r2=1.2),
                Manifold.sphere(1.5, config.seg(24)).translate((0, 0, z_ap + 1.4))])
    roof = U([shell, lip, collar, finial])
    roof = D(roof, [cyl(TC[0], TC[1], z_e - 5, rh, 60, config.seg(48))])

    # ---- crown: flat-topped cypress canopy on a short stub, seated on the trunk-top pin
    zc = Z_T
    rs = trunk_r(Z_T) + 0.2
    stub = cyl(TC[0], TC[1], zc, rs, 4.5, config.seg(32), r2=rs - 0.6)
    pads, limbs = [], []
    n = 9
    for j in range(n):
        a = 2 * math.pi * (j + rng.uniform(-0.25, 0.25)) / n
        rr = rng.uniform(6.0, 9.5) if j % 2 else rng.uniform(8.0, 10.0)
        c, s = math.cos(a), math.sin(a)
        px, py = TC[0] + rr * c, TC[1] + rr * s
        limbs.append(rod((TC[0] + 1.5 * c, TC[1] + 1.5 * s, zc + 2.5), (TC[0] + (rr - 1.0) * c, TC[1] + (rr - 1.0) * s, zc + 8.5),
                         config.r_haft(1.0)))
        pads.append(Manifold.sphere(1.0, config.seg(32)).scale((rng.uniform(4.2, 5.6), rng.uniform(3.6, 4.6), rng.uniform(2.1, 2.6)))
                    .rotate((0, 0, math.degrees(a) + rng.uniform(-25, 25))).translate((px, py, zc + 9.0 + rng.uniform(-0.6, 0.4))))
    pads.append(Manifold.sphere(1.0, config.seg(32)).scale((7.0, 6.5, 2.8)).translate((TC[0], TC[1], zc + 9.0)))
    z_cut = zc + 10.4
    tufts = []
    if not config.FDM:
        for j in range(40):
            a = rng.uniform(0, 2 * math.pi)
            rr = rng.uniform(1.5, 6.0)
            tufts.append(Manifold.sphere(rng.uniform(1.0, 1.5), config.seg(16))
                         .translate((TC[0] + rr * math.cos(a), TC[1] + rr * math.sin(a), zc + 7.2)))
    canopy = U(pads + tufts) ^ box(-G, G, -G, G, zc + 5.6, z_cut)
    crown = D(U([stub, canopy] + limbs) ^ box(-G + 0.1, G - 0.1, -G + 0.1, G - 0.1, zc - 1, z_cut),
              [socket(TC[0], TC[1], zc)])
    return {"base": base, "hut": hut, "roof": roof, "crown": crown}


tree_hut.open_view = (("crown", "roof"), ("crown", "roof", "hut"))

TREE = {
    "swamp_tree_hut": ("Cypress Tree Hut", (2, 2), tree_hut),
}
