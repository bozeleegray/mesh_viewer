"""Desert Oasis Town (#272): Water Cistern (#282, `desert_cistern`, 2x2), built on the shared desert
kit (village/desert_kit.py, #466).

A round mud-brick cistern house on a wind-rippled sand plate. Outside steps climb to a raised pointed
doorway (30 mm clear) at the front; inside, a landing behind the door and a curved flight of steps
along the inner wall lead down to the water, which fills the floor with ripple rings. Two square
ventilation towers (badgirs) stand against the left and right of the drum, with louvred slots near
their tops, a vent slot through the drum wall into the cistern, a 45-degree corbelled cap and
palm-trunk beam ends. The drum carries coursed brick grooves, a plinth band and a ring of beam ends
under the wall top.

The low dome is a separate lid: a flat ring slab that sits on a round locating lip on the wall top
(the groove in its underside has a 45-degree peaked ceiling) and a shallow dome (rise 0.42 of its
radius) on a short drum with a finial and four small vent cowls. The lid is solid and prints flat
on its underside.

Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village.desert_civic import _trough, _water
from village.desert_kit import PH, drum_dome, jar, lip_gap, pebbles, rbox, ring_lip, sand_plate
from village.vkit import G, T, D, U, box, cyl, cyl_y, pointed_shape, rod

HALF = G / 2
FL = 1.6                     # floor slab above the plate (the water surface)

# ================================================================== #282 Water Cistern
CI_Y = 3.0                   # drum centre (pushed back to leave room for the outside steps)
CI_R = 16.5                  # drum outer radius
CI_RI = CI_R - T             # inner radius
CI_ZL = PH + 7.0             # landing / threshold level
CI_DW, CI_DH = 10.0, 30.0    # doorway
CI_ZT = CI_ZL + CI_DH + 3.0  # wall top
CI_ZW = PH + FL              # water surface
CI_RL = CI_R + 0.2           # lid rim radius (a small drip overhang; clears the vent towers)
CI_VX = CI_RL + 0.4 + 2.8    # vent-tower axis, |x| (0.4 mm clear of the lid rim)
CI_VH = 2.8                  # vent-tower half-size
CI_VZ = CI_ZT + 14.0         # vent-tower top


def _course_grooves(r, z0, z1, rng, pitch=2.6):
    """Brick course grooves round a drum of radius r with staggered head joints."""
    gw = fdm_pick(0.6, 1.0)
    d = fdm_pick(0.3, 0.4)
    sg = config.seg(128)
    cuts = []
    for k, z in enumerate(np.arange(z0 + pitch, z1 - 1.0, pitch)):
        cuts.append(cyl(0, 0, z, r + 1, gw, sg) - cyl(0, 0, z - 1, r - d, gw + 2, sg))
        n = 0 if config.FDM else 26     # FDM: course lines only (head joints leave sub-1 mm corners)
        off = rng.uniform(0, 360.0 / max(n, 1))
        for j in range(n):
            if rng.uniform() < 0.25:
                continue
            a = off + 360.0 * (j + 0.5 * (k % 2)) / n
            cuts.append(box(r - d, r + 1, -gw / 2, gw / 2, z - pitch + gw, z).rotate((0, 0, a)))
    return cuts


def _beam_ring(r, z, n, rng, skip=()):
    """Palm-trunk beam ends standing radially out of the drum at z, teardrop section (45-degree
    underside), sawn ends with a growth ring."""
    rb = 1.0
    out = []
    for j in range(n):
        a = 360.0 * (j + 0.5) / n
        if any(abs(((a - s + 180) % 360) - 180) < w for s, w in skip):
            continue
        L = float(rng.uniform(1.6, 2.4))
        c = cyl_y(0.0, z, rb, -(r + L), -(r - 1.0), config.seg(20))
        k = box(-0.05, 0.05, -(r + L), -(r - 1.0), z - rb * 1.414, z - rb * 1.414 + 0.01)
        b = Manifold.batch_hull([c, k])
        if not config.FDM:
            ring = cyl_y(0.0, z, rb * 0.55, -(r + L) - 0.3, -(r + L) + 0.2, config.seg(16)) \
                - cyl_y(0.0, z, rb * 0.55 - 0.35, -(r + L) - 1, -(r + L) + 1, config.seg(16))
            b = D(b, [ring])
        out.append(b.rotate((0, 0, a + 90)))    # a = 0 at the front (-Y)
    return U(out)


def _vent_tower(sx, rng):
    """Square ventilation tower against the drum on side sx (-1 left, +1 right), local to the drum
    centre. Returns (adds, cuts)."""
    x = sx * CI_VX
    h = CI_VH
    body = rbox(x - h, x + h, -h, h, PH - 0.3, CI_VZ, 0.8)
    # louvred slots near the top on the three free faces, each with a 45-degree sill hood above
    sw, sh, z0s = fdm_pick(1.0, 1.6), 7.0, CI_VZ - 10.0
    cuts, adds = [], []
    for u in ((0.0,) if config.FDM else (-1.2, 1.2)):
        xa, xb = sorted((x + sx * (h - 1.6), x + sx * (h + 1)))
        cuts.append(box(xa, xb, u - sw / 2, u + sw / 2, z0s, z0s + sh))   # outer face
        for sy in (-1, 1):
            ya, yb = sorted((sy * (h - 1.6), sy * (h + 1)))
            cuts.append(box(x + u - sw / 2, x + u + sw / 2, ya, yb, z0s, z0s + sh))
    # dark shaft behind the slots so they read as openings, not grooves
    cuts.append(box(x - h + 1.2, x + h - 1.2, -h + 1.2, h - 1.2, z0s - 1.0, CI_VZ - 1.6))
    # 45-degree corbelled cap with a stepped top
    zc = CI_VZ
    cap = Manifold.batch_hull([rbox(x - h, x + h, -h, h, zc - 0.01, zc, 0.8),
                               rbox(x - h - 0.9, x + h + 0.9, -h - 0.9, h + 0.9, zc + 0.9 - 0.01, zc + 0.9, 1.2)])
    slab = rbox(x - h - 0.9, x + h + 0.9, -h - 0.9, h + 0.9, zc + 0.89, zc + 2.0, 1.2)
    top = Manifold.batch_hull([rbox(x - h, x + h, -h, h, zc + 1.99, zc + 2.0, 0.8),
                               rbox(x - 0.6, x + 0.6, -0.6, 0.6, zc + 4.2, zc + 4.21, 0.3)])
    adds += [cap, slab, top]
    # beam ends under the cap on the outer face
    for v in (-1.4, 1.4):
        b = cyl_y(0.0, 0.0, 0.7, -1.8, 0.5, config.seg(16))
        k = box(-0.05, 0.05, -1.8, 0.5, -0.7 * 1.414, -0.7 * 1.414 + 0.01)
        b = Manifold.batch_hull([b, k]).rotate((0, 0, 90 * sx)).translate((x + sx * h, v, z0s - 2.4))
        adds.append(b)
    # brick neck joining the tower to the drum below the wall top
    xa, xb = sorted((sx * (CI_R - 1.0), sx * (CI_VX - h + 0.5)))
    adds.append(box(xa, xb, -2.0, 2.0, PH - 0.3, CI_ZT - 0.6))
    # plinth step
    adds.append(rbox(x - h - 0.7, x + h + 0.7, -h - 0.7, h + 0.7, PH - 0.3, PH + 1.6, 1.0))
    # vent slot through the drum wall into the cistern, under the tower's dark shaft
    cuts.append(box(min(sx * (CI_RI - 1.0), sx * (CI_VX - h + 1.6)), max(sx * (CI_RI - 1.0), sx * (CI_VX - h + 1.6)),
                    -1.2, 1.2, CI_ZT - 9.0, CI_ZT - 4.0))
    return adds, cuts


def _ci_door():
    """Pointed doorway at the front of the drum: cut, raised frame, threshold slab and lintel beams."""
    z0, w, h = CI_ZL, CI_DW, CI_DH
    y0, y1 = -(CI_R + 3.0), -(CI_RI - 2.0)
    cut = pointed_shape(0.0, z0, w, h, y0, y1)
    frame = pointed_shape(0.0, z0, w, h, -(CI_R + 0.8), -(CI_R - 1.5), grow=1.4) \
        - pointed_shape(0.0, z0 - 1, w, h + 1, -(CI_R + 2), -(CI_RI - 1))
    return cut, frame


def _ci_steps_out():
    """Outside flight from the sand up to the threshold, with low cheek walls."""
    n = 5
    rise = (CI_ZL - PH) / n
    run = 1.9
    w = 6.0
    yd = -(CI_R - 0.6)          # where the flight meets the drum
    parts = []
    for k in range(n):
        zt = PH + rise * (k + 1)
        ya = yd - (n - k) * run
        parts.append(box(-w, w, ya, yd + 1.0, PH - 0.3, zt))
    cw = fdm_pick(1.2, 1.4)
    for sx in (-1, 1):
        xa, xb = sorted((sx * w, sx * (w + cw)))
        ya = yd - n * run
        cheek = Manifold.batch_hull([box(xa, xb, ya, ya + 0.01, PH - 0.3, PH + 1.6),
                                     box(xa, xb, yd - 0.5, yd + 1.0, PH - 0.3, CI_ZL + 2.4)])
        parts.append(cheek)
    return U(parts)


def _ci_interior(rng):
    """Landing behind the door, steps curving down the right-hand wall to the water, water surface."""
    sg = config.seg(128)
    adds = []
    # landing: a solid block behind the threshold, clipped to the cistern
    land = box(-CI_DW / 2 - 1.5, CI_DW / 2 + 1.5, -CI_RI - 0.5, -CI_RI + 6.5, PH - 0.3, CI_ZL) ^ cyl(0, 0, PH - 1, CI_RI + 0.3, 20, sg)
    adds.append(land)
    # curved flight: annular sectors stepping down counter-clockwise (towards the right wall)
    r0 = CI_RI - 5.6
    a_land = math.degrees(math.atan2(CI_DW / 2 + 1.5, CI_RI - 6.5))
    n = 6
    rise = (CI_ZL - CI_ZW) / (n + 0.5)
    span = 15.0
    for k in range(n):
        zt = CI_ZL - rise * (k + 1)
        a0 = -90.0 + a_land - 1.0 + span * k
        sector = cyl(0, 0, PH - 0.3, CI_RI + 0.3, zt - PH + 0.3, sg) - cyl(0, 0, PH - 1, r0, 20, sg)
        wedge = Manifold.batch_hull([box(0, 0.01, -0.01, 0.01, PH - 1, zt + 1),
                                     box(30 * math.cos(math.radians(a0)), 30 * math.cos(math.radians(a0)) + 0.01,
                                         30 * math.sin(math.radians(a0)), 30 * math.sin(math.radians(a0)) + 0.01, PH - 1, zt + 1),
                                     box(30 * math.cos(math.radians(a0 + span + 0.5)), 30 * math.cos(math.radians(a0 + span + 0.5)) + 0.01,
                                         30 * math.sin(math.radians(a0 + span + 0.5)), 30 * math.sin(math.radians(a0 + span + 0.5)) + 0.01, PH - 1, zt + 1)])
        adds.append(sector ^ wedge)
    # a mooring post and a bucket on the landing, a dipping jar on the last step
    adds.append(cyl(-CI_DW / 2 + 0.2, -CI_RI + 4.6, CI_ZL - 0.1, fdm_pick(0.7, 0.8), 3.6, config.seg(16)))
    bt = fdm_pick(0.7, 1.1)
    bx, by = 3.4, -CI_RI + 4.2
    bucket = cyl(bx, by, CI_ZL - 0.1, 1.5, 2.4, config.seg(32), r2=1.9) \
        - cyl(bx, by, CI_ZL + 0.6, 1.5 - bt + 0.1, 2.4, config.seg(32), r2=1.9 - bt + 0.4)
    adds.append(bucket)
    ak = math.radians(-90.0 + a_land + span * (n - 1) + span / 2)
    rj = (r0 + CI_RI) / 2
    adds.append(jar(rj * math.cos(ak), rj * math.sin(ak), CI_ZL - rise * n - 0.1, 1.5, 3.4, handle=True))
    # the water: ripple rings on the floor, centred off the stairs
    adds.append(_water(-9.0, 5.0, -2.0, 11.0, CI_ZW, rng, 3))
    # tide mark: a slightly proud band round the wall above the water
    tm = cyl(0, 0, CI_ZW + 3.0, CI_RI + 0.05, 0.6, sg) - cyl(0, 0, CI_ZW, CI_RI - 0.3, 5, sg)
    adds.append(tm)
    return adds


def _ci_base(rng):
    sg = config.seg(160)
    drum = cyl(0, 0, PH - 0.3, CI_R, CI_ZT - PH + 0.3, sg)
    cav = cyl(0, 0, CI_ZW, CI_RI, CI_ZT, sg)
    plinth = U([cyl(0, 0, PH - 0.3, CI_R + 0.9, 2.6, sg), cyl(0, 0, PH + 2.29, CI_R + 0.9, 0.9, sg, r2=CI_R)])
    lipm = ring_lip(CI_RI, CI_ZT, seg=sg)
    adds, cuts = [plinth], _course_grooves(CI_R, PH + 3.2, CI_ZT - 1.0, rng)
    beams = _beam_ring(CI_R, CI_ZT - 2.4, 14, rng, skip=((0, 16), (90, 18), (270, 18)))
    vt_adds, vt_cuts = [], []
    for sx in (-1, 1):
        a, c = _vent_tower(sx, rng)
        vt_adds += a
        vt_cuts += c
    dcut, dframe = _ci_door()
    # outside steps and the threshold lead in; the door cut runs through drum, plinth and frame
    shell = D(U([drum] + adds), cuts + [cav]) + lipm + D(dframe, [cav]) + beams
    shell = D(shell, [dcut])
    interior = _ci_interior(rng)
    bodies = [rbox(sx * CI_VX - CI_VH, sx * CI_VX + CI_VH, -CI_VH, CI_VH, PH - 0.3, CI_VZ, 0.8) for sx in (-1, 1)]
    house = D(U([shell] + bodies + vt_adds + interior + [_ci_steps_out()]), vt_cuts)
    return house.translate((0, CI_Y, 0))


def _ci_lid(rng):
    sg = config.seg(160)
    z0 = CI_ZT
    th = 2.2
    slab = cyl(0, 0, z0, CI_RL, th, sg)
    # 45-degree drip moulding round the rim
    mould = cyl(0, 0, z0 + th - 0.01, CI_RL, 0.8, sg, r2=CI_RL - 0.8)
    groove = ring_lip(CI_RI, z0, grow=lip_gap(), seg=sg)
    zb = z0 + th + 0.7
    dome, zt = drum_dome(0.0, 0.0, zb, CI_RL - 2.4, 1.6, k=0.42, fin=0.9)
    # four small vent cowls on the dome shoulder, open to the front and back
    cowls = []
    rd = CI_RL - 2.4
    for j in range(4):
        a = 45.0 + 90.0 * j
        rc = rd * 0.62
        zc = zb + 1.6 + rd * 0.42 * math.sqrt(max(0.0, 1 - (rc / rd) ** 2)) - 0.6
        c = U([cyl(0, -rc, zc - 1.5, 1.6, 3.4, config.seg(24)),
               Manifold.sphere(1.6, config.seg(24)).translate((0, -rc, zc + 1.9))])
        hole = cyl_y(0.0, zc + 1.0, fdm_pick(0.6, 0.6), -rc - 2.0, -rc + 2.0, config.seg(16)) if not config.FDM else None
        if hole is not None:
            c = D(c, [hole])
        cowls.append(c.rotate((0, 0, a)))
    lid = D(U([slab, mould, dome] + cowls), [groove])
    return lid.translate((0, CI_Y, 0))


# ------------------------------------------------------------------ detail pass
def _palm(x, y, rng):
    """Small date palm in the back corner: a leaning trunk of stacked, slightly flared drums (leaf-scar
    rings), a crown of seven drooping fronds and a cluster of dates under them."""
    parts = []
    top = np.array([x - 1.2, y - 1.0, PH + 24.0])
    base = np.array([x, y, PH - 0.3])
    n = 9
    for k in range(n):
        a = base + (top - base) * k / n
        b = base + (top - base) * (k + 1) / n
        r0 = 1.5 - 0.5 * k / n
        seg = Manifold.cylinder(float(np.linalg.norm(b - a)) + 0.1, r0 * 0.85, r0, config.seg(16))
        d = b - a
        tilt = math.degrees(math.acos(d[2] / np.linalg.norm(d)))
        az = math.degrees(math.atan2(d[1], d[0]))
        parts.append(seg.rotate((0, tilt, 0)).rotate((0, 0, az)).translate(tuple(a)))
    parts.append(cyl(x, y, PH - 0.3, 2.4, 1.0, config.seg(16), r2=1.5))           # root flare in the sand
    ft = fdm_pick(0.45, 0.62)
    for j in range(7):
        az = math.radians(360.0 * j / 7 + rng.uniform(-10, 10))
        L = rng.uniform(4.6, 5.4)
        pts = []
        for t in np.linspace(0.0, 1.0, 6):
            pts.append(top + np.array([math.cos(az) * L * t, math.sin(az) * L * t, 1.8 * t - 4.2 * t * t + 0.4]))
        blobs = []
        for t, p in zip(np.linspace(0.0, 1.0, 6), pts):
            w = 1.3 - 0.75 * t
            blobs.append(Manifold.sphere(1.0, 12).scale((w, w, ft)).translate(tuple(p)))
        for a, b in zip(blobs[:-1], blobs[1:]):
            parts.append(Manifold.batch_hull([a, b]))
    parts.append(Manifold.sphere(1.4, 16).translate(tuple(top + np.array([0, 0, 0.3]))))
    for j in range(5):
        az = math.radians(72.0 * j + 20)
        parts.append(Manifold.sphere(fdm_pick(0.5, 0.6), 10).translate(tuple(top + np.array([1.1 * math.cos(az), 1.1 * math.sin(az), -1.3]))))
    return U(parts)


def _yoke(x, y0, y1):
    """Water-carrier's yoke resting across the rims of two wooden buckets on the sand, with the rope
    loops from its ends to the bucket handles."""
    w = fdm_pick(0.6, 1.0)
    parts = []
    for y in (y0, y1):
        b = cyl(x, y, PH - 0.1, 1.3, 2.6, 24, r2=1.55) - cyl(x, y, PH + 0.7, 1.55 - w, 3, 24)
        parts += [b, cyl(x, y, PH + 0.4, 1.4, fdm_pick(0.4, 0.7), 24), cyl(x, y, PH + 1.8, 1.55, fdm_pick(0.4, 0.7), 24)]
        parts.append(cyl(x, y, PH + 0.7, 1.55 - w + 0.05, 1.3, 24))                  # water in it
    zy = PH + 2.9
    parts.append(rod((x, y0 - 1.6, zy), (x, y1 + 1.6, zy), config.r_haft(0.6), config.seg(12)))
    rr = config.r_haft(0.4)
    for y, s_ in ((y0, -1), (y1, 1)):
        parts.append(rod((x, y + s_ * 1.2, zy), (x - 1.1, y, PH + 2.4), rr, config.seg(8)))
        parts.append(rod((x, y + s_ * 1.2, zy), (x + 1.1, y, PH + 2.4), rr, config.seg(8)))
    return U(parts)


def desert_cistern(seed=282):
    rng = np.random.default_rng(seed)
    base = _ci_base(rng)
    keep = [(0.0, CI_Y, CI_R + 1.5), (-CI_VX, CI_Y, 4.5), (CI_VX, CI_Y, 4.5), (0.0, -20.0, 7.0), (-17.0, -19.0, 6.0),
            (20.0, 20.0, 3.0), (20.5, -13.0, 5.0)]
    plate = sand_plate(-G + 0.2, G - 0.2, -G + 0.2, G - 0.2, rng, keep=keep,
                       rip_boxes=[(-24.4, 24.4, -24.4, -14.0), (-24.4, 24.4, 20.0, 24.4)])
    peb = pebbles([(10.0, 23.0, -23.0, -15.0, PH), (-23.0, -12.0, 15.0, 23.0, PH), (14.0, 23.0, 16.0, 23.0, PH)], rng, 14)
    # a stone drinking trough and water jars by the steps
    extras = [_trough(-23.0, -13.0, -22.0, -17.2, 4.0, rng),
              jar(12.0, -20.0, PH - 0.1, 1.8, 4.6, handle=True), jar(15.2, -21.6, PH - 0.1, 1.5, 3.8),
              jar(-20.5, 15.5, PH - 0.1, 1.7, 4.2)]
    # detail pass: a date palm in the back-right corner and a carrier's yoke with two buckets
    extras += [_palm(20.0, 20.0, np.random.default_rng(seed + 7)), _yoke(20.5, -16.2, -9.8)]
    base = U([plate, peb, base] + extras) ^ box(-G + 0.05, G - 0.05, -G + 0.05, G - 0.05, -1, 200)
    return {"base": base, "dome": _ci_lid(rng)}


DESERT_WATER = {
    "desert_cistern": ("Water Cistern", (2, 2), desert_cistern),
}

desert_cistern.open_view = (("dome",),)
desert_cistern.open_el = 78.0


# /// mesh_viewer
# {"path": "dnd-minis/src/village/desert_water.py",
#  "items": [
#   {"id": "village:desert_cistern", "name": "Water Cistern", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/desert_cistern.jpg", "function": "desert_cistern",
#    "tags": {
#     "environment": ["desert"],
#     "set": ["desert"]}}
#  ]}
# ///
