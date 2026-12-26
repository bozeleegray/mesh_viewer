"""Royal Capital (#209): Guildhall (`capital_guildhall`, #216), Counting House (`capital_bank`, #217),
Royal Library (`capital_library`, #218) and Courthouse (`capital_courthouse`, #219).

`capital_guildhall` (3x2, 76.2 x 50.8 mm) - three prints:
    ground  - a flagstone plate and the ground storey. The front is an open arcade of five
              round arches (10 x 30 mm) on piers with engaged columns (moulded bases, 45-degree
              capitals and abaci), archivolts and keystones, and an original guild crest over the
              central arch: a heater shield with a raised rim, a chevron and three coins, on a
              ribbon scroll under a merchant's mark (a cross-topped staff with a "4" pennant).
              The arcade opens into a 10 mm loggia (arched side openings) in front of an ashlar
              inner wall with an arched double door (31 mm, leaves standing open) and four arched
              windows. In the loggia: two stone benches, a notice board with pinned bills and a
              tariff tablet. Inside the hall: flagstones, two counting tables with stools, a
              strongbox, shelves of ledgers on the back wall, a banner on each side wall and two
              floor candelabra.
    upper   - the removable great hall storey (lip, floorboards): five tall arched windows
              (5.5 x 24 mm, mullion and transom, archivolt rings, sills) on the front between
              pilasters, three on each side, five at the back; a string course at the floor line
              and a dentilled cornice at the eaves. Inside: a long feast table with two benches,
              the guildmaster's high-backed chair, a hearth on the back wall and two hanging
              banners with the coin emblem; platters, goblets and jars on the table and a
              sideboard with standing plates on the back wall.
    roof    - the removable 45-degree slate gable roof with stone gables (oculus in the left
              gable), two gabled dormers on each slope and, on the ridge, a clock and bell
              turret: an ashlar clock stage with a dial on all four faces (rim, twelve hour
              marks, two hands, boss), a 45-degree cornice, an open belfry with round arches on
              all four sides and a bell hung from a headstock beam under a 45-degree pyramidal
              vault, and a slate spire on a 45-degree eave flare with a ball and a weather vane.

`capital_bank` (2x2, 50.8 x 50.8 mm) - two prints:
    base    - a flagstone plate, a podium with three front steps and a portico of four fluted
              columns (plinth, torus, 45-degree echinus, abacus; plain shafts in FDM) under an
              entablature ring (architrave fillet, frieze triglyphs) that the roof's lip drops
              inside; antae at the hall front. The ashlar banking hall (40 mm walls, quoins,
              cornice) has a double door standing open and barred windows (mullion, transom and two
              iron bars) on every face. Inside: a chequer of small flagstones, a teller counter with
              a bar grille, two teller windows and raised panels on its public face, scales, two
              teller stools, a strongbox, a waiting bench, a clerk's desk with a ledger and a
              stool, a ledger case on the back wall, and the strongroom in the back corner: 3 mm
              walls, a round door frame ringed with bolt heads and the round vault door swung open
              on its hinge block clear of the counter (locking bolts on the rim, spoked wheel),
              with coin stacks, ingots, a chest, coin sacks and a pigeonhole rack of sacks inside.
    roof    - the removable 45-degree slate gable roof over hall and portico; the front gable is
              the pediment: a horizontal cornice on a cove, a tympanum relief of a coin roundel
              with a key between two laurel sprigs, and an apex acroterion. The rear gable has a
              horizontal and raking cornices, a blind oculus with keystones and its own apex
              acroterion; block-and-ball acroteria stand at the four eave corners.

`capital_courthouse` (3x2, 76.2 x 50.8 mm) - three prints:
    base    - a flagstone plate, a podium with three steps flanked by two lamp posts and a
              portico of four fluted columns under an entablature ring (frieze triglyphs and a
              lettered central tablet); the ashlar hall (40 mm walls, cornice) with an arched
              double door and tall arched windows; at the back middle the clock tower rises from
              the ground through the roof to 90 mm: ashlar, a string course, arched windows above
              the roof, a dial on each face (71-87 mm), a dentilled top cornice, hollow and open at
              the top, with the judge's door (leaf open, three steps) in its back face. Inside the
              courtroom: the judge's dais running into an arched niche in the tower's base, with
              the bench (gavel, books, candle) and a high-backed chair; royal arms over the niche;
              two banners on the back wall; the clerk's table with a ledger, papers and an
              inkwell; the dock
              (panelled, rail posts with ball finials); a raised witness stand; a stepped jury
              box with two benches and a front panel; the bar across the room with a gap; public
              benches with backrests.
    roof    - the removable 45-degree slate gable roof (stone gables, oculus) cut round the tower
              (with a curb under the slab along the cut), joined to the portico roof whose
              ridge runs to the front: the pediment carries the scales of justice between laurel
              sprigs over a cornice, and an apex acroterion.
    spire   - the removable belfry (`belfry_spire`, shared with the guildhall turret) and slate
              spire with ball and weather vane, plugged into the tower top.

`capital_library` (3x2, 76.2 x 50.8 mm) - three prints:
    base    - a flagstone plate and the ashlar reading hall (44 mm walls): an arched double door
              between pilasters under a lettered tablet, tall arched windows (5.5 x 26 mm) with
              archivolts, a plinth band and a dentilled cornice (no dentils in FDM), and bracket
              lanterns on the entrance pilasters. Inside: bookcases on the walls between the
              windows and two pairs of freestanding back-to-back cases (shelves with rows of books
              of varied height), a plan chest with rolled maps on the left wall, a scroll rack on
              the right wall, a library ladder, a globe on a stand, a reading lectern, four
              reading tables with books, candlesticks and stools, and a round reading desk under
              the dome.
    roof    - the removable 45-degree slate gable roof (stone gables, oculus) carrying the drum:
              a 26 mm ring open to the hall below, trimmed to the roof underside, with eight
              arched windows, sills, pilasters and a cornice ring on a 45-degree cove.
    dome    - the removable dome: a 45-degree flare, a hemisphere with eight ribs, a 45-degree
              conical cavity, a plug into the drum, and a lantern with four arched openings, a
              cap, a ball and a spike. Built with the dome kit (`vkit_dome.dome_cap`, #137).

Frame: x across, y deep (front -Y), z up, mm; everything stays inside its footprint box."""
import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village.capital_houses import (chest, cornice, cove, drop, faced_shell, hearth, jar, plate, shelf, stool,
                                    table, win, xz_prism, _clear)
from village.capital_kit import ZG, ashlar_face
from village.mtn_gatehouse import face_xf, flag_joints
from village.vkit import _ccw, CLEAR, FLOOR, T, D, U, box, cyl, cyl_x, cyl_y, floorboards, gable_roof, lip_frame, opening_cut, \
    opening_dress, prism, rod
from village.vkit_fit import make_room
from village.vkit_dome import dome_cap

# ================================================================== Guildhall (#216)
GX = 36.6                    # half width of the storeys
GY0, GY1 = -23.0, 23.0       # front and back faces
GZ1, GZ2 = 50.0, 84.0        # ground-storey top, upper-storey top (eaves)
YL = -13.6                   # front face of the loggia's inner wall
ARCH_U = (-28.8, -14.4, 0.0, 14.4, 28.8)
ARCH_W, ARCH_H = 10.0, 30.0
WIN_W, WIN_H = 5.5, 24.0
FACES = ("front", "right", "back", "left")


def archivolt(u, top, w, ring=1.3, key=True):
    """Face-local moulded ring round a semicircular arch head (springing line `top`, span w),
    with a keystone at the crown."""
    r = w / 2
    ring = fdm_pick(ring, max(ring, 1.0))
    yp = fdm_pick(0.7, 1.1)
    a = cyl_y(u, top, r + ring, -yp, 0.3, config.seg(64)) - cyl_y(u, top, r, -2, 1, config.seg(64))
    a = a - box(u - r - ring - 1, u + r + ring + 1, -2, 1, top - r - ring - 1, top)
    parts = [a]
    if key:
        kw = fdm_pick(0.9, 1.0)
        kp = fdm_pick(1.0, 1.4)
        parts.append(Manifold.batch_hull([box(u - kw, u + kw, -kp, 0.3, top + r - 0.2, top + r - 0.19),
                                          box(u - kw - 0.5, u + kw + 0.5, -kp, 0.3, top + r + ring + 0.5,
                                              top + r + ring + 0.51)]))
    return U(parts)


def column(u, z0, z1, r=1.0, yc=-0.7):
    """Face-local engaged column from z0 to z1: moulded base, shaft, 45-degree capital, abacus."""
    seg = config.seg(32)
    base = Manifold.batch_hull([box(u - 1.7, u + 1.7, yc - 1.5, 0.3, z0 - 0.01, z0 + 0.8),
                                box(u - 1.3, u + 1.3, yc - 1.1, 0.3, z0 + 1.2, z0 + 1.21)])
    shaft = cyl(u, yc, z0 + 1.0, r, z1 - z0 - 2.0, seg)
    cap = Manifold.batch_hull([cyl(u, yc, z1 - 1.7, r, 0.01, seg),
                               box(u - r - 0.6, u + r + 0.6, yc - r - 0.6, 0.3, z1 - 1.1, z1 - 1.09)])
    abacus = box(u - r - 0.6, u + r + 0.6, yc - r - 0.6, 0.3, z1 - 1.1, z1)
    return U([base, shaft, cap, abacus])


def shield_poly(w, h, n=10):
    """Heater-shield outline (x, z), top edge at z = 0, point at z = -h."""
    pts = [(-w / 2, 0.0), (w / 2, 0.0), (w / 2, -h * 0.42)]
    for k in range(1, n):
        t = k / n
        a = t * np.pi / 2
        pts.append((w / 2 * np.cos(a), -h * 0.42 - (h * 0.58) * np.sin(a)))
    pts.append((0.0, -h))
    for x, z in reversed(pts[3:-1]):
        pts.append((-x, z))
    pts.append((-w / 2, -h * 0.42))
    return pts


def guild_crest(u, ztop):
    """Face-local original guild crest, the shield's top edge at ztop: a rimmed heater shield with
    a chevron and three coins, a ribbon scroll under it and a merchant's mark above."""
    w, h = 8.0, 9.0
    rim = fdm_pick(0.8, 1.0)
    poly = [(u + x, ztop + z) for x, z in shield_poly(w, h)]
    inner = [(u + x * (1 - 2 * rim / w), ztop - rim + z * (1 - 1.8 * rim / h)) for x, z in shield_poly(w, h)]
    sh = xz_prism(poly, -1.0, 0.3) - xz_prism(inner, -2.0, -0.5)
    cw = fdm_pick(0.9, 1.0)
    zc = ztop - 4.6                                    # chevron apex
    chev = xz_prism([(u - 3.0, zc - 3.2), (u, zc), (u + 3.0, zc - 3.2), (u + 3.0, zc - 3.2 - cw * 1.4),
                     (u, zc - cw * 1.4), (u - 3.0, zc - 3.2 - cw * 1.4)], -0.95, -0.4)
    chev = chev ^ xz_prism(inner, -2.0, 0.0)
    coins = [cyl_y(u + du, z, 0.95, -1.05, -0.4, config.seg(32)) for du, z in ((-1.9, ztop - 2.4), (1.9, ztop - 2.4),
                                                                              (0.0, ztop - 7.0))]
    # ribbon scroll under the shield point, curled ends
    zs = ztop - h - 0.4
    rib = box(u - 5.5, u + 5.5, -0.9, 0.3, zs - 1.4, zs)
    curls = [cyl_y(u + s * 5.5, zs - 0.7, 0.9, -1.1, 0.3, config.seg(24)) for s in (-1, 1)]
    # merchant's mark: a staff with a cross bar and a pennant shaped like a "4"
    sw = fdm_pick(0.8, 1.0)
    staff = box(u - sw / 2, u + sw / 2, -0.8, 0.3, ztop - 0.01, ztop + 4.6)
    bar = box(u - 1.6, u + 1.6, -0.8, 0.3, ztop + 3.4, ztop + 3.4 + sw)
    pen = xz_prism([(u + sw / 2 - 0.01, ztop + 4.6), (u + 2.6, ztop + 3.6), (u + sw / 2 - 0.01, ztop + 2.4)], -0.8, 0.3)
    return U([sh, chev, rib, staff, bar, pen] + coins + curls)


def faced_wall(x0, x1, yf, zb, zt, ops, tex):
    """A straight wall from x0 to x1 with its front face at yf (2.4 mm thick, back at yf + T),
    face texture tex (face-local) with stones round the openings dropped, openings cut and dressed."""
    w = box(x0, x1, yf, yf + T, zb, zt)
    t = drop(tex, [_clear(o) for o in ops])
    xf = lambda m: face_xf(m, "front", x0, x1, yf, yf + T)
    w = D(U([w, xf(t)]), [xf(opening_cut(o)) for o in ops])
    return U([w] + [xf(opening_dress(o, "stone")) for o in ops])


def bench(x0, x1, y, z, h=3.6, d=2.4):
    leg = fdm_pick(1.0, 1.2)
    parts = [box(x0, x1, y - d / 2, y + d / 2, z + h - fdm_pick(0.9, 1.3), z + h)]
    for x in (x0 + 0.8, x1 - 0.8 - leg):
        parts.append(box(x, x + leg, y - d / 2 + 0.2, y + d / 2 - 0.2, z - 0.4, z + h - 0.5))
    return U(parts)


def high_chair(x, y, z, facing=+1):
    """Guildmaster's chair facing +x (facing=+1) or -x: seat, legs, tall back with a finial pair."""
    s = facing
    parts = [box(x - 2.0, x + 2.0, y - 2.0, y + 2.0, z + 3.6, z + 4.6)]
    leg = fdm_pick(1.0, 1.2)
    for dx in (-1.4, 1.4):
        for dy in (-1.4, 1.4):
            parts.append(box(x + dx - leg / 2, x + dx + leg / 2, y + dy - leg / 2, y + dy + leg / 2, z - 0.4, z + 3.61))
    xb0, xb1 = sorted((x - s * 2.0, x - s * 1.0))
    parts.append(box(xb0, xb1, y - 2.0, y + 2.0, z + 4.59, z + 12.0))
    parts += [Manifold.sphere(0.8, config.seg(16)).translate(((xb0 + xb1) / 2, y + dy, z + 12.4)) for dy in (-1.4, 1.4)]
    return U(parts)


def banner(x, yw, ztop, w=5.0, h=10.0):
    """Swallowtail banner hanging flat on a back wall (wall face y = yw, banner toward -y), with a
    rod, a raised border and the coin emblem."""
    th = fdm_pick(0.8, 1.0)
    cloth = xz_prism([(x - w / 2, ztop), (x + w / 2, ztop), (x + w / 2, ztop - h), (x, ztop - h + 2.2),
                      (x - w / 2, ztop - h)], yw - th, yw + 0.01)
    rodp = box(x - w / 2 - 0.8, x + w / 2 + 0.8, yw - th - 0.8, yw + 0.01, ztop - 0.2, ztop + 0.8)
    coin = cyl_y(x, ztop - 3.6, 1.3, yw - th - 0.5, yw - th + 0.1, config.seg(32))
    return U([cloth, rodp, coin])


def guild_ground(rng):
    parts = [plate(38.1, 25.4, rng)]
    zt_arch = ZG + ARCH_H - ARCH_W / 2              # springing line of the arcade
    yl_c = (GY0 + YL) / 2                           # loggia centre line (y)
    ops = {"front": [win("arch_door", u, ZG, ARCH_W, ARCH_H) for u in ARCH_U],
           "right": [win("arch_door", yl_c, ZG, 7.0, 28.0), win("arch", 6.0, ZG + 13.0, 5.0, 14.0)],
           "left": [win("arch_door", -yl_c, ZG, 7.0, 28.0), win("arch", -6.0, ZG + 13.0, 5.0, 14.0)],
           "back": [win("arch", u, ZG + 13.0, 5.0, 14.0) for u in (-22.0, 0.0, 22.0)]}
    tex = lambda f, L, i: ashlar_face(L, ZG, GZ1, rng, parity=i % 2, quoins=True)
    parts.append(faced_shell(-GX, GX, GY0, GY1, ZG - 0.4, GZ1, ZG, ops, tex, style="civic"))
    fx = lambda m: face_xf(m, "front", -GX, GX, GY0, GY1)
    # arcade dressing: archivolts, keystones, engaged columns on the piers
    for u in ARCH_U:
        parts.append(fx(archivolt(u, zt_arch, ARCH_W)))
    for u in (-21.6, -7.2, 7.2, 21.6):
        parts.append(fx(column(u, ZG - 0.4, zt_arch)))       # base fills the flag joints
    for s in (-1, 1):                               # end piers: pilaster strips
        parts.append(fx(box(s * GX - (2.4 if s > 0 else 0.0), s * GX + (0.0 if s > 0 else 2.4), -0.7, 0.3, ZG - 0.01,
                            GZ1)))
    for f in ("right", "left"):                     # side loggia arches
        u = yl_c if f == "right" else -yl_c
        parts.append(face_xf(archivolt(u, ZG + 28.0 - 3.5, 7.0, ring=1.1), f, -GX, GX, GY0, GY1))
    parts.append(fx(guild_crest(0.0, GZ1 - 5.5)))
    # loggia inner wall with the hall door and windows
    wops = [win("arch_door", 0.0, ZG, 10.0, 31.0, leaf="both")] + \
        [win("arch", u, ZG + 12.0, 5.0, 13.0) for u in (-28.0, -19.5, 19.5, 28.0)]
    wtex = ashlar_face(2 * (GX - T), ZG, GZ1, rng, quoins=False)
    inner = faced_wall(-GX + T, GX - T, YL, ZG - 0.4, GZ1, wops, wtex)
    # notches for the upper storey's locating lip rails
    inner = D(inner, [box(s * 31.9 - 0.01 if s > 0 else -34.3, 34.3 if s > 0 else -31.9, YL - 1, YL + T + 1,
                          GZ1 - 3.4, GZ1 + 1) for s in (-1, 1)])
    parts.append(inner)
    # hall fittings
    yb = GY1 - T
    for x in (-14.0, 14.0):
        parts.append(table(x, 3.0, ZG, 11.0, 5.0, 7.0))
        parts += [stool(x - 3.0, -1.8, ZG), stool(x + 3.0, -1.8, ZG)]
        parts.append(box(x - 3.2, x - 0.2, 2.2, 4.2, ZG + 6.99, ZG + 7.8))      # ledger on the table
    parts.append(chest(-4.0, 4.0, yb - 4.4, yb, ZG, h=4.4))
    for z in (ZG + 9.0, ZG + 15.0):
        parts.append(shelf(-30.0, -12.0, yb, z))
        parts.append(shelf(12.0, 30.0, yb, z))
        for x in list(np.arange(-29.0, -12.5, 1.6)) + list(np.arange(13.0, 29.5, 1.6)):
            if rng.uniform() < 0.8:
                parts.append(box(x, x + 1.2, yb - 1.8, yb - 0.4, z + 0.99, z + 1.0 + rng.uniform(2.6, 3.4)))
    parts.append(jar(-32.6, yb - 1.6, ZG, r=1.2, h=3.0))
    parts.append(jar(32.6, yb - 1.6, ZG, r=1.2, h=3.0))
    # side walls: a banner each between the window and the back corner, a floor candelabrum each
    xi = GX - T
    parts.append(banner(-16.0, xi, ZG + 32.0, w=6.0, h=14.0).rotate((0, 0, -90)))
    parts.append(banner(16.0, xi, ZG + 32.0, w=6.0, h=14.0).rotate((0, 0, 90)))
    parts += [candelabrum(s_ * (xi - 2.4), -5.0, ZG) for s_ in (-1, 1)]
    # loggia: stone benches against the inner wall, a notice board and a tariff tablet over them
    for s_ in (-1, 1):
        x0, x1 = sorted((s_ * 7.0, s_ * 16.0))
        parts.append(loggia_bench(x0, x1, YL, ZG))
    fw = lambda m: face_xf(m, "front", -GX + T, GX - T, YL, YL + T)
    parts.append(fw(notice_board(7.6, 15.4, ZG + 13.0, ZG + 20.5, rng)))
    parts.append(fw(tariff_tablet(-15.4, -7.6, ZG + 13.0, ZG + 21.0)))
    return U(parts)


def candelabrum(x, y, z, h=10.0):
    """Floor candelabrum: a stepped foot, a turned shaft, a drip dish and a candle."""
    sr = fdm_pick(0.5, 0.7)
    cr = fdm_pick(0.5, 0.7)
    return U([cyl(x, y, z - 0.01, 1.5, 0.6, config.seg(24)), cyl(x, y, z + 0.59, 1.0, 0.6, config.seg(24)),
              cyl(x, y, z + 1.18, sr, h - 1.2, config.seg(16)), cyl(x, y, z + h - 0.6, 0.8, 0.61, config.seg(16)),
              cyl(x, y, z + h, 1.3, 0.6, config.seg(24)), cyl(x, y, z + h + 0.59, cr, 2.2, config.seg(16))])


def loggia_bench(x0, x1, yw, z, h=4.0, d=2.4):
    """Stone bench against a wall face y = yw (bench toward -y): a slab on two end blocks."""
    slab = box(x0, x1, yw - d, yw + 0.01, z + h - 1.2, z + h)
    ends = [box(x, x + 1.4, yw - d + 0.3, yw + 0.01, z - 0.01, z + h - 1.19) for x in (x0 + 0.6, x1 - 2.0)]
    return U([slab] + ends)


def notice_board(u0, u1, z0, z1, rng):
    """Face-local notice board: a framed timber board with a small gabled hood and pinned bills of
    assorted sizes."""
    fr = fdm_pick(0.6, 1.0)
    board = box(u0, u1, -0.8, 0.3, z0, z1) - box(u0 + fr, u1 - fr, -2, -0.4, z0 + fr, z1 - fr)
    hood = prism([(-1.6, z1 - 0.01), (0.3, z1 - 0.01), (0.3, z1 + 1.6)], u0 - 0.5, u1 + 0.5)
    bills = []
    u = u0 + fr + 0.3
    while u < u1 - fr - 1.6:
        w = rng.uniform(1.4, 2.4)
        zb = rng.uniform(z0 + fr + 0.3, z0 + fr + 1.5)
        hh = rng.uniform(2.6, z1 - fr - 0.3 - zb)
        bills.append(box(u, min(u + w, u1 - fr - 0.3), -0.75, -0.39, zb, zb + hh))
        u += w + 0.4
    return U([board, hood] + bills)


def tariff_tablet(u0, u1, z0, z1):
    """Face-local stone tablet of tolls: a raised border, rows of incised strokes (resin), a
    moulded cap."""
    tab = box(u0, u1, -0.9, 0.3, z0, z1) - box(u0 + 0.8, u1 - 0.8, -2, -0.5, z0 + 0.8, z1 - 0.8)
    if not config.FDM:
        tab = D(tab, [box(u - 0.15, u + 0.15, -0.8, -0.3, zz, zz + 0.7)
                      for zz in np.arange(z0 + 1.4, z1 - 1.5, 1.2) for u in np.arange(u0 + 1.4, u1 - 1.3, 0.75)])
    cap = Manifold.batch_hull([box(u0 - 0.3, u1 + 0.3, -1.3, 0.3, z1 - 0.01, z1 + 0.8),
                               box(u0 + 0.3, u1 - 0.3, -0.6, 0.3, z1 + 1.4, z1 + 1.41)])
    return U([tab, cap])


def dentils(u0, u1, z, out=0.9, h=1.1):
    w = fdm_pick(0.8, 1.2)
    out = fdm_pick(out, 1.3)
    h = fdm_pick(h, 1.4)
    pitch = w + fdm_pick(0.9, 1.1)
    return U([box(u, u + w, -out, 0.3, z - h, z) for u in np.arange(u0 + 0.6, u1 - w - 0.5, pitch)])


def guild_upper(rng):
    z1, z2 = GZ1, GZ2
    zw = z1 + FLOOR + 5.0
    ops = {"front": [win("arch", u, zw, WIN_W, WIN_H) for u in ARCH_U],
           "back": [win("arch", u, zw, WIN_W, WIN_H) for u in ARCH_U],
           "right": [win("arch", u, zw, WIN_W, WIN_H) for u in (-13.0, 0.0, 13.0)],
           "left": [win("arch", u, zw, WIN_W, WIN_H) for u in (-13.0, 0.0, 13.0)]}
    tex = lambda f, L, i: ashlar_face(L, z1 + 3.0, z2 - 4.0, rng, parity=i % 2, quoins=True)
    shell = faced_shell(-GX, GX, GY0, GY1, z1, z2, z1 + FLOOR, ops, tex, style="civic")
    shell = D(shell, [floorboards(2 * GX, GY1 - GY0, z1 + FLOOR)])
    lip = lip_frame(2 * GX, GY1 - GY0, z1 + 0.01, 3.01)
    parts = [shell, lip]
    for f in FACES:
        L = 2 * GX if f in ("front", "back") else GY1 - GY0
        xf = lambda m, f=f: face_xf(m, f, -GX, GX, GY0, GY1)
        parts.append(xf(cornice(-L / 2 - 0.8, L / 2 + 0.8, z1 + 2.6, out=0.8, h=1.2)))       # string course
        parts.append(xf(cornice(-L / 2 - 1.4, L / 2 + 1.4, z2, out=1.4, h=1.6)))             # eaves cornice
        parts.append(xf(dentils(-L / 2, L / 2, z2 - 1.6 - 1.4)))
        for o in ops[f]:
            parts.append(xf(archivolt(o["u"], o["z0"] + o["h"] - o["w"] / 2, o["w"], ring=1.0)))
    fx = lambda m: face_xf(m, "front", -GX, GX, GY0, GY1)
    for u in (-21.6, -7.2, 7.2, 21.6):                 # pilasters between the front windows
        parts.append(fx(box(u - 1.4, u + 1.4, -0.6, 0.3, z1 + 2.6, z2 - 4.4)))
        parts.append(fx(Manifold.batch_hull([box(u - 1.4, u + 1.4, -0.6, 0.3, z2 - 5.8, z2 - 5.79),
                                             box(u - 2.0, u + 2.0, -1.2, 0.3, z2 - 4.4, z2 - 4.39)])))
    zf = z1 + FLOOR
    yb = GY1 - T
    parts.append(table(0.0, 1.0, zf, 34.0, 7.0, 7.5))
    for y in (-5.2, 7.2):
        parts.append(bench(-15.0, 15.0, y, zf))
    parts.append(high_chair(-22.0, 1.0, zf, facing=+1))
    parts.append(hearth(24.0, yb, zf))
    for x in (-12.0, 8.0):
        parts.append(banner(x, yb, z2 - 7.0))
    parts += [jar(x, 1.0, zf + 7.5, r=0.9, h=2.0) for x in (-10.0, -2.0, 6.0)]
    zt = zf + 7.5                                                                        # table top
    pt = fdm_pick(0.6, 0.8)
    parts += [cyl(x, y, zt - 0.01, 1.5, pt, config.seg(32)) for x, y in ((-14.0, -0.8), (-6.0, 2.8), (2.0, -0.8),
                                                                       (10.0, 2.8), (14.0, -0.8))]   # platters
    gr = fdm_pick(0.5, 0.6)
    for x, y in ((-12.0, 3.0), (-4.0, -1.2), (4.0, 3.0), (12.0, -1.2)):                  # goblets
        parts += [cyl(x, y, zt - 0.01, 0.8, 0.4, config.seg(16)), cyl(x, y, zt + 0.39, gr, 1.2, config.seg(16)),
                  cyl(x, y, zt + 1.58, 0.85, 1.0, config.seg(16))]
    parts.append(sideboard(-25.0, -18.5, yb, zf))
    return U(parts)


def sideboard(x0, x1, yw, z, h=8.0, depth=3.0):
    """Sideboard against the wall y = yw (toward -y): a cupboard with two panelled doors, a top
    with a back rail and three plates standing on edge."""
    ya = yw - depth
    body = box(x0, x1, ya, yw + 0.01, z - 0.4, z + h)
    xm = (x0 + x1) / 2
    body = D(body, [box(a + 0.6, b - 0.6, ya - 1, ya + 0.3, z + 1.2, z + h - 1.2) for a, b in ((x0, xm), (xm, x1))])
    top = box(x0 - 0.3, x1 + 0.3, ya - 0.3, yw + 0.01, z + h - 0.01, z + h + 0.8)
    rail = box(x0, x1, yw - 0.8, yw + 0.01, z + h + 0.79, z + h + 2.4)
    pt = fdm_pick(0.8, 1.0)
    plates = [cyl_y(x, z + h + 0.8 + 1.1, 1.3, yw - 0.8 - pt, yw - 0.79, config.seg(32)) for x in (x0 + 1.6, xm, x1 - 1.6)]
    return U([body, top, rail] + plates)


def clock_face(u, zc, r=3.8):
    """Face-local clock dial: a raised disc with a rim, twelve hour marks, two hands and a boss."""
    seg = config.seg(64)
    rim = fdm_pick(0.6, 1.0)
    disc = cyl_y(u, zc, r, -0.5, 0.3, seg)
    ring = cyl_y(u, zc, r + rim, -fdm_pick(0.9, 1.3), 0.3, seg) - cyl_y(u, zc, r, -2, 1, seg)
    mw = fdm_pick(0.6, 1.0)
    marks = []
    for k in range(12):
        a = np.radians(30 * k)
        L = 1.2 if k % 3 else 1.6
        m = box(-mw / 2, mw / 2, -0.85, -0.4, r - L - 0.3, r - 0.3).rotate((0, a * 180 / np.pi, 0))
        marks.append(m.translate((u, 0, zc)))
    hw = fdm_pick(0.7, 1.0)
    hour = box(-hw / 2, hw / 2, -1.0, -0.4, 0.0, r * 0.55).rotate((0, -60, 0)).translate((u, 0, zc))
    minute = box(-hw / 2, hw / 2, -1.0, -0.4, 0.0, r * 0.85).rotate((0, 0, 0)).translate((u, 0, zc))
    boss = cyl_y(u, zc, 0.8, -1.3, -0.4, config.seg(24))
    return U([disc, ring, hour, minute, boss] + marks)


def bell(x, y, ztop, r=2.2, h=4.0):
    """Revolved bell hanging from ztop: crown, waist, flared lip."""
    lip = fdm_pick(0.4, 1.0)
    prof = [(0.0, 0.0), (r * 0.5, 0.0), (r * 0.55, -h * 0.35), (r * 0.75, -h * 0.75), (r, -h), (r * 0.95, -h - lip),
            (0.0, -h - lip)]
    b = Manifold.revolve(CrossSection([_ccw(prof)]), config.seg(48)).translate((x, y, ztop))
    crown = cyl(x, y, ztop - 0.01, 0.6, 1.2, config.seg(16))
    return U([b, crown])


def turret(rt, rng):
    """Clock and bell turret on the ridge; rt = ridge top. Returns (body, underside cutter).
    The body is trimmed to the region above the roof's underside by the caller."""
    h1 = 6.0
    z1t = rt + 11.5                                  # clock stage top
    stage = box(-h1, h1, -h1, h1, GZ2 + 8.0, z1t + 0.8)
    parts = [stage]
    for f in FACES:
        xf = lambda m, f=f: face_xf(m, f, -h1, h1, -h1, h1)
        tex = ashlar_face(2 * h1, rt - 4.0, z1t - 1.2, rng, quoins=True)
        parts.append(xf(drop(tex, [box(-5.2, 5.2, -2, 1, rt + 6.0 - 5.2, rt + 6.0 + 5.2)])))
        parts.append(xf(clock_face(0.0, rt + 6.0)))
        parts.append(xf(cornice(-h1 - 0.8, h1 + 0.8, z1t + 0.8, out=0.8, h=fdm_pick(0.8, 1.3))))
    parts.append(belfry_spire(z1t + 0.8))
    return U(parts)


def belfry_spire(zb, h2=5.0, aw=4.0, ah=8.0, bh=11.0, H=16.0):
    """Open belfry (half width h2, from zb, bh tall): round arches on all four faces with
    archivolts and sills, a bell on a headstock under a 45-degree pyramidal vault; then a slate
    spire on a 45-degree eave flare with a ball and a weather vane. Centred on the z axis."""
    parts = []
    t2 = 1.8
    zt = zb + bh
    bel = box(-h2, h2, -h2, h2, zb - 0.01, zt)
    hi = h2 - t2
    hollow = U([box(-hi, hi, -hi, hi, zb + 0.6, zt - 1.6),
                Manifold.batch_hull([box(-hi, hi, -hi, hi, zt - 1.61, zt - 1.6),
                                     box(-0.01, 0.01, -0.01, 0.01, zt - 1.6 + hi, zt - 1.6 + hi + 0.01)])])
    cuts = [face_xf(opening_cut(win("arch", 0.0, zb + 1.0, aw, ah), t=t2), f, -h2, h2, -h2, h2) for f in FACES]
    rings = [face_xf(archivolt(0.0, zb + 1.0 + ah - aw / 2, aw, ring=0.8, key=False), f, -h2, h2, -h2, h2)
             for f in FACES]
    sills = [face_xf(box(-aw / 2 - 0.6, aw / 2 + 0.6, -0.8, 0.3, zb + fdm_pick(0.4, 0.0), zb + 1.0), f, -h2, h2, -h2, h2) for f in FACES]
    belfry = D(bel, [hollow] + cuts)
    head = box(-hi - 0.3, hi + 0.3, -0.6, 0.6, zt - 1.9, zt - 0.9)    # headstock, ends in the vault
    parts += [belfry, head, bell(0.0, 0.0, zt - 1.89)] + rings + sills
    # spire: 45-degree eave flare, fascia, pyramid with slate steps, ball and weather vane
    ov = 1.0
    flare = Manifold.batch_hull([box(-h2, h2, -h2, h2, zt - 0.01, zt), box(-h2 - ov, h2 + ov, -h2 - ov, h2 + ov, zt + ov,
                                                                          zt + ov + 0.8)])
    zs = zt + ov + 0.8
    R = h2 + ov
    spire = Manifold.batch_hull([box(-R, R, -R, R, zs - 0.01, zs), box(-0.5, 0.5, -0.5, 0.5, zs + H, zs + H + 0.01)])
    step = fdm_pick(0.4, 0.5)
    courses = []
    for k in range(1, 6):
        z = zs + k * 2.4
        rr = R * (1 - (z - zs) / H)
        rb = R * (1 - (z - 2.4 * 0.0 - zs) / H)
        courses.append(Manifold.batch_hull([box(-rb, rb, -rb, rb, z - 0.01, z),
                                            box(-rr - step, rr + step, -rr - step, rr + step, z + step, z + step + 0.01),
                                            box(-rr, rr, -rr, rr, z + step + fdm_pick(0.6, 1.1), z + step + fdm_pick(0.61, 1.11))]))
    ball = Manifold.sphere(1.1, config.seg(24)).translate((0, 0, zs + H + 0.6))
    vr = fdm_pick(0.6, 0.7)
    vtop = zs + H + 7.0
    vane_rod = cyl(0, 0, zs + H - 0.5, vr, vtop - (zs + H - 0.5), config.seg(16))
    th = fdm_pick(0.8, 1.0)
    arrow = U([box(-3.5, 2.0, -th / 2, th / 2, vtop - 2.4, vtop - 1.4),
               prism([(2.0, vtop - 3.0), (4.0, vtop - 1.9), (2.0, vtop - 0.8)], -th / 2, th / 2,
                     A=[[1, 0, 0], [0, 0, 1], [0, 1, 0]]),
               prism([(-3.5, vtop - 1.4), (-2.0, vtop - 1.4), (-3.0, vtop + 0.2), (-4.4, vtop + 0.2)], -th / 2, th / 2,
                     A=[[1, 0, 0], [0, 0, 1], [0, 1, 0]])])
    parts += [flare, spire, ball, vane_rod, arrow] + courses
    return U(parts)


def dormer(e, hw, half):
    """capital_houses._dormer with a thicker gable eave (the gable triangle overhangs the cheeks
    on a 0.9 mm band, 1.3 mm in FDM, instead of a knife edge)."""
    yf = -(half - 6.0)
    keep = prism([(-half - 3, hw - 3), (0.0, hw + half), (0.0, hw + 80), (-half - 3, hw + 80)], -60, 60)
    body = box(e - 4.0, e + 4.0, yf, -6.0, hw + 6.3, hw + 14.0) ^ keep
    eb = fdm_pick(0.9, 1.3)
    gable = xz_prism([(e - 4.6, hw + 13.9 - eb), (e + 4.6, hw + 13.9 - eb), (e + 4.6, hw + 13.9), (e, hw + 18.5),
                      (e - 4.6, hw + 13.9)], yf - 0.6, -6.0)
    m = 0.5
    rec = box(e - 2.2, e + 2.2, yf - 1, yf + 1.2, hw + 7.6, hw + 12.4)
    bars = [box(e - m, e + m, yf - 0.2, yf + 1.3, hw + 7.6, hw + 12.4),
            box(e - 2.2, e + 2.2, yf - 0.2, yf + 1.3, hw + 10.0 - m, hw + 10.0 + m)]
    sill = box(e - 3.0, e + 3.0, yf - 1.0, yf + 0.01, hw + 6.8, hw + 7.6)
    return U([D(U([body, gable]), [rec])] + bars + [sill])


def guild_roof(rng):
    d = GY1 - GY0
    gw = [win("round", 0.0, GZ2 + 6.0, 5.0, 5.0)]
    r, info = gable_roof(2 * GX, d, GZ2, rng, pitch=45.0, kind="slate", oe=1.8, og=0.6, gable="stone", gable_ops=gw)
    dorms = []
    for e in (-22.0, 22.0):
        dm = dormer(e, GZ2, half=d / 2)
        dorms += [dm, dm.mirror((0, 1, 0))]
    hw = d / 2
    above = prism([(-hw - 3, GZ2 - 3), (0.0, GZ2 + hw), (hw + 3, GZ2 - 3), (hw + 3, GZ2 + 200), (-hw - 3, GZ2 + 200)],
                  -12, 12)
    tur = turret(info["ridge_top"], rng) ^ above
    return U([r, tur] + dorms)


def guildhall(seed=216):
    """Guildhall (#216), 3x2. See the module docstring."""
    rng = np.random.default_rng(seed)
    return {"ground": guild_ground(rng), "upper": guild_upper(rng), "roof": guild_roof(rng)}


guildhall.open_view = (("roof",), ("upper", "roof"))
guildhall.open_el = 60.0


# ================================================================== Counting House (#217)
BX = 23.4                    # half width
BY0, BY1 = -24.0, 23.4       # portico entablature front, back face
BYW = -12.0                  # front face of the banking hall
BZS = ZG + 3.0               # podium (stylobate and hall floor) top
BHW = 40.0                   # wall and entablature top
COL_X = (-16.5, -5.5, 5.5, 16.5)
COL_Y = -21.0


def fluted_column(x, y, z0, z1, r=1.5):
    """Free-standing column: square plinth, torus, fluted shaft, 45-degree echinus, abacus."""
    seg = config.seg(48)
    plinth = box(x - 1.9, x + 1.9, y - 1.9, y + 1.9, z0 - 0.01, z0 + 0.8)
    torus = Manifold.batch_hull([cyl(x, y, z0 + 0.79, r + 0.4, 0.4, seg), cyl(x, y, z0 + 1.5, r, 0.01, seg)])
    shaft = cyl(x, y, z0 + 1.0, r, z1 - z0 - 2.4, seg)
    fl, nf = fdm_pick((0.28, 12), (0.4, 8))
    flutes = [cyl(x + (r + 0.1) * np.cos(a), y + (r + 0.1) * np.sin(a), z0 + 2.2, fl, z1 - z0 - 5.0, config.seg(12))
              for a in np.linspace(0, 2 * np.pi, nf, endpoint=False)]
    ech = Manifold.batch_hull([cyl(x, y, z1 - 2.0, r, 0.01, seg), cyl(x, y, z1 - 1.0, r + 0.9, 0.01, seg)])
    abacus = box(x - r - 0.9, x + r + 0.9, y - r - 0.9, y + r + 0.9, z1 - 1.0, z1)
    return U([plinth, torus, shaft if config.FDM else D(shaft, flutes), ech, abacus])   # FDM: plain shaft


def barred(o):
    """Two extra iron bars in a window opening (face-local), beside the dressing's mullion."""
    bw = fdm_pick(0.7, 1.1)
    u, z0, w, h = o["u"], o["z0"], o["w"], o["h"]
    return U([box(x - bw / 2, x + bw / 2, T / 2 - 0.5, T / 2 + 0.5, z0, z0 + h) for x in (u - w / 4 - 0.1, u + w / 4 + 0.1)])


def coin_sack(x, y, z, r=1.0):
    """Tied coin sack: a squat body, a gathered neck and a tie ring."""
    nr = fdm_pick(0.45, 0.6)
    body = Manifold.sphere(r, config.seg(24)).scale((1.0, 1.0, 0.85)).translate((x, y, z + 0.8 * r))
    neck = cyl(x, y, z + 1.4 * r, nr, 0.7 * r + 0.3, config.seg(12))
    tie = cyl(x, y, z + 1.5 * r + 0.1, nr + 0.25, 0.4, config.seg(16))
    return U([body, neck] + ([] if config.FDM else [tie]))   # FDM: no overhanging tie ring


def sack_rack(xw, y0, y1, z, h=13.0, depth=2.6):
    """Pigeonhole rack against a wall at x = xw (rack toward -x): three rows of two niches, each
    holding a small coin sack."""
    ft = fdm_pick(0.8, 1.2)
    case = box(xw - depth, xw + 0.01, y0, y1, z - 0.4, z + h)
    rows, cols = 3, 1
    ph = (h - ft) / rows
    pw = (y1 - y0 - ft) / cols
    cuts, sacks = [], []
    for i in range(rows):
        for j in range(cols):
            za, zb = z + ft + i * ph, z + (i + 1) * ph
            ya, yb = y0 + ft + j * pw, y0 + (j + 1) * pw
            cuts.append(box(xw - depth - 1, xw - 0.6, ya, yb, za, zb))
            sacks.append(coin_sack(xw - depth / 2 - 0.3, (ya + yb) / 2, za - 0.1, min(0.8, (yb - ya) / 2 - 0.2)))
    cap = box(xw - depth - 0.4, xw + 0.01, y0 - 0.4, y1 + 0.4, z + h - 0.01, z + h + fdm_pick(0.8, 1.3))
    return U([D(case, cuts), cap] + sacks)


def ledger_case(x0, x1, yw, z, h, rng, depth=2.6, shelves=4):
    """Ledger case against the wall y = yw (case toward -y): carcass, shelves of thick bound
    ledgers standing upright with the odd flat stack, a cornice board."""
    ft = fdm_pick(0.8, 1.2)
    ya = yw - depth
    case = box(x0, x1, ya, yw + 0.01, z - 0.4, z + h)
    pitch = (h - 1.2) / shelves
    cuts, books = [], []
    for k in range(shelves):
        zb = z + 0.6 + k * pitch
        zt = zb + pitch - ft
        cuts.append(box(x0 + ft, x1 - ft, ya - 0.5, yw - 0.6, zb, zt))
        x = x0 + ft + 0.2
        while x < x1 - ft - 1.4:
            w = rng.uniform(1.2, 1.8) if not config.FDM else rng.uniform(1.6, 2.2)
            if rng.uniform() < 0.15 and not config.FDM:       # flat stack of three
                books.append(box(x, min(x + 2.4, x1 - ft), ya + 0.3, yw - 0.7, zb - 0.01, zb + 1.8))
                x += 2.6
                continue
            hh = (zt - zb) * rng.uniform(0.7, 0.92) if not config.FDM else zt - zb + 0.01   # FDM: up to the shelf
            books.append(box(x, min(x + w - 0.2, x1 - ft), ya + 0.3, yw - 0.7, zb - 0.01, zb + hh))
            x += w
    cor = box(x0 - 0.4, x1 + 0.4, ya - 0.5, yw + 0.01, z + h - 0.01, z + h + fdm_pick(0.8, 1.3))
    return U([D(case, cuts), cor] + books)


def vault(rng):
    """Strongroom in the back-left of the hall: thick walls, a round door frame and the round vault
    door swung open on its hinge block (locking bolts round the rim, a spoked wheel), with coin
    stacks, ingots, a chest, coin sacks and a pigeonhole rack of sacks inside."""
    x0, x1 = -BX + T, 1.0                  # inner side wall face to the strongroom's own side wall
    yf, yb = 10.4, BY1 - T                 # strongroom front wall face, back wall face
    zt = BZS + 22.0
    tw = 3.0
    cx, cz, r = -9.0, BZS + 8.5, 4.5       # the open leaf clears the counter's back face (y = 0) by 0.8
    wall = U([box(x0 - 0.01, x1, yf, yf + tw, BZS - 0.01, zt), box(x1 - tw, x1, yf, yb + 0.01, BZS - 0.01, zt)])
    seg = config.seg(64)
    frame = cyl_y(cx, cz, r + 1.8, yf - 0.8, yf + 0.01, seg)
    wall = D(U([wall, frame]), [cyl_y(cx, cz, r, yf - 2, yf + tw + 1, seg)])
    bolts = [cyl_y(cx + (r + 1.0) * np.cos(a), cz + (r + 1.0) * np.sin(a), 0.7, yf - 1.2, yf - 0.79, config.seg(16))
             for a in np.linspace(0, 2 * np.pi, 12, endpoint=False)]
    # the door: a disc r - 0.2 thick 2.0, swung 90 degrees open toward -y about a hinge at x = cx + r + 1.4
    hx = cx + r + 1.4
    dt = 2.0
    dy = yf - 1.0 - (r - 0.2)
    leaf = cyl_x(dy, cz, r - 0.2, hx - dt, hx, seg)
    br = fdm_pick(0.55, 0.65)
    lbolts = [cyl_x(dy + (r - 0.2) * np.cos(a), cz + (r - 0.2) * np.sin(a), br, hx - dt + 0.4, hx - 0.4, config.seg(12))
              for a in np.linspace(0, 2 * np.pi, 10, endpoint=False)]
    lbolts = [rod((hx - dt / 2, dy + (r - 0.6) * np.cos(a), cz + (r - 0.6) * np.sin(a)),
                  (hx - dt / 2, dy + (r + 0.6) * np.cos(a), cz + (r + 0.6) * np.sin(a)), br, config.seg(12))
              for a in np.linspace(0, 2 * np.pi, 10, endpoint=False) if np.cos(a) > -0.6]
    hinge = box(hx - 0.2, hx + 1.4, yf - 1.6, yf + 0.01, cz - 4.0, cz + 4.0)
    knuckles = [cyl(hx + 0.6, yf - 1.6, cz + dz, 0.9, 2.0, config.seg(16)) for dz in (-3.5, 1.5)]
    arm = box(hx - 0.5, hx + 0.8, yf - 2.5, yf - 0.8, cz - 1.0, cz + 1.0)
    wr0, wr1 = 2.6, 2.6 - fdm_pick(0.7, 1.0)
    ww = fdm_pick(0.7, 1.0)
    wheel = cyl_x(dy, cz, wr0, hx - dt - ww, hx - dt + 0.01, seg) - cyl_x(dy, cz, wr1, hx - dt - 2, hx - dt + 0.5, seg)
    spokes = [box(hx - dt - ww, hx - dt + 0.01, -ww / 2, ww / 2, -wr0 + 0.2, wr0 - 0.2).rotate((a, 0, 0)).translate((0, dy, cz))
              for a in (0, 60, 120)]
    hub = cyl_x(dy, cz, 1.0, hx - dt - ww - 0.4, hx - dt + 0.01, config.seg(24))
    inside = []
    for k, (x, y) in enumerate(((-18.0, 15.0), (-15.5, 15.5), (-18.0, 18.5), (-15.5, 19.2), (-13.0, 19.5))):
        inside.append(cyl(x, y, BZS - 0.01, 1.1, 1.6 + 0.7 * (k % 3), config.seg(24)))
    for k in range(3):
        inside.append(box(-11.0, -7.0, 18.0 + k * 0.01, 20.0, BZS - 0.01 + k * 1.0, BZS + 1.0 + k * 1.0) if k < 2 else
                      box(-10.4, -7.6, 18.3, 19.7, BZS + 1.99, BZS + 2.9))
    inside.append(chest(-6.0, -1.0, yb - 3.6, yb, BZS, h=3.6))
    inside += [coin_sack(x, y, BZS, 1.1) for x, y in ((-10.5, 14.8), (-8.4, 15.1), (-9.6, 16.8))]
    inside.append(sack_rack(x1 - tw, yf + tw + 0.2, yb - 4.4, BZS))
    return U([wall, leaf, hinge, arm, wheel, hub] + bolts + lbolts + knuckles + spokes + inside)


def bank_base(rng):
    parts = [plate(25.4, 25.4, rng)]
    # podium under the portico, three front steps
    parts.append(box(-BX, BX, -23.0, BYW + 0.01, ZG - 0.4, BZS))
    for k in range(3):
        parts.append(box(-BX + 2.0, BX - 2.0, -23.0 - (3 - k) * 0.75, -22.99, ZG - 0.4, ZG + (k + 1) * 1.0))
    parts[-4] = D(parts[-4], flag_joints(-BX + 0.5, BX - 0.5, -22.5, BYW - 0.5, BZS, rng, size=4.2))
    # banking hall
    wo = lambda u, z0=BZS + 10.0: win("window", u, z0, 5.0, 13.0)
    ops = {"front": [win("door", 0.0, BZS, 9.0, 30.0, leaf="both"), wo(-14.5), wo(14.5)],
           "right": [wo(-8.0), wo(9.0)], "left": [wo(8.0), wo(-9.0)], "back": [wo(10.0)]}
    tex = lambda f, L, i: ashlar_face(L, BZS, BHW - 4.0, rng, parity=i % 2, quoins=True)
    hall = faced_shell(-BX, BX, BYW, BY1, ZG - 0.4, BHW, BZS, ops, tex)
    hall = D(hall, flag_joints(-BX + T, BX - T, BYW + T, BY1 - T, BZS, rng, size=3.2))
    # notches in the hall's front wall top for the roof's lip rails (they run the full roof depth)
    hall = D(hall, [box(s * (BX - T - 2.2) if s > 0 else -BX + T - 0.01, BX - T + 0.01 if s > 0 else -(BX - T - 2.2),
                        BYW - 1, BYW + T + 1, BHW - 3.4, BHW + 1) for s in (-1, 1)])
    parts.append(hall)
    yc = (BYW + BY1) / 2
    for f, fo in ops.items():
        for o in fo:
            if o["kind"] == "window":
                parts.append(face_xf(barred(o), f, -BX, BX, BYW, BY1))
    # entablature ring over the portico: front architrave/frieze beam and two side beams
    zb = BHW - 4.0
    ent = [box(-BX, BX, BY0, BY0 + T, zb, BHW)] + [box(s * BX - (T if s > 0 else 0), s * BX + (0 if s > 0 else T), BY0,
                                                        BYW + 0.01, zb, BHW) for s in (-1, 1)]
    fx = lambda m: face_xf(m, "front", -BX, BX, BY0, BYW)
    trig = fdm_pick(0.8, 1.0)
    tp = fdm_pick(0.5, 1.0)
    ent.append(fx(box(-BX, BX, -tp, 0.3, zb + 1.6, zb + 1.6 + fdm_pick(0.6, 1.0))))      # architrave fillet
    ent += [fx(box(u - trig / 2 - 0.5, u + trig / 2 + 0.5, -tp - 0.1, 0.3, zb + 2.3, BHW - 0.3)) for u in
            np.arange(-BX + 1.6, BX - 1.0, 3.6)]                                         # frieze triglyphs
    parts += ent
    for x in COL_X:
        parts.append(fluted_column(x, COL_Y, BZS - 0.01, zb + 0.01))
    for s in (-1, 1):                                                                    # antae at the hall front
        parts.append(box(s * BX - (3.0 if s > 0 else 0), s * BX + (0 if s > 0 else 3.0), BYW - 0.8, BYW + 0.01, BZS - 0.01, zb + 0.01))
    for f in ("right", "back", "left"):
        L = 2 * BX if f == "back" else BY1 - BYW
        parts.append(face_xf(cornice(-L / 2 - (1.0 if f == "back" else 0.0), L / 2 + (1.0 if f == "back" else 0.0),
                                     BHW, out=1.0, h=1.4), f, -BX, BX, BYW, BY1))
    for s in (-1, 1):
        parts.append(face_xf(cornice(-(BYW - BY0) / 2, (BYW - BY0) / 2, BHW, out=1.0, h=1.4), "right" if s > 0 else "left",
                             -BX, BX, BY0, BYW))
    # banking hall fittings: teller counter with a grille, a clerk's desk, scales
    cy0, cy1 = -2.4, 0.0
    parts.append(box(-BX + T - 0.01, 10.0, cy0, cy1, BZS - 0.01, BZS + 7.0))
    parts.append(box(-BX + T - 0.01, 10.4, cy0 - 0.4, cy1 + 0.4, BZS + 7.0, BZS + 8.0))
    gr = fdm_pick(0.4, 0.6)
    for x in np.arange(-19.0, 9.6, 2.2):
        if abs(x + 9.0) < 1.5 or abs(x - 1.0) < 1.5:
            continue                                                                     # teller windows
        parts.append(cyl(x, (cy0 + cy1) / 2, BZS + 7.99, gr, 7.02, config.seg(12)))
    parts.append(box(-BX + T - 0.01, 10.4, cy0 + 0.2, cy1 - 0.2, BZS + 15.0, BZS + 16.2))
    parts.append(box(9.0, 10.4, cy0 + 0.2, cy1 - 0.2, BZS + 7.99, BZS + 15.01))
    parts.append(table(15.0, 13.0, BZS, 8.0, 5.0, 7.0))
    parts.append(stool(15.0, 9.0, BZS))
    parts.append(box(12.0, 14.5, 12.0, 14.0, BZS + 6.99, BZS + 7.7))                       # ledger
    sc = [cyl(-5.0, -1.2, BZS + 7.99, 0.6, 3.6, config.seg(16)), box(-7.6, -2.4, -1.7, -0.7, BZS + 11.4, BZS + 12.2),
          cyl(-7.2, -1.2, BZS + 7.99, 1.2, 0.8, config.seg(24)), cyl(-2.8, -1.2, BZS + 7.99, 1.2, 0.8, config.seg(24))]
    parts += sc
    # raised panels on the counter's public face, teller stools, a strongbox, ledger cases, a bench
    parts += [box(x - 1.5, x + 1.5, cy0 - 0.4, cy0 + 0.01, BZS + 1.2, BZS + 6.0) for x in np.arange(-18.6, 9.0, 3.9)]
    parts += [stool(x, 2.6, BZS) for x in (-9.0, 1.0)]
    parts.append(chest(-20.0, -15.6, 5.0, 8.0, BZS, h=3.2))
    parts.append(ledger_case(3.0, 19.6, BY1 - T, BZS, 17.0, rng))
    parts.append(bench(8.0, 18.0, BYW + T + 0.9, BZS))
    parts.append(vault(rng))
    return U(parts)


def tympanum(zb, ztop, yf):
    """Pediment relief on the front gable face (world y = yf, proud toward -y): a coin roundel
    with a raised ring and a key, flanked by two laurel sprigs; a horizontal cornice on a cove."""
    seg = config.seg(64)
    zc = zb + 8.0
    rim = fdm_pick(0.8, 1.0)
    roundel = cyl_y(0.0, zc, 4.2, yf - 0.6, yf + 0.3, seg)
    ring = cyl_y(0.0, zc, 4.2, yf - 1.0, yf + 0.3, seg) - cyl_y(0.0, zc, 4.2 - rim, yf - 2, yf + 1, seg)
    kw = fdm_pick(0.8, 1.0)
    bow = cyl_y(-1.7, zc, 1.2, yf - 1.0, yf - 0.5, config.seg(32)) - cyl_y(-1.7, zc, 1.2 - kw, yf - 2, yf, config.seg(32))
    shaft = box(-0.6, 2.6, yf - 1.0, yf - 0.5, zc - kw / 2, zc + kw / 2)
    bits = [box(x, x + kw, yf - 1.0, yf - 0.5, zc - 1.6, zc) for x in (1.0, 2.0)]
    leaves = []
    for s in (-1, 1):
        for k in range(5):
            x = s * (6.0 + k * 2.4)
            z = zb + 4.0 + k * 0.4 * 0
            lf = Manifold.sphere(1.0, config.seg(16)).scale((1.3, 0.5, 0.7)).rotate((0, s * 30, 0)).translate((x, yf - 0.2, z + 1.0))
            lf2 = Manifold.sphere(1.0, config.seg(16)).scale((1.3, 0.5, 0.7)).rotate((0, -s * 30, 0)).translate((x, yf - 0.2, z - 0.6))
            leaves += [lf, lf2]
        leaves.append(box(min(s * 5.0, s * 17.0), max(s * 5.0, s * 17.0), yf - 0.6, yf + 0.3, zb + 4.0 - kw / 2, zb + 4.0 + kw / 2))
    leaves = [l ^ box(-BX + 2.0, BX - 2.0, yf - 2, yf + 1, zb + 0.5, ztop) for l in leaves]
    cor = U([box(-BX, BX, yf - 1.0, yf + 0.3, zb, zb + 1.4),
             prism([(yf + 0.3, zb - 1.0), (yf + 0.3, zb + 0.01), (yf - 1.0, zb + 0.01)], -BX, BX)])
    return U([roundel, ring, bow, shaft, cor] + bits + leaves)


def rear_gable(zb, zr, yb):
    """Rear gable dressing (outer face y = yb, proud toward +y): a horizontal cornice, raking
    cornices tucked under the slab overhang, and a blind oculus with four keystones."""
    out = fdm_pick(0.8, 1.0)
    parts = [box(-BX, BX, yb - 0.01, yb + out, zb, zb + 1.4)]
    hh = 1.6
    for s_ in (-1, 1):                     # slab underside over the gable face: z = zb + (BX - |x|)
        pts = [(s_ * BX, zb + 0.2), (0.0, zb + BX + 0.2), (0.0, zb + BX - hh), (s_ * (BX - hh), zb + 0.2)]
        parts.append(xz_prism(pts if s_ < 0 else pts[::-1], yb - 0.01, yb + out))
    zc = zb + 9.0
    seg = config.seg(48)
    ro, rim = 3.4, fdm_pick(0.9, 1.2)
    parts.append(cyl_y(0.0, zc, ro, yb - 0.01, yb + out, seg) - cyl_y(0.0, zc, ro - rim, yb - 1, yb + 2, seg))
    parts.append(cyl_y(0.0, zc, ro - rim + 0.01, yb - 0.01, yb + 0.3, seg))             # sunk disc face
    for a in (0, 90, 180, 270):
        k = box(-0.8, 0.8, yb - 0.01, yb + out + 0.3, ro - rim - 0.2, ro + 0.6).rotate((0, a, 0))
        parts.append(k.translate((0, 0, zc)))
    return parts


def bank_roof(rng):
    dep, wid = BY1 - BY0, 2 * BX
    r, info = gable_roof(dep, wid, BHW, rng, pitch=45.0, kind="slate", oe=1.2, og=1.0, gable="none")
    yc = (BY0 + BY1) / 2
    r = r.rotate((0, 0, 90)).translate((0, yc, 0))
    zr = info["ridge_under"]
    parts = [r, tympanum(BHW, zr, BY0)]
    # acroteria: a palmette block and ball at the front apex
    rt = info["ridge_top"]
    parts.append(box(-1.4, 1.4, BY0 - 1.0, BY0 + 2.0, rt - 1.5, rt + 2.6))
    parts.append(Manifold.sphere(1.6, config.seg(24)).translate((0, BY0 + 0.5, rt + 3.6)))
    parts += rear_gable(BHW, zr, BY1)
    parts.append(box(-1.4, 1.4, BY1 - 2.0, BY1 + 1.0, rt - 1.5, rt + 2.6))              # rear apex block and ball
    parts.append(Manifold.sphere(1.6, config.seg(24)).translate((0, BY1 - 0.5, rt + 3.6)))
    ze = BHW - 1.2 + T / np.cos(np.radians(45.0))                                       # slab top at the eave edge
    for s_ in (-1, 1):                                                                   # corner acroteria
        for y0, y1 in ((BY0 - 1.0, BY0 + 1.6), (BY1 - 1.6, BY1 + 1.0)):
            xa, xb = sorted((s_ * (BX - 1.6), s_ * (BX + 1.0)))
            parts.append(box(xa, xb, y0, y1, ze - 0.7, ze + 3.6))
            parts.append(Manifold.sphere(1.1, config.seg(24)).translate((s_ * (BX - 0.3), (y0 + y1) / 2, ze + 4.4)))
    return U(parts)


@make_room(("base", "roof"))
def counting_house(seed=217):
    """Counting House (#217), 2x2. See the module docstring."""
    rng = np.random.default_rng(seed)
    return {"base": bank_base(rng), "roof": bank_roof(rng)}


counting_house.open_view = (("roof",),)
counting_house.open_el = 60.0


# ================================================================== Courthouse (#219)
CX = 36.6
CY0, CYW, CY1 = -24.0, -12.0, 23.0      # portico entablature front, hall front, back
CHW = 40.0                              # hall walls and portico entablature top
CZS = ZG + 3.0                          # podium and courtroom floor
PX = 15.0                               # portico half width
TX, TY0 = 7.0, 9.0                      # clock tower half width and front face (back face = CY1)
TZ = 90.0                               # tower top
TYC = (TY0 + CY1) / 2


def scales_relief(zb, yf):
    """Pediment relief (front face y = yf, proud toward -y): the scales of justice - a post on a
    stepped foot, a beam with ball ends, chains as slim triangles and two pans - between two
    laurel sprigs."""
    kw = fdm_pick(0.8, 1.3)
    y0, y1 = yf - fdm_pick(1.0, 1.3), yf - fdm_pick(0.4, 1.0)
    zc = zb + 3.0
    parts = [box(-2.2, 2.2, y0, yf + 0.3, zc - 1.0, zc), box(-1.3, 1.3, y0, yf + 0.3, zc - 0.01, zc + 0.8),
             box(-kw / 2, kw / 2, y0, yf + 0.3, zc + 0.79, zc + 9.0),
             box(-6.0, 6.0, y0, yf + 0.3, zc + 7.6, zc + 7.6 + kw),
             cyl_y(0, zc + 9.4, 0.9, y0, yf + 0.3, config.seg(24))]
    for s_ in (-1, 1):
        x = s_ * 5.6
        parts.append(cyl_y(x, zc + 7.6 + kw / 2, 0.8, y0, yf + 0.3, config.seg(16)))
        parts.append(xz_prism([(x, zc + 7.7), (x - 2.0, zc + 3.2), (x - 2.0 + kw, zc + 3.2), (x, zc + 7.7 - 1.6),
                               (x + 2.0 - kw, zc + 3.2), (x + 2.0, zc + 3.2)], y1 - 0.2, yf + 0.3))
        parts.append(xz_prism([(x - 2.6, zc + 3.3), (x + 2.6, zc + 3.3), (x + 1.6, zc + 1.8), (x - 1.6, zc + 1.8)], y0, yf + 0.3))
        for k in range(3):
            xx = s_ * (9.5 + k * 1.9)
            z = zb + 2.6 + k * 0.9
            parts.append(Manifold.sphere(1.0, config.seg(16)).scale((1.2, fdm_pick(0.5, 0.9), 0.65)).rotate((0, s_ * 35, 0))
                         .translate((xx, yf - 0.2, z + 0.8)))
        parts.append(box(min(s_ * 9.0, s_ * 14.0), max(s_ * 9.0, s_ * 14.0), y1, yf + 0.3, zb + 2.0, zb + 2.0 + kw))
    cove_ = (prism([(yf + 0.3, zb - 1.0), (yf + 0.3, zb + 0.01), (yf - 1.0, zb + 0.01)], -PX, PX) if not config.FDM else
             box(-PX, PX, yf - 0.6, yf + 0.3, zb - 1.2, zb + 0.01))
    cor = U([box(-PX, PX, yf - 1.0, yf + 0.3, zb, zb + 1.4), cove_])
    return U(parts + [cor])


def dock(x, y, z, w=8.0, d=6.0, h=6.0):
    """Prisoner's dock: a panelled box open at the back, rail posts with ball finials."""
    t = fdm_pick(1.0, 1.2)
    wall = box(x - w / 2, x + w / 2, y - d / 2, y + d / 2, z - 0.4, z + h) - \
        box(x - w / 2 + t, x + w / 2 - t, y - d / 2 + t, y + d / 2 + 1, z - 1, z + h + 1)
    panels = [box(xx - 1.2, xx + 1.2, y - d / 2 - 0.3, y - d / 2 + 0.01, z + 1.2, z + h - 1.4)
              for xx in np.linspace(x - w / 2 + 1.8, x + w / 2 - 1.8, 3)]
    rail = box(x - w / 2 - 0.3, x + w / 2 + 0.3, y - d / 2 - 0.3, y - d / 2 + t + 0.3, z + h, z + h + 0.8)
    pr = fdm_pick(0.5, 0.6)
    posts = []
    for xx in (x - w / 2 + t / 2, x + w / 2 - t / 2):
        for yy in (y - d / 2 + t / 2, y + d / 2 - t / 2):
            posts.append(cyl(xx, yy, z + h - 0.01, pr, 3.0, config.seg(16)))
            posts.append(Manifold.sphere(0.8, config.seg(16)).translate((xx, yy, z + h + 3.2)))
    return U([wall, rail] + panels + posts)


def bar_rail(x0, x1, y, z, h=5.0, pitch=2.2, gap=(-4.0, 4.0)):
    """Courtroom bar: posts and a top rail across the room, with an opening between gap[0] and gap[1]."""
    pr = fdm_pick(0.45, 0.6)
    parts = []
    for a, b in ((x0, gap[0]), (gap[1], x1)):
        parts.append(box(a, b, y - 0.7, y + 0.7, z + h - 0.01, z + h + 0.9))
        parts.append(box(a, b, y - 0.6, y + 0.6, z - 0.4, z + 0.6))
        for xx in np.arange(a + 0.8, b - 0.5, pitch):
            parts.append(cyl(xx, y, z + 0.59, pr, h - 0.58, config.seg(12)))
        for xx in (a + 0.7, b - 0.7) if a != x0 and b != x1 else ((b - 0.7,) if a == x0 else (a + 0.7,)):
            parts.append(box(xx - 0.7, xx + 0.7, y - 0.7, y + 0.7, z - 0.4, z + h + 1.6))
    return U(parts)


JUDGE_DOOR = win("door", 0.0, CZS, 5.0, 14.0, leaf="left")    # tower back face (face-local u = 0)


def court_arms(u, ztop):
    """Face-local royal arms over the judge's niche, the shield's top edge at ztop: a rimmed heater
    shield with a sword palewise, a crown above."""
    w, h = 7.0, 8.0
    rim = fdm_pick(0.8, 1.0)
    poly = [(u + x, ztop + z) for x, z in shield_poly(w, h)]
    inner = [(u + x * (1 - 2 * rim / w), ztop - rim + z * (1 - 1.8 * rim / h)) for x, z in shield_poly(w, h)]
    sh = xz_prism(poly, -1.0, 0.3) - xz_prism(inner, -2.0, -0.5)
    bw = fdm_pick(0.8, 1.0)
    sword = U([box(u - bw / 2, u + bw / 2, -0.95, -0.4, ztop - h + 1.6, ztop - 2.2),     # blade
               xz_prism([(u - bw / 2, ztop - h + 1.61), (u + bw / 2, ztop - h + 1.61), (u, ztop - h + 0.9)], -0.95, -0.4),
               box(u - 1.8, u + 1.8, -0.95, -0.4, ztop - 2.2, ztop - 2.2 + bw),           # cross guard
               box(u - bw / 2, u + bw / 2, -0.95, -0.4, ztop - 2.21, ztop - rim + 0.01)])  # grip
    sword = sword ^ xz_prism(inner, -2.0, 0.0)
    cb = fdm_pick(0.9, 1.1)
    crown = [box(u - 2.6, u + 2.6, -0.9, 0.3, ztop + 0.4, ztop + 0.4 + cb), box(u - 2.0, u + 2.0, -0.6, 0.3, ztop - 0.01, ztop + 0.41)]
    for du in (-2.0, 0.0, 2.0):
        crown.append(xz_prism([(u + du - 0.8, ztop + 0.39 + cb), (u + du + 0.8, ztop + 0.39 + cb), (u + du, ztop + 2.4 + cb)], -0.9, 0.3))
        if not config.FDM:
            crown.append(Manifold.sphere(0.5, config.seg(12)).translate((u + du, -0.3, ztop + 2.4 + cb)))
    return U([sh, sword] + crown)


def lamp_post(x, y, z, h=16.0):
    """Street lamp: square foot, round post, a lantern box with a pyramid cap and a ball."""
    r = fdm_pick(0.7, 0.9)
    foot = box(x - 0.9, x + 0.9, y - 0.9, y + 0.9, z - 0.01, z + 1.4)
    post = cyl(x, y, z + 1.39, r, h - 1.38, config.seg(16))
    collar = cyl(x, y, z + h - 0.6, 1.0, 0.61, config.seg(16))
    lan = box(x - 1.2, x + 1.2, y - 1.2, y + 1.2, z + h, z + h + 2.8)
    if not config.FDM:                                                                    # glazing panes
        lan = D(lan, [box(x - 0.7, x + 0.7, y - 2, y + 2, z + h + 0.5, z + h + 2.3),
                      box(x - 2, x + 2, y - 0.7, y + 0.7, z + h + 0.5, z + h + 2.3)])
        lan = U([lan, box(x - 0.8, x + 0.8, y - 0.8, y + 0.8, z + h + 0.3, z + h + 2.5)])  # the lamp inside
    cap = Manifold.batch_hull([box(x - 1.6, x + 1.6, y - 1.6, y + 1.6, z + h + 2.79, z + h + fdm_pick(3.2, 3.7)),
                               box(x - 0.3, x + 0.3, y - 0.3, y + 0.3, z + h + 4.4, z + h + 4.41)])
    ball = Manifold.sphere(0.6, config.seg(12)).translate((x, y, z + h + 4.8))
    return U([foot, post, collar, lan, cap, ball])


def court_base(rng):
    parts = [plate(38.1, 25.4, rng)]
    pod = box(-PX, PX, -23.0, CYW + 0.01, ZG - 0.4, CZS)
    parts.append(D(pod, flag_joints(-PX + 0.5, PX - 0.5, -22.5, CYW - 0.5, CZS, rng, size=4.2)))
    for k in range(3):
        parts.append(box(-PX + 2.0, PX - 2.0, -23.0 - (3 - k) * 0.75, -22.99, ZG - 0.4, ZG + (k + 1) * 1.0))
    yc = (CYW + CY1) / 2
    wa = lambda u: win("arch", u, CZS + 10.0, 5.0, 17.0)
    ops = {"front": [win("arch_door", 0.0, CZS, 9.0, 30.0, leaf="both"), wa(-25.0), wa(-31.5), wa(25.0), wa(31.5)],
           "right": [wa(-5.0 - yc), wa(15.0 - yc)], "left": [wa(yc + 5.0), wa(yc - 15.0)],
           "back": [wa(u) for u in (-29.0, -18.0, 18.0, 29.0)] + [JUDGE_DOOR]}
    tex = lambda f, L, i: ashlar_face(L, CZS, CHW - 2.0, rng, parity=i % 2, quoins=True)
    hall = faced_shell(-CX, CX, CYW, CY1, ZG - 0.4, CHW, CZS, ops, tex)
    hall = D(hall, flag_joints(-CX + T, CX - T, CYW + T, CY1 - T, CZS, rng, size=4.0))
    parts.append(hall)
    for f in FACES:
        L = 2 * CX if f in ("front", "back") else CY1 - CYW
        cn = cornice(-L / 2 - 1.0, L / 2 + 1.0, CHW, out=1.0, h=1.4)
        if f == "front":
            cn = D(cn, [box(-PX - 0.01, PX + 0.01, -3, 1, 0, 200)])
        if f == "back":
            cn = D(cn, [box(-TX - 0.01, TX + 0.01, -3, 1, 0, 200)])
        parts.append(face_xf(cn, f, -CX, CX, CYW, CY1))
    # portico: columns and entablature ring
    zb = CHW - 4.0
    parts += [box(-PX, PX, CY0, CY0 + T, zb, CHW)] + [box(s * PX - (T if s > 0 else 0), s * PX + (0 if s > 0 else T), CY0,
                                                          CYW + 0.01, zb, CHW) for s in (-1, 1)]
    fx = lambda m: face_xf(m, "front", -PX, PX, CY0, CYW)
    tp = fdm_pick(0.5, 1.0)
    parts.append(fx(box(-PX, PX, -tp, 0.3, zb + 1.6, zb + 1.6 + fdm_pick(0.6, 1.0))))
    trig = fdm_pick(0.8, 1.0)
    parts += [fx(box(u - trig / 2 - 0.5, u + trig / 2 + 0.5, -tp - 0.1, 0.3, zb + 2.3, CHW - 0.3))
              for u in (-13.0, -9.4, -5.8, 5.8, 9.4, 13.0)]                                # frieze triglyphs
    tab = fx(box(-4.4, 4.4, -tp - 0.3, 0.3, zb + 2.1, CHW - 0.2))                          # central tablet
    if not config.FDM:                                                                    # incised strokes
        tab = D(tab, [fx(box(u - 0.2, u + 0.2, -tp - 0.6, -tp + 0.05, zb + 2.6, CHW - 0.7))
                      for u in np.arange(-3.4, 3.5, 0.85)])
    parts.append(tab)
    for s_ in (-1, 1):
        parts.append(lamp_post(s_ * 17.0, -23.6, ZG))
    for u in (-10.8, -3.6, 3.6, 10.8):
        parts.append(fluted_column(u, -21.0, CZS - 0.01, zb + 0.01))
    for s in (-1, 1):
        parts.append(face_xf(cornice(-(CYW - CY0) / 2, (CYW - CY0) / 2 + 1.0, CHW, out=1.0, h=1.4),
                             "right" if s > 0 else "left", -PX, PX, CY0, CYW))
    # clock tower: hollow shaft open at the top, judge's niche on the courtroom side
    tops = {"front": [win("arch_door", 0.0, CZS, 10.0, 22.0), win("arch", 0.0, 62.0, 3.4, 8.0)],
            "back": [win("arch", 0.0, 62.0, 3.4, 8.0)],
            "right": [win("arch", 0.0, 62.0, 3.4, 8.0)], "left": [win("arch", 0.0, 62.0, 3.4, 8.0)]}
    ttex = lambda f, L, i: ashlar_face(L, CHW + 1.0, TZ - 2.0, rng, parity=i % 2, quoins=True)
    tower = faced_shell(-TX, TX, TY0, CY1, ZG - 0.4, TZ, CZS, tops, ttex)
    tower = D(tower, [face_xf(opening_cut(JUDGE_DOOR), "back", -TX, TX, TY0, CY1)])          # judge's door
    parts.append(tower)
    for k in range(3):                                                                    # its steps
        parts.append(box(-3.6, 3.6, CY1 - 0.01, CY1 + (3 - k) * 0.75, ZG - 0.4, ZG + (k + 1) * 1.0))
    parts.append(face_xf(court_arms(0.0, CZS + 33.5), "front", -TX, TX, TY0, CY1))      # over the niche
    for x in (-11.5, 11.5):
        parts.append(banner(x, CY1 - T, CZS + 28.0, w=5.0, h=11.0))
    for f in FACES:
        xf = lambda m, f=f: face_xf(m, f, -TX, TX, TY0, CY1)
        parts.append(xf(cornice(-TX - 0.8, TX + 0.8, 71.0, out=0.8, h=fdm_pick(1.2, 1.6))))  # string course
        parts.append(xf(clock_face(0.0, 79.0, r=4.4)))
        parts.append(xf(cornice(-TX - 1.2, TX + 1.2, TZ, out=1.2, h=1.4)))               # top cornice
        if not config.FDM:
            parts.append(xf(dentils(-TX, TX, TZ - 1.4 - 1.2)))
    # courtroom
    z = CZS
    parts.append(box(-9.0, 9.0, 4.0, 15.0, z - 0.4, z + 2.0))                             # judge's dais
    parts.append(box(-7.0, 7.0, 4.0, 5.4, z + 1.99, z + 8.5))                             # bench front
    parts.append(box(-7.4, 7.4, 3.6, 6.2, z + 8.5, z + 9.4))                              # bench top
    parts.append(high_chair(0.0, 0.0, 0.0, facing=+1).rotate((0, 0, -90)).translate((0.0, 9.0, z + 2.0)))
    zt = z + 9.4                                                                          # bench top
    gh = fdm_pick(0.6, 0.8)
    if not config.FDM:                                                                    # gavel on its block
        parts += [cyl(3.6, 4.6, zt - 0.01, 1.0, 0.5, config.seg(24)), cyl_x(4.6, zt + 0.5 + gh, gh, 2.6, 4.6, config.seg(16)),
                  box(3.6 - gh / 2, 3.6 + gh / 2, 4.6 - 2.6, 4.6, zt + 0.49, zt + 0.5 + gh)]
    parts += [box(-5.6, -3.0, 4.0, 5.8, zt - 0.01, zt + 1.2), box(-5.3, -3.3, 4.2, 5.6, zt + 1.19, zt + 2.0),
              cyl(-1.6, 5.2, zt - 0.01, 0.9, 0.5, config.seg(24)), cyl(-1.6, 5.2, zt + 0.49, 0.5, 2.0, config.seg(16))]
    parts.append(table(0.0, 0.5, z, 9.0, 3.4, 6.0))                                       # clerk's table
    parts += [box(-3.6, -0.8, -0.6, 1.4, z + 5.99, z + 6.5), box(2.0, 3.8, -0.5, 1.5, z + 5.99, z + 6.6),
              cyl(0.6, 1.4, z + 5.99, 0.7, 1.0, config.seg(16))]                          # ledger, papers, inkwell
    parts.append(dock(-20.0, 3.0, z))
    parts.append(box(11.0, 16.0, 2.0, 7.0, z - 0.4, z + 1.5))                             # witness stand
    parts.append(dock(13.5, 4.5, z + 1.5, w=5.0, d=5.0, h=4.5))
    parts.append(box(22.0, 34.2, 0.0, 17.0, z - 0.4, z + 1.5))                            # jury box: stepped
    parts.append(box(29.0, 34.2, 0.0, 17.0, z + 1.49, z + 3.0))
    for xx, zz in ((25.5, z + 1.5), (31.5, z + 3.0)):
        parts.append(U([box(xx - 1.2, xx + 1.2, 1.0, 16.0, zz + 2.7, zz + 3.6 + fdm_pick(0.0, 0.4)),
                        box(xx - 1.0, xx + 1.0, 1.8, 15.2, zz - 0.01, zz + 2.71),
                        box(xx + 1.2 - 0.01, xx + fdm_pick(2.0, 2.4), 1.0, 16.0, zz + 2.7, zz + 7.0)]))
    parts.append(box(21.4, 22.6, 0.0, 17.0, z + 1.49, z + 6.0))                           # jury box front
    parts.append(bar_rail(-CX + T - 0.01, CX - T + 0.01, -4.0, z))
    bt = fdm_pick(0.8, 1.2)
    for x0, x1 in ((-30.0, -8.0), (8.0, 30.0)):
        parts.append(bench(x0, x1, -7.0, z))
        parts.append(box(x0, x1, -8.2, -8.2 + bt, z + 3.59, z + 7.0))                    # backrest
    return U(parts)


def court_roof(rng):
    d = CY1 - CYW
    yc = (CYW + CY1) / 2
    gw = [win("round", 0.0, CHW + 6.0, 5.0, 5.0)]
    r, info = gable_roof(2 * CX, d, CHW, rng, pitch=45.0, kind="slate", oe=1.2, og=0.6, gable="stone", gable_ops=gw)
    r = r.translate((0, yc, 0))
    # portico roof: a gable roof with its ridge along y, pediment to the front, buried in the main roof
    pdep = yc - CY0
    pr, pinfo = gable_roof(pdep, 2 * PX, CHW, rng, pitch=45.0, kind="slate", oe=0.8, og=0.8, gable="none")
    pr = pr.rotate((0, 0, 90)).translate((0, (CY0 + yc) / 2, 0))
    keep = U([box(-50, 50, -50, CYW - 0.3, CHW - 5.0, 300), box(-50, 50, CYW - 0.31, CYW + 0.01, CHW - 0.01, 300),
              prism([(CYW, CHW), (yc, CHW + d / 2), (yc + 1, CHW + d / 2), (yc + 1, 300), (CYW, 300)], -50, 50)])
    pr = pr ^ keep
    parts = [r, pr, scales_relief(CHW, CY0)]
    rt = pinfo["ridge_top"]
    parts.append(box(-1.4, 1.4, CY0 - 1.0, CY0 + 2.0, rt - 1.5, rt + 2.6))
    parts.append(Manifold.sphere(1.6, config.seg(24)).translate((0, CY0 + 0.5, rt + 3.6)))
    # a curb under the slab along the tower cut, so the cut does not leave a 45-degree knife edge
    yt = TY0 - 0.3
    zu = CHW + (CY1 - yt)                                 # slab underside at the cut
    parts.append(prism([(yt + 0.01, zu - 3.0), (yt + 0.01, zu + 2.0), (yt - 3.0, zu + 2.0), (yt - 3.0, zu)],
                       -TX - 1.5, TX + 1.5))
    roof = U(parts)
    return D(roof, [box(-TX - 0.3, TX + 0.3, yt, 60, CHW - 10, 300)])


def court_spire(rng):
    """Removable belfry and spire on the clock tower, with a plug into the tower's open top."""
    hi = TX - T - CLEAR
    plug = box(-hi, hi, TYC - hi, TYC + hi, TZ - 3.0, TZ + 0.01)
    bs = belfry_spire(TZ, h2=6.0, aw=4.4, ah=9.0, bh=12.0, H=18.0).translate((0, TYC, 0))
    return U([bs, plug])


@make_room(("roof", "base"), reach=2.0)
def courthouse(seed=219):
    """Courthouse (#219), 3x2. See the module docstring."""
    rng = np.random.default_rng(seed)
    base = U([p for p in court_base(rng).decompose() if p.volume() > 5.0])   # drops texture crumbs by the tower windows
    return {"base": base, "roof": court_roof(rng), "spire": court_spire(rng)}


courthouse.open_view = (("roof",), ("roof", "spire"))
courthouse.open_el = 60.0


# ================================================================== Royal Library (#218)
LX = 36.6
LY0, LY1 = -23.0, 23.0
LHW = 44.0                       # wall top
DR = 13.0                        # drum outer radius
DT = 2.4                         # drum wall


def bookcase(x0, x1, y_back, z, h, side=+1, depth=2.6, shelves=4, rng=None):
    """Bookcase against a wall at y = y_back (side=+1: wall behind at +y, case toward -y; -1 the
    reverse): carcass, shelves, rows of books of varied height, a cornice board."""
    s_ = side
    ya, yb = sorted((y_back + 0.01 * s_, y_back - depth * s_))
    case = box(x0, x1, ya, yb, z - 0.4, z + h)
    pitch = (h - 1.2) / shelves
    ft = fdm_pick(0.6, 1.0)
    yo = ya if s_ > 0 else yb                      # open (front) face
    cuts, books = [], []
    for k in range(shelves):
        zb = z + 0.6 + k * pitch
        zt = zb + pitch - ft
        cuts.append(box(x0 + ft, x1 - ft, *sorted((yo - 0.5 * s_, yo + (depth - 0.6) * s_)), zb, zt))
        x = x0 + ft
        while x < x1 - ft - 0.6:
            w = rng.uniform(0.8, 1.15) if not config.FDM else rng.uniform(1.0, 1.4)   # resin: >= 0.65 mm after the gap
            hh = (zt - zb) * rng.uniform(0.6, 0.92)
            if config.FDM:
                hh = zt - zb + 0.01                    # FDM: books run up to the shelf above (no free top edges)
            yy0, yy1 = sorted((yo + 0.25 * s_, yo + (depth - 0.4) * s_))
            if rng.uniform() < 0.9:
                books.append(box(x, min(x + w - 0.15, x1 - ft), yy0, yy1, zb - 0.01, zb + hh))
            x += w
    cor = box(x0 - 0.4, x1 + 0.4, *sorted((y_back, yo - 0.5 * s_)), z + h - 0.01, z + h + fdm_pick(0.8, 1.3))
    return U([D(case, cuts), cor] + books)


def reading_table(x, y, z, w=9.0, d=4.0, rng=None):
    parts = [table(x, y, z, w, d, 6.5)]
    parts.append(box(x - 3.0, x - 0.8, y - 1.0, y + 0.6, z + 6.49, z + 7.0))              # open book
    parts.append(box(x + 1.2, x + 3.2, y - 0.8, y + 1.0, z + 6.49, z + 7.6))              # stacked books
    parts.append(cyl(x + 0.6, y + 1.2, z + 6.49, 0.6, 2.4, config.seg(16)))               # candle stick
    parts += [stool(x - 2.5, y - d / 2 - 1.8, z), stool(x + 2.5, y - d / 2 - 1.8, z)]
    return U(parts)


def scroll_rack(x0, x1, y_back, z, h, depth=2.6):
    """Scroll rack against the wall y = y_back (rack toward -y): a carcass of square pigeonholes,
    each holding three scroll ends (two side by side, one on top)."""
    ft = fdm_pick(0.6, 1.0)
    r = fdm_pick(0.5, 0.75)
    ya = y_back - depth
    case = box(x0, x1, ya, y_back + 0.01, z - 0.4, z + h)
    nw = fdm_pick(2.4, 3.4)
    cols = int((x1 - x0 - ft) // (nw + ft))
    pw = (x1 - x0 - ft) / cols
    rows = int((h - ft) // (nw + ft))
    ph = (h - ft) / rows
    cuts, rolls = [], []
    for i in range(rows):
        for j in range(cols):
            xa, xb = x0 + ft + j * pw, x0 + (j + 1) * pw
            za, zb = z + ft + i * ph, z + (i + 1) * ph
            cuts.append(box(xa, xb, ya - 1, y_back - 0.6, za, zb))
            cx = (xa + xb) / 2
            for dx, dz in ((-r - 0.05, r - 0.05), (r + 0.05, r - 0.05), (0.0, 2.6 * r)):
                rolls.append(cyl_y(cx + dx, za + dz, r, ya + 0.2, y_back - 0.5, config.seg(12)))
    return U([D(case, cuts)] + rolls)


def plan_chest(x0, x1, y_back, z, h=9.0, depth=3.2):
    """Plan chest against the wall y = y_back (chest toward -y): shallow map drawers marked by
    grooves, a moulded top slab, two rolled maps lying on it."""
    g = fdm_pick(0.35, 0.5)
    ya = y_back - depth
    body = box(x0, x1, ya, y_back + 0.01, z - 0.4, z + h)
    cuts = [box(x0 + 0.6, x1 - 0.6, ya - 1, ya + g, zz - g / 2, zz + g / 2) for zz in np.arange(z + 1.6, z + h - 0.6, 1.6)]
    cuts.append(box((x0 + x1) / 2 - g / 2, (x0 + x1) / 2 + g / 2, ya - 1, ya + g, z + 0.8, z + h - 0.6))   # two drawer stacks
    top = box(x0 - 0.4, x1 + 0.4, ya - 0.4, y_back + 0.01, z + h - 0.01, z + h + 1.0)
    r = fdm_pick(0.7, 0.8)
    maps = [cyl_x(ya + 1.2 + k * 1.5, z + h + 1.0 + r - 0.1, r, x0 + 1.5 + k * 2.0, x0 + 9.0 + k * 2.0, config.seg(16))
            for k in range(2)]
    return U([D(body, cuts), top] + maps)


def library_ladder(x, y_rest, z, ztop, w=2.0, foot=4.4):
    """Library ladder leaning on a bookcase front (y = y_rest): two rails from the floor, foot
    out toward -y, tops let into the case, round rungs every 2.4 mm."""
    rr = fdm_pick(0.45, 0.65)
    rg = fdm_pick(0.35, 0.55)
    y0, y1 = y_rest - foot, y_rest + 0.3
    rails = [rod((x + s_ * w / 2, y0, z - 0.3), (x + s_ * w / 2, y1, ztop), rr, config.seg(12)) for s_ in (-1, 1)]
    rungs = []
    for zz in np.arange(z + 2.0, ztop - 1.0, 2.4):
        yy = y0 + (y1 - y0) * (zz - z + 0.3) / (ztop - z + 0.3)
        rungs.append(cyl_x(yy, zz, rg, x - w / 2, x + w / 2, config.seg(12)))
    return U(rails + rungs)


def globe(x, y, z):
    """Terrestrial globe on a turned stand: foot, post, cradle, a sphere (r 2.2) and, in resin,
    a meridian ring."""
    pr = fdm_pick(0.6, 0.8)
    parts = [cyl(x, y, z - 0.01, 1.8, 0.6, config.seg(24)), cyl(x, y, z + 0.59, pr, 4.22, config.seg(16)),
             cyl(x, y, z + 4.8, 1.4, 0.6, config.seg(24)),
             Manifold.sphere(2.2, config.seg(32)).translate((x, y, z + 7.4))]
    if not config.FDM:
        parts.append(cyl_y(x, z + 7.4, 3.0, y - 0.3, y + 0.3, config.seg(48)) - cyl_y(x, z + 7.4, 2.4, y - 1, y + 1, config.seg(48)))
    return U(parts)


def lectern(x, y, z):
    """Reading lectern facing -y: foot, square post, a sloping desk with a lip and an open book."""
    pw = fdm_pick(1.0, 1.2)
    lt = fdm_pick(0.6, 1.0)
    parts = [box(x - 1.6, x + 1.6, y - 1.0, y + 1.0, z - 0.4, z + 0.6), box(x - pw / 2, x + pw / 2, y - pw / 2, y + pw / 2, z + 0.59, z + 7.1)]
    desk = prism([(y - 1.4, z + 7.0), (y + 1.4, z + 7.0), (y + 1.4, z + 8.6 + lt), (y - 1.4, z + 7.0 + lt)], x - 1.8, x + 1.8)
    lip = box(x - 1.8, x + 1.8, y - 1.6, y - 1.0, z + 6.6, z + 7.4 + lt)
    book = prism([(y - 1.0, z + 7.0 + lt - 0.2), (y + 1.1, z + 8.5 + lt - 0.2), (y + 1.1, z + 8.5 + lt + 0.4),
                  (y - 1.0, z + 7.0 + lt + 0.4)], x - 1.5, x + 1.5)
    return U([desk, lip, book] + parts)


def bracket_lantern(u, zl):
    """Face-local wall lantern on a pilaster (face at y = -0.7): an iron arm on a 45-degree brace
    and a lantern with a pyramid cap, let 0.2 mm into the pilaster; proud 2.3 mm at most."""
    at = fdm_pick(0.9, 1.1)
    arm = box(u - 0.5, u + 0.5, -2.0, -0.5, zl + 3.2, zl + 3.2 + at)
    brace = prism([(-0.5, zl + 1.6), (-0.5, zl + 3.21), (-2.0, zl + 3.21)], u - 0.4, u + 0.4)
    lan = box(u - 0.9, u + 0.9, -2.3, -0.5, zl, zl + 2.4)
    if not config.FDM:
        lan = D(lan, [box(u - 0.5, u + 0.5, -2.6, -2.0, zl + 0.4, zl + 2.0)])
    cap = Manifold.batch_hull([box(u - 1.1, u + 1.1, -2.3, -0.5, zl + 2.39, zl + fdm_pick(3.0, 3.3)),
                               box(u - 0.2, u + 0.2, -1.5, -1.1, zl + 3.6, zl + 3.61)])
    return U([arm, brace, lan, cap])


def library_base(rng):
    parts = [plate(38.1, 25.4, rng)]
    wa = lambda u: win("arch", u, ZG + 8.0, WIN_W, 26.0)
    ops = {"front": [win("arch_door", 0.0, ZG, 10.0, 31.0, leaf="both"), wa(-13.5), wa(-24.0), wa(13.5), wa(24.0)],
           "back": [wa(u) for u in (-24.0, -12.0, 0.0, 12.0, 24.0)],
           "right": [wa(u) for u in (-11.0, 11.0)], "left": [wa(u) for u in (-11.0, 11.0)]}
    tex = lambda f, L, i: ashlar_face(L, ZG, LHW - 3.0, rng, parity=i % 2, quoins=True)
    hall = faced_shell(-LX, LX, LY0, LY1, ZG - 0.4, LHW, ZG, ops, tex, style="civic")
    parts.append(D(hall, flag_joints(-LX + T, LX - T, LY0 + T, LY1 - T, ZG, rng, size=4.0)))
    for f in FACES:
        L = 2 * LX if f in ("front", "back") else LY1 - LY0
        xf = lambda m, f=f: face_xf(m, f, -LX, LX, LY0, LY1)
        parts.append(xf(cornice(-L / 2 - 1.2, L / 2 + 1.2, LHW, out=1.2, h=1.5)))
        if not config.FDM:                                                               # as the courthouse tower
            parts.append(xf(dentils(-L / 2, L / 2, LHW - 1.5 - 1.2)))
        parts.append(xf(cornice(-L / 2 - 0.8, L / 2 + 0.8, ZG + 6.0, out=0.8, h=1.2)))       # plinth band
        for o in ops[f]:
            parts.append(xf(archivolt(o["u"], o["z0"] + o["h"] - o["w"] / 2, o["w"], ring=1.1)))
    # entrance: two pilasters and a tablet over the door
    fx = lambda m: face_xf(m, "front", -LX, LX, LY0, LY1)
    for u in (-7.6, 7.6):
        parts.append(fx(box(u - 1.3, u + 1.3, -0.7, 0.3, ZG + 6.0, LHW - 4.0)))
    parts.append(fx(box(-5.5, 5.5, -0.8, 0.3, ZG + 34.0, ZG + 38.0) - box(-4.7, 4.7, -2, -0.4, ZG + 34.8, ZG + 37.2)))
    parts.append(fx(U([box(u - 0.4, u + 0.4, -0.7, -0.2, ZG + 35.4, ZG + 36.6) for u in np.arange(-3.6, 4.0, 1.2)])))
    # bookcases along the walls between the windows
    yi0, yi1 = LY0 + T, LY1 - T
    xi = LX - T
    z = ZG
    for x0, x1 in ((-xi, -27.5), (-20.5, -17.0), (-7.0, -5.0), (5.0, 7.0), (17.0, 20.5), (27.5, xi)):
        if x1 - x0 > 3.0:
            parts.append(bookcase(x0, x1, yi1, z, 20.0, side=+1, rng=rng))
    for x0, x1 in ((-xi, -27.5), (-20.5, -17.5), (17.5, 20.5), (27.5, xi)):
        parts.append(bookcase(x0, x1, yi0, z, 20.0, side=-1, rng=rng))
    # freestanding cases, back to back, in two bays
    for xc in (-24.0, 24.0):
        for s_ in (-1, 1):
            parts.append(bookcase(xc - 4.5, xc + 4.5, 3.0 * 0 + 0.0, z, 16.0, side=s_, rng=rng, depth=2.4))
    # reading tables and the round reading desk under the dome
    for x, y in ((-12.0, -12.0), (12.0, -12.0), (-12.0, 12.0), (12.0, 12.0)):
        parts.append(reading_table(x, y, z, rng=rng))
    # side walls between the windows: a plan chest of map drawers on the left, a scroll rack on the right
    parts.append(plan_chest(-7.4, 7.4, xi, z).rotate((0, 0, 90)))
    parts.append(scroll_rack(-7.4, 7.4, xi, z, 20.0).rotate((0, 0, -90)))
    parts.append(library_ladder(30.6, yi1 - 2.6, z, 19.4))                                # on the back corner case
    parts.append(globe(-30.0, -11.0, z))
    parts.append(lectern(0.0, 17.0, z))
    for u in (-7.6, 7.6):
        parts.append(fx(bracket_lantern(u, ZG + 22.0)))
    ring = cyl(0, 0, z - 0.4, 6.0, 7.4, config.seg(64)) - cyl(0, 0, z - 1, 3.6, 10, config.seg(64))
    top = cyl(0, 0, z + 6.9, 6.6, 0.9, config.seg(64)) - cyl(0, 0, z + 6, 3.0, 3, config.seg(64))
    parts += [ring, top, cyl(0, 0, z - 0.4, 1.8, 9.0, config.seg(24)),
              box(-5.0, -3.0, -1.0, 1.0, z + 7.79, z + 8.6), box(3.4, 5.2, -0.8, 1.2, z + 7.79, z + 9.2)]
    parts.append(cyl(0, 0, z + 8.59, 0.8, 2.0, config.seg(16)))
    return U(parts)


def library_roof(rng):
    d = LY1 - LY0
    gw = [win("round", 0.0, LHW + 6.0, 5.0, 5.0)]
    r, info = gable_roof(2 * LX, d, LHW, rng, pitch=45.0, kind="slate", oe=1.2, og=0.6, gable="stone", gable_ops=gw)
    hw = d / 2
    above = prism([(-hw - 3, LHW - 3), (0.0, LHW + hw), (hw + 3, LHW - 3), (hw + 3, LHW + 200), (-hw - 3, LHW + 200)],
                  -DR - 2, DR + 2)
    zt = info["ridge_top"] + 7.0                       # drum top
    seg = config.seg(96)
    drum = cyl(0, 0, LHW, DR, zt - LHW, seg) ^ above
    # drum windows: eight arched openings with sills, pilasters between, a cornice ring on a cove
    zw = info["ridge_top"] - 1.0
    aw, ah = 3.4, 6.5
    cuts, adds = [], []
    for k in range(8):
        a = 22.5 + 45.0 * k
        c = opening_cut(win("arch", 0.0, zw, aw, ah), t=DT).translate((0, -DR, 0)).rotate((0, 0, a))
        cuts.append(c)
        adds.append(box(-aw / 2 - 0.5, aw / 2 + 0.5, -DR - 0.8, -DR + 0.6, zw - 0.8, zw).rotate((0, 0, a)))
        adds.append(box(-1.0, 1.0, -DR - 0.7, -DR + 0.6, zw - 3.0, zt - 1.6).rotate((0, 0, a + 22.5)))
    band = Manifold.revolve(CrossSection([_ccw([(DR - 0.5, zt - 2.6), (DR, zt - 2.6), (DR + 1.0, zt - 1.6),
                                                (DR + 1.0, zt), (DR - 0.5, zt)])]), seg)
    drum = D(U([drum] + adds + [band]), cuts + [cyl(0, 0, LHW - 10, DR - DT, 300, seg)])
    roof = D(r, [cyl(0, 0, LHW - 10, DR - DT, 300, seg)])
    return U([roof, drum]), zt


def library_dome(zt):
    """Removable dome on the drum, from the dome kit (#137): plug into the drum bore, 45-degree
    foot flare, hemisphere with eight ribs, an open lantern with a cap, ball and spike."""
    return dome_cap(0.0, 0.0, zt, DR - DT, DR + 0.8, kind="hemi", n_ribs=8, lantern_r=3.2, lantern_h=6.0,
                    finial_kind="ball_spike")


def library(seed=218):
    """Royal Library (#218), 3x2. See the module docstring."""
    rng = np.random.default_rng(seed)
    base = library_base(rng)
    roof, zt = library_roof(rng)
    return {"base": base, "roof": roof, "dome": library_dome(zt)}


library.open_view = (("dome",), ("roof", "dome"))
library.open_el = 60.0

CAPITAL_CIVIC = {
    "capital_guildhall": ("Guildhall", (3, 2), guildhall),
    "capital_bank": ("Counting House", (2, 2), counting_house),
    "capital_courthouse": ("Courthouse", (3, 2), courthouse),
    "capital_library": ("Royal Library", (3, 2), library),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/capital_civic.py",
#  "items": [
#   {"id": "village:capital_bank", "name": "Counting House", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/capital_bank.jpg", "function": "counting_house",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["capital"]}},
#   {"id": "village:capital_courthouse", "name": "Courthouse", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/capital_courthouse.jpg", "function": "courthouse",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["capital"]}},
#   {"id": "village:capital_guildhall", "name": "Guildhall", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/capital_guildhall.jpg", "function": "guildhall",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["capital"]}},
#   {"id": "village:capital_library", "name": "Royal Library", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/capital_library.jpg", "function": "library",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["capital"]}}
#  ]}
# ///
