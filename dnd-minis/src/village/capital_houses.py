"""Royal Capital (#209): Grand Townhouse (`capital_townhouse`, #214) and Row-House Terrace
(`capital_row_houses`, #215).

`capital_townhouse` (2x2, 50.8 x 50.8 mm) - four prints:
    ground  - a flagstone plate and the ashlar ground storey (quoins), the shop: a 16 mm shop
              window with mullion and transom, a stone lintel, a painted fascia board above, a
              stall board on 45-degree brackets set out with crates and a bolt of cloth, an
              arched door with a voussoir ring and a plank leaf standing open inward, and a hanging
              sign (coin emblem) on an iron bracket. Inside: flagstones, a counter with scales, a
              till box and a ledger, three shelves on 45-degree cleats with jars, two barrels, a
              stack of cloth bolts, and a ladder up to a trap hatch in the first-storey floor.
    first   - the removable first storey, jettied 2 mm out over the street on joist-end corbels:
              timber framing with plaster panels on a floor slab with a locating lip, a canted
              oriel bay window (leaded panes, 45-degree corbel under it, lead roof on top),
              shuttered windows, floorboards, a table and two stools, the trap hatch (curb, open
              lid) and a dresser with a plate rack.
    second  - the removable second storey, jettied another 2 mm; shuttered windows, floorboards,
              a bed, a chest, a washstand with basin and jug, and a wardrobe.
    roof    - the removable slate gable roof, gable to the street (timber gable with a shuttered
              window), a gabled dormer on each side slope and a chimney; lip into the second storey.

`capital_row_houses` (3x1, 76.2 x 25.4 mm) - seven prints:
    base    - a cobbled plate and the ground storeys of three narrow houses (party walls between),
              each with a raised floor, a hearth, a table with stools, a shelf of jars, a door leaf
              standing open inward and its own front: A dressed ashlar with an
              arched door and a window; B banded rustication with a square-headed door and a
              window; C ashlar with a door between two engaged columns under a coved entablature.
              Each door has a three-step stoop with railings, newel posts and ball finials.
              Pilaster strips divide the fronts; downpipes run up the back at the party walls.
    upper_a, upper_b, upper_c
            - the removable upper storeys (lip, floorboards, a bed, a chest, a side table with
              a candle, a stool), each a different height:
              A ashlar with two dressed windows, B smooth stucco with pedimented windows and a
              string course, C ashlar with an arcade of three round-arched windows; cornices;
              downpipes with hopper heads on A and C.
    roof_a  - crow-stepped front gable (ashlar steps, oculus) over a slate gable roof.
    roof_b  - plain stucco front gable with a round window and a ball finial, slate roof.
    roof_c  - side-gabled slate roof behind a balustraded parapet, with a gabled dormer; the
              stone gable end rises over roof B. Rooflines step: A 89 mm, B 80 mm, C 88 mm.
              Each roof carries a brick chimney above its house's hearth.

Frame: x across, y deep (front -Y), z up, mm; everything stays inside its footprint box."""
import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village.capital_kit import ZG, ashlar_face
from village.mtn_gatehouse import face_xf, flag_joints
from village.vkit import (CLEAR, FLOOR, T, D, U, box, cyl, cyl_x, cyl_y, floorboards, gable_roof, lip_frame,
                          opening_cut, opening_dress, prism, rod, stone_texture, walls)
from village.vkit_fit import make_room

FACES = ("front", "right", "back", "left")
EYE = np.eye(3)
XZ = [[1, 0, 0], [0, 0, -1], [0, 1, 0]]


def xz_prism(poly, y0, y1):
    """Polygon (x, z) extruded along y over [y0, y1]."""
    return prism(poly, -y1, -y0, A=XZ)


def win(kind, u, z0, w, h, **kw):
    o = {"kind": kind, "u": u, "z0": z0, "w": w, "h": h}
    o.update(kw)
    return o


def _clear(o):
    """Face-local area the wall texture is removed from round an opening and its dressing."""
    u, z0, w, h = o["u"], o["z0"], o["w"], o["h"]
    g = 1.8 if o["kind"] == "round" else 2.6
    return box(u - w / 2 - g, u + w / 2 + g, -2, 1, z0 - 1.4, z0 + h + g)


def drop(tex, clears):
    """Remove from a stone texture every whole stone that touches a clear zone (by bounding box),
    instead of clipping stones at its edge, which leaves slivers under the FDM minimum."""
    clears = [c for c in clears if c is not None and not c.is_empty()]
    if not clears or tex.is_empty():
        return tex
    bbs = [c.bounding_box() for c in clears]
    parts = tex.decompose()
    if len(parts) == 1:                      # one connected skin (scored stucco): clip it
        return D(tex, clears)
    keep = []
    for p in parts:
        a = p.bounding_box()
        if not any(a[0] < b[3] and a[3] > b[0] and a[1] < b[4] and a[4] > b[1] and a[2] < b[5] and a[5] > b[2] for b in bbs):
            keep.append(p)
    return U(keep)


def trim_eave(r, d, hw, sf=1.4):
    """Cut the knife-edge wedge of the gable triangles below the soffit of a gable_roof built with
    no eave overhang (oe = 0): local frame, ridge along x, shell depth d, wall top hw."""
    return D(r, [box(-200, 200, d / 2 - 1.45, d / 2 + 5, hw - 10, hw + sf),
                 box(-200, 200, -d / 2 - 5, -d / 2 + 1.45, hw - 10, hw + sf)])


def faced_shell(x0, x1, y0, y1, zb, zt, zin, ops, tex, faces=FACES, style="stone"):
    """Wall shell x0..x1, y0..y1 from zb to zt, hollow from zin up (open top). ops: {face: [opening
    dicts, z absolute]}; tex(face, L, i) -> face-local texture or None. Openings are cut through
    the shell and its texture, then dressed (vkit.opening_dress)."""
    s = box(x0, x1, y0, y1, zb, zt) - box(x0 + T, x1 - T, y0 + T, y1 - T, zin, zt + 1)
    texs, cuts, dress = [], [], []
    for i, f in enumerate(faces):
        L = (x1 - x0) if f in ("front", "back") else (y1 - y0)
        fo = ops.get(f, [])
        t = tex(f, L, i)
        if t is not None:
            texs.append(face_xf(drop(t, [_clear(o) for o in fo]), f, x0, x1, y0, y1))
        for o in fo:
            cuts.append(face_xf(opening_cut(o), f, x0, x1, y0, y1))
            dress.append(face_xf(opening_dress(o, style), f, x0, x1, y0, y1))
    return U([D(U([s] + texs), cuts)] + dress)


def plate(hx, hy, rng, size=4.0):
    p = Manifold.batch_hull([box(-hx, hx, -hy, hy, 0, ZG - 0.6),
                             box(-hx + 0.6, hx - 0.6, -hy + 0.6, hy - 0.6, ZG - 0.01, ZG)])
    return D(p, flag_joints(-hx + 1.0, hx - 1.0, -hy + 1.0, hy - 1.0, ZG, rng, size=size))


def cove(u0, u1, z, out):
    """Face-local moulding under a projecting band: 45-degree cove from the face out to `out`."""
    return prism([(0.3, z - out - 0.3), (0.3, z + 0.01), (-out, z + 0.01), (-out, z), (0.0, z - out)], u0, u1)


def cornice(u0, u1, ztop, out=1.2, h=1.2):
    """Face-local cornice: a band `h` tall `out` proud, over a 45-degree cove."""
    band = box(u0, u1, -out, 0.3, ztop - h, ztop)
    return U([band, cove(u0, u1, ztop - h, out)])


def shelf(x0, x1, yw, z, depth=2.0, side=+1):
    """Wall shelf on a 45-degree cleat; the wall face is y = yw, the shelf runs away from it toward
    -side*y (side=+1: wall behind at +y)."""
    s = side
    poly = [(yw + 0.3 * s, z - depth), (yw + 0.3 * s, z + 1.0), (yw - depth * s, z + 1.0), (yw - depth * s, z),
            (yw, z - depth)]
    return prism(poly, x0, x1)


def jar(x, y, z, r=1.0, h=2.4):
    return U([cyl(x, y, z - 0.01, r, h, config.seg(24)), cyl(x, y, z + h - 0.02, r * 0.6, 0.8, config.seg(16))])


def table(x, y, z, w, d, h):
    leg = fdm_pick(1.0, 1.2)
    parts = [box(x - w / 2, x + w / 2, y - d / 2, y + d / 2, z + h - 1.0, z + h)]
    for sx in (-1, 1):
        for sy in (-1, 1):
            lx, ly = x + sx * (w / 2 - 0.9), y + sy * (d / 2 - 0.9)
            parts.append(box(lx - leg / 2, lx + leg / 2, ly - leg / 2, ly + leg / 2, z - 0.4, z + h - 0.99))
    return U(parts)


def stool(x, y, z, h=4.5):
    return U([cyl(x, y, z + h - 1.0, 1.6, 1.0, config.seg(24)), cyl(x, y, z - 0.4, 0.9, h - 0.6, config.seg(16)), cyl(x, y, z - 0.4, 1.3, 1.4, config.seg(24))])


def bed(x0, x1, y0, y1, z):
    """Box bed with a headboard at y1 and a pillow."""
    parts = [box(x0, x1, y0, y1, z - 0.4, z + 3.0),
             box(x0, x1, y1 - 1.2, y1, z - 0.4, z + 6.0),
             box(x0 + 0.8, x1 - 0.8, y1 - 4.2, y1 - 1.2, z + 2.9, z + 3.9)]
    xm = (x0 + x1) / 2
    blanket = box(x0 + 0.4, x1 - 0.4, y0 + 0.4, y1 - 4.6, z + 2.9, z + 3.5)
    return U(parts + [blanket, box(xm - 0.3, xm + 0.3, y0 - 0.01, y0 + 0.4, z, z + 3.0)])


def chest(x0, x1, y0, y1, z, h=4.0):
    lid = Manifold.batch_hull([box(x0, x1, y0, y1, z + h - 0.01, z + h), box(x0 + 0.6, x1 - 0.6, y0, y1, z + h + 0.8, z + h + 0.81)])
    band = fdm_pick(0.8, 1.0)
    straps = [box(x - band / 2, x + band / 2, y0 - 0.3, y1 + 0.3, z, z + h) for x in (x0 + 1.4, x1 - 1.4)]
    return U([box(x0, x1, y0, y1, z - 0.4, z + h), lid] + straps)


def hearth(x, yw, z, side=+1):
    """Fireplace against a wall at y = yw (side=+1: wall behind at +y): breast, mantel, firebox."""
    s = side
    ya, yb = sorted((yw + 0.3 * s, yw - 2.4 * s))
    body = box(x - 4.0, x + 4.0, ya, yb, z - 0.4, z + 9.0)
    fire = box(x - 2.4, x + 2.4, ya - 1, yb + 1, z - 0.3, z + 5.0)
    fire = D(fire, [box(x - 3, x + 3, *sorted((yw + 0.31 * s, yw - 1.0 * s)), z - 1, z + 6)])
    ma, mb = sorted((yw + 0.3 * s, yw - 3.0 * s))
    mantel = box(x - 4.8, x + 4.8, ma, mb, z + 9.0, z + 10.0)
    corb = [prism([(yw, z + 9.0 - 0.6), (yw, z + 9.01), (yw - 0.6 * s, z + 9.01)], x + dx - 0.6, x + dx + 0.6)
            for dx in (-4.2, 4.2)]
    logs = [cyl_x(yw - 1.2 * s, z + 0.8, 0.6, x - 1.6, x + 1.6)]
    return U([D(body, [fire]), mantel] + corb + logs)


# ================================================================== Grand Townhouse (#214)
TX = 23.0                       # half width of every storey
TYB = 23.0                      # back face
TYF = (-19.0, -21.0, -23.0)     # fronts of the ground, first and second storeys: two 2 mm jetties
TZ1, TZ2, TZ3 = 38.0, 68.0, 96.0


def _sign(x, y0, zt):
    """Hanging shop sign on an iron bracket at x, wall face y0, arm at zt. Plate in the YZ plane."""
    ar = fdm_pick(0.6, 0.7)
    pt = fdm_pick(1.0, 1.0)
    parts = [box(x - 1.4, x + 1.4, y0 - 0.6, y0 + 0.3, zt - 2.0, zt + 1.4),
             cyl_y(x, zt, ar, y0 - 5.0, y0 - 0.3),
             rod((x, y0 - 0.3, zt - 1.6), (x, y0 - 3.0, zt), ar)]
    py0, py1 = y0 - 4.6, y0 - 0.8
    z1 = zt - 2.2
    plate_ = box(x - pt / 2, x + pt / 2, py0, py1, z1 - 6.0, z1)
    border = box(x - pt / 2 - 0.35, x + pt / 2 + 0.35, py0, py1, z1 - 6.0, z1) - \
        box(x - 2, x + 2, py0 + 0.7, py1 - 0.7, z1 - 5.3, z1 - 0.7)
    coin = cyl_x((py0 + py1) / 2, z1 - 3.0, 1.2, x - pt / 2 - 0.4, x + pt / 2 + 0.4, config.seg(32))
    hooks = [box(x - 0.6, x + 0.6, yy - 0.5, yy + 0.5, z1 - 0.01, zt) for yy in (py0 + 0.8, py1 - 0.8)]
    return U(parts + [plate_, border, coin] + hooks)


def town_ground(rng):
    y0 = TYF[0]
    ops = {"front": [win("window", -8.0, ZG + 9.0, 16.0, 15.0), win("arch_door", 12.0, ZG, 9.0, 31.0)],
           "right": [win("window", 0.0, ZG + 14.0, 6.0, 10.0)],
           "left": [win("window", 0.0, ZG + 14.0, 6.0, 10.0)],
           "back": [win("window", -10.0, ZG + 14.0, 6.0, 10.0)]}
    tex = lambda f, L, i: ashlar_face(L, ZG, TZ1 - 2.4, rng, parity=i % 2, quoins=True)
    shell = faced_shell(-TX, TX, y0, TYB, ZG - 0.4, TZ1, ZG, ops, tex)
    parts = [plate(25.4, 25.4, rng), shell]
    # stall board on brackets, with goods
    zs = ZG + 8.0
    parts.append(box(-17.0, 1.0, y0 - 3.6, y0 + 0.01, zs - 1.2, zs))
    bw = fdm_pick(1.2, 1.2)
    for x in (-15.6, -0.4):
        parts.append(prism([(y0 + 0.01, zs - 1.2 - 3.4), (y0 + 0.01, zs - 1.19), (y0 - 3.4, zs - 1.19)], x - bw / 2, x + bw / 2))
    for x in (-16.0, -12.6):
        parts.append(box(x, x + 3.0, y0 - 3.2, y0 - 0.6, zs - 0.01, zs + 2.2))
    parts.append(box(-12.3, -9.9, y0 - 2.9, y0 - 0.9, zs + 2.19, zs + 3.8))
    parts.append(cyl_x(y0 - 1.9, zs + 1.1, 1.1, -7.0, -2.0, config.seg(32)))
    parts.append(cyl_x(y0 - 1.9, zs + 1.1, 1.5, -7.0, -6.0, config.seg(32)))
    # fascia board over the shop window
    fb = box(-16.0, 0.0, y0 - 0.8, y0 + 0.01, ZG + 27.2, ZG + 31.2)
    rim = fdm_pick(0.6, 1.0)
    fb = D(fb, [box(-16.0 + rim, -rim, y0 - 1.0, y0 - 0.4, ZG + 27.2 + rim, ZG + 31.2 - rim)])
    parts.append(fb)
    parts.append(_sign(20.6, y0, TZ1 - 6.0))
    # shop fittings
    yi = TYB - T
    parts.append(box(-20.6, -4.0, -4.0, -1.6, ZG - 0.01, ZG + 9.0))
    parts.append(box(-21.0, -3.6, -4.4, -1.2, ZG + 9.0, ZG + 10.2))
    for z in (ZG + 11.0, ZG + 18.0, ZG + 25.0):
        parts.append(shelf(-20.6, 6.0, yi, z))
        for k, x in enumerate(np.arange(-18.5, 5.0, 3.6)):
            if (k + int(z)) % 3:
                parts.append(jar(x, yi - 1.1, z + 1.0, r=0.9, h=2.2))
    # on the counter: scales, a till box, a ledger; barrels and a stack of cloth bolts
    zc = ZG + 10.2
    sp = fdm_pick(0.5, 0.7)
    bh, ph = fdm_pick(0.4, 0.8), fdm_pick(0.6, 1.0)
    parts += [cyl(-17.0, -2.8, zc - 0.01, 1.0, bh, config.seg(24)), cyl(-17.0, -2.8, zc + bh - 0.01, sp, 3.6 - bh, config.seg(12)),
              box(-19.4, -14.6, -3.2 - fdm_pick(0, 0.2), -2.4 + fdm_pick(0, 0.2), zc + 3.5, zc + 3.5 + fdm_pick(0.6, 1.1)),
              cyl(-19.0, -2.8, zc - 0.01, 1.1, ph, config.seg(24)), cyl(-15.0, -2.8, zc - 0.01, 1.1, ph, config.seg(24)),
              box(-12.0, -8.6, -4.0, -1.6, zc - 0.01, zc + 2.0), box(-11.8, -8.8, -4.2, -1.4, zc + 1.99, zc + 2.5),  # till
              box(-7.4, -5.0, -3.6, -2.0, zc - 0.01, zc + fdm_pick(0.7, 1.4))]                                  # ledger (FDM: thicker, the audit flagged 0.7 mm)
    parts += [barrel(x, yi - 2.0, ZG) for x in (-18.4, -14.6)]
    parts += [cyl_x(y, z, 1.0, 1.0, 5.6, config.seg(24)) for y, z in ((14.1, ZG + 0.95), (15.9, ZG + 0.95), (15.0, ZG + 2.65))]
    # ladder in the back-right corner up to the hatch in the first-storey floor
    parts.append(_ladder(18.6, yi - 0.4, ZG, TZ1 - 0.6, foot=7.0))          # rail tops touch the back wall
    # the shop door leaf, swung in against the right jamb
    lt = fdm_pick(1.0, 1.3)
    leaf = box(16.5 - lt, 17.0, y0 + T - 0.8, y0 + T + 8.6, ZG - 0.01, ZG + 26.5)          # let 0.5 x 0.8 into the jamb
    leaf = D(leaf, [box(16.5 - lt - 1, 16.5 - lt + 0.3, y, y + fdm_pick(0.3, 0.5), ZG + 0.5, ZG + 26.0)
                    for y in np.arange(y0 + T + 1.9, y0 + T + 8.0, 2.2)])                       # plank joints
    straps = [box(16.5 - lt - 0.3, 17.0, y0 + T - 0.8, y0 + T + 7.6, z, z + fdm_pick(0.8, 1.0)) for z in (ZG + 5.0, ZG + 20.0)]
    parts += [leaf] + straps
    return U(parts)


def barrel(x, y, z, r=1.7, h=5.0):
    """Upright barrel: a bellied stave body and two proud hoops."""
    body = Manifold.batch_hull([cyl(x, y, z - 0.01, r * 0.85, 0.01, config.seg(24)), cyl(x, y, z + h / 2 - 0.3, r, 0.6, config.seg(24)),
                                cyl(x, y, z + h - 0.01, r * 0.85, 0.01, config.seg(24))])
    hoops = [cyl(x, y, zz, r * 0.9 + 0.25 if abs(zz - z - h / 2) > 1 else r + 0.2, 0.6, config.seg(24))
             for zz in (z + 0.7, z + h - 1.3)]
    return U([body] + ([] if config.FDM else hoops))          # FDM: plain staves (hoop rims are sub-line)


def _ladder(x, y_top, z, ztop, w=2.4, foot=6.0):
    """Ladder leaning toward +y: rails from the floor at y_top - foot up to y_top at ztop, rungs."""
    rr = fdm_pick(0.45, 0.65)
    rg = fdm_pick(0.35, 0.55)
    y0 = y_top - foot
    rails = [rod((x + s * w / 2, y0, z - 0.3), (x + s * w / 2, y_top, ztop), rr) for s in (-1, 1)]
    rungs = []
    for zz in np.arange(z + 2.4, ztop - 1.0, 2.6):
        yy = y0 + foot * (zz - z + 0.3) / (ztop - z + 0.3)
        rungs.append(cyl_x(yy, zz, rg, x - w / 2, x + w / 2, config.seg(12)))
    return U(rails + rungs)


def _hatch(zf):
    """Trap hatch through a storey floor in the back-right corner (top face zf): the cut, a curb
    and the lid standing open against the back wall."""
    x0, x1, y0, y1 = 15.6, TX - T, TYB - T - 5.6, TYB - T
    cut = box(x0, x1 + 0.01, y0, y1 + 0.01, zf - FLOOR - 4.0, zf + 0.01)
    cw = fdm_pick(0.8, 1.2)
    curb = box(x0 - cw, x1, y0 - cw, y1, zf - 0.01, zf + 0.8) - box(x0, x1 + 1, y0, y1 + 1, zf - 1, zf + 2)
    lid = box(x0, x1, y1 - fdm_pick(0.9, 1.2), y1 + 0.01, zf + 0.79, zf + 0.8 + (y1 - y0))
    return cut, U([curb, lid])


def _joists(y_wall, y_out, z, skip=0.0, pitch=4.1, w=1.4):
    """Joist-end corbels under a jetty: wall face y_wall, jetty front y_out, slab bottom z."""
    out = []
    for x in np.arange(-TX + 2.0, TX - 1.0, pitch):
        if abs(x) < skip:
            continue
        out.append(prism([(y_wall + 0.2, z - 2.2), (y_wall + 0.2, z + 0.01), (y_out, z + 0.01)], x - w / 2, x + w / 2))
    return out


def _oriel(zb, zt):
    """Canted oriel bay on the first-storey front: 45-degree corbel, leaded panes, lead roof."""
    yf, yo = TYF[1], TYF[1] - 3.5
    poly = [(-10.5, yf + 0.4), (-10.5, yf), (-7.0, yo), (7.0, yo), (10.5, yf), (10.5, yf + 0.4)]
    body = prism(poly, zb, zt, A=EYE)
    corbel = Manifold.batch_hull([prism(poly, zb - 0.01, zb + 0.01, A=EYE),
                                  box(-10.5, 10.5, yf, yf + 0.4, zb - 3.9, zb - 3.88)])
    roof = Manifold.batch_hull([prism(poly, zt - 0.01, zt, A=EYE), box(-10.5, 10.5, yf, yf + 0.4, zt + 3.6, zt + 3.61)])
    mw = fdm_pick(0.8, 1.0)
    za, zc = zb + 2.4, zt - 2.4
    zm = (za + zc) / 2
    front = D(box(-5.0, 5.0, yo - 1, yo + 0.8, za, zc),
              [box(x - mw / 2, x + mw / 2, yo - 2, yo + 2, za, zc) for x in (-1.7, 1.7)] +
              [box(-6, 6, yo - 2, yo + 2, zm - mw / 2, zm + mw / 2)])
    cuts = [front]
    for s in (-1, 1):
        c = D(box(-1.3, 1.3, -1, 0.8, za, zc), [box(-2, 2, -2, 2, zm - mw / 2, zm + mw / 2)])
        cuts.append(c.rotate((0, 0, -45 * s)).translate((s * 8.75, yf - 1.75, 0)))
    sill = Manifold.batch_hull([prism(poly, zb - 0.01, zb + 1.2, A=EYE).scale((1.04, 1.0, 1.0)).translate((0, -0.3, 0)),
                                prism(poly, zb - 0.9, zb - 0.89, A=EYE)])
    return U([D(U([body, corbel]), cuts), roof, sill])


def town_first(rng):
    yf, yb = TYF[1], TYB
    d = yb - yf
    yc = (yf + yb) / 2
    h = TZ2 - TZ1
    faces = {"front": [win("window", s * 17.0, 9.0, 5.0, 11.0) for s in (-1, 1)],
             "right": [win("window", 0.0, 9.0, 6.0, 11.0)], "left": [win("window", 0.0, 9.0, 6.0, 11.0)],
             "back": [win("window", 0.0, 9.0, 6.0, 11.0)]}
    w = walls(2 * TX, d, h, faces, "timber", rng).translate((0, yc, TZ1))
    w = D(w, [floorboards(2 * TX, d, FLOOR).translate((0, yc, TZ1))])
    lip = lip_frame(2 * TX, TYB - TYF[0], TZ1 + 0.01, 3.01).translate((0, (TYF[0] + TYB) / 2, 0))
    zf = TZ1 + FLOOR
    parts = [w, lip, _oriel(TZ1 + 7.0, TZ2 - 4.6)] + _joists(TYF[0], yf, TZ1)
    parts += [table(-8.0, 8.0, zf, 10.0, 6.0, 7.0), stool(-15.0, 8.0, zf), stool(-1.0, 8.0, zf)]
    cut, curb = _hatch(zf)
    parts.append(_dresser(-19.0, -8.0, TYB - T, zf))
    return D(U(parts), [cut]) + curb


def _dresser(x0, x1, yw, z, depth=3.0):
    """Dresser against the wall y = yw: a cupboard (two panelled doors), a shelved plate rack above
    with plates standing on edge."""
    ya = yw - depth
    body = box(x0, x1, ya, yw + 0.01, z - 0.4, z + 7.0)
    xm = (x0 + x1) / 2
    body = D(body, [box(a + 0.7, b - 0.7, ya - 1, ya + 0.3, z + 1.0, z + 6.0) for a, b in ((x0, xm), (xm, x1))])
    top = box(x0 - 0.3, x1 + 0.3, ya - 0.3, yw + 0.01, z + 6.99, z + 7.8)
    rack = box(x0, x1, yw - 1.4, yw + 0.01, z + 7.79, z + 15.0) - box(x0 + 0.8, x1 - 0.8, yw - 2, yw - 0.6, z + 8.6, z + 14.2)
    shelf_ = box(x0 + 0.79, x1 - 0.79, yw - 1.4, yw - 0.59, z + 11.2, z + 11.2 + fdm_pick(0.6, 1.0))
    pt = fdm_pick(0.7, 0.9)
    plates = []
    for zb in (z + 8.6, z + 11.2 + fdm_pick(0.6, 1.0)):
        for x in np.arange(x0 + 2.0, x1 - 1.4, 2.4):
            plates.append(cyl_y(x, zb + 1.0, 1.1, yw - 0.6 - pt, yw - 0.59, config.seg(24)))
    return U([body, top, rack, shelf_] + plates)


def town_second(rng):
    yf, yb = TYF[2], TYB
    d = yb - yf
    yc = (yf + yb) / 2
    h = TZ3 - TZ2
    faces = {"front": [win("window", u, 8.5, 5.0, 10.0) for u in (-13.0, 0.0, 13.0)],
             "right": [win("window", 0.0, 8.5, 6.0, 10.0)], "left": [win("window", 0.0, 8.5, 6.0, 10.0)],
             "back": [win("window", -8.0, 8.5, 6.0, 10.0)]}
    w = walls(2 * TX, d, h, faces, "timber", rng).translate((0, yc, TZ2))
    w = D(w, [floorboards(2 * TX, d, FLOOR).translate((0, yc, TZ2))])
    lip = lip_frame(2 * TX, TYB - TYF[1], TZ2 + 0.01, 3.01).translate((0, (TYF[1] + TYB) / 2, 0))
    zf = TZ2 + FLOOR
    parts = [w, lip] + _joists(TYF[1] - 0.6, yf, TZ2, skip=11.8)
    parts += [bed(6.0, 16.0, 4.0, TYB - T, zf), chest(-18.0, -10.0, TYB - T - 4.0, TYB - T, zf)]
    xi = TX - T
    # washstand on the left wall below the window: stand, basin, jug
    parts += [box(-xi - 0.01, -xi + 3.0, -6.0, -1.6, zf - 0.4, zf + 6.0),
              cyl(-xi + 1.6, -4.4, zf + 5.99, 1.2, 0.8, config.seg(24)) - cyl(-xi + 1.6, -4.4, zf + 6.4, 0.8, 1, config.seg(24)),
              cyl(-xi + 1.5, -2.4, zf + 5.99, 0.6, 1.8, config.seg(16)), cyl(-xi + 1.5, -2.4, zf + 7.0, 0.75, 0.9, config.seg(16))]
    # wardrobe on the right wall near the front: carcass, two doors, a cornice
    wd = box(xi - 3.4, xi + 0.01, -18.0, -9.0, zf - 0.4, zf + 15.0)
    wd = D(wd, [box(xi - 4, xi - 3.1, y + 0.7, y + 3.8, zf + 1.0, zf + 13.6) for y in (-18.0, -13.5)])
    parts += [wd, box(xi - 3.8, xi + 0.01, -18.4, -8.6, zf + 14.99, zf + 15.8)]
    return U(parts)


def _dormer(e, hw, half=23.0):
    """Gabled dormer on the local -y slope of a 45-degree gable roof (ridge along local x) whose
    shell is 2*half deep: front face at local y = -(half - 6), centred on local x = e."""
    yf = -(half - 6.0)
    keep = prism([(-half - 3, hw - 3), (0.0, hw + half), (0.0, hw + 80), (-half - 3, hw + 80)], -60, 60)
    body = box(e - 4.0, e + 4.0, yf, -6.0, hw + 6.3, hw + 14.0) ^ keep
    gable = xz_prism([(e - 4.6, hw + 13.9), (e + 4.6, hw + 13.9), (e, hw + 18.5)], yf - 0.6, -6.0)
    m = fdm_pick(0.5, 0.5)
    rec = box(e - 2.2, e + 2.2, yf - 1, yf + 1.2, hw + 7.6, hw + 12.8)
    bars = [box(e - m, e + m, yf - 0.2, yf + 1.3, hw + 7.6, hw + 12.8),
            box(e - 2.2, e + 2.2, yf - 0.2, yf + 1.3, hw + 10.2 - m, hw + 10.2 + m)]
    sill = box(e - 3.0, e + 3.0, yf - 1.0, yf + 0.01, hw + 6.8, hw + 7.6)
    return U([D(U([body, gable]), [rec])] + bars + [sill])


def town_roof(rng):
    gw = [win("window", 0.0, TZ3 + 3.0, 6.0, 10.0)]
    # gable_roof puts the ridge along x: build it with w = depth, d = width, then turn it
    r, _ = gable_roof(TYB - TYF[2], 2 * TX, TZ3, rng, pitch=45.0, kind="slate", oe=1.8, og=0.6,
                      gable="timber", gable_ops=gw, chimney=(10.0, 9.0, 5.0))
    dorm = _dormer(-6.0, TZ3)
    r = U([r, dorm, dorm.mirror((0, 1, 0))])
    return r.rotate((0, 0, 90)).translate((0, (TYF[2] + TYB) / 2, 0))


@make_room(("ground", "first"), ("first", "second"))
def townhouse(seed=214):
    """Grand Townhouse (#214), 2x2. See the module docstring."""
    rng = np.random.default_rng(seed)
    return {"ground": town_ground(rng), "first": town_first(rng), "second": town_second(rng), "roof": town_roof(rng)}


townhouse.open_view = (("second", "roof"), ("first", "second", "roof"))   # first storey and shop (the sheet holds two pairs)
townhouse.open_el = 60.0


# ================================================================== Row-House Terrace (#215)
RXS = (-36.9, -12.3, 12.3, 36.9)        # house boundaries
RYF, RYB = -10.0, 11.4
RYC = (RYF + RYB) / 2
RZ1 = 39.0                              # ground-storey top
RZS = ZG + 3.0                          # raised ground floor (stoop top)
EAVE = (70.0, 64.0, 74.0)               # upper-storey tops of houses A, B, C
DOOR_U = (-4.5, 3.5, 0.0)


def _rustic(L, z0, z1, rng, parity=0):
    """Banded rustication: long, tall blocks with deep, wide joints."""
    return stone_texture(L, z0, z1, rng, parity=parity, course=(4.3, 4.5), length=(8.0, 11.0),
                         gap=fdm_pick(0.7, 0.9), proud=(0.4, 0.5), quoins=False)


def _scored(L, z0, z1, rng, course=3.6):
    """Scored stucco: even, flush-looking blocks (0.12 mm proud) with narrow joints, as if lined
    out in the render; separate blocks, so openings drop whole blocks."""
    return stone_texture(L - 3.4, z0, z1, rng, course=(course, course), length=(7.2, 7.2),
                         gap=fdm_pick(0.35, 0.55), proud=(0.12, 0.12), quoins=False)


def _strips(x0, x1, z0, z1):
    """Pilaster strips at both ends of a house front (y = RYF)."""
    return [box(x0, x0 + 1.8, RYF - 0.6, RYF + 0.01, z0, z1), box(x1 - 1.8, x1, RYF - 0.6, RYF + 0.01, z0, z1)]


def _stoop(x):
    parts = []
    for k in range(3):
        parts.append(box(x - 5.0, x + 5.0, RYF - (3 - k) * 0.85, RYF + 0.01, ZG - 0.4, ZG + (k + 1) * 1.0))
    pr = fdm_pick(0.55, 0.6)
    rr = fdm_pick(0.5, 0.55)
    for s in (-1, 1):
        xx = x + s * 4.3
        y_a, y_b = RYF - 1.75, RYF - 0.45
        za, zb = ZG + 1.0, ZG + 3.0
        parts.append(cyl(xx, y_a, za - 0.01, pr, 6.5, config.seg(16)))
        parts.append(Manifold.sphere(0.9, config.seg(16)).translate((xx, y_a, za + 6.9)))
        parts.append(cyl(xx, y_b, zb - 0.01, pr, 6.5, config.seg(16)))
        parts.append(rod((xx, y_a, za + 6.0), (xx, y_b, zb + 6.0), rr, config.seg(16)))
        parts.append(cyl(xx, (y_a + y_b) / 2, ZG + 1.99, rr, 6.0, config.seg(16)))
    return U(parts)


def _column_door(u, z0, h):
    """Face-local engaged columns and a coved entablature round a square-headed door at u."""
    cr = 1.2
    parts = []
    for s in (-1, 1):
        x = u + s * 7.4
        parts.append(cyl(x, -1.1, z0 - 0.01, cr, h + 0.02, config.seg(24)))
        parts.append(box(x - 1.7, x + 1.7, -2.6, 0.3, z0 - 0.01, z0 + 1.2))
        parts.append(Manifold.batch_hull([box(x - 1.2, x + 1.2, -2.3, 0.1, z0 + h - 1.2, z0 + h - 1.19),
                                          box(x - 1.8, x + 1.8, -2.6, 0.3, z0 + h - 0.01, z0 + h)]))
    za = z0 + h
    parts.append(prism([(0.3, za - 2.9), (0.3, za + 2.4), (-2.6, za + 2.4), (-2.6, za), (0.0, za - 2.6)], u - 9.4, u + 9.4))
    parts.append(prism([(0.3, za + 2.4), (-2.6, za + 2.4), (-1.4, za + 3.6), (0.3, za + 3.6)], u - 9.4, u + 9.4))
    return U(parts)


def _balconette(u, zb):
    """Face-local balconette under a window: slab on a 45-degree cove, turned balusters, rail."""
    br = fdm_pick(0.5, 0.55)
    parts = [box(u - 4.0, u + 4.0, -2.2, 0.3, zb - 1.0, zb), cove(u - 4.0, u + 4.0, zb - 1.0, 2.2),
             box(u - 4.0, u + 4.0, -2.2, -1.1, zb + 4.0, zb + 5.0)]
    parts += [box(u + s * 4.0 - (1.0 if s > 0 else 0.0), u + s * 4.0 + (0.0 if s > 0 else 1.0), -2.2, 0.3, zb - 0.01, zb + 5.0)
              for s in (-1, 1)]
    for x in np.linspace(u - 2.8, u + 2.8, 5):
        parts.append(cyl(x, -1.65, zb - 0.01, br, 4.02, config.seg(24)))
        parts.append(Manifold.sphere(br + 0.25, config.seg(16)).translate((x, -1.65, zb + 2.0)))
    return U(parts)


def _pediment(u, zt, w):
    """Face-local triangular pediment over a window lintel top zt."""
    return xz_prism([(u - w / 2, zt - 0.01), (u + w / 2, zt - 0.01), (u + w / 2, zt + 1.0), (u, zt + 1.0 + w * 0.28),
                     (u - w / 2, zt + 1.0)], -0.9, 0.3)


def row_base(rng):
    hy = 12.7
    parts = [plate(38.1, hy, rng, size=3.0)]
    win_lo = lambda u: win("window", u, ZG + 15.0, 5.0, 11.0)
    house_ops = [
        {"front": [win("arch_door", DOOR_U[0], RZS, 8.0, 30.5), win_lo(6.0)], "back": [win_lo(0.0)],
         "left": [win_lo(0.0)]},
        {"front": [win("door", DOOR_U[1], RZS, 8.0, 30.5), win_lo(-6.0)], "back": [win_lo(0.0)]},
        {"front": [win("door", DOOR_U[2], RZS, 8.0, 30.5)], "back": [win_lo(0.0)], "right": [win_lo(0.0)]},
    ]
    for k in range(3):
        x0, x1 = RXS[k], RXS[k + 1]
        faces = ["front", "back"] + (["left"] if k == 0 else []) + (["right"] if k == 2 else [])
        if k == 1:
            tex = lambda f, L, i: _rustic(L, ZG, RZ1, rng, parity=i % 2)
        else:
            tex = lambda f, L, i: ashlar_face(L, ZG, RZ1, rng, parity=i % 2, quoins=False)
        parts.append(faced_shell(x0, x1, RYF, RYB, ZG - 0.4, RZ1, ZG, house_ops[k], tex, faces=faces))
        fl = box(x0 + T, x1 - T, RYF + T, RYB - T, ZG - 0.4, RZS)
        parts.append(D(fl, flag_joints(x0 + T, x1 - T, RYF + T, RYB - T, RZS, rng, size=4.0)))
        parts += _strips(x0, x1, ZG - 0.4, RZ1)
        xc = (x0 + x1) / 2
        parts.append(_stoop(xc + DOOR_U[k]))
        parts.append(hearth(xc + (-4.0 if k != 1 else 4.0), RYB - T, RZS))
        tx = xc + (3.0 if k != 1 else -4.0)
        parts.append(table(tx, -1.0, RZS, 7.0, 5.0, 6.5))
        parts += [stool(tx - 2.0, 3.4, RZS), stool(tx + 2.0, 3.4, RZS)]
        sx0, sx1 = (xc + 3.0, x1 - T) if k != 1 else (x0 + T, xc - 3.0)       # wall shelf beside the back window
        parts.append(shelf(sx0, sx1, RYB - T, RZS + 14.0))
        parts += [jar(x, RYB - T - 1.1, RZS + 15.0, r=0.8, h=2.0) for x in np.arange(sx0 + 1.2, sx1 - 0.6, 2.2)]
        # door leaf standing open inward, hinged on the jamb away from the window
        dx = xc + DOOR_U[k]
        lt = fdm_pick(1.0, 1.3)
        xa, xb = (dx - 4.5, dx - 4.0 + lt) if k != 1 else (dx + 4.0 - lt, dx + 4.5)
        zl = RZS + (26.5 if k == 0 else 30.0)
        leaf = box(xa, xb, RYF + T - 0.8, RYF + T + 8.0, RZS - 0.01, zl)
        xg = xb - 0.01 if k != 1 else xa - fdm_pick(0.3, 0.5) + 0.01                        # plank joints on the room side
        leaf = D(leaf, [box(xg, xg + fdm_pick(0.3, 0.5), y, y + fdm_pick(0.3, 0.5), RZS + 0.5, zl - 0.5)
                        for y in np.arange(RYF + T + 1.8, RYF + T + 7.4, 2.0)])
        parts.append(leaf)
    parts.append(face_xf(_column_door(DOOR_U[2], RZS, 30.5), "front", RXS[2], RXS[3], RYF, RYB))
    parts += _downpipes(ZG - 0.01, RZ1, None)
    return U(parts)


PIPE_X = (RXS[1] - 1.3, RXS[2] + 1.3)    # downpipes on the back face, just inside houses A and C


def _downpipes(z0, z1, xs, hopper=False):
    """Cast downpipes on the back face (y = RYB) between z0 and z1, with brackets every 9 mm and,
    at the top of the upper storeys, a hopper head."""
    r = fdm_pick(0.65, 0.75)
    yc = RYB + r - fdm_pick(0.2, 0.25)
    out = []
    for x in (xs if xs is not None else PIPE_X):
        out.append(cyl(x, yc, z0, r, z1 - z0, config.seg(16)))
        if not config.FDM:
            out += [cyl(x, yc, zz, r + 0.3, 0.6, config.seg(16)) ^ box(x - 2, x + 2, RYB - 0.1, RYB + 1.2, zz - 1, zz + 1)
                    for zz in np.arange(z0 + 5.0, z1 - 2.0, 9.0)]
        if hopper:
            out.append(Manifold.batch_hull([box(x - 1.1, x + 1.1, RYB - 0.2, RYB + 1.2, z1 - 3.2, z1 - 0.6),
                                            cyl(x, yc, z1 - 5.0, r, 0.01, config.seg(16))]))
    return out


def row_upper(k, rng):
    x0, x1 = RXS[k], RXS[k + 1]
    xc = (x0 + x1) / 2
    zt = EAVE[k]
    z1 = RZ1
    wu = lambda u, w=5.0, h=12.0, kind="window": win(kind, u, z1 + 9.0, w, h)
    if k == 0:
        ops = {"front": [wu(-5.0), wu(5.0)], "back": [wu(0.0)], "left": [wu(0.0)]}
        tex = lambda f, L, i: ashlar_face(L, z1, zt, rng, parity=i % 2, quoins=False)
        faces = ["front", "back", "left"]
    elif k == 1:
        ops = {"front": [win("window", -5.0, z1 + 7.0, 5.0, 11.0), win("window", 5.0, z1 + 7.0, 5.0, 11.0)],
               "back": [win("window", 0.0, z1 + 7.0, 5.0, 11.0)]}
        tex = lambda f, L, i: _scored(L, z1 + 3.0, zt - 1.6, rng)
        faces = ["front", "back"]
    else:
        ops = {"front": [win("arch", u, z1 + 10.0, 3.8, 16.0) for u in (-7.5, 0.0, 7.5)],
               "back": [wu(0.0)], "right": [wu(0.0)]}
        tex = lambda f, L, i: ashlar_face(L, z1, zt, rng, parity=i % 2, quoins=False)
        faces = ["front", "back", "right"]
    shell = faced_shell(x0, x1, RYF, RYB, z1, zt, z1 + FLOOR, ops, tex, faces=faces)
    shell = D(shell, [floorboards(x1 - x0, RYB - RYF, FLOOR).translate((xc, RYC, z1))])
    lip = lip_frame(x1 - x0, RYB - RYF, z1 + 0.01, 3.01).translate((xc, RYC, 0))
    parts = [shell, lip] + _strips(x0, x1, z1, zt)
    fx = lambda m: face_xf(m, "front", x0, x1, RYF, RYB)
    hw = (x1 - x0) / 2
    parts.append(fx(cornice(-hw, hw, zt, out=1.2, h=1.4)))
    if k == 1:
        parts.append(fx(cornice(-hw, hw, z1 + 2.4, out=0.7, h=1.2)))
        for u in (-5.0, 5.0):
            parts.append(fx(_pediment(u, z1 + 7.0 + 11.0 + 2.6, 9.4)))
            parts.append(fx(_balconette(u, z1 + 6.0)))
    zf = z1 + FLOOR
    parts.append(bed(xc - 9.4, xc - 2.4, RYF + T + 1.0, RYB - T, zf))
    parts.append(chest(xc + 2.0, xc + 8.0, RYB - T - 3.6, RYB - T, zf, h=3.4))
    parts.append(table(xc + 6.0, -4.6, zf, 3.4, 3.0, 5.4))                                  # side table, candle
    parts += [cyl(xc + 6.0, -4.6, zf + 5.39, 0.8, 0.5, config.seg(16)), cyl(xc + 6.0, -4.6, zf + 5.88, fdm_pick(0.4, 0.5), 1.6, config.seg(12))]
    parts.append(stool(xc + 6.0, -0.8, zf))
    if k != 1:                                                                              # downpipe to the higher eave
        parts += _downpipes(z1, zt, [PIPE_X[0] if k == 0 else PIPE_X[1]], hopper=True)
    return U(parts)


def _crow_steps(x0, x1, zt, y0, y1, rng, front):
    """Crow-stepped gable wall over a front-gabled 45-degree roof on a house x0..x1 with eaves at zt."""
    hw = (x1 - x0) / 2
    xc = (x0 + x1) / 2
    tv = T / np.cos(np.radians(45.0))
    ws = hw / 5.0
    steps = []
    for i in range(5):
        top = zt + (i + 1) * ws + tv + 1.0 + (1.6 if i == 4 else 0.0)
        a, b = hw - (i + 1) * ws, hw - i * ws
        if i == 4:
            steps.append(box(xc - b, xc + b, y0, y1, zt - 0.01, top))
        else:
            steps += [box(xc + a, xc + b, y0, y1, zt - 0.01, top), box(xc - b, xc - a, y0, y1, zt - 0.01, top)]
    wall = U(steps)
    if front:
        tex = ashlar_face(x1 - x0, zt, zt + hw + tv + 4.0, rng, quoins=False)
        tex = face_xf(tex, "front", x0, x1, y0, y1) ^ U([s.translate((0, -1.0, 0)) for s in steps] + steps)
        tex = tex ^ box(x0 + 0.01, x1 - 0.01, y0 - 1, y0 + 0.5, zt, zt + 40)
        caps = []
        for s in steps:
            bx0, by0, bz0, bx1, by1, bz1 = s.bounding_box()
            caps.append(Manifold.batch_hull([box(bx0, bx1, y0 - 0.0, y1, bz1 - 0.8, bz1 - 0.79),
                                             box(bx0, bx1, y0 - 0.6, y1, bz1 - 0.01, bz1 + 0.4)]))
        zo = zt + 6.5
        ring = cyl_y(xc, zo, 3.6, y0 - 0.6, y0 + 0.3, config.seg(48)) - cyl_y(xc, zo, 2.4, y0 - 1, y0 + 1, config.seg(48))
        wall = D(U([wall, tex, ring] + caps), [cyl_y(xc, zo, 2.4, y0 - 2, y1 + 6, config.seg(48))])
        mf = fdm_pick(0.8, 1.0)
        wall = U([wall, box(xc - mf / 2, xc + mf / 2, y0 + 0.6, y0 + 1.6, zo - 2.5, zo + 2.5),
                  box(xc - 2.5, xc + 2.5, y0 + 0.6, y0 + 1.6, zo - mf / 2, zo + mf / 2)])
    return wall


def row_roof(k, rng):
    x0, x1 = RXS[k], RXS[k + 1]
    xc = (x0 + x1) / 2
    zt = EAVE[k]
    W, Dp = x1 - x0, RYB - RYF
    if k == 0:
        r, info = gable_roof(Dp, W, zt, rng, pitch=45.0, kind="slate", oe=0.0, og=0.0, gable="none",
                             chimney=(4.0, 4.0, 4.0))                      # over the hearth (world x = xc - 4)
        r = trim_eave(r, W, zt, fdm_pick(0.9, 1.4))
        r = r.rotate((0, 0, 90)).translate((xc, RYC, 0))
        cw = _crow_steps(x0, x1, zt, RYF, RYF + T, rng, front=True)
        bw = _crow_steps(x0, x1, zt, RYB - T, RYB, rng, front=False)
        return U([r, cw, bw])
    if k == 1:
        gw = [win("round", 0.0, zt + 4.0, 5.0, 5.0)]
        r, info = gable_roof(Dp, W, zt, rng, pitch=45.0, kind="slate", oe=0.0, og=0.6, gable="none", gable_ops=gw,
                             chimney=(4.0, -4.0, 4.0))                     # over the hearth (world x = xc + 4)
        r = trim_eave(r, W, zt, fdm_pick(0.9, 1.4))
        r = r.rotate((0, 0, 90)).translate((xc, RYC, 0))
        top = info["ridge_top"]
        fin = U([box(xc - 1.2, xc + 1.2, RYF - 0.6, RYF + 1.8, top - 1.0, top + 1.0),
                 Manifold.sphere(1.5, config.seg(24)).translate((xc, RYF + 0.6, top + 2.3))])
        coping = []
        for s in (-1, 1):
            coping.append(xz_prism([(xc, top - 0.2), (xc + s * W / 2, zt + 0.0), (xc + s * W / 2, zt + 1.2),
                                    (xc, top + 1.0)], RYF - fdm_pick(0.6, 0.8), RYF + fdm_pick(0.01, 0.3)))  # FDM (#1126): 1.1 mm deep, so not a fin
        return U([r, fin] + coping)
    r, info = gable_roof(W, Dp, zt, rng, pitch=45.0, kind="slate", oe=0.0, og=0.0, gable="stone",
                         chimney=(-4.0, 4.0, 4.0))                         # over the hearth, back slope
    r = trim_eave(r, Dp, zt, fdm_pick(0.9, 1.4))
    dorm = _dormer_c(zt).translate((xc, RYC, 0))
    r = U([r.translate((xc, RYC, 0)), dorm])
    # balustraded parapet along the front
    y0, y1 = RYF, RYF + 1.6
    br = fdm_pick(0.55, 0.6)
    par = [box(x0, x1, y0, y1, zt - 0.01, zt + 4.5),
           box(x0, x1, y0 - 0.2, y1 + 0.2, zt + 8.5, zt + 9.7)]
    par += [box(x, x + 2.0, y0, y1, zt - 0.01, zt + 9.7) for x in (x0, x1 - 2.0, xc - 1.0)]
    for x in list(np.arange(x0 + 3.2, xc - 1.6, 1.9)) + list(np.arange(xc + 2.2, x1 - 2.4, 1.9)):
        par.append(cyl(x, (y0 + y1) / 2, zt + 4.49, br, 4.02, config.seg(16)))
    return U([r] + par)


def _dormer_c(hw):
    """Gabled dormer with a round-headed window on the front slope of roof C (local frame:
    house centre at the origin, depth 22, 45-degree pitch)."""
    half = (RYB - RYF) / 2
    yf = -5.0
    keep = prism([(-half - 3, hw - 3 + 0.0), (0.0, hw + half), (0.0, hw + 80), (-half - 3, hw + 80)], -60, 60)
    body = box(-3.0, 3.0, yf, 0.0, hw + (half + yf) + 0.3, hw + 11.0) ^ keep
    gable = xz_prism([(-3.5, hw + 10.9), (3.5, hw + 10.9), (0.0, hw + 14.4)], yf - 0.5, 0.0)
    rec = box(-1.6, 1.6, yf - 1, yf + 1.2, hw + 6.4, hw + 8.8) + cyl_y(0, hw + 8.8, 1.6, yf - 1, yf + 1.2)
    m = fdm_pick(0.5, 0.5)
    bar = box(-m, m, yf - 0.2, yf + 1.3, hw + 6.4, hw + 10.4)
    return U([D(U([body, gable]), [rec]), bar])


@make_room(("base", "upper_c"))
def row_houses(seed=215):
    """Row-House Terrace (#215), 3x1. See the module docstring."""
    rng = np.random.default_rng(seed)
    out = {"base": row_base(rng)}
    for k, n in enumerate("abc"):
        out["upper_" + n] = row_upper(k, rng)
    for k, n in enumerate("abc"):
        out["roof_" + n] = row_roof(k, rng)
    return out


row_houses.open_view = (("roof_a", "roof_b", "roof_c"),
                        ("upper_a", "upper_b", "upper_c", "roof_a", "roof_b", "roof_c"))
row_houses.open_el = 60.0

CAPITAL_HOUSES = {
    "capital_townhouse": ("Grand Townhouse", (2, 2), townhouse),
    "capital_row_houses": ("Row-House Terrace", (3, 1), row_houses),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/capital_houses.py",
#  "items": [
#   {"id": "village:capital_row_houses", "name": "Row-House Terrace", "kind": "building", "grid_w": 3, "grid_h": 1, "preview": "dnd-minis/previews/village/capital_row_houses.jpg", "function": "row_houses",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["capital"]}},
#   {"id": "village:capital_townhouse", "name": "Grand Townhouse", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/capital_townhouse.jpg", "function": "townhouse",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["capital"]}}
#  ]}
# ///
