"""Japan-Inspired Village (#230): Warrior's Residence (#246, `jp_samurai_residence`, 3x3).

A walled residence. The front of the plot is closed by a long gatehouse: a plaster-and-timber row
building on a stone footing with barred guard-room windows on the street, and a gate passage through
its middle whose two plank leaves stand open inward. Plastered perimeter walls on stone footings
with tile copings run from the gatehouse round the other three sides. Inside: the main house at the
back right, a timber-and-plaster hall on a footing with a plank veranda along its front and two wide
openings half closed by lattice screens, and a garden on the left with a rock-edged pond, a cloud-pruned pine
(`_res_pine`, placed for this plot), a stone lantern (`jp_teahouse._lantern`), rocks and stepping stones
leading from the gate to the veranda. Inside the house: tatami floor, a raised alcove with a scroll,
an armour stand with a helmet, a sword rack and a chest; the guard rooms hold a bench and a spear
rack. Three pieces: walls (plate, perimeter walls, gatehouse, house, garden) and two removable
roofs, round-tile hip-and-gable with lifted corners (curved roof kit, vkit_hip.hip_roof, #136).
Original design; not a copy of a specific building.

Detail pass (#577): jointed stone footings and round-tile coping rows on the perimeter walls, a raised
cross gable over the gate passage, a second screen per house opening and two shoe stones, a pine
placed for this plot, raked gravel with rings round the pond, and moss by the pond."""
import math

import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.jp_farmhouse import _pits
from village.jp_lantern_garden import _pad, rock
from village.jp_teahouse import _lantern
from village.vkit import FLOOR, T, D, U, box, vgroove, cyl, cyl_x, cyl_y, floorboards, on_face, prism, rod, shell
from village.vkit_fit import make_room
from village.vkit_hip import gable_outline, hip_roof
from village.vkit_masonry import lattice_screen, plaster_timber_texture, shoji_panel

H3 = 38.1 - 0.3
PH = 3.2                               # plate top
ZW = 1.6                               # pond water
GW, GD, GH = 52.0, 10.0, 34.0          # gatehouse shell
GY = -H3 + GD / 2 + 2.6                # gatehouse centre y
PW = 12.0                              # gate passage width
WH = 14.0                              # perimeter wall height above the plate
HX, HY = 16.5, 18.0                    # main house centre
HW_, HD_, HH = 34.0, 22.0, 34.0        # main house shell
VER = 5.0
OE = 3.0
PCX, PCY, PA, PB = -19.0, 4.0, 9.5, 7.5


def _pond_pts(n=60, grow=0.0):
    pts = []
    for i in range(n):
        t = 2 * math.pi * i / n
        r = 1.0 + 0.1 * math.sin(2 * t + 0.7) + 0.06 * math.sin(3 * t + 2.0)
        pts.append((PCX + (PA * r + grow) * math.cos(t), PCY + (PB * r + grow) * math.sin(t)))
    return pts


def _pond(z0, z1, grow=0.0):
    return Manifold.extrude(CrossSection([_pond_pts(grow=grow)]), z1 - z0).translate((0, 0, z0))


def _coping(x0, x1, y0, y1, z):
    """Tile coping along a wall top: a capping slab with 45-degree undersides and a round ridge."""
    if x1 - x0 >= y1 - y0:
        prof = [(y0 - 1.0, z + 0.8), (y0 + (y1 - y0) / 2, z + 2.4), (y1 + 1.0, z + 0.8), (y1, z - 0.2), (y0, z - 0.2)]
        c = prism(prof, x0 - 1.0, x1 + 1.0)
        ridge = cyl_x((y0 + y1) / 2, z + 2.2, fdm_pick(0.7, 0.8), x0 - 1.0, x1 + 1.0, 16)
        tiles = _coping_tiles(x0, x1, y0, y1, z, along_x=True)
    else:
        prof = [(x0 - 1.0, z + 0.8), (x0 + (x1 - x0) / 2, z + 2.4), (x1 + 1.0, z + 0.8), (x1, z - 0.2), (x0, z - 0.2)]
        c = prism(prof, y0 - 1.0, y1 + 1.0, A=np.array([[1, 0, 0], [0, 0, 1], [0, 1, 0]], float))
        ridge = cyl_y((x0 + x1) / 2, z + 2.2, fdm_pick(0.7, 0.8), y0 - 1.0, y1 + 1.0, 16)
        tiles = _coping_tiles(y0, y1, x0, x1, z, along_x=False)
    return U([c, ridge] + tiles)


def _coping_tiles(a0, a1, b0, b1, z, along_x):
    """Round-tile rows down both slopes of a coping: half-buried rods from the ridge to the drip edge
    (a: along the wall, b: across it)."""
    r, pitch = fdm_pick((0.45, 1.5), (0.6, 2.0))
    bc = (b0 + b1) / 2
    out = []
    for a in np.arange(a0 - 0.4, a1 + 0.6, pitch):
        for be in (b0 - 0.9, b1 + 0.9):
            f = (be - bc) / ((b1 - b0) / 2 + 1.0)                      # fraction of the slope reached
            p_, q_ = (a, bc, z + 2.3), (a, be, z + 2.4 - 1.6 * abs(f))
            if not along_x:
                p_, q_ = (p_[1], p_[0], p_[2]), (q_[1], q_[0], q_[2])
            out.append(rod(p_, q_, r, 10))
    return out


def _perimeter(rng):
    """Perimeter walls on stone footings with tile copings: left, right, back and the two front runs
    from the gatehouse ends to the corners."""
    t = T
    zt = PH + WH
    yg = GY + GD / 2 - 0.5
    runs = [(-H3 + 1.0, -H3 + 1.0 + t, yg, H3 - 1.0), (H3 - 1.0 - t, H3 - 1.0, yg, H3 - 1.0),
            (-H3 + 1.0, H3 - 1.0, H3 - 1.0 - t, H3 - 1.0),
            (-H3 + 1.0, -GW / 2 + 0.5, GY - t / 2, GY + t / 2), (GW / 2 - 0.5, H3 - 1.0, GY - t / 2, GY + t / 2)]
    parts, cuts = [], []
    for x0, x1, y0, y1 in runs:
        parts.append(box(x0, x1, y0, y1, PH - 0.2, zt))
        alx = x1 - x0 >= y1 - y0
        fo = 0.6
        fx0, fx1, fy0, fy1 = (x0 - 0.5, x1 + 0.5, y0 - fo, y1 + fo) if alx else (x0 - fo, x1 + fo, y0 - 0.5, y1 + 0.5)
        parts.append(box(fx0, fx1, fy0, fy1, PH - 0.2, PH + 3.4))          # stone footing course
        parts.append(_coping(x0, x1, y0, y1, zt))
        # stone joints on both long faces of the footing: a bed joint and staggered head joints (V-cut)
        dep = fdm_pick(0.35, 0.45)
        zj = PH + 1.7
        for side in (-1, 1):
            if alx:
                yf = fy1 if side > 0 else fy0
                n = (0, side, 0)
                cuts.append(vgroove((fx0 - 1, yf, zj), (fx1 + 1, yf, zj), n, dep))
                for row, (za_, zb_) in enumerate(((PH, zj), (zj, PH + 3.4))):
                    for xx in np.arange(fx0 + 1.6 + 1.6 * row + rng.uniform(0, 0.6), fx1 - 0.8, 3.2):
                        cuts.append(vgroove((xx, yf, za_ + 0.2), (xx, yf, zb_ + 0.6), n, dep))
            else:
                xf = fx1 if side > 0 else fx0
                n = (side, 0, 0)
                cuts.append(vgroove((xf, fy0 - 1, zj), (xf, fy1 + 1, zj), n, dep))
                for row, (za_, zb_) in enumerate(((PH, zj), (zj, PH + 3.4))):
                    for yy in np.arange(fy0 + 1.6 + 1.6 * row + rng.uniform(0, 0.6), fy1 - 0.8, 3.2):
                        cuts.append(vgroove((xf, yy, za_ + 0.2), (xf, yy, zb_ + 0.6), n, dep))
    walls = D(U(parts), cuts) ^ box(-H3, H3, -H3, H3, 0, 60)
    return walls


def _gatehouse(rng):
    w, d, h = GW, GD, GH
    body = shell(w, d, h, floor=FLOOR)
    passage = box(-PW / 2, PW / 2, -d / 2 - 1, d / 2 + 1, FLOOR - 0.01, FLOOR + 30.5)
    body = body - passage
    adds = []
    for face in ("front", "back"):
        cuts = [box(u - 4.0, u + 4.0, -0.1, T + 0.1, 17.0, 23.0) for u in (-17.0, 17.0)]
        for c in cuts:
            body = body - on_face(c, face, w, d)
        tex = plaster_timber_texture(w, FLOOR, h, cuts=cuts + [box(-PW / 2, PW / 2, -1, 3, FLOOR, FLOOR + 30.5)], post_pitch=8.6, tie=0.45)
        adds.append(on_face(tex, face, w, d))
        for u in (-17.0, 17.0):
            bw = fdm_min(0.8, 1.1)
            bars = [box(x - bw / 2, x + bw / 2, 0.5, 0.5 + fdm_min(0.9, 1.1), 16.9, 23.1) for x in np.arange(u - 3.0, u + 3.5, fdm_pick(1.5, 2.0))]
            fr = box(u - 5.0, u + 5.0, -fdm_min(0.8, 1.2), 0.05, 16.0, 24.0) - box(u - 4.0, u + 4.0, -2, 1, 17.0, 23.0)
            adds += [on_face(U(bars), face, w, d), on_face(fr, face, w, d)]
    for face in ("left", "right"):
        adds.append(on_face(plaster_timber_texture(d, FLOOR, h, post_pitch=6.0, tie=0.45), face, w, d))
    # heavy gate frame: posts, a tie beam over the passage, two plank leaves open inward along the passage walls
    bwp = 2.2
    frame = [box(s * (PW / 2) - (bwp if s > 0 else 0) + (0 if s > 0 else -0.0), s * (PW / 2) + (0 if s > 0 else 0), -d / 2 - 0.9, -d / 2 + T + 0.5, FLOOR, FLOOR + 30.5) for s in (-1, 1)]
    frame = [box(-PW / 2 - 0.2, -PW / 2 + 1.6, -d / 2 - 0.9, -d / 2 + T + 0.6, FLOOR - 0.01, FLOOR + 30.6),
             box(PW / 2 - 1.6, PW / 2 + 0.2, -d / 2 - 0.9, -d / 2 + T + 0.6, FLOOR - 0.01, FLOOR + 30.6),
             box(-PW / 2 - 1.5, PW / 2 + 1.5, -d / 2 - 0.9, -d / 2 + T + 0.6, FLOOR + 30.5, FLOOR + 33.0)]
    lt = fdm_pick(1.0, 1.3)
    leaves = []
    for s in (-1, 1):
        x0 = s * (PW / 2 - 1.6) - (lt if s > 0 else 0)
        leaf = box(min(x0, x0 + lt), max(x0, x0 + lt) if s < 0 else x0 + lt, -d / 2 + T + 0.7, -d / 2 + T + 0.7 + 5.4, FLOOR + 0.2, FLOOR + 30.2)
        leaf = box(s * (PW / 2 - 1.6) - (lt if s > 0 else 0), s * (PW / 2 - 1.6) + (0 if s > 0 else lt), -d / 2 + T + 0.4, d / 2 - T - 0.2, FLOOR - 0.01, FLOOR + 30.2)
        studs = [Manifold.sphere(0.45 if not config.FDM else 0.6, 10).translate((s * (PW / 2 - 1.6 - lt) + (0 if s > 0 else 0), y, z))
                 for y in (-d / 2 + T + 2.0, d / 2 - T - 1.6) for z in np.arange(FLOOR + 4.0, FLOOR + 28.0, 4.0)]
        leaves += [leaf] + studs
    # guard rooms: partitions beside the passage, a bench and a spear rack
    ix = w / 2 - T
    parts = [box(-PW / 2 - T, -PW / 2, -d / 2 + 0.1, d / 2 - 0.1, FLOOR - 0.1, h),
             box(PW / 2, PW / 2 + T, -d / 2 + 0.1, d / 2 - 0.1, FLOOR - 0.1, h)]
    parts.append(box(-ix + 0.01, -PW / 2 - T - 2.0, d / 2 - T - 2.6, d / 2 - T + 0.01, FLOOR + 3.0, FLOOR + 4.2))
    parts += [box(x - 0.5, x + 0.5, d / 2 - T - 2.4, d / 2 - T, FLOOR - 0.1, FLOOR + 3.1) for x in (-ix + 1.0, -PW / 2 - T - 3.0)]
    sx0 = PW / 2 + T + 2.0
    parts.append(box(sx0, sx0 + 10.0, d / 2 - T - 2.2, d / 2 - T + 0.01, FLOOR - 0.1, FLOOR + 1.2))
    parts.append(box(sx0, sx0 + 10.0, d / 2 - T - 1.0, d / 2 - T + 0.01, FLOOR + 16.0, FLOOR + 17.2))
    parts += [cyl(x, d / 2 - T - 1.0, FLOOR + 1.0, config.r_haft(0.5), 20.0, 10) for x in np.arange(sx0 + 1.2, sx0 + 10.0, 2.2)]
    body = U([body] + adds + frame + leaves + parts)
    body = D(body, [floorboards(w, d, FLOOR, pitch=2.6) - box(-PW / 2 - T, PW / 2 + T, -d, d, -1, 10)])
    za = PH
    return body.translate((0, GY, za - FLOOR))


def _house(rng):
    w, d, h = HW_, HD_, HH
    body = shell(w, d, h, floor=FLOOR)
    ops = [(-7.0, 12.0), (8.0, 12.0)]
    fcuts = [box(u - ww / 2, u + ww / 2, -0.1, T + 0.1, FLOOR, FLOOR + 30.0) for u, ww in ops]
    wins = {"back": [(-8.0, 8.0), (8.0, 8.0)], "left": [(0.0, 8.0)], "right": [(0.0, 8.0)]}
    adds = []
    for face in ("front", "right", "back", "left"):
        L = w if face in ("front", "back") else d
        cuts = list(fcuts) if face == "front" else [box(u - ww / 2, u + ww / 2, -0.1, T + 0.1, 16.0, 24.0) for u, ww in wins[face]]
        for c in cuts:
            body = body - on_face(c, face, w, d)
        adds.append(on_face(plaster_timber_texture(L, FLOOR, h, cuts=cuts, post_pitch=L / 4 + 0.1, tie=0.62), face, w, d))
        if face != "front":
            for u, ww in wins[face]:
                fr = box(u - ww / 2 - 1.0, u + ww / 2 + 1.0, -fdm_min(0.8, 1.2), 0.05, 15.0, 25.0) - box(u - ww / 2, u + ww / 2, -2, 1, 16.0, 24.0)
                adds += [on_face(lattice_screen(u, 16.0, ww, 8.0), face, w, d), on_face(fr, face, w, d)]
    front = [box(-w / 2, w / 2, -0.9, T, FLOOR + 30.0, FLOOR + 32.0)]
    front += [box(u - 0.9, u + 0.9, -0.9, T, FLOOR, FLOOR + 30.1) for u in (-14.0, -1.0, 1.0 - 0.0, 14.0)]
    front += [shoji_panel(-13.5, -7.5, FLOOR + 0.2, FLOOR + 29.8, rail=0.0), shoji_panel(8.0, 13.9, FLOOR + 0.2, FLOOR + 29.8, rail=0.0)]
    adds.append(on_face(U(front), "front", w, d))
    # second screen per opening on an inner track, set back in the opening and overlapping the first
    sy = T * 0.5
    inner = [shoji_panel(-9.6, -4.0, FLOOR + 0.2, FLOOR + 29.8, rail=0.0).translate((0, sy + fdm_pick(1.2, 1.5), 0)),
             shoji_panel(4.4, 10.0, FLOOR + 0.2, FLOOR + 29.8, rail=0.0).translate((0, sy + fdm_pick(1.2, 1.5), 0))]
    track = [box(u - ww / 2 - 0.1, u + ww / 2 + 0.1, sy - 0.2, sy + fdm_pick(1.4, 1.7), FLOOR - 0.1, FLOOR + 0.3) for u, ww in ops]
    adds.append(on_face(U(inner + track), "front", w, d))
    body = U([body] + adds)
    ix0, ix1, iy0, iy1 = -w / 2 + T, w / 2 - T, -d / 2 + T, d / 2 - T
    g = fdm_pick(0.4, 0.6)
    seams = [box(x - g / 2, x + g / 2, iy0 - 1, iy1 + 1, FLOOR - 0.3, FLOOR + 1) for x in np.arange(ix0 + 7.0, ix1, 7.0)]
    seams += [box(ix0 - 1, ix1 + 1, iy0 + 8.5 - g / 2, iy0 + 8.5 + g / 2, FLOOR - 0.3, FLOOR + 1)]
    body = D(body, seams)
    parts = []
    # alcove at the back left: dais, post, scroll
    ax1 = ix0 + 10.0
    parts += [box(ix0 - 0.01, ax1, iy1 - 4.5, iy1 + 0.01, FLOOR - 0.1, FLOOR + 1.6),
              box(ax1 - 1.4, ax1, iy1 - 4.8, iy1 + 0.01, FLOOR - 0.1, h),
              box(ix0 + 2.5, ax1 - 3.0, iy1 - fdm_min(0.6, 1.0), iy1 + 0.01, FLOOR + 6.0, FLOOR + 22.0)]
    parts += [cyl_x(iy1 - fdm_min(0.6, 0.8), z, fdm_min(0.6, 0.8), ix0 + 1.9, ax1 - 2.4) for z in (FLOOR + 6.0, FLOOR + 22.0)]
    # armour stand: a box seat, a cuirass block, a helmet with side flaps and a crest plate
    axx, ayy = ix1 - 5.0, iy1 - 4.0
    parts += [box(axx - 3.0, axx + 3.0, ayy - 2.5, ayy + 2.5, FLOOR - 0.1, FLOOR + 4.0),
              Manifold.batch_hull([box(axx - 2.2, axx + 2.2, ayy - 1.6, ayy + 1.6, FLOOR + 4.0, FLOOR + 4.1),
                                   box(axx - 2.8, axx + 2.8, ayy - 2.0, ayy + 2.0, FLOOR + 9.0, FLOOR + 9.6)]),
              box(axx - 3.4, axx + 3.4, ayy - 1.0, ayy + 1.0, FLOOR + 8.6, FLOOR + 10.0),
              Manifold.sphere(2.0, 32).translate((axx, ayy, FLOOR + 11.4)) ^ box(axx - 3, axx + 3, ayy - 3, ayy + 3, FLOOR + 10.0, FLOOR + 14),
              cyl(axx, ayy, FLOOR + 9.6, 2.9, 1.0, 32, r2=2.2),
              box(axx - 1.8, axx + 1.8, ayy - 1.8 - fdm_min(0.6, 1.0), ayy - 1.2, FLOOR + 12.0, FLOOR + 15.0)]
    # sword rack on a low stand, a chest
    parts += [box(-2.0, 6.0, iy1 - 3.0, iy1 + 0.01, FLOOR - 0.1, FLOOR + 1.2),
              box(-2.0, -1.0, iy1 - 3.0, iy1 - 1.0, FLOOR, FLOOR + 6.0), box(5.0, 6.0, iy1 - 3.0, iy1 - 1.0, FLOOR, FLOOR + 6.0)]
    parts += [cyl_x(iy1 - 2.0, z, config.r_haft(0.55), -3.0, 7.0, 12) for z in (FLOOR + 3.6, FLOOR + 5.6)]
    parts.append(box(ix1 - 6.0, ix1 - 0.01, iy0 + 1.0, iy0 + 5.0, FLOOR - 0.1, FLOOR + 4.0))
    body = U([body] + parts)
    house = body.translate((HX, HY, PH + 1.6 - FLOOR + FLOOR))
    # footing and veranda (world)
    zf0 = PH + 1.6
    foot = box(HX - w / 2 - 0.7, HX + w / 2 + 0.7, HY - d / 2 - 0.7, HY + d / 2 + 0.7, PH - 0.2, zf0)
    yv0 = HY - d / 2 - VER
    deck = box(HX - w / 2, HX + w / 2, yv0, HY - d / 2 + 0.1, PH - 0.2, zf0 + FLOOR)
    gg = fdm_pick(0.34, 0.6)
    deck = D(deck, [box(x - gg / 2, x + gg / 2, yv0 - 1, HY - d / 2, zf0 + FLOOR - 0.3, zf0 + FLOOR + 1) for x in np.arange(HX - w / 2 + 2.7, HX + w / 2 - 0.5, 2.4)])
    step = box(HX - 7.0 - 4.0, HX - 7.0 + 4.0, yv0 - 3.2, yv0 + 0.1, PH - 0.2, PH + 1.8)
    # flat shoe stones: one before the step, one under the second opening
    srng = np.random.default_rng(2461)
    shoes = [rock(HX - 7.0, yv0 - 5.4, PH, 3.0, 2.0, 1.4, srng, yaw=5.0),
             rock(HX + 8.0, yv0 - 1.9, PH, 3.2, 1.8, 1.6, srng, yaw=-4.0)]
    return U([foot, house.translate((0, 0, zf0 - (PH + 1.6))), deck, step] + shoes)


def _garden(rng):
    parts = []
    for i, (x, y) in enumerate(_pond_pts(n=24, grow=0.3)):
        if rng.random() < 0.15:
            continue
        s = rng.uniform(1.3, 2.1)
        parts.append(rock(x, y, ZW + 0.3, s, s * rng.uniform(0.7, 1.0), rng.uniform(2.8, 3.8), rng, yaw=float(rng.uniform(0, 180))))
    parts += [rock(-28.0, 18.0, PH, 3.6, 2.8, 5.0, rng, yaw=30.0), rock(-24.0, 22.0, PH, 2.4, 2.0, 3.4, rng, yaw=80.0),
              rock(-8.0, 14.0, PH, 2.6, 2.0, 3.2, rng, yaw=10.0)]
    stones = [(0.0, -24.0), (1.0, -19.0), (-0.5, -14.0), (1.0, -9.0), (3.0, -4.0)]
    for x, y in stones:
        parts.append(rock(x, y, PH, 2.2, 1.8, 1.4, rng, yaw=float(rng.uniform(0, 180))))
    parts.append(_lantern(-8.0, -12.0).translate((0, 0, PH - 0.4)))      # _lantern stands on z = 0
    parts.append(_res_pine(-27.0, -10.0, rng))
    # moss patches round the pond, between its edging rocks
    mrng = np.random.default_rng(2462)
    for x, y in _pond_pts(n=11, grow=2.4):
        parts.append(Manifold.sphere(1.0, 12).scale((mrng.uniform(1.2, 1.8), mrng.uniform(1.0, 1.6), 0.6)).translate((x, y, PH + 0.05)))
    return U(parts)


def _res_pine(x, y, rng):
    """Cloud-pruned pine placed for this plot: the trunk leans to the right-front, away from the left
    wall, and the branch pads are kept inside the perimeter walls (the shared jp_lantern_garden._pine
    clamps its pads to the 2x2 lantern-garden plate)."""
    xlo, xhi = -H3 + 1.0 + T + 0.6, H3 - 1.0 - T - 0.6
    ylo, yhi = GY + GD / 2 + 0.6, H3 - 1.0 - T - 0.6
    pts = []
    n = 9
    for i in range(n + 1):
        f = i / n
        pts.append(np.array([x + 4.0 * f + 1.0 * math.sin(3.2 * f), y - 1.5 * f + 0.8 * math.sin(2.5 * f + 1), PH - 0.4 + 28.0 * f]))
    rad = [2.1 - 1.0 * (i / n) for i in range(n + 1)]
    parts = [cyl(x, y, PH - 0.4, 3.0, 1.0, 20, r2=2.0)]
    for i in range(n):
        parts.append(rod(pts[i], pts[i + 1], rad[i], seg=14))
        parts.append(Manifold.sphere(rad[i + 1], 14).translate(tuple(pts[i + 1])))
    if not config.FDM:
        for i in range(1, n - 1):
            for k in range(3):
                a = 2.1 * i + 2.1 * k
                p = pts[i] + 0.5 * (pts[i + 1] - pts[i])
                r = rad[i] * 0.95
                parts.append(Manifold.sphere(0.55, 8).scale((1, 1, 1.8)).translate((p[0] + r * math.cos(a), p[1] + r * math.sin(a), p[2])))
    branches = [(3, (5.5, 3.5, 2.0), (5.0, 3.6, 1.8)), (5, (-1.5, -5.5, 2.5), (5.2, 3.8, 1.8)), (7, (4.5, -2.5, 2.0), (4.6, 3.4, 1.7))]
    for i, (dx, dy, dz), (rx, ry, h) in branches:
        a = pts[i]
        b = a + np.array([dx, dy, dz])
        b[0] = float(np.clip(b[0], xlo + rx, xhi - rx))
        b[1] = float(np.clip(b[1], ylo + ry, yhi - ry))
        parts.append(rod(a, b, rad[i] * 0.6, seg=10))
        parts.append(_pad(b[0], b[1], b[2] - 0.2, rx, ry, h, rng))
    top = pts[-1]
    parts.append(_pad(top[0], top[1], top[2] - 0.5, 4.4, 3.6, 2.0, rng))
    return U(parts)


def _plate(rng):
    plate = box(-H3, H3, -H3, H3, 0, PH)
    plate = plate - _pond(ZW, PH + 1)
    rake, zone = _raking()
    plate = plate - (_pits(-H3 + 3.0, H3 - 3.0, GY + GD / 2 + 1.0, H3 - 3.0, PH, rng, density=0.08) - zone)
    plate = plate - rake
    rw, rh = fdm_pick((0.75, 0.2), (1.1, 0.3))
    deco = []
    for cx, cy, r0 in ((PCX + 3.0, PCY + 1.0, 1.4), (PCX - 3.5, PCY - 1.5, 1.0)):
        for k in range(2):
            r = r0 + k * fdm_pick(1.5, 2.2)
            deco.append(cyl(cx, cy, ZW - 0.1, r + rw / 2, rh + 0.1, 40) - cyl(cx, cy, ZW - 0.2, r - rw / 2, rh + 0.4, 40))
    pond = _pond(ZW - 0.2, ZW + 1.0, grow=0.01)
    return U([plate] + [x ^ pond for x in deco])


def _raking():
    """Raked gravel in the open yard on the left: straight furrows along X, and two rings following
    the pond outline. V-cut furrows (45-degree flanks). Returns (cutters, raked zone)."""
    dep = fdm_pick(0.3, 0.4)
    pitch = fdm_pick(1.4, 1.8)
    x0, x1, y0, y1 = -H3 + 1.0 + T + 1.0, -5.5, GY + GD / 2 + 1.6, 13.0
    zone = box(x0, x1, y0, y1, -1, 10)
    g0 = 4.6
    keep_out = U([_pond(-1, 10, grow=g0 + 2 * pitch + 0.4), cyl(-27.0, -10.0, -1, 4.2, 12, 24), cyl(-8.0, -12.0, -1, 4.0, 12, 24),
                  cyl(-8.0, 14.0, -1, 3.6, 12, 24)])
    lines = [vgroove((x0 - 1, y, PH), (x1 + 1, y, PH), (0, 0, 1), dep) for y in np.arange(y0 + 0.8, y1 - 0.5, pitch)]
    straight = (U(lines) ^ zone) - keep_out
    rings = []
    for g in (g0, g0 + pitch, g0 + 2 * pitch):
        pp = _pond_pts(n=48, grow=g)
        for a_, b_ in zip(pp, pp[1:] + pp[:1]):
            rings.append(vgroove((a_[0], a_[1], PH), (b_[0], b_[1], PH), (0, 0, 1), dep))
    ring = (U(rings) ^ zone) - U([cyl(-27.0, -10.0, -1, 4.2, 12, 24), cyl(-8.0, 14.0, -1, 3.6, 12, 24)])
    return U([straight, ring]), zone


def _grooves(roof, info):
    Xg, B = info["gable_x"], info["B"]
    outline = gable_outline(info)
    zg = outline[0][1]
    tri = [(float(np.sign(y)) * max(0.0, abs(y) - 1.0), z - 1.0) for y, z in outline]
    gw = fdm_pick(0.34, 0.6)
    cuts = []
    for s in (-1, 1):
        xo = s * Xg
        gp = prism(tri, xo - 1.0, xo + 1.0)
        for y in np.arange(-B + 2.4, B - 1.0, 2.4):
            gx0, gx1 = sorted((xo, xo - s * 0.3))
            cuts.append(box(gx0 - 0.01, gx1 + 0.01, y - gw / 2, y + gw / 2, zg - 1, zg + 40) ^ gp)
    return D(roof, cuts)


def _cross_gable(roof, info):
    """Raised cross gable over the gate passage on the front slope of the gatehouse roof (roof-local
    frame, ridge along X at y = 0): a concave-sided gable whose ridge stands 0.6 mm above the main
    ridge, with a recessed gable face, bargeboards following its edges, a hanging ornament under the
    apex, a ridge cap and round-tile rows down both slopes."""
    B, H = info["B"], info["H"]
    bw = PW / 2 + 1.0
    yf = -B + 1.0                                        # gable face, 1 mm in from the eave edge
    zb = float(H(1.0)) - 0.6                             # base, buried in the main slope
    zap = info["ridge_top"] + 0.6
    k = 1.6

    def zc(x):
        return zb + (zap - zb) * (1.0 - min(1.0, abs(x) / bw)) ** k

    xs = np.linspace(-bw, bw, 25)
    prof = [(float(x), zc(x)) for x in xs] + [(bw, zb - 1.0), (-bw, zb - 1.0)]
    A = np.array([[1, 0, 0], [0, 0, 1], [0, 1, 0]], float)      # profile (x, z), extruded along y
    body = prism(_ccw_xy(prof), yf, 0.2, A=A)
    # recessed gable face: the same outline shrunk, cut 0.6 mm deep
    sh = [(float(x) * 0.78, zb + 0.9 + (zc(x) - zb) * 0.72) for x in xs]
    body = body - prism(_ccw_xy(sh + [(0.78 * bw, zb + 0.9), (-0.78 * bw, zb + 0.9)]), yf - 1.0, yf + 0.6, A=A)
    r = fdm_pick(0.6, 0.7)
    adds = []
    yb = yf - 0.3
    for x_a, x_b in zip(xs[:-1], xs[1:]):
        adds.append(rod((x_a, yb, zc(x_a) + 0.1), (x_b, yb, zc(x_b) + 0.1), r, 10))
    adds.append(cyl_y(0.0, zap + 0.2, fdm_pick(0.9, 1.0), yf - 0.2, -0.2, 16))
    adds.append(box(-1.0, 1.0, yb - fdm_pick(0.4, 0.55), yf + 0.9, zap - 3.0, zap - 0.2))      # reaches the recess back
    adds.append(cyl_y(0.0, zap - 3.0, 1.0, yb - fdm_pick(0.4, 0.55), yb + fdm_pick(0.4, 0.55), 20))
    rt, pitch = fdm_pick((0.45, 1.6), (0.6, 2.0))
    for y in np.arange(yf + 1.0, -0.5, pitch):
        for sgn in (-1, 1):
            xx = np.linspace(0.6, bw * 0.92, 7) * sgn
            for x_a, x_b in zip(xx[:-1], xx[1:]):
                adds.append(rod((x_a, y, zc(x_a)), (x_b, y, zc(x_b)), rt, 10))
    return U([roof, body] + adds)


def _ccw_xy(pts):
    a = 0.0
    for (x0, y0), (x1, y1) in zip(pts, pts[1:] + pts[:1]):
        a += x0 * y1 - x1 * y0
    return pts if a > 0 else pts[::-1]


@make_room(("walls", "gate_roof"), ("walls", "house_roof"), limit=130)
def jp_samurai_residence(seed=246):
    rng = np.random.default_rng(seed)
    walls_ = U([_plate(rng), _perimeter(rng), _gatehouse(rng), _house(rng), _garden(rng)])
    groof, gi = hip_roof(GW, GD, PH - FLOOR + GH, np.random.default_rng(seed + 1), kind="tile", gable=4.0, oe=2.4,
                         s0=0.5, s1=1.5, p=1.6, lift=1.4, ridge_rise=1.6)
    groof = _cross_gable(_grooves(groof, gi), gi).translate((0, GY, 0))
    hroof, hi = hip_roof(HW_, HD_, PH + 1.6 + HH, np.random.default_rng(seed + 2), kind="tile", gable=7.0, oe=OE,
                         s0=0.5, s1=1.5, p=1.6, lift=1.8, ridge_rise=2.0)
    hroof = _grooves(hroof, hi).translate((HX, HY, 0))
    return {"walls": walls_, "gate_roof": groof, "house_roof": hroof}


jp_samurai_residence.open_view = (("gate_roof", "house_roof"),)

JP_SAMURAI_RESIDENCE = {
    "jp_samurai_residence": ("Warrior's Residence", (3, 3), jp_samurai_residence),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/jp_samurai_residence.py",
#  "items": [
#   {"id": "village:jp_samurai_residence", "name": "Warrior's Residence", "kind": "building", "grid_w": 3, "grid_h": 3, "preview": "dnd-minis/previews/village/jp_samurai_residence.jpg", "function": "jp_samurai_residence",
#    "tags": {
#     "environment": ["urban"],
#     "origin": ["japanese"],
#     "set": ["japanese"]}}
#  ]}
# ///
