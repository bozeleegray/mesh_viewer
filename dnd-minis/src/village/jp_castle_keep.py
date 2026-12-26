"""Japan-Inspired Village (#230): Castle Keep (#237, `jp_castle_keep`, 3x3).

A three-storey castle keep on a battered stone base in a raked-gravel square. The base is a
truncated pyramid of stepped stone courses with staggered vertical joints; a stair is cut into its
front up to the keep door. Each storey is a white plaster shell with a dark board band at its foot,
square, round and triangular loopholes, and barred windows on the upper storeys; the ground storey
has projecting stone-drop bays at the front corners (45-degree undersides with a drop slot in the
floor of each). The pieces stack like the pagoda's: each tier is a round-tile hip roof with lifted
corners (curved roof kit, vkit_hip.hip_roof, #136) carrying a triangular front gable with board
grooves, plus the storey standing on it, and drops onto the storey below on the roof's locating lip.
The top roof is a round-tile hip-and-gable roof whose ridge ends carry curling scroll ornaments
(an original design: a rising wave-scroll on a block, ending in a bead). Inside: floorboards,
a stair block and weapon racks on the ground floor, chests and a table above. Four pieces: base
(plate, stone base and ground storey), tier1, tier2 and top. Original design; not a copy of a
specific building.

Detail pass (#575): concave battered base with V-cut irregular joints, side gables on tier1, a cusped
(bell) front gable on tier2, larger ridge ornaments with scales and a fin row, plank shutters on the
upper windows, an outer gallery round the top storey, and a low outer wall with a gateway."""
import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.vkit import CLEAR, FLOOR, T, D, U, box, cyl, cyl_x, cyl_y, floorboards, on_face, prism, rod, shell
from village.vkit_hip import gable_outline, hip_roof
from village.vkit_masonry import lattice_screen
from village.vkit import vgroove
from village.vkit_fit import make_room

H3 = 38.1 - 0.3
CY = 2.0
ZB = 9.6                               # top of the battered stone base
BX0, BY0, BX1, BY1 = 30.0, 27.0, 26.0, 23.0   # base half sizes at the bottom and the top
SIZES = ((44.0, 42.0), (34.0, 30.0), (26.0, 22.0))
HEIGHTS = (34.0, 17.0, 14.0)
OES = (5.0, 4.5, 4.0)
LIP = 3.0


def _hb(k, n):
    """Half sizes of the base at course boundary k of n: a concave batter (flared foot, near-vertical top)."""
    f = (1.0 - k / n) ** 2
    return BX1 + (BX0 - BX1) * f, BY1 + (BY0 - BY1) * f


def _base(rng):
    """Battered base with a concave (curved) profile: six courses, each a frustum between the half
    sizes at its boundaries, with V-cut bed joints and irregular, staggered V-cut head joints and
    long-and-short corner stones."""
    n = 6
    ch = ZB / n
    courses, joints = [], []
    dep = fdm_pick(0.35, 0.45)
    for k in range(n):
        (hx0, hy0), (hx1, hy1) = _hb(k, n), _hb(k + 1, n)
        z0, z1 = k * ch, (k + 1) * ch
        courses.append(Manifold.batch_hull([box(-hx0, hx0, CY - hy0, CY + hy0, z0, z0 + 0.01),
                                            box(-hx1, hx1, CY - hy1, CY + hy1, z1 - 0.01, z1 + 0.01)]))
        # faces: (outward horizontal unit, half length along the face, run inward over the course)
        for hdir, (L0, L1), (r0, r1) in (((0, -1, 0), (hx0, hx1), (hy0, hy1)), ((0, 1, 0), (hx0, hx1), (hy0, hy1)),
                                         ((-1, 0, 0), (hy0, hy1), (hx0, hx1)), ((1, 0, 0), (hy0, hy1), (hx0, hx1))):
            h = np.array(hdir, float)
            t = np.array([-h[1], h[0], 0.0])                           # along the face
            nrm = h * ch + np.array([0, 0, 1.0]) * (r0 - r1)
            nrm /= np.linalg.norm(nrm)
            c0 = np.array([0, CY, z0]) + h * r0
            c1 = np.array([0, CY, z1]) + h * r1
            if k > 0:
                joints.append(vgroove(c0 - t * (L0 + 1), c0 + t * (L0 + 1), nrm, dep))
            # head joints: irregular lengths; the corner stones alternate long and short
            u = -L0 + (4.2 if k % 2 else 2.4)
            while u < L0 - 2.0:
                joints.append(vgroove(c0 + t * u + np.array([0, 0, 0.15]), c1 + t * u * (L1 / L0) + np.array([0, 0, 0.4]), nrm, dep))
                u += rng.uniform(3.4, 6.6)
    base = D(U(courses), joints)
    # stair cut into the front, with a stone cheek either side
    yf = CY - BY0
    sw = 6.0
    notch = box(-sw, sw, yf - 1, CY - BY1 + 1.8, 0.8, ZB + 1)
    base = base - notch
    nst = 6
    run = (CY - BY1 + 1.8 - yf) / nst
    steps = [box(-sw - 0.01, sw + 0.01, yf + k * run, CY - BY1 + 1.9, 0, ZB * (k + 1) / nst) for k in range(nst)]
    return U([base] + steps)


def _loophole(kind, u, z, s=1.8):
    """Face-local loophole cutter: square, round or triangular, through the wall."""
    if kind == "sq":
        return box(u - s / 2, u + s / 2, -0.5, T + 0.5, z - s / 2, z + s / 2)
    if kind == "rd":
        return cyl_y(u, z, s / 2 + 0.1, -0.5, T + 0.5, 20)
    tri = [(u - s * 0.65, z - s * 0.5), (u + s * 0.65, z - s * 0.5), (u, z + s * 0.6)]
    return prism([(a, b) for a, b in tri], -0.5, T + 0.5, A=np.array([[1, 0, 0], [0, 0, 1], [0, 1, 0]], float))


def _band(L, h):
    pr = fdm_pick(0.5, 0.6)
    slab = box(-L / 2, L / 2, -pr, 0.05, 0.0, h)
    g = fdm_pick(0.34, 0.6)
    grooves = [box(x - g / 2, x + g / 2, -pr - 0.1, -pr + 0.3, -0.1, h + 0.1) for x in np.arange(-L / 2 + 2.0, L / 2 - 0.5, 2.0)]
    cap = box(-L / 2, L / 2, -pr - 0.5, 0.05, h - 0.1, h + fdm_min(1.0, 1.5))
    return U([D(slab, grooves), cap])


def _storey(k, rng):
    """Storey k shell (origin at its floor-slab bottom) with board band, loopholes, windows, interior."""
    w, d = SIZES[k]
    h = HEIGHTS[k]
    body = shell(w, d, h, floor=FLOOR)
    adds = []
    kinds = ("sq", "rd", "tri")
    for i, face in enumerate(("front", "right", "back", "left")):
        L = w if face in ("front", "back") else d
        cuts = []
        if k == 0 and face == "front":
            cuts.append(box(-5.0, 5.0, -0.1, T + 0.1, FLOOR, FLOOR + 30.0))
        zl = FLOOR + (9.0 if k == 0 else 4.0)
        n = max(2, int(L // 8))
        for j in range(n):
            u = -L / 2 + (j + 0.5) * L / n
            if k == 0 and face == "front" and (abs(u) < 8.0 or abs(u) > w / 2 - 9.0):     # door and stone-drop bays
                continue
            cuts.append(_loophole(kinds[(i + j) % 3], u, zl, fdm_pick(1.8, 2.2)))
        if k > 0 or face != "front":
            ww, hh = (8.0, 6.0) if k == 0 else (min(9.0, L - 10.0), h - FLOOR - 8.0)
            wz = FLOOR + (20.0 if k == 0 else 7.0)
            cuts.append(box(-ww / 2, ww / 2, -0.1, T + 0.1, wz, wz + hh))
            bw = fdm_min(0.7, 1.0)
            bars = [box(x - bw / 2, x + bw / 2, 0.6, 0.6 + fdm_min(0.8, 1.1), wz - 0.1, wz + hh + 0.1)
                    for x in np.arange(-ww / 2 + 1.4, ww / 2 - 0.6, fdm_pick(1.6, 2.2))]
            fr = box(-ww / 2 - 1.0, ww / 2 + 1.0, -fdm_min(0.8, 1.2), 0.05, wz - 1.0, wz + hh + 1.0) - box(-ww / 2, ww / 2, -2, 1, wz, wz + hh)
            adds += [on_face(U(bars), face, w, d), on_face(fr, face, w, d)]
            if k > 0:
                # two plank shutters hinged open flat against the wall either side of the frame
                st_ = fdm_min(0.8, 1.4)
                sw_ = min(ww / 2, L / 2 - ww / 2 - 1.6)
                shut = [box(ww / 2 + 1.1, ww / 2 + 1.1 + sw_, -st_, 0.05, wz - 0.6, wz + hh + 0.6),
                        box(-ww / 2 - 1.1 - sw_, -ww / 2 - 1.1, -st_, 0.05, wz - 0.6, wz + hh + 0.6)]
                gg = fdm_pick(0.34, 0.6)
                sg2 = [box(sgn * (ww / 2 + 1.1 + f * sw_) - gg / 2, sgn * (ww / 2 + 1.1 + f * sw_) + gg / 2, -st_ - 0.1, -st_ + 0.3, wz - 0.7, wz + hh + 0.7)
                       for sgn in (-1, 1) for f in (1 / 3, 2 / 3)] if not config.FDM else []
                adds.append(on_face(D(U(shut), sg2), face, w, d))
        for c in cuts:
            body = body - on_face(c, face, w, d)
        hb = FLOOR + (6.0 if k == 0 else 2.5)
        band = _band(L, hb)
        # notch the band round each opening; a notch whose foot falls inside the cap is taken down to
        # the slab top, so it leaves no thin strip of cap under the opening
        band = D(band, [box(*(lambda b: (b[0], b[3], -3.0, 1.0, (min(b[2], hb - 0.2) if b[2] < hb + 1.6 else b[2]), b[5]))(c.bounding_box()))
                        for c in cuts])
        adds.append(on_face(band, face, w, d))
        adds.append(on_face(box(-L / 2, L / 2, -0.6, 0.05, h - fdm_min(1.0, 1.2), h), face, w, d))     # head beam
    if k == 0:
        # plank door leaves standing open and a heavy lintel
        lint = box(-6.4, 6.4, -0.9, T, FLOOR + 30.0, FLOOR + 32.4)
        jambs = [box(s * 5.0 - (0.8 if s > 0 else -0.8) - 0.8, s * 5.0 + 0.8, -0.9, T, FLOOR, FLOOR + 30.0) for s in (-1, 1)]
        jambs = [box(-6.6, -5.0, -0.9, T, FLOOR, FLOOR + 30.1), box(5.0, 6.6, -0.9, T, FLOOR, FLOOR + 30.1)]
        leaf = [box(-6.4 - 5.0, -6.8, fdm_pick(-1.0, -1.3), 0.05, FLOOR + 0.2, FLOOR + 29.8), box(6.8, 6.8 + 4.6, fdm_pick(-1.0, -1.3), 0.05, FLOOR + 0.2, FLOOR + 29.8)]
        studs = [Manifold.sphere(0.45 if not config.FDM else 0.6, 10).translate((x, fdm_pick(-1.0, -1.3), z))
                 for x in (-9.0, 9.2) for z in np.arange(FLOOR + 4.0, FLOOR + 28.0, 4.0)]
        adds.append(on_face(U([lint] + jambs + leaf + studs), "front", w, d))
        # stone-drop bays at the front corners: 45-degree underside, drop slot in the bay floor
        for s in (-1, 1):
            u = s * (w / 2 - 4.5)
            prof = [(0.05, FLOOR + 6.0), (-3.0, FLOOR + 6.0), (-3.0, FLOOR + 3.0), (0.05, FLOOR - 0.05)]
            bay = prism(prof, u - 3.5, u + 3.5)
            bay = bay + box(u - 3.5, u + 3.5, -3.0, 0.05, FLOOR + 6.0, FLOOR + 9.4)
            bay = bay + box(u - 3.8, u + 3.8, -3.3, 0.05, FLOOR + 9.4, FLOOR + 10.4)
            slot = box(u - 2.0, u + 2.0, -1.9, -0.9, FLOOR - 1, FLOOR + 8.0)
            hole = box(u - 2.0, u + 2.0, -0.2, T + 0.5, FLOOR + 1.0, FLOOR + 8.0)
            body = body - on_face(hole, "front", w, d)
            adds.append(on_face(D(bay, [slot, box(u - 2.0, u + 2.0, -1.9, 0.06, FLOOR + 1.0, FLOOR + 8.0)]), "front", w, d))
    body = U([body] + adds)
    if k == 0:                                            # open the stone-drop bays through the band too
        body = D(body, [on_face(box(s * (w / 2 - 4.5) - 2.0, s * (w / 2 - 4.5) + 2.0, -1.9, T + 0.5, FLOOR + 1.0, FLOOR + 8.0), "front", w, d)
                        for s in (-1, 1)])
    body = D(body, [floorboards(w, d, FLOOR, pitch=2.6)])
    if k == 2:
        body = U([body, _gallery(w, d)])
    ix0, ix1, iy0, iy1 = -w / 2 + T, w / 2 - T, -d / 2 + T, d / 2 - T
    parts = []
    if k == 0:
        nst, sw = 8, 3.0
        for j in range(nst):
            x0 = ix1 - 6.0 - (j + 1) * sw
            parts.append(box(x0, x0 + sw if j else ix1 - 6.0, iy1 - 5.0, iy1 + 0.01, FLOOR - 0.1, FLOOR + 3.4 * (nst - j)))
        for y0 in (iy0 + 8.0,):
            parts.append(box(ix0 - 0.01, ix0 + 1.4, y0, y0 + 12.0, FLOOR + 10.0, FLOOR + 11.2))
            parts.append(box(ix0 - 0.01, ix0 + 3.0, y0, y0 + 12.0, FLOOR - 0.1, FLOOR + 1.2))
            parts += [cyl(ix0 + 1.8, y, FLOOR + 1.0, config.r_haft(0.5), 18.0, 10) for y in np.arange(y0 + 1.5, y0 + 11.0, 2.4)]
        parts.append(box(ix1 - 7.0, ix1 - 0.01, iy0 + 2.0, iy0 + 6.0, FLOOR - 0.1, FLOOR + 4.0))
    else:
        parts.append(box(ix0 + 1.0, ix0 + 6.0, iy1 - 4.0, iy1 - 0.01, FLOOR - 0.1, FLOOR + 3.5))
        parts.append(box(-3.0, 3.0, -2.0, 2.0, FLOOR + 2.2, FLOOR + 2.2 + fdm_min(0.8, 1.2)))
        parts += [box(s * 2.5 - 0.5, s * 2.5 + 0.5, -1.6, 1.6, FLOOR - 0.1, FLOOR + 2.3) for s in (-1, 1)]
    return U([body] + parts)


def _gallery(w, d, out=3.0):
    """Outer gallery round the top storey at its floor: a deck on a 45-degree underside (a ring, so the
    stacking cavity under the storey stays clear), plank grooves, posts and two rails."""
    deck = Manifold.batch_hull([box(-w / 2 - out, w / 2 + out, -d / 2 - out, d / 2 + out, FLOOR - 1.0, FLOOR),
                                box(-w / 2, w / 2, -d / 2, d / 2, FLOOR - 1.0 - out - 0.01, FLOOR - 1.0 - out)])
    deck = deck - box(-w / 2 + T, w / 2 - T, -d / 2 + T, d / 2 - T, -10, FLOOR - 0.5)
    planks = [vgroove((x, -d / 2 - out - 1, FLOOR), (x, d / 2 + out + 1, FLOOR), (0, 0, 1), fdm_pick(0.25, 0.35))
              for x in np.arange(-w / 2 - out + 2.0, w / 2 + out - 1.0, 2.0)]          # V-cut plank joints
    deck = D(deck, [U(planks) - box(-w / 2 - 0.4, w / 2 + 0.4, -d / 2 - 0.4, d / 2 + 0.4, -10, 10)])     # grooves stop short of the walls
    po = out - 0.7
    pr = config.r_haft(0.5)
    hx, hy = w / 2 + po, d / 2 + po
    posts = []
    for x in np.linspace(-hx, hx, max(2, int(2 * hx // 3.4) + 1)):
        posts += [cyl(x, -hy, FLOOR - 0.1, pr, 3.8, 10), cyl(x, hy, FLOOR - 0.1, pr, 3.8, 10)]
    for y in np.linspace(-hy, hy, max(2, int(2 * hy // 3.4) + 1))[1:-1]:
        posts += [cyl(-hx, y, FLOOR - 0.1, pr, 3.8, 10), cyl(hx, y, FLOOR - 0.1, pr, 3.8, 10)]
    rw = fdm_min(0.8, 1.1)
    rails = []
    for zr in (FLOOR + 1.8, FLOOR + 3.4):
        rails += [box(-hx - rw / 2, hx + rw / 2, sy * hy - rw / 2, sy * hy + rw / 2, zr, zr + rw) for sy in (-1, 1)]
        rails += [box(sx * hx - rw / 2, sx * hx + rw / 2, -hy - rw / 2, hy + rw / 2, zr, zr + rw) for sx in (-1, 1)]
    return U([deck] + posts + rails)


def _outer_walls(za, rng):
    """Low stone outer wall round the plate with a coped top, V-cut joints and a front gateway of two
    posts and two crossbeams in line with the stair."""
    t, hw, gw2 = 2.4, 5.5, 7.5
    e = H3
    runs = [(-e, e, e - t, e), (-e, -e + t, -e, e), (e - t, e, -e, e), (-e, -gw2, -e, -e + t), (gw2, e, -e, -e + t)]
    parts, cuts = [], []
    dep = fdm_pick(0.35, 0.45)
    for x0, x1, y0, y1 in runs:
        parts.append(box(x0, x1, y0, y1, za - 0.2, za + hw))
        if x1 - x0 >= y1 - y0:
            parts.append(box(x0, x1, y0 - 0.4, y1 + 0.4, za + hw, za + hw + 0.8) ^ box(-e, e, -e, e, 0, 50))
            parts.append(cyl_x((y0 + y1) / 2, za + hw + 0.8, fdm_pick(0.8, 0.9), x0, x1, 16))
            for yf, sgn in ((y0, -1), (y1, 1)):
                if abs(yf) > e - 0.01:
                    continue                                                   # outer face is the plate edge
                for row, zz in enumerate((za + 1.9, za + 3.7)):
                    cuts.append(vgroove((x0, yf, zz), (x1, yf, zz), (0, sgn, 0), dep))
                for row, (zl, zh) in enumerate(((za, za + 1.9), (za + 1.9, za + 3.7), (za + 3.7, za + hw))):
                    for xx in np.arange(x0 + 1.5 + 1.7 * (row % 2) + rng.uniform(0, 0.8), x1 - 1.0, 3.4):
                        cuts.append(vgroove((xx, yf, zl + 0.2), (xx, yf, zh), (0, sgn, 0), dep))
        else:
            parts.append(box(x0 - 0.4, x1 + 0.4, y0, y1, za + hw, za + hw + 0.8) ^ box(-e, e, -e, e, 0, 50))
            parts.append(cyl_y((x0 + x1) / 2, za + hw + 0.8, fdm_pick(0.8, 0.9), y0, y1, 16))
            for xf, sgn in ((x0, -1), (x1, 1)):
                if abs(xf) > e - 0.01:
                    continue
                for zz in (za + 1.9, za + 3.7):
                    cuts.append(vgroove((xf, y0, zz), (xf, y1, zz), (sgn, 0, 0), dep))
                for row, (zl, zh) in enumerate(((za, za + 1.9), (za + 1.9, za + 3.7), (za + 3.7, za + hw))):
                    for yy in np.arange(y0 + 1.5 + 1.7 * (row % 2) + rng.uniform(0, 0.8), y1 - 1.0, 3.4):
                        cuts.append(vgroove((xf, yy, zl + 0.2), (xf, yy, zh), (sgn, 0, 0), dep))
    walls = D(U(parts), cuts)
    # gateway: posts at the opening, a tie beam and a longer top beam with tilted ends
    pw = 1.8
    gate = [box(-gw2, -gw2 + pw, -e, -e + pw + 0.4, za - 0.2, za + 15.0), box(gw2 - pw, gw2, -e, -e + pw + 0.4, za - 0.2, za + 15.0)]
    gate.append(box(-gw2 - 0.6, gw2 + 0.6, -e + 0.2, -e + pw + 0.2, za + 11.5, za + 12.7))
    gate.append(box(-gw2 - 2.4, gw2 + 2.4, -e + 0.1, -e + pw + 0.3, za + 15.0, za + 16.4))
    gate += [Manifold.batch_hull([box(sx * (gw2 + 2.4) - 0.01, sx * (gw2 + 2.4) + 0.01, -e + 0.1, -e + pw + 0.3, za + 15.0, za + 16.4),
                                  box(sx * (gw2 + 3.4) - 0.01, sx * (gw2 + 3.4) + 0.01, -e + 0.1, -e + pw + 0.3, za + 15.8, za + 17.0)])
             for sx in (-1, 1)]
    gate.append(box(-1.2, 1.2, -e + 0.1, -e + pw + 0.3, za + 12.7, za + 15.0))      # strut between the beams
    return U([walls] + gate)


def _front_gable(info, wg, hg, depth, half=None, curved=False):
    """Gable standing on the front slope of a hip roof, its face at the eave line, with board grooves,
    bargeboards and a ridge cap; it runs back into the roof. half: the roof's half extent on that side
    (info["B"] for the front; info["A"] for a side gable, which the caller rotates into place).
    curved: a cusped (bell) gable, rounded at the apex and flaring to the eaves."""
    B = info["B"] if half is None else half
    z0 = float(info["H"](0.0)) - 0.2
    if curved:
        xs = np.linspace(-wg / 2, wg / 2, 25)
        e0 = 0.9                                         # edge height: the flare does not run out to a sliver
        zf = [z0 + e0 + (hg - e0) * (1.0 - (2 * x / wg) ** 2) ** 2 for x in xs]
        tri = [(float(x), float(z)) for x, z in zip(xs, zf)] + [(wg / 2, z0 - 1.0), (-wg / 2, z0 - 1.0)]
        tri = tri[::-1]
    else:
        xs = np.array([-wg / 2, 0.0, wg / 2])
        zf = [z0, z0 + hg, z0]
        tri = [(-wg / 2, z0), (wg / 2, z0), (0.0, z0 + hg)]
    A = np.array([[1, 0, 0], [0, 0, 1], [0, 1, 0]], float)                  # (a, b, e) -> (a, e, b)
    yb = -B + 0.6
    g = prism(tri, yb, yb + depth, A=A)
    gw = fdm_pick(0.34, 0.6)
    grooves = [box(x - gw / 2, x + gw / 2, yb - 0.1, yb + 0.3, z0 - 1, z0 + hg + 1) for x in np.arange(-wg / 2 + 2.0, wg / 2 - 1.0, 2.0)]
    g = D(g, grooves) ^ prism(tri, yb - 1, yb + depth + 1, A=A)
    th = fdm_min(1.0, 1.2)
    barge = []
    lift = [0.2 + 0.4 * (1 - abs(2 * x / wg)) for x in xs]
    xo = [x + (np.sign(x) * 0.4 if abs(x) > wg / 2 - 1e-6 else 0.0) for x in xs]
    for a_ in range(len(xs) - 1):
        barge.append(rod((xo[a_], yb - 0.3, zf[a_] + lift[a_]), (xo[a_ + 1], yb - 0.3, zf[a_ + 1] + lift[a_ + 1]), th * 0.7, 10))
    ridge = rod((0.0, yb - 0.3, z0 + hg + 0.6), (0.0, yb + depth, z0 + hg + 0.6), th, 12)
    crest = cyl_y(0.0, z0 + hg * 0.45, fdm_pick(1.6, 1.8), yb - 0.6, yb + 0.1, 24) - cyl_y(0.0, z0 + hg * 0.45, fdm_pick(0.8, 0.6), yb - 1, yb + 0.2, 20)
    return U([g, ridge, crest] + barge)


def _cavity(w, d, z_wall, cap):
    hx, hy = w / 2 - T - CLEAR - 1.6, d / 2 - T - CLEAR - 1.6
    hx, hy = min(hx, cap[0]), min(hy, cap[1])
    z0 = z_wall - LIP - 0.01
    top = box(-(hx - hy) - 0.01, (hx - hy) + 0.01, -0.01, 0.01, z0 + hy, z0 + hy + 0.01)
    return Manifold.batch_hull([box(-hx, hx, -hy, hy, z0, z0 + 0.01), top]), z0 + hy


def _tier(k, z_wall, rng, seed):
    (wl, dl), (wu, du) = SIZES[k], SIZES[k + 1]
    roof, info = hip_roof(wl, dl, z_wall, np.random.default_rng(seed), kind="tile", gable=None, oe=OES[k],
                          s0=0.7, s1=1.4, p=1.2, lift=2.0, ridge_rise=0.0, lip_depth=LIP)
    ax, ay = wu / 2, du / 2
    H, A, B = info["H"], info["A"], info["B"]
    z_f = max(float(H(A - ax)), float(H(B - ay))) + 1.0
    cav, ridge = _cavity(wl, dl, z_wall, (ax - 1.5, ay - 1.5))
    z_f = max(z_f, ridge + 2.4)
    core = box(-ax, ax, -ay, ay, z_wall - LIP, z_f - FLOOR + 0.1) - cav
    gable = _front_gable(info, wg=min(16.0, wu * 0.6), hg=6.0 if k == 0 else 5.5, depth=B - ay + 1.0, curved=(k == 1))
    if k == 0:                                            # side gables on the first tier
        sg_ = [_front_gable(info, wg=min(14.0, du * 0.55), hg=5.0, depth=A - ax + 1.0, half=A).rotate((0, 0, s * 90.0))
               for s in (-1, 1)]
        gable = U([gable] + sg_)
    st = _storey(k + 1, rng).translate((0, 0, z_f - FLOOR))
    i = ax - T
    j = ay - T
    low = U([roof, core, gable]) - box(-i, i, -j, j, z_f - 0.3, z_f + 80)       # roof clear of the room
    return U([low, st]), z_f - FLOOR + HEIGHTS[k + 1]


def _ornament(x, s, z0):
    """Original ridge-end ornament: a block carrying rows of round scales, a wave-scroll rising and
    curling back toward the roof centre with a row of cone fins along its outer edge, ending in a
    bead. s = +1 at the right ridge end, -1 at the left."""
    sc = 1.3                                              # scale over the first build
    blk = box(x - 1.4 * sc, x + 1.4 * sc, -1.3 * sc, 1.3 * sc, z0 - 0.6, z0 + 1.8 * sc)
    sr = fdm_pick(0.5, 0.6)
    scales = []
    for row, zz in enumerate(np.arange(z0 + 0.4, z0 + 1.8 * sc - 0.3, 1.0)):
        for xx in np.arange(x - 1.4 * sc + 0.6 + 0.5 * (row % 2), x + 1.4 * sc - 0.4, 1.0):
            for yy in (-1.3 * sc, 1.3 * sc):
                scales.append(Manifold.sphere(sr, 10).translate((xx, yy, zz)))
    pts = []
    R0 = 2.6 * sc
    zb = z0 + 1.8 * sc
    for t in np.linspace(0, 1.0, 11):
        a = np.pi * 1.5 * t
        r = R0 * (1 - 0.55 * t)
        pts.append((x - s * (r * np.sin(a)), zb + R0 + r * -np.cos(a) + R0 * t))
    rr = [fdm_pick(1.1, 1.2) * (1 - 0.35 * i / 10) for i in range(len(pts))]
    curl = [rod((pts[i][0], 0.0, pts[i][1]), (pts[i + 1][0], 0.0, pts[i + 1][1]), rr[i], 12) for i in range(len(pts) - 1)]
    curl += [Manifold.sphere(rr[i], 12).translate((pts[i][0], 0.0, pts[i][1])) for i in range(1, len(pts) - 1)]
    stem = rod((x, 0.0, zb - 0.2), (pts[0][0], 0.0, pts[0][1]), fdm_pick(1.2, 1.3), 12)
    # fin row: cones standing out from the curl, pointing away from its centre
    cx_, cz_ = x, zb + R0
    fins = []
    fr, fh = fdm_pick((0.6, 1.3), (0.7, 1.4))
    for i in range(1, len(pts) - 2):
        px, pz = pts[i]
        vx, vz = px - cx_, pz - cz_
        L = float(np.hypot(vx, vz)) or 1.0
        vx, vz = vx / L, vz / L
        base = (px + vx * (rr[i] - 0.3), 0.0, pz + vz * (rr[i] - 0.3))
        tip = (base[0] + vx * fh, 0.0, base[2] + vz * fh)
        fins.append(Manifold.batch_hull([Manifold.sphere(fr, 10).translate(base), Manifold.sphere(0.3 if not config.FDM else 0.45, 8).translate(tip)]))
    ball = Manifold.sphere(fdm_pick(1.2, 1.3), 16).translate((pts[-1][0], 0.0, pts[-1][1]))
    return U([blk, stem, ball] + curl + fins + scales)


def _top(z_wall, seed):
    w, d = SIZES[2]
    roof, info = hip_roof(w, d, z_wall, np.random.default_rng(seed), kind="tile", gable=6.0, oe=OES[2],
                          s0=0.5, s1=1.5, p=1.6, lift=1.8, ridge_rise=1.0, lip_depth=LIP)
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
    roof = D(roof, cuts)
    zr = info["ridge_top"]
    orn = [_ornament(s * (Xg - 2.0), s, zr - 0.4) for s in (-1, 1)]
    return U([roof] + orn)


@make_room(("base", "tier1"), ("tier1", "tier2"), ("tier2", "top"), limit=130)
def jp_castle_keep(seed=237):
    rng = np.random.default_rng(seed)
    za = fdm_pick(1.0, 1.6)
    plate = box(-H3, H3, -H3, H3, 0, za)
    rp, rw, rd = fdm_pick(1.6, 2.4), fdm_pick(0.6, 1.0), fdm_pick(0.4, 0.5)
    rakes = [box(-H3 - 0.1, H3 + 0.1, y - rw / 2, y + rw / 2, za - rd, za + 1) for y in np.arange(-H3 + 2.2, H3 - 1.8, rp)]
    plate = D(plate, [U(rakes) - box(-BX0 - 0.5, BX0 + 0.5, CY - BY0 - 0.5, CY + BY0 + 0.5, -1, 5)])
    st1 = _storey(0, rng).translate((0, CY, ZB - 0.01))
    base = U([plate, _base(rng), st1, _outer_walls(za, rng)])
    z1 = ZB - 0.01 + HEIGHTS[0]
    t1, z2 = _tier(0, z1, rng, seed + 1)
    t2, z3 = _tier(1, z2, rng, seed + 2)
    top = _top(z3, seed + 3)
    return {"base": base, "tier1": t1.translate((0, CY, 0)), "tier2": t2.translate((0, CY, 0)), "top": top.translate((0, CY, 0))}


jp_castle_keep.open_view = (("top",), ("top", "tier2"), ("top", "tier2", "tier1"))

JP_CASTLE_KEEP = {
    "jp_castle_keep": ("Castle Keep", (3, 3), jp_castle_keep),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/jp_castle_keep.py",
#  "items": [
#   {"id": "village:jp_castle_keep", "name": "Castle Keep", "kind": "building", "grid_w": 3, "grid_h": 3, "preview": "dnd-minis/previews/village/jp_castle_keep.jpg", "function": "jp_castle_keep",
#    "tags": {
#     "environment": ["urban"],
#     "origin": ["japanese"],
#     "set": ["japanese"]}}
#  ]}
# ///
