"""Japan-Inspired Village (#230): Stone Lantern Garden (#249, `jp_lantern_garden`, 2x2).

A garden scene on one plate: a kidney-shaped pond edged with stones, crossed by a gently arched stone
slab bridge on two stone piers, with lily pads and ripple rings on the water; raked gravel (straight
rake lines with rings raked round the features); a rock group; a line of stepping stones from the
front edge to the bridge; two stone lanterns of different styles (a tall hexagonal pedestal lantern
and a low three-legged lantern with a wide umbrella roof standing over the pond edge); and a
cloud-pruned pine with a leaning, twisting trunk and foliage pads. One piece, solid scenery.
Original design; not a copy of a specific garden."""
import math

import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.vkit import G, D, U, bevel_plate, box, cyl, prism, rod
from village.vkit_terrain import engrave_key, rake_cuts, rake_spec

HP = G - 0.3                           # plate half size
PH = 3.2                               # plate top
ZW = 2.0                               # water surface
PCX, PCY, PA, PB = 7.0, 4.0, 13.5, 8.5  # pond centre and semi-axes
LA = (-14.0, -11.0)                    # pedestal lantern
LB = (19.0, -7.5)                      # umbrella lantern (straddles the pond edge)
PINE = (-15.5, 12.5)
ROCKS = [(-3.0, 18.5, 3.6, 2.8, 4.2, 20), (2.6, 20.0, 2.4, 2.0, 2.6, 70), (-21.0, -1.0, 2.6, 2.2, 3.0, 130),
         (-7.5, 20.6, 1.8, 1.5, 1.8, 10)]


def _pond_pts(n=72, grow=0.0):
    pts = []
    for i in range(n):
        t = 2 * math.pi * i / n
        r = 1.0 + 0.10 * math.sin(2 * t + 1.0) + 0.06 * math.sin(3 * t + 2.2)
        pts.append((PCX + (PA * r + grow) * math.cos(t), PCY + (PB * r + grow) * math.sin(t)))
    return pts


def _in_pond(x, y, grow=0.0):
    t = math.atan2((y - PCY) / PB, (x - PCX) / PA)
    r = 1.0 + 0.10 * math.sin(2 * t + 1.0) + 0.06 * math.sin(3 * t + 2.2)
    return math.hypot((x - PCX) / (PA * r + grow), (y - PCY) / (PB * r + grow)) < 1.0


def _pond_solid(z0, z1, grow=0.0):
    return Manifold.extrude(CrossSection([_pond_pts(grow=grow)]), z1 - z0).translate((0, 0, z0))


def rock(x, y, z, rx, ry, h, rng, yaw=0.0):
    """Weathered garden stone: hull of a few squashed spheres jittered about rx x ry x h, cut flat
    at the bottom, sunk 0.4 mm into the surface it stands on."""
    s = config.seg(16)
    blobs = []
    for _ in range(6):
        cx, cy = rng.uniform(-0.35, 0.35) * rx, rng.uniform(-0.35, 0.35) * ry
        cz = rng.uniform(0.25, 0.65) * h
        blobs.append(Manifold.sphere(1.0, s).scale((rx * rng.uniform(0.55, 0.75), ry * rng.uniform(0.55, 0.75),
                                                    h * rng.uniform(0.4, 0.55))).translate((cx, cy, cz)))
    r = Manifold.batch_hull(blobs) ^ box(-2 * rx, 2 * rx, -2 * ry, 2 * ry, 0.0, 2 * h)
    return r.rotate((0, 0, yaw)).translate((x, y, z - 0.4))


def _plate(rng):
    plate = bevel_plate(-HP, HP, -HP, HP, PH, 0.6)
    # pond basin and water surface
    plate = plate - _pond_solid(ZW, PH + 1)
    gw, pitch, dep = rake_spec()
    keep = [(LA[0], LA[1], 5.2), (PINE[0], PINE[1], 4.2), (-1.0, 19.0, 7.5), (-21.0, -1.0, 4.0)]
    # FDM: the straight lines stop short of the line raked round the pond, which would leave slivers between them
    clear = [_pond_solid(PH - 1, PH + 1, grow=fdm_pick(2.2, 4.6)), box(-3.4, 3.4, -HP, -6.0, PH - 1, PH + 1)]   # pond, stepping-stone strip
    cuts = rake_cuts(-HP + 1.6, HP - 1.6, np.arange(-HP + 2.0, HP - 1.6, pitch), PH, keep, clear)
    # one rake line following the pond edge
    edge = _pond_solid(PH - dep, PH + 0.1, grow=2.2 + 0.6 + gw / 2) - _pond_solid(PH - dep - 0.1, PH + 0.2, grow=2.2 + 0.6 - gw / 2)
    cuts.append(edge)
    plate = D(plate, cuts)
    # ripple rings and lily pads on the water
    rw, rh = fdm_pick((0.75, 0.2), (1.1, 0.3))
    deco = []
    for cx, cy, r0 in ((PCX + 6.0, PCY + 2.0, 1.6), (PCX - 6.5, PCY - 1.5, 1.2)):
        for k in range(2):
            r = r0 + k * fdm_pick(1.5, 2.2)
            deco.append(cyl(cx, cy, ZW - 0.1, r + rw / 2, rh + 0.1, 40) - cyl(cx, cy, ZW - 0.2, r - rw / 2, rh + 0.4, 40))
    for cx, cy, r in ((PCX + 9.0, PCY - 3.5, 1.5), (PCX + 10.6, PCY - 1.6, 1.1), (PCX - 3.5, PCY + 5.0, 1.3)):
        pad = cyl(cx, cy, ZW - 0.1, r, fdm_pick(0.4, 0.5), 24)
        notch = Manifold.extrude(CrossSection([[(0, 0), (r + 0.5, -0.45), (r + 0.5, 0.45)]]), 2.0).translate((0, 0, -0.5))
        deco.append(pad - notch.rotate((0, 0, float(rng.uniform(0, 360)))).translate((cx, cy, ZW - 0.5)))
    pond = _pond_solid(ZW - 0.2, ZW + 1.0, grow=0.01)
    deco = [d ^ pond for d in deco]
    return U([plate] + deco)


def _edging(rng):
    """Stones set round the pond rim, half over the water, leaving the bridge landings clear."""
    pts = _pond_pts(n=34, grow=0.4)
    out = []
    for i, (x, y) in enumerate(pts):
        if abs(x - PCX) < 4.6:
            continue
        if math.hypot(x - LB[0], y - LB[1]) < 4.0:
            continue
        if rng.random() < 0.18:
            continue
        s = rng.uniform(1.2, 2.0)
        out.append(rock(x, y, ZW + 0.2, s, s * rng.uniform(0.7, 1.0), rng.uniform(1.4, 2.2), rng,
                        yaw=float(rng.uniform(0, 180))))
    return U(out)


def _bridge(rng):
    """Arched stone slab across the pond along Y at x = PCX, on two stone piers."""
    y0, y1 = PCY - PB - 3.6, PCY + PB + 3.6
    n = 30
    ys = np.linspace(y0, y1, n)
    u = (ys - y0) / (y1 - y0)
    top = PH + 0.6 + 1.9 * np.sin(np.pi * u)
    bot = top - 1.6
    bot[0] = bot[-1] = PH - 0.6
    poly = [(float(y), float(z)) for y, z in zip(ys, bot)] + [(float(y), float(z)) for y, z in zip(ys[::-1], top[::-1])]
    hw = 2.5
    slab = prism(poly, PCX - hw, PCX + hw)
    # joint between the two slab halves and chisel marks along the edges
    g = fdm_pick(0.35, 0.6)
    slab = slab - box(PCX - hw - 0.1, PCX + hw + 0.1, PCY - g / 2, PCY + g / 2, PH + 2.2, PH + 4.0)
    piers = []
    for f in (0.33, 0.67):
        y = y0 + f * (y1 - y0)
        zt = PH + 0.6 + 1.9 * math.sin(math.pi * f) - 1.5
        piers.append(box(PCX - hw - 0.4, PCX + hw + 0.4, y - 1.3, y + 1.3, ZW - 0.2, zt))
        piers.append(box(PCX - hw - 0.7, PCX + hw + 0.7, y - 1.6, y + 1.6, ZW - 0.2, ZW + 0.5))
    # landing stones under each end
    lands = [box(PCX - hw - 0.8, PCX + hw + 0.8, yy - 1.6, yy + 1.6, PH - 0.3, PH + 0.3) for yy in (y0 + 1.2, y1 - 1.2)]
    return U([slab] + piers + lands)


def _stepping(rng):
    """Flat stepping stones from the front edge to the bridge landing."""
    out = []
    pts = [(-0.5, -21.5), (1.4, -17.4), (3.0, -13.4), (5.2, -9.8)]
    for x, y in pts:
        r = rng.uniform(1.6, 2.0)
        s = cyl(0, 0, PH - 0.3, r, 0.75, 20, r2=r - 0.25).scale((rng.uniform(1.0, 1.25), 1.0, 1.0))
        out.append(s.rotate((0, 0, float(rng.uniform(0, 180)))).translate((x, y, 0)))
    return U(out)


def _hexr(x, y, z, r, h, r2=None):
    """Hexagonal prism (or frustum to r2) with flats facing +-Y."""
    return Manifold.cylinder(h, r, r if r2 is None else r2, 6).translate((x, y, z))


def _lantern_pedestal(x, y):
    """Tall hexagonal pedestal lantern: foot, banded round column, flared platform, firebox with
    open windows, hexagonal roof with upturned corner curls and a bud finial."""
    z = PH - 0.2
    parts = [_hexr(x, y, z, 3.8, 1.2), _hexr(x, y, z + 1.2, 3.8, 1.0, r2=2.2)]
    z += 2.2
    col = cyl(x, y, z - 0.1, 1.5, 10.2, config.seg(24))
    bands = [cyl(x, y, z + h, 1.85, fdm_min(0.6, 1.0), config.seg(24)) for h in (4.6, 5.6)]
    parts += [col] + bands
    z += 10.0
    parts += [_hexr(x, y, z, 2.0, 1.0, r2=3.4), _hexr(x, y, z + 1.0, 3.4, 0.8)]
    z += 1.8
    fb = _hexr(x, y, z, 2.8, 4.4)
    # resin: hollow light chamber with windows through the walls; FDM: solid box, windows recessed
    # 0.9 mm (the walls between openings would fall below two extrusion lines)
    win = [] if config.FDM else [cyl(x, y, z + 0.8, 1.3, 2.9, 20)]
    wy = -(2.42 - 0.9) if config.FDM else -0.6
    ww = fdm_pick(1.3, 1.4)
    for a in (0.0, 120.0, 240.0):                        # three rectangular openings
        win.append(box(-ww / 2, ww / 2, -4, wy, z + 0.9, z + 3.6).rotate((0, 0, a)).translate((x, y, 0)))
    # three round (sun) windows; FDM: 1.2 mm round recesses 0.6 mm deep (#550), leaving 0.8 mm lands
    rw = fdm_pick(0.75, 0.6)
    wr = -(2.42 - 0.6) if config.FDM else wy
    for a in (60.0, 180.0, 300.0):
        c = Manifold.cylinder(3.2, rw, rw, 20).rotate((90, 0, 0)).translate((0, wr, z + 2.3))
        win.append(c.rotate((0, 0, a)).translate((x, y, 0)))
    parts.append(D(fb, win))
    z += 4.4
    et = fdm_pick(0.9, 1.3)
    roof = U([_hexr(x, y, z, 4.6, et), _hexr(x, y, z + et, 4.6, 2.4, r2=0.9)])
    curls = []
    for k in range(6):
        a = math.radians(30 + 60 * k)
        cx, cy = x + 4.2 * math.cos(a), y + 4.2 * math.sin(a)
        curls.append(Manifold.sphere(0.65, 12).scale((1, 1, 1.3)).translate((cx, cy, z + 0.9)))
    parts += [roof] + curls
    z += 3.0
    parts += [cyl(x, y, z - 0.2, 0.7, 0.8, 16), Manifold.sphere(1.0, 20).scale((1, 1, 1.15)).translate((x, y, z + 1.4)),
              cyl(x, y, z + 2.4, 0.45, 0.9, 12, r2=0.1)]
    return U(parts)


def _lantern_umbrella(x, y):
    """Low three-legged lantern: curved legs straddling the pond edge, round firebox platform,
    hexagonal firebox, wide round umbrella roof and a knob."""
    zl = ZW - 0.2
    parts = []
    zt = PH + 5.6
    rl = config.r_haft(0.75)
    for k in range(3):
        a = math.radians(90 + 120 * k)
        foot = np.array([x + 4.2 * math.cos(a), y + 4.2 * math.sin(a), PH - 0.3 if k == 0 else zl])
        knee = np.array([x + 3.4 * math.cos(a), y + 3.4 * math.sin(a), (PH + 2.4)])
        top = np.array([x + 2.0 * math.cos(a), y + 2.0 * math.sin(a), zt])
        parts += [rod(foot, knee, rl, seg=10), rod(knee, top, rl, seg=10),
                  Manifold.sphere(rl, 10).translate(tuple(knee)), cyl(foot[0], foot[1], foot[2], 1.0, 0.7, 12)]
    parts.append(cyl(x, y, zt - fdm_pick(0.4, 0.7), 2.9, fdm_pick(0.9, 1.2), config.seg(32)))  # FDM: 1.2 mm platform
    z = zt + 0.5
    fb = _hexr(x, y, z, fdm_pick(1.9, 2.3), 3.0)
    ww = fdm_pick(1.1, 1.2)
    wy = -(2.0 - 0.8) if config.FDM else 0.0          # FDM: recessed windows, not slots through
    win = [box(-ww / 2, ww / 2, -3, wy, z + 0.6, z + 2.4).rotate((0, 0, a)).translate((x, y, 0)) for a in (0.0, 120.0, 240.0)]
    parts.append(D(fb, win))
    z += 3.0
    rr = 5.6
    roof = U([cyl(x, y, z, rr, fdm_pick(1.0, 1.4), config.seg(48)),
              cyl(x, y, z + fdm_pick(1.0, 1.4) - 0.01, rr, 2.2, config.seg(48), r2=1.2)])
    # six ribs on the roof (FDM: 0.8 mm radius, two extrusion lines wide)
    for k in range(6):
        a = math.radians(60 * k)
        p0 = (x + 1.3 * math.cos(a), y + 1.3 * math.sin(a), z + 2.7)
        p1 = (x + (rr - 0.4) * math.cos(a), y + (rr - 0.4) * math.sin(a), z + 0.85)
        roof = U([roof, rod(p0, p1, fdm_pick(0.35, 0.8), seg=8)])
    parts.append(roof)
    parts += [cyl(x, y, z + 2.7, 0.6, 0.6, 12), Manifold.sphere(0.9, 16).translate((x, y, z + 3.9))]
    return U(parts)


def _pad(x, y, z, rx, ry, h, rng):
    """Cloud-pruned foliage pad: a flattened dome with a tufted top."""
    s = config.seg(24)
    body = Manifold.sphere(1.0, s).scale((rx, ry, h)).translate((x, y, z))
    body = body ^ box(x - rx - 1, x + rx + 1, y - ry - 1, y + ry + 1, z - h * 0.35, z + h + 1)
    tufts = []
    tr = fdm_pick(0.7, 1.0)
    for _ in range(int(rx * ry * 0.7)):
        a, r = rng.uniform(0, 2 * math.pi), math.sqrt(rng.uniform(0, 0.8))
        tx, ty = x + r * rx * math.cos(a), y + r * ry * math.sin(a)
        tz = z + h * math.sqrt(max(0.0, 1 - r * r)) - 0.35
        tufts.append(Manifold.sphere(tr * rng.uniform(0.9, 1.3), 10).translate((tx, ty, tz)))
    return U([body] + tufts)


def _taper(a, b, ra, rb, seg=14):
    """Tapered limb: hull of two spheres of radius ra at a and rb at b."""
    return Manifold.batch_hull([Manifold.sphere(ra, seg).translate(tuple(a)), Manifold.sphere(rb, seg).translate(tuple(b))])


def _cloud_pad(x, y, z, rx, ry, h, rng):
    """Cloud-pruned foliage pad (detail pass #550): a lobed dome (a centre lobe and a ring of smaller
    lobes, so the outline scallops like a clipped pine pad) over an underside that tapers at 45 degrees
    to the branch, so the pad prints without supports. Needle tufts (flattened grains) on the top."""
    s = config.seg(24)
    lobes = [Manifold.sphere(1.0, s).scale((rx * 0.62, ry * 0.62, h)).translate((x, y, z))]
    n = 6
    a0 = rng.uniform(0, 2 * math.pi)
    for k in range(n):
        a = a0 + 2 * math.pi * k / n + rng.uniform(-0.25, 0.25)
        f = rng.uniform(0.40, 0.48)
        lr = rng.uniform(0.48, 0.58)
        lobes.append(Manifold.sphere(1.0, s).scale((rx * lr, ry * lr, h * rng.uniform(0.75, 0.95)))
                     .translate((x + f * rx * math.cos(a), y + f * ry * math.sin(a), z)))
    top = U(lobes)                       # whole lobes: their lower halves round off the rim
    # underside: a shallow rounded bowl (lower half-ellipsoid, 0.45 of the reach deep), vertical at the
    # rim and flattening only round the branch, which enters at its lowest point
    dz = 0.45 * max(rx, ry)
    under = [Manifold.sphere(1.0, s).scale((rx * 0.9, ry * 0.9, dz)).translate((x, y, z))
             ^ box(x - 2 * rx, x + 2 * rx, y - 2 * ry, y + 2 * ry, z - dz - 1, z)]
    # needle tufts over the underside, so it reads as foliage, not a funnel
    tr = fdm_pick(0.7, 0.9)
    for _ in range(int(rx * ry * 0.5)):
        a, t = rng.uniform(0, 2 * math.pi), rng.uniform(0.15, 0.85)
        if config.FDM:
            continue
        px = x + t * 0.9 * rx * math.cos(a)
        py = y + t * 0.9 * ry * math.sin(a)
        pz = z - dz * math.sqrt(max(0.0, 1 - t * t))
        under.append(Manifold.sphere(tr, 10).scale((rng.uniform(1.1, 1.5), 0.9, 0.85))
                     .rotate((0, 0, math.degrees(a) + 90)).translate((px, py, pz)))
    under = U(under)
    tufts = []
    tr = fdm_pick(0.75, 1.0)
    for _ in range(int(rx * ry * 0.45)):
        a, r = rng.uniform(0, 2 * math.pi), math.sqrt(rng.uniform(0, 0.7))
        tx, ty = x + r * rx * math.cos(a), y + r * ry * math.sin(a)
        tz = z + h * 0.62 * math.sqrt(max(0.0, 1 - r * r))
        tufts.append(Manifold.sphere(tr, 10).scale((rng.uniform(1.0, 1.6), rng.uniform(0.8, 1.1), fdm_pick(0.8, 1.0)))
                     .rotate((0, 0, float(rng.uniform(0, 180)))).translate((tx, ty, tz)))
    return U([top, under] + tufts)


def _pine(x, y, rng):
    """Leaning, twisting pine (detail pass #550): a trunk tapering from 2.6 to 0.8 mm radius along an
    S-curve, on four buttress roots; flat bark plates laid in a steep spiral (the twist of the grain);
    three tapered branches ending in cloud pads and a crown pad."""
    n = 14
    pts, rad = [], []
    for i in range(n + 1):
        f = i / n
        pts.append(np.array([x + 4.6 * f + 2.0 * math.sin(3.4 * f), y - 2.6 * f + 1.6 * math.sin(3.0 * f + 1.0) - 1.34,
                             PH - 0.4 + 30.0 * f]))
        rad.append(0.8 + 1.8 * (1 - f) ** 1.4)
    parts = []
    for i in range(n):
        parts.append(_taper(pts[i], pts[i + 1], rad[i], rad[i + 1], seg=config.seg(20)))
    # buttress roots running out over the gravel
    for k in range(4):
        a = math.radians(25 + 90 * k + rng.uniform(-15, 15))
        L = rng.uniform(2.2, 3.0)
        b = pts[0] + np.array([0.0, 0.0, 1.2])
        e = np.array([pts[0][0] + (rad[0] + L) * math.cos(a), pts[0][1] + (rad[0] + L) * math.sin(a), PH - 0.3])
        parts.append(_taper(b, e, 1.4, 0.75, seg=12))
    # bark: long flat plates (thin radially) that join end to end into ridges spiralling up the
    # trunk at about 20 degrees (the twist of the grain), with short breaks between plates
    pr, pt, pa = fdm_pick((0.4, 0.5, 1.6), (0.6, 0.8, 1.6))
    for i in range(0, n - 2):
        d = pts[i + 1] - pts[i]
        d = d / np.linalg.norm(d)
        th = math.degrees(math.acos(d[2]))
        ph = math.degrees(math.atan2(d[1], d[0]))
        nr = 5 if rad[i] > 1.4 else 4
        for k in range(nr):
            a = 0.32 * i + 2 * math.pi * k / nr
            r = rad[i] * 0.9
            pl = (Manifold.sphere(1.0, 10).scale((pr, pt, pa)).rotate((-20, 0, 0))
                  .translate((r, 0, 0)).rotate((0, 0, math.degrees(a))))
            mid = pts[i] + 0.5 * (pts[i + 1] - pts[i])
            parts.append(pl.rotate((0, th, ph)).translate(tuple(mid)))
    branches = [(5, (-5.5, 3.0, 2.2), (5.0, 3.6, 1.8)), (8, (6.0, 2.5, 2.6), (5.2, 3.8, 1.8)),
                (11, (-3.5, -4.0, 2.0), (4.6, 3.4, 1.7))]
    for i, (dx, dy, dz), (rx, ry, h) in branches:
        a = pts[i]
        b = a + np.array([dx, dy, dz])
        b[0] = float(np.clip(b[0], -HP + rx + 0.4, HP - rx - 0.4))
        b[1] = float(np.clip(b[1], -HP + ry + 0.4, HP - ry - 0.4))
        parts.append(_taper(a, b, rad[i] * 0.65, config.r_haft(0.55), seg=12))
        parts.append(_cloud_pad(b[0], b[1], b[2] + 0.2, rx, ry, h, rng))
    top = pts[-1]
    parts.append(_cloud_pad(top[0], top[1], top[2] - 0.3, 4.4, 3.6, 2.0, rng))
    return U(parts)


def jp_lantern_garden(seed=249):
    rng = np.random.default_rng(seed)
    parts = [_plate(rng), _edging(rng), _bridge(rng), _stepping(rng),
             _lantern_pedestal(*LA), _lantern_umbrella(*LB), _pine(*PINE, rng)]
    for x, y, rx, ry, h, yaw in ROCKS:
        parts.append(rock(x, y, PH, rx, ry, h, rng, yaw=yaw))
    return {"garden": engrave_key(U(parts), "jp_lantern_garden", 2 * G, 2 * G)}


JP_LANTERN_GARDEN = {
    "jp_lantern_garden": ("Stone Lantern Garden", (2, 2), jp_lantern_garden),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/jp_lantern_garden.py",
#  "items": [
#   {"id": "village:jp_lantern_garden", "name": "Stone Lantern Garden", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/jp_lantern_garden.jpg", "function": "jp_lantern_garden",
#    "tags": {
#     "environment": ["urban"],
#     "origin": ["japanese"],
#     "set": ["japanese"]}}
#  ]}
# ///
