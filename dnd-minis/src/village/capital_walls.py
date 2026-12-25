"""Royal Capital (#211, #212): curtain walls, wall tower and castle gatehouse.

Three buildings on the 25.4 mm grid that line up along a wall run (front = -Y, Z up, mm).
The wall-walk top is Z_WALK = 40 everywhere, so wall segments, towers and the gatehouse chain
together, locked by separate dog-bone clips that sit in half-sockets at the segment ends.

`capital_curtain_wall` (3x1) - two prints:
    wall         - a 75.9 mm run of dressed-ashlar wall with a battered plinth, a proud cornice under
                   the walk, a flagstone wall-walk 23 mm wide behind a crenellated outer parapet
                   and three blind cross arrow loops in dressed frames. Half dog-bone sockets
                   in the walk at both ends.
    clip         - the loose dog-bone clip, shown lying on the walk; it fills the two sockets of
                   abutting pieces.

`capital_wall_tower` (2x2) - three prints:
    tower        - a 38 mm round ashlar tower, 76 mm tall, on a battered plinth, with an open
                   32 mm bore (a 25 mm base stands inside), flagstone floor at wall-walk height,
                   a corbelled cornice, blind arrow loops, through loops into the chamber and two
                   arched doorways from the wall-walks of the two 25 mm wall stubs that run off
                   left and right along the front row.
    roof         - removable slate cone on a 45-degree eave with a lead finial; a plug locates it in
                   the bore.
    clip         - the dog-bone clip.

`capital_gatehouse` (3x2) - four prints:
    gate         - a plate with a cobbled road through a 28 mm arched passage in a 60 mm wide
                   gate block, ashlar with quoins, a voussoir arch ring with keystone on both
                   faces, a carved string course and a royal crest (a shield bearing a tower) over
                   the front arch, chain eye bolts, drawbridge hinge blocks with open pin notches,
                   a portcullis slot and a roof recess. Wall stubs run off both sides at the back
                   row so curtain walls line up.
    portcullis   - an iron-shod grid with spiked feet and a heavy top beam; drops into the slot.
    drawbridge   - a plank leaf with iron straps, hinge pegs and chain eyes, raised against the
                   front arch (the pegs sit in the hinge blocks on the plate).
    roof         - the removable battlemented roof platform: a flagstone deck with a crenellated
                   parapet on pointed-arch machicolations along the front and both sides (open
                   slots between the corbels), a windlass over the portcullis slot, a plank hatch
                   and a plug that drops into the recess.

Frame: x across, y along the road, z up; everything stays inside its footprint box."""
import math

import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village.capital_kit import ZG, Z_WALK, ashlar_face, round_ashlar, round_parapet, conical_roof, walk_socket, dogbone
from village.mtn_gatehouse import crenellate, crenel_cuts, flag_joints, face_xf, arrow_loop, BREAST, MERLON, CW
from village.vkit import CLEAR, T, G, U, D, box, cyl, cyl_x, cyl_y, prism, _planks

XZ = [[1, 0, 0], [0, 0, -1], [0, 1, 0]]       # (a, b, e) -> (x = a, y = -e, z = b): profile in XZ, extruded along y


def xz_prism(poly, y0, y1):
    return prism(poly, -y1, -y0, A=XZ)


def wall_run(x0, x1, yc, rng, sockets=(True, True), loops=(), cornice=True):
    """Straight wall x0..x1, centre line y = yc, from z = 0 to the walk Z_WALK (see module doc)."""
    L = x1 - x0
    xm = (x0 + x1) / 2
    body = box(x0, x1, yc - 12.4, yc + 12.4, 0, Z_WALK)
    plinth = Manifold.batch_hull([box(x0, x1, yc - 12.6, yc + 12.6, 0, 4.0),
                                  box(x0, x1, yc - 12.4, yc + 12.4, 4.2, 4.21)])
    front = ashlar_face(L, 4.2, Z_WALK, rng, parity=0, quoins=False)
    back = ashlar_face(L, 4.2, Z_WALK, rng, parity=1, quoins=False)
    adds, cuts, clears = [], [], []
    for u in loops:
        fr, ct, cl = arrow_loop(u, 16.0)
        adds.append(face_xf(fr, "front", x0, x1, yc - 12.4, yc + 12.4))
        cuts.append(face_xf(ct, "front", x0, x1, yc - 12.4, yc + 12.4))
        clears.append(cl)
    front = D(front, clears)
    tex = [face_xf(front, "front", x0, x1, yc - 12.4, yc + 12.4),
           face_xf(back, "back", x0, x1, yc - 12.4, yc + 12.4)]
    k = max(1, round(L / 9.0))
    par = crenellate(x0, x1, yc - 12.4, yc - 12.4 + 1.8, Z_WALK - 0.01, k, along="x")
    cornice_m = prism([(yc - 12.4, Z_WALK - 2.25), (yc - 12.4, Z_WALK - 1.0), (yc - 12.65, Z_WALK - 1.0),
                     (yc - 12.65, Z_WALK - 2.0)], x0, x1)
    m = U([body, plinth] + tex + adds + [par] + ([cornice_m] if cornice else []))
    cuts += flag_joints(x0 + 0.5, x1 - 0.5, yc - 12.4 + 1.8, yc + 12.4 - 0.5, Z_WALK, rng, size=5.0)
    if sockets[1]:
        cuts.append(walk_socket(x1, +1, yc + 1.0))
    if sockets[0]:
        cuts.append(walk_socket(x0, -1, yc + 1.0))
    return D(m, cuts)


# ------------------------------------------------------------------ curtain wall
def curtain_wall(seed=212):
    """Curtain Wall (#212), 3x1: the wall run and a loose clip."""
    rng = np.random.default_rng(seed)
    wall = wall_run(-37.95, 37.95, 0.0, rng, loops=(-24.0, 0.0, 24.0))
    wall = wall ^ box(-38.1, 38.1, -12.7, 12.7, -1, 100)
    return {"wall": wall, "clip": dogbone(x=0.0, y=1.0, z=Z_WALK + 0.01)}


# ------------------------------------------------------------------ wall tower
RT = 19.0
RI = RT - T
ZTT = Z_WALK + 36.0


def _loop_cut(r0, z0, ang, h=9.0):
    w = fdm_pick(1.2, 1.5)
    zc = z0 + h * 0.55
    c = U([box(r0, RT + 1.0, -w / 2, w / 2, z0, z0 + h), box(r0, RT + 1.0, -1.9, 1.9, zc - w / 2, zc + w / 2)])
    return c.rotate((0, 0, ang))


def wall_tower(seed=213):
    """Curtain Wall Tower (#212), 2x2."""
    rng = np.random.default_rng(seed)
    seg = config.seg(96)
    body = U([cyl(0, 0, 0, RT, ZTT, seg), cyl(0, 0, 0, RT + 1.0, 4.0, seg),
              Manifold.cylinder(1.0, RT + 1.0, RT, seg).translate((0, 0, 4.0))])
    body = D(body, round_ashlar(0, 0, RT, 5.0, ZTT, rng, course=fdm_pick(3.5, 5.0), block=fdm_pick(9.0, 18.0)))
    stubs = [wall_run(-25.25, 0.0, -12.7, rng, sockets=(True, False), cornice=False),
             wall_run(0.0, 25.25, -12.7, rng, sockets=(False, True), cornice=False)]
    m = U([body] + stubs)
    chamber = cyl(0, 0, Z_WALK, RI, ZTT - Z_WALK + 1, seg)
    cuts = [chamber]
    fl = cyl(0, 0, Z_WALK - 1, RI - 0.5, 3, seg)
    cuts += [c ^ fl for c in flag_joints(-RI, RI, -RI, RI, Z_WALK, rng, size=5.0)]
    for s in (1, -1):
        x0, x1 = sorted((s * 8.0, s * (RT + 1)))
        # the front jamb is cut square to the curved wall, or it would end in a 60-degree edge (#1410)
        yi = -math.sqrt(RI ** 2 - 8.0 ** 2)
        q = (RT + 1.5) / RI
        jamb = CrossSection([[(8.0, yi), (8.0, yi * q), (8.0 * q, yi * q)]]).extrude(40).translate((0, 0, Z_WALK - 1))
        cuts.append(box(x0, x1, -11.7 - 6, -11.7 + 6, Z_WALK, Z_WALK + 25) +
                    cyl_x(-11.7, Z_WALK + 25, 6.0, x0, x1) - (jamb if s > 0 else jamb.mirror((1, 0, 0))))
    for a in (90, 30, 150):
        cuts.append(_loop_cut(RT - 1.0, 15.0, a))
        cuts.append(_loop_cut(RI - 0.5, Z_WALK + 10, a))
    cuts.append(_loop_cut(RI - 0.5, Z_WALK + 14, -90))
    m = D(m, cuts)
    corn = U([Manifold.cylinder(1.2, RT, RT + 1.2, seg).translate((0, 0, ZTT - 5.2)),
              cyl(0, 0, ZTT - 4.0, RT + 1.2, 4.0, seg)])
    m = D(U([m, corn]), [chamber])
    return {"tower": m, "roof": conical_roof(0, 0, RT + 1.2, ZTT, 30.0, RI, rows=fdm_pick(3.2, 4.0)),
            "clip": dogbone(x=12.0, y=-11.7, z=Z_WALK + 0.01)}


wall_tower.open_view = (("roof",),)
wall_tower.open_el = 60.0

# ------------------------------------------------------------------ gatehouse
HX, HY = 38.1, 25.4
GX = 30.0
YF, YB = -18.0, 25.1
PW = 14.0
ZS = 24.0
ZB = 58.0
ZF = ZB + 3.0
SY = -12.0
PC_T = 1.6
MO = 3.4
PT = 1.8
PC_HW = PW - 0.4


def passage_region(grow, y0, y1):
    return box(-PW - grow, PW + grow, y0, y1, ZG - 1, ZS) + cyl_y(0, ZS, PW + grow, y0, y1, config.seg(128))


def plate(rng):
    base = Manifold.batch_hull([box(-HX, HX, -HY, HY, 0, ZG - 0.6),
                                box(-HX + 0.6, HX - 0.6, -HY + 0.6, HY - 0.6, ZG - 0.01, ZG)])
    parts = [base]
    W = PW + 2.0
    sw, sl, g = 2.9, 2.2, 0.45
    xs = np.arange(-W + 0.6, W - sw * 0.5, sw + g)
    xs = xs + (W - (xs[-1] + sw)) / 2
    row = 0
    for y in np.arange(-HY + 0.9, HY - 0.9 - sl, sl + g):
        off = (sw + g) / 2 if row % 2 else 0.0
        for x in xs:
            xa, xb = max(x + off - 0.3, -W + 0.5), min(x + off + sw - 0.3, W - 0.5)
            if xb - xa > 1.2:
                parts.append(Manifold.batch_hull([box(xa, xb, y, y + sl, ZG - 0.1, ZG + 0.15),
                                                  box(xa + 0.2, xb - 0.2, y + 0.2, y + sl - 0.2, ZG + 0.38, ZG + 0.4)]))
        row += 1
    return U(parts)


def voussoir(y0, y1, key, rng):
    seg = config.seg(128)
    ring = (cyl_y(0, ZS, PW + 4.0, y0, y1, seg) - cyl_y(0, ZS, PW, y0 - 1, y1 + 1, seg)) ^ \
        box(-PW - 5, PW + 5, y0 - 1, y1 + 1, ZS, ZS + PW + 5)
    gw = fdm_pick(0.35, 0.6)
    cuts = []
    for i in range(1, 13):
        a = 180.0 * i / 13
        cuts.append(box(PW - 0.5, PW + 5, y0 - 1, y1 + 1, -gw / 2, gw / 2).rotate((0, -a, 0)).translate((0, 0, ZS)))
    ring = D(ring, cuts)
    if key:
        ring = U([ring, box(-1.8, 1.8, y0 - 0.4, y1, ZS + PW - 0.5, ZS + PW + 5.0)])
    return ring


def crest():
    pts = [(-4.5, 54.0), (4.5, 54.0), (4.5, 49.0)]
    for th in np.linspace(0, math.pi / 2, 9)[1:-1]:
        pts.append((4.5 * math.cos(th), 49.0 - 3.5 * math.sin(th)))
    pts.append((0.0, 45.5))
    for th in np.linspace(math.pi / 2, 0, 9)[1:-1]:
        pts.append((-4.5 * math.cos(th), 49.0 - 3.5 * math.sin(th)))
    pts.append((-4.5, 49.0))
    shield = xz_prism(pts, YF - 0.6, YF + 0.01)
    tw = xz_prism([(-2.3, 48.5), (2.3, 48.5), (2.3, 51.5), (-2.3, 51.5)], YF - 1.0, YF - 0.59)
    tw = D(tw, [xz_prism([(c - 0.4, 51.0), (c + 0.4, 51.0), (c + 0.4, 51.6), (c - 0.4, 51.6)], YF - 1.1, YF - 0.8)
                for c in (-0.5, 0.5)])
    return U([shield, tw])


def gate(rng):
    parts = [plate(np.random.default_rng(int(rng.integers(1 << 30))))]
    blk = box(-GX, GX, YF, YB, ZG - 0.01, ZB)
    blk = D(blk, [passage_region(0.0, YF - 1, YB + 1) ^ box(-60, 60, -60, 60, ZG, 100)])
    tex = []
    stop = passage_region(4.2, -2, 1)
    for f, par in (("front", 0), ("back", 1)):
        t = ashlar_face(2 * GX, ZG, ZB - 4.0, rng, parity=par, quoins=True)
        t = D(t, [stop])
        tex.append(face_xf(t, f, -GX, GX, YF, YB))
    for f in ("left", "right"):
        t = ashlar_face(YB - YF, ZG, ZB - 4.0, rng, parity=0, quoins=False)
        tex.append(face_xf(t, f, -GX, GX, YF, YB))
    vous = [voussoir(YF - 0.6, YF + 0.01, True, rng), voussoir(YB - 0.01, YB + 0.3, False, rng)]
    sc = prism([(YF, 43.0), (YF, 45.0), (YF - 0.8, 45.0), (YF - 0.8, 43.8)], -GX, GX)
    chev = [xz_prism([(x - 0.6, 45.1), (x + 0.6, 45.1), (x, 44.0)], YF - 0.9, YF - 0.5)
            for x in np.arange(-GX + 2.0, GX - 1.5, 3.0)]
    sc = D(sc, chev)
    stubs = [wall_run(GX - 0.5, 37.95, 12.7, rng, sockets=(False, True)),
             wall_run(-37.95, -GX + 0.5, 12.7, rng, sockets=(True, False))]
    hinge = []
    for s in (-1, 1):
        hx0, hx1 = sorted((s * 15.8, s * 20.3))  # outer end cap 1.3 mm (was 0.5 mm: too thin for a 0.4 mm nozzle)
        hb = box(hx0, hx1, -23.6, YF, ZG - 0.01, ZG + 4.0)
        nx0, nx1 = sorted((s * 15.0, s * 19.0))
        hb = D(hb, [cyl_x(-20.1, ZG + 1.5, 1.0 + CLEAR, nx0, nx1),
                    box(nx0, nx1, -20.1 - 1.0 - CLEAR, -20.1 + 1.0 + CLEAR, ZG + 1.5, ZG + 5.0)])
        hinge.append(hb)
    eyes = []
    ew = fdm_pick(0.7, 1.0)
    for x in (-17.0, 17.0):
        eyes.append(cyl_y(x, 47.0, 1.3, YF - 2.0, YF) - cyl_y(x, 47.0, 1.3 - ew, YF - 3, YF + 1))
        eyes.append(box(x - 1.5, x + 1.5, YF - 0.4, YF + 0.01, 45.5, 48.5))
    m = U(parts + [blk] + tex + vous + [sc, crest()] + stubs + hinge + eyes)
    m = D(m, [box(-PW + 0.1, PW - 0.1, SY - PC_T / 2 - CLEAR, SY + PC_T / 2 + CLEAR, ZG, ZB + 1),
              box(-GX + 4.0, GX - 4.0, YF + 4.0, YB - 4.0, ZB - 3.0, ZB + 1)])
    return m ^ box(-HX, HX, -HY, HY, -1, 200)


def portcullis():
    bw = fdm_pick(1.2, 1.3)
    z0, zt = ZG + 0.05, ZB - 3.5
    y0, y1 = SY - PC_T / 2, SY + PC_T / 2
    xs = np.linspace(-PC_HW + bw / 2, PC_HW - bw / 2, 9)
    zb = z0 + 2.4
    tip = fdm_pick(0.5, 0.5)
    parts = []
    for x in xs:
        parts.append(box(x - bw / 2, x + bw / 2, y0, y1, zb, zt - 1.0))
        parts.append(Manifold.batch_hull([box(x - bw / 2, x + bw / 2, y0, y1, zb, zb + 0.01),
                                          box(x - tip, x + tip, SY - tip, SY + tip, z0, z0 + 0.01)]))
    for z in np.arange(zb + 1.6, zt - 3.0, 4.2):
        parts.append(box(-PC_HW, PC_HW, y0 + 0.2, y1 - 0.2, z, z + bw))
    parts.append(box(-PC_HW, PC_HW, y0 - 0.2, y1 + 0.2, zt - 3.0, zt))
    parts += [box(x - bw / 2 - 0.2, x + bw / 2 + 0.2, y0 - 0.35, y1 + 0.35, zt - 2.6, zt - 1.4) for x in xs[::8]]
    return U(parts)


def drawbridge():
    zb = ZG + 0.6
    zt = zb + 36.0
    yb0, yb1 = -21.0, -19.2
    pl = _planks(-15.5, 15.5, zb, zt, yb0, yb1, vertical=True)
    sp = fdm_pick(0.6, 1.0)
    straps = [box(-15.5, 15.5, yb0 - sp, yb0 + 0.01, z, z + 1.4) for z in (ZG + 5, ZG + 18, ZG + 31)]
    pr = fdm_pick(1.0, 1.0)
    pegs = [cyl_x(-20.1, ZG + 1.5, pr, 15.49, 18.8), cyl_x(-20.1, ZG + 1.5, pr, -18.8, -15.49)]
    ew = fdm_pick(0.7, 1.0)
    eyes = [cyl_y(x, zt + 1.0, 1.3, -20.6, -19.6) - cyl_y(x, zt + 1.0, 1.3 - ew, -21, -19) for x in (-13.5, 13.5)]
    return U([pl] + straps + pegs + eyes)


def gallery(u0, u1, k):
    """Machicolation gallery in face-local coordinates: u along the face, face at y = 0, out = -y."""
    n = int((u1 - u0 - 4.0) // 7.0) + 1
    mid = (u0 + u1) / 2
    cs = [mid + (i - (n - 1) / 2) * 7.0 for i in range(n)]
    corb = [prism([(-0.3, ZB - 3.1), (-1.0, ZB - 3.1), (-MO, ZB - 3.1 + MO - 1.0), (-MO, ZF), (-0.3, ZF)], c - 1.2, c + 1.2) for c in cs]
    par = box(u0, u1, -MO, -MO + PT, ZB - 3.1, ZF + BREAST + MERLON)
    par = D(par, crenel_cuts(u0, u1, -MO, -MO + PT, ZF - 0.01, k, along="x"))
    arch = [xz_prism([(c + 3.5 - 2.3, ZB - 3.2), (c + 3.5 + 2.3, ZB - 3.2), (c + 3.5, ZB - 3.1 + 2.3)],
                     -MO - 0.5, -MO + PT + 0.5) for c in cs[:-1]]
    par = D(par, arch)
    return U(corb + [par])


def roof(rng):
    slab = box(-GX - 0.3, GX + 0.3, YF - 0.3, YB, ZB, ZF)
    plug = box(-GX + 4.0 + CLEAR, GX - 4.0 - CLEAR, YF + 4.0 + CLEAR, YB - 4.0 - CLEAR, ZB - 2.7, ZB + 0.01)
    hatch_skip = [box(9.6, 16.4, 5.6, 14.4, 0, 200)]
    slab = D(slab, flag_joints(-GX + PT + 0.5, GX - PT - 0.5, YF + 0.5, YB - PT - 0.5, ZF, rng, size=5.0,
                               skip=hatch_skip))
    front = gallery(-GX - MO, GX + MO, 9).translate((0, YF, 0))
    right = gallery(YF - MO, YB, 6).rotate((0, 0, 90)).translate((GX, 0, 0))
    left = right.mirror((1, 0, 0))
    back = crenellate(-GX, GX, YB - PT, YB, ZF - 0.01, 7, along="x")
    pw = fdm_pick(1.0, 1.2)
    posts = [box(x - 1.2, x + 1.2, SY - 1.2, SY + 1.2, ZF - 0.01, ZF + 6.0) for x in (-8.0, 8.0)]
    cz = ZF + 4.5
    drum = cyl_x(SY, cz, 1.6, -8.0, 8.0)
    rr = fdm_pick(0.6, 0.8)
    crank = [cyl_x(SY, cz, rr, 7.0, 10.5), box(10.0, 10.0 + 2 * rr, SY - rr, SY + rr, cz - 0.5, cz + 3.5)]
    panel = box(10.3, 15.7, 6.3, 13.7, ZF - 0.01, ZF + 0.4)
    gv = fdm_pick(0.35, 0.5)
    panel = D(panel, [box(x - gv / 2, x + gv / 2, 6.0, 14.0, ZF + 0.1, ZF + 1) for x in (11.8, 14.2)])
    return U([slab, plug, front, right, left, back] + posts + [drum] + crank + [panel])


def gatehouse(seed=211):
    """Castle Gatehouse (#211), 3x2. See the module docstring."""
    rng = np.random.default_rng(seed)
    return {"gate": gate(rng), "portcullis": portcullis(), "drawbridge": drawbridge(), "roof": roof(rng)}


gatehouse.open_view = (("roof", "portcullis", "drawbridge"),)
gatehouse.open_el = 60.0

CAPITAL_WALLS = {
    "capital_gatehouse": ("Castle Gatehouse", (3, 2), gatehouse),
    "capital_curtain_wall": ("Curtain Wall", (3, 1), curtain_wall),
    "capital_wall_tower": ("Curtain Wall Tower", (2, 2), wall_tower),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/capital_walls.py",
#  "items": [
#   {"id": "village:capital_curtain_wall", "name": "Curtain Wall", "kind": "building", "grid_w": 3, "grid_h": 1, "preview": "dnd-minis/previews/village/capital_curtain_wall.jpg", "function": "curtain_wall",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["capital"]}},
#   {"id": "village:capital_gatehouse", "name": "Castle Gatehouse", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/capital_gatehouse.jpg", "function": "gatehouse",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["capital"]}},
#   {"id": "village:capital_wall_tower", "name": "Curtain Wall Tower", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/capital_wall_tower.jpg", "function": "wall_tower",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["capital"]}}
#  ]}
# ///
