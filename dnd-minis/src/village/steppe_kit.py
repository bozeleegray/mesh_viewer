"""Shared kit for the Steppe Nomad Camp set (#162).

Helpers:
  grass_plate      short-grass plate with grass tufts, trampled earth patches, hoof prints and stones
  tent_wall        round felt tent wall: felt skirt and upper felt layer, panel seams with stitching,
                   rope bands, inner lattice wall (crossing helical laths), a painted door frame with
                   double door leaves opened inward, and a locating ring lip on the wall top
  felt_roof        removable roof shell revolved from an inner profile (every underside 45 degrees or
                   steeper), with an eave band, roof poles inside, radial ropes outside and an open
                   crown ring (or a closed crown for a decorated finial)
  cloud_scroll, horse_relief, eagle_relief   original relief motifs on a planar face
  cart2, cart4     two-wheeled and four-wheeled carts
  standard         standard pole with a spear tip and a horsehair tassel
  saddle, rope_coil, saddle_blanket, bedroll, chest, bed, low_table, pot_tripod   tack and furniture

Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import CrossSection, JoinType, Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.arctic_kit import flat_rod, stitch_seam
from village.desert_kit import lip_gap, ring_lip
from village.vkit import T, U, bevel_plate, box, cyl, cyl_x, cyl_y, rod

GP = 2.0          # grass plate top height


# ------------------------------------------------------------------ small helpers
def frame(o, u, v):
    """Planar face frame: origin o, in-plane unit u (right) and v (up); n = u x v points out."""
    o, u, v = (np.asarray(a, float) for a in (o, u, v))
    u = u / np.linalg.norm(u)
    v = v - u * float(np.dot(u, v))
    v = v / np.linalg.norm(v)
    return o, u, v, np.cross(u, v)


def _pt(fr, x, y, z=0.0):
    o, u, v, n = fr
    return o + u * x + v * y + n * z


def _relief(poly, fr, s, h, blunt=False):
    """Polygon (x, y) scaled by s and centred, extruded h proud of the face frame fr (0.2 mm sunk). The
    outline may run either way round: it is turned counterclockwise, as CrossSection's positive fill rule
    drops clockwise contours. blunt rounds off points narrower than 0.4 mm and thickens the outline."""
    pts = np.asarray(poly, float) * s
    pts -= (pts.min(0) + pts.max(0)) / 2
    x, y = pts.T
    if np.dot(x, np.roll(y, -1)) < np.dot(y, np.roll(x, -1)):
        pts = pts[::-1]
    cs = CrossSection([[tuple(p) for p in pts]])
    if blunt:
        cs = cs.offset(-0.2, JoinType.Round, 2.0, 12).offset(fdm_pick(0.4, 0.55), JoinType.Round, 2.0, 12)
    elif config.FDM:
        cs = cs.offset(0.2, JoinType.Round, 2.0, 12)
    m = Manifold.extrude(cs, h + 0.2).translate((0, 0, -0.2))
    o, u, v, n = fr
    mat = np.column_stack([u, v, n, o])
    return m.transform(mat)


_HORSE = [(0.0, 4.6), (1.2, 4.0), (1.9, 3.2), (2.0, 2.2), (1.3, 0.0), (2.3, 0.0), (2.9, 1.9), (3.5, 2.5), (6.3, 2.5),
          (7.0, 1.1), (6.6, 0.0), (7.6, 0.0), (8.1, 1.4), (8.0, 2.9), (8.5, 4.1), (8.9, 5.4), (9.8, 6.0), (10.2, 5.5),
          (10.0, 6.4), (9.3, 7.1), (8.5, 6.9), (7.5, 5.2), (6.8, 4.3), (2.7, 4.3), (1.6, 5.2), (0.6, 5.5)]
_EAGLE_R = [(0.0, 7.0), (0.7, 6.6), (0.8, 5.6), (2.2, 6.0), (4.2, 7.0), (6.4, 7.8), (5.9, 6.8), (6.9, 6.5),
            (5.8, 5.6), (6.6, 5.0), (5.2, 4.5), (5.6, 3.8), (3.8, 3.6), (1.2, 3.0), (1.9, 0.0), (0.0, 0.8)]
_EAGLE = _EAGLE_R + [(-x, y) for x, y in reversed(_EAGLE_R[1:-1])]


def horse_relief(fr, width, h=None):
    """Original galloping-horse silhouette, width mm across, standing h proud of the face."""
    return _relief(_HORSE, fr, width / 10.2, h or fdm_pick(0.4, 0.6))


def eagle_relief(fr, width, h=None):
    """Original spread-winged eagle silhouette, width mm across, its feather tips blunted to a printable width."""
    return _relief(_EAGLE, fr, width / 13.8, h or fdm_pick(0.4, 0.6), blunt=True)


def cloud_scroll(fr, width, turns=None):
    """Cloud scroll: two opposed spirals joined by an S stroke, as flat raised bands on the face fr."""
    turns = turns or fdm_pick(1.15, 0.8)
    rmax = width / 4.6
    n = int(24 * turns) + 4
    sp = []
    for i in range(n + 1):
        a = 2 * math.pi * turns * i / n
        r = rmax * (0.18 + 0.82 * i / n)
        sp.append((-width / 4 + r * math.cos(a + math.pi), r * math.sin(a + math.pi)))
    other = [(-x, -y) for x, y in sp]
    path = sp + list(reversed(other))
    hw, hh = fdm_pick(0.36, 0.55), fdm_pick(0.3, 0.45)
    n_ = fr[3]
    pts = [_pt(fr, x, y, -0.1) for x, y in path]
    return U([flat_rod(p, q, hw, hh, n_) for p, q in zip(pts[:-1], pts[1:])])


# ------------------------------------------------------------------ ground
def _blade(x, y, z, h, lean, az, rng):
    r0, r1 = fdm_pick(0.4, 0.55), fdm_pick(0.36, 0.5)
    b = Manifold.cylinder(h, r0, r1, 8).rotate((lean, 0, az))
    return b.translate((x, y, z - 0.2))


def grass_tuft(x, y, z, rng, n=None):
    n = n or int(rng.integers(4, 7))
    return U([_blade(x + rng.uniform(-0.6, 0.6), y + rng.uniform(-0.6, 0.6), z, rng.uniform(1.3, 2.3),
                     rng.uniform(10, 30), rng.uniform(0, 360), rng) for _ in range(n)])


def hoof_print(x, y, ang, depth=0.35):
    """Cutter for one hoof print: an oval with a notched heel, `depth` deep in the plate top."""
    o = Manifold.cylinder(1.0, 1.0, 1.0, 20).scale((1.05, 1.25, 1.0))
    notch = Manifold.cylinder(1.0, 0.45, 0.45, 3).scale((1.0, 1.6, 1.0)).translate((0, -1.25, 0))
    c = (o - notch).scale((1, 1, depth + 0.5))
    return c.rotate((0, 0, ang)).translate((x, y, GP - depth))


def hoof_trail(x0, y0, x1, y1, step=3.2):
    """Hoof-print cutters in a staggered pair along a line."""
    L = math.hypot(x1 - x0, y1 - y0)
    ang = math.degrees(math.atan2(y1 - y0, x1 - x0)) - 90
    nx, ny = -(y1 - y0) / L, (x1 - x0) / L
    out = []
    for i in range(int(L // step) + 1):
        t = i * step / L
        s = 1.0 if i % 2 else -1.0
        out.append(hoof_print(x0 + (x1 - x0) * t + nx * s * 1.4, y0 + (y1 - y0) * t + ny * s * 1.4, ang))
    return out


def stone(x, y, r, rng, z=GP):
    pts = [Manifold.sphere(r * rng.uniform(0.6, 0.85), 14).scale((1, 1, 0.55)).translate(
        (x + o[0], y + o[1], z + o[2] * 0.4)) for o in rng.normal(0, r * 0.3, (4, 3))]
    return Manifold.batch_hull(pts) ^ box(x - 3 * r, x + 3 * r, y - 3 * r, y + 3 * r, z - 0.4, z + 3 * r)


def grass_plate(hx, hy, rng, keep_out, tufts=14, stones=3, trampled=(), prints=()):
    """Grass plate of half-size hx x hy (z 0..GP) with grass tufts and stones kept off keep_out (a
    Manifold), trampled earth patches [(x, y, rx, ry)] sunk 0.3 mm with pebbles, and hoof-print trails
    [(x0, y0, x1, y1)] cut into the top."""
    plate = bevel_plate(-hx, hx, -hy, hy, GP, 0.6)
    cuts, adds = [], []
    for x, y, rx, ry in trampled:
        cuts.append(Manifold.cylinder(1.0, 1.0, 1.0, 40).scale((rx, ry, 1.0)).translate((x, y, GP - 0.3)))
        for _ in range(int(rx * ry / 8)):
            a, f = rng.uniform(0, 2 * math.pi), rng.uniform(0, 0.8)
            px, py = x + math.cos(a) * rx * f, y + math.sin(a) * ry * f
            pr = fdm_pick(0.45, 0.6) * rng.uniform(1.0, 1.4)
            adds.append(Manifold.sphere(pr, 10).scale((1, 1, 0.7)).translate((px, py, GP - 0.3)))
    for tr in prints:
        cuts += hoof_trail(*tr)
    plate = plate - U(cuts) if cuts else plate
    keep = keep_out + U(cuts) if cuts else keep_out
    lim = box(-hx + 1.2, hx - 1.2, -hy + 1.2, hy - 1.2, -1, 50)
    placed = 0
    for _ in range(tufts * 30):
        if placed >= tufts:
            break
        x, y = rng.uniform(-hx + 1.8, hx - 1.8), rng.uniform(-hy + 1.8, hy - 1.8)
        t = grass_tuft(x, y, GP, rng)
        if (t ^ keep).is_empty() and (t - lim).is_empty():
            adds.append(t)
            placed += 1
    placed = 0
    for _ in range(stones * 40):
        if placed >= stones:
            break
        r = rng.uniform(1.0, 1.7)
        x, y = rng.uniform(-hx + 3, hx - 3), rng.uniform(-hy + 3, hy - 3)
        s = stone(x, y, r, rng)
        if (s ^ keep).is_empty():
            adds.append(s)
            placed += 1
    return U([plate] + adds)


# ------------------------------------------------------------------ felt tent wall
def _helices(r, z0, h, rr, n, sign, phase=0.0, slope=52.0):
    """n helical laths of horizontal section radius rr round radius r, from z0 up h, rising at slope degrees."""
    tw = math.degrees(h / math.tan(math.radians(slope)) / r) * sign
    circ = CrossSection.circle(rr, 10)
    cs = CrossSection()
    for k in range(n):
        a = math.radians(phase + 360.0 * k / n)
        cs = cs + circ.translate((r * math.cos(a), r * math.sin(a)))
    return Manifold.extrude(cs, h, int(abs(tw) / 4) + 2, tw).translate((0, 0, z0))


def door_cut(dw, dh, R):
    return box(-dw / 2, dw / 2, -R - 5, 0, GP - 0.05, GP + dh)


def tent_wall(R, hw, dw, dh, rng, seams=6, bands=(0.22, 0.52, 0.82), lattice_n=None, leaves=True, motifs=True):
    """Round felt wall of outer radius R and height hw on the plate, with a door dw x dh at the front.
    Returns (wall, door_keep): the wall solid with door frame, laths, ropes and lip, and a keep-out
    volume for furniture round the door swing."""
    ri = R - T
    zt = GP + hw
    sg = config.seg(128)
    wall = cyl(0, 0, GP - 0.1, R, hw + 0.1, sg) - cyl(0, 0, GP - 1, ri, hw + 2, sg)
    # felt skirt at the foot and the upper felt layer (45-degree lower edge), both proud of the wall
    sk = 0.55
    prof = [(ri + 0.5, GP - 0.1), (R + sk, GP - 0.1), (R + sk, GP + 2.4), (R, GP + 2.4 + sk), (ri + 0.5, GP + 2.4 + sk)]
    parts = [wall, Manifold.revolve(CrossSection([prof]), sg)]
    zl = GP + hw * 0.47
    prof = [(ri + 0.5, zl), (R, zl), (R + sk, zl + sk), (R + sk, zt), (ri + 0.5, zt)]
    parts.append(Manifold.revolve(CrossSection([prof]), sg))
    # panel seams with stitches (skip the door sector)
    for k in range(seams):
        a = math.radians(90 + 360.0 * (k + 0.5) / seams)
        c, s = math.cos(a), math.sin(a)
        if s < 0 and abs(R * c) < dw / 2 + 4:
            continue
        nrm = (c, s, 0)
        p0, p1 = (c * (R + sk), s * (R + sk), GP + 3.2), (c * (R + sk), s * (R + sk), zt - 1.0)
        parts.append(stitch_seam(p0, p1, fdm_pick(0.5, 0.7), int(hw / 3.5), normal=nrm))
    # rope bands
    rr = fdm_pick(0.55, 0.7)
    for f in bands:
        z = GP + hw * f
        rb = R + (sk if z > zl else 0.0) + rr * 0.5
        parts.append(Manifold.revolve(CrossSection.circle(rr, 12).translate((rb, z)), sg))
        # rope ties: small knots on the band
        for k in range(4):
            a = math.radians(45 + 90 * k)
            parts.append(Manifold.sphere(rr * 1.6, 12).scale((1, 1, 0.8)).translate((rb * math.cos(a), rb * math.sin(a), z)))
    fx = dw / 2 + 1.8
    yin = -math.sqrt(ri * ri - fx * fx) + 0.6
    frame_box = box(-fx, fx, -R - 1.0, yin, GP - 0.1, GP + dh + 2.2)
    shell = U(parts)
    shell = shell - box(-fx, fx, -R - 5, yin - 0.2, GP + 2.6 + sk, GP + dh + 2.8) + (
        U(parts[:2]) ^ box(-fx, fx, -R - 5, 0, GP - 1, GP + 2.6 + sk))     # keep the skirt under the frame
    # inner lattice wall: two sets of crossing helical laths, a head band and a foot band
    n = lattice_n or int(2 * math.pi * ri / 3.6)
    lr = fdm_pick(0.5, 0.7)
    rl = ri - lr * 0.55
    zl0, hl = GP + 0.6, hw - 1.6
    lat = _helices(rl, zl0, hl, lr, n, 1) + _helices(rl, zl0, hl, lr, n, -1, phase=180.0 / n)
    hb = fdm_pick(0.6, 0.8)
    lat = lat + Manifold.revolve(CrossSection.square((hb * 1.6, hb * 1.4)).translate((ri - hb * 1.2, zt - 1.0 - hb * 1.4)), sg)
    lat = lat + Manifold.revolve(CrossSection.square((hb * 1.6, 1.8)).translate((ri - hb * 1.2, GP - 0.1)), sg)
    shell = shell + (lat - box(-fx, fx, -R - 5, 0, GP - 1, GP + dh + 2.3))
    # door-side stiles closing the lattice ends
    for sx in (-1, 1):
        y0 = -math.sqrt(ri * ri - fx * fx) - 0.3
        y1 = -math.sqrt(max((ri - 1.4) ** 2 - fx * fx, 1.0))
        x0, x1 = (fx - 0.1, fx + 1.4) if sx > 0 else (-fx - 1.4, -fx + 0.1)
        shell = shell + (box(x0, x1, y0, y1, GP - 0.1, zt - 0.4) ^ cyl(0, 0, GP - 1, ri + 0.5, hw + 2, sg))
    shell = shell - door_cut(dw, dh, R)
    # painted door frame: posts, lintel with a scroll, threshold
    fr_parts = [frame_box - box(-dw / 2, dw / 2, -R - 5, 0, GP + 0.6, GP + dh),
                box(-fx - 0.4, fx + 0.4, -R - 1.4, yin, GP + dh + 2.2, GP + dh + 3.0)]
    for sx in (-1, 1):              # raised border strip on each post
        x = sx * (dw / 2 + 0.9)
        sw = fdm_pick(0.4, 0.55)
        fr_parts.append(box(x - sw, x + sw, -R - 1.35, -R - 0.9, GP + 1.2, GP + dh - 0.4))
    if motifs:
        fr_parts.append(cloud_scroll(frame((0, -R - 1.0, GP + dh + 1.1), (1, 0, 0), (0, 0, 1)), min(dw - 1, 10.0)))
    parts = [shell] + fr_parts
    keep = box(-dw / 2 - 1, dw / 2 + 1, -R, -R + 9.0, GP, GP + dh)
    if leaves:
        lt = fdm_pick(1.0, 1.2)
        lw = dw / 2 - 0.2
        for sx in (-1, 1):
            hx, hy = sx * (dw / 2), -math.sqrt(ri * ri - (dw / 2) ** 2) + lt + 0.2
            leaf = box(0, lw, -lt / 2, lt / 2, GP - 0.1, GP + dh - 0.6)
            pan = [box(0.6, lw - 0.6, -lt / 2 - 0.35, -lt / 2 + 0.05, GP + 1.4, GP + dh * 0.45),
                   box(0.6, lw - 0.6, -lt / 2 - 0.35, -lt / 2 + 0.05, GP + dh * 0.5, GP + dh - 2.0)]
            leaf = U([leaf] + pan)
            if motifs and lw > 4.0:      # painted scroll on the upper panel (outer face, -Y when closed)
                leaf = leaf + cloud_scroll(frame((lw / 2, -lt / 2 - 0.3, GP + dh * 0.72), (1, 0, 0), (0, 0, 1)),
                                           min(lw - 1.6, 5.0), turns=fdm_pick(1.0, 0.7))
            if sx > 0:
                leaf = leaf.mirror((1, 0, 0))
            parts.append(leaf.rotate((0, 0, 100.0 * -sx)).translate((hx, hy, 0)))
    lip = ring_lip(ri, zt)
    return U(parts + [lip]), keep


# ------------------------------------------------------------------ roof
def roof_profile(ri, zt, rc, slopes, drum=None):
    """Inner roof profile [(r, z)] from (ri, zt) to (rc, ztop): slopes is (eave, crown) in degrees,
    interpolated; drum = (r1, h) inserts a vertical drum of height h at radius r1 (two-tier roof)."""
    pts = [(ri, zt)]
    r, z = ri, zt
    steps = 24
    segs = [(ri, drum[0])] + [(drum[0], rc)] if drum else [(ri, rc)]
    for j, (ra, rb) in enumerate(segs):
        for i in range(steps):
            t = (i + 0.5) / steps
            s = slopes[0] + (slopes[1] - slopes[0]) * ((ri - (ra + (rb - ra) * t)) / (ri - rc))
            dr = (ra - rb) / steps
            r -= dr
            z += dr * math.tan(math.radians(max(45.0, s)))
            pts.append((r, z))
        if drum and j == 0:
            z += drum[1]
            pts.append((r, z))
    return pts


def felt_roof(ri, R, zt, prof, t=2.0, eave=1.4, ropes=8, poles=24, scrolls=0, open_crown=True, rng=None):
    """Removable roof: the inner profile prof [(r, z)] (from roof_profile) revolved as the cavity, the
    shell t thick outside it, an eave band to R + eave, the lip groove for the wall lip at ri, roof
    poles on the inner face, radial ropes and an optional ring of cloud scrolls outside, and a raised
    crown ring round the opening at the top (open_crown) or a closed crown.
    Returns (roof, crown_z, cavity): crown_z is the top of the shell at the crown, cavity the revolved
    inner solid (to trim crown ornaments added later)."""
    rc, ztop = prof[-1]
    sg = config.seg(128)
    re = R + eave
    th0 = math.atan2(prof[1][1] - prof[0][1], prof[0][0] - prof[1][0])
    ledge = lip_gap() + 0.9                 # flat inner ledge so the groove has a solid inner wall
    prof = [(r - ledge, z) for r, z in prof]
    rc, ztop = prof[-1]
    drip = 1.0
    t = max(t, math.cos(th0) * (drip + (re - prof[0][0]) * math.tan(th0)))     # outer slope reaches the drip edge
    cav = [(0.0, zt - 1.0), (ri, zt - 1.0)] + prof + [(0.0, ztop)]
    cav_cs = CrossSection([cav])
    outer_cs = cav_cs.offset(t, JoinType.Round, 2.0, 24) ^ CrossSection.square((re, 200)).translate((0, zt))
    sec = outer_cs - cav_cs
    roof = Manifold.revolve(sec, sg)
    # drip edge: vertical eave band, its top under the roof slope
    eb = [(ri + 0.2, zt), (re, zt), (re, zt + drip), (ri + 0.2, zt + drip)]
    roof = roof + Manifold.revolve(CrossSection([eb]), sg)
    roof = roof - ring_lip(ri, zt, grow=lip_gap())
    # outer surface sampler: outward normal offset of the inner profile
    def out_pt(i, off=0.0):
        r0, z0 = prof[i]
        r1, z1 = prof[min(i + 1, len(prof) - 1)] if i + 1 < len(prof) else prof[i - 1]
        if i + 1 >= len(prof):
            r1, z1 = r0 - (prof[i - 1][0] - r0), z0 - (prof[i - 1][1] - z0)
        dr, dz = r1 - r0, z1 - z0
        L = math.hypot(dr, dz)
        nr, nz = dz / L, -dr / L                  # outward (away from the axis, upward)
        if nr < 0:
            nr, nz = -nr, -nz
        return r0 + nr * (t + off), z0 + nz * (t + off), (nr, nz)
    parts = [roof]
    # roof poles inside, along the inner profile
    pr = fdm_pick(0.5, 0.65)
    idx = list(range(0, len(prof)))
    for k in range(poles):
        a = math.radians(360.0 * (k + 0.5) / poles)
        c, s = math.cos(a), math.sin(a)
        pts = []
        for i in idx:
            r, z = prof[i]
            if r < rc + 1.0:
                continue
            pts.append((c * (r - pr * 0.4), s * (r - pr * 0.4), z + 0.2))
        pts = pts[2:]
        parts += [rod(p, q, pr, 10) for p, q in zip(pts[:-1], pts[1:]) if np.linalg.norm(np.subtract(p, q)) > 0.05]
    if open_crown:                # inner crown ring (wheel rim seen from inside)
        parts.append(Manifold.revolve(CrossSection.square((1.4, 1.6)).translate((rc, ztop - 1.6)), sg))
    # radial ropes over the outside
    rr = fdm_pick(0.5, 0.65)
    for k in range(ropes):
        a = math.radians(360.0 * k / ropes)
        c, s = math.cos(a), math.sin(a)
        pts = []
        pts.append((c * (re + rr * 0.2), s * (re + rr * 0.2), zt + drip * 0.5))
        for i in range(2, len(prof), 2):
            r, z, _ = out_pt(i, -rr * 0.55)
            if r < re - 0.3:
                pts.append((c * r, s * r, z))
        parts += [rod(p, q, rr, 10) for p, q in zip(pts[:-1], pts[1:])]
        parts += [Manifold.sphere(rr, 10).translate(p) for p in pts[1:-1]]
    # cloud scrolls round the lower slope between the ropes
    if scrolls:
        i = len(prof) // 5
        r, z, (nr, nz) = out_pt(i, -0.05)
        for k in range(scrolls):
            a = math.radians(360.0 * (k + 0.5) / scrolls)
            c, s = math.cos(a), math.sin(a)
            o = (c * r, s * r, z)
            u = (-s, c, 0.0)
            v = (-c * nz, -s * nz, nr)
            parts.append(cloud_scroll(frame(o, u, v), 6.0))
    crown_z = out_pt(len(prof) - 1)[1]
    if open_crown:
        cut = cyl(0, 0, ztop - 3, rc, 40, config.seg(64))
        parts = [p - cut for p in parts]
        # wooden crown ring standing proud of the felt
        cr = [(rc, ztop - 1.8), (rc + 2.2, ztop - 1.8), (rc + 2.2, crown_z + 1.2), (rc, crown_z + 1.2)]
        parts.append(Manifold.revolve(CrossSection([cr]), config.seg(64)))
    return U(parts), crown_z, Manifold.revolve(cav_cs, sg)


# ------------------------------------------------------------------ carts
def wheel(x, y, z, r, axis_y=False, spokes=8, w=None):
    """Spoked wheel standing on z (bottom at z) centred at (x, y); axis along X (default) or Y."""
    w = w or fdm_pick(0.9, 1.2)
    rim = fdm_pick(0.7, 1.0)
    sg = config.seg(40)
    m = cyl(0, 0, -w / 2, r, w, sg) - cyl(0, 0, -w, r - rim, 2 * w, sg)
    m = m + cyl(0, 0, -w * 0.9, r * 0.22, w * 1.8, 16)
    sr = fdm_pick(0.35, 0.5)
    for k in range(spokes):
        a = 2 * math.pi * k / spokes
        m = m + rod((0, 0, 0), ((r - rim * 0.5) * math.cos(a), (r - rim * 0.5) * math.sin(a), 0), sr, 8)
    m = m.rotate((0, 90, 0)) if not axis_y else m.rotate((90, 0, 0))
    return m.translate((x, y, z + r))


def _cart_bed(L, W, zb, hb):
    """Plank bed L x W (along Y x X) at zb with slatted side rails hb high."""
    bt = fdm_pick(0.9, 1.2)
    parts = [box(-W / 2, W / 2, -L / 2, L / 2, zb, zb + bt)]
    pw = fdm_pick(0.6, 1.0)
    for sx in (-1, 1):
        x = sx * (W / 2 - pw / 2)
        parts.append(box(x - pw / 2, x + pw / 2, -L / 2, L / 2, zb + hb - pw, zb + hb))
        for yk in np.linspace(-L / 2 + pw / 2, L / 2 - pw / 2, max(3, int(L / 3.0))):
            parts.append(box(x - pw / 2, x + pw / 2, yk - pw / 2, yk + pw / 2, zb, zb + hb))
    for yk in np.linspace(-L / 2 + 1.0, L / 2 - 1.0, max(2, int(L / 2.2))):    # plank joints
        parts.append(box(-W / 2 + 0.3, W / 2 - 0.3, yk - 0.15, yk + 0.15, zb + bt - 0.1, zb + bt + 0.2))
    return parts


def cart2(x, y, z, ang, L=10.0, W=6.0, r=3.4, shaft=9.0, load=None):
    """Two-wheeled cart, shafts resting on the ground ahead (+Y before rotation by ang)."""
    zb = r + 0.4
    parts = _cart_bed(L, W, z + zb, 2.2)
    ar = fdm_pick(0.5, 0.65)
    parts.append(cyl_x(0, z + r, ar, -W / 2 - 1.3, W / 2 + 1.3, 12))
    parts.append(box(-W / 2, W / 2, -0.6, 0.6, z + r, z + zb + 0.1))
    for sx in (-1, 1):
        parts.append(wheel(sx * (W / 2 + 0.8), 0, z - 0.3, r))
        sr = fdm_pick(0.5, 0.65)
        parts.append(rod((sx * (W / 2 - 0.6), -L / 2 + 0.5, z + zb + 0.4), (sx * (W / 2 - 1.2), L / 2 + shaft, z + sr - 0.25), sr, 10))
    if load is not None:
        parts.append(load.translate((0, 0, z + zb + 0.9)))
    return U(parts).rotate((0, 0, ang)).translate((x, y, 0))


def cart4(x, y, z, ang, L=16.0, W=7.0, r=2.8, load=None):
    """Four-wheeled cart with a tongue resting on the ground ahead (+Y before rotation by ang)."""
    zb = 2 * r - 0.6
    parts = _cart_bed(L, W, z + zb, 2.4)
    ar = fdm_pick(0.5, 0.65)
    for yy in (-L / 2 + r + 0.5, L / 2 - r - 0.5):
        parts.append(cyl_x(yy, z + r, ar, -W / 2 - 1.3, W / 2 + 1.3, 12))
        parts.append(box(-W / 2 + 0.5, W / 2 - 0.5, yy - 0.6, yy + 0.6, z + r, z + zb + 0.1))
        for sx in (-1, 1):
            parts.append(wheel(sx * (W / 2 + 0.8), yy, z - 0.3, r))
    parts.append(rod((0, L / 2 - r, z + r), (0, L / 2 + 7.0, z + fdm_pick(0.6, 0.7) - 0.25), fdm_pick(0.6, 0.7), 10))
    if load is not None:
        parts.append(load.translate((0, 0, z + zb + 0.9)))
    return U(parts).rotate((0, 0, ang)).translate((x, y, 0))


# ------------------------------------------------------------------ standards and tack
def standard(x, y, z, h, rng, banner=None):
    """Standard pole h tall with a leaf-shaped spear tip, a disc and a hanging horsehair tassel.
    banner = (width, height) hangs a cloth banner with an eagle from a crossbar below the tassel."""
    pr = config.r_haft(fdm_pick(0.55, 0.7))
    parts = [cyl(x, y, z - 0.2, pr * 1.8, 0.8, 16), cyl(x, y, z, pr, h, 12)]
    zt = z + h
    tip = Manifold.cylinder(3.2, 0.9, fdm_pick(0.0, 0.5), 4).scale((1, fdm_pick(0.6, 1.0), 1)).translate((x, y, zt + 1.0))
    parts += [tip, Manifold.sphere(0.9, 12).translate((x, y, zt + 0.8)), cyl(x, y, zt - 0.6, 2.0, 0.7, 20)]
    sr = fdm_pick(0.32, 0.5)
    for k in range(14):
        a = 2 * math.pi * k / 14 + rng.uniform(-0.1, 0.1)
        L = rng.uniform(4.0, 5.5)
        p0 = (x + 1.6 * math.cos(a), y + 1.6 * math.sin(a), zt - 0.5)
        p1 = (x + 2.3 * math.cos(a), y + 2.3 * math.sin(a), zt - 0.5 - L)
        parts.append(rod(p0, p1, sr, 8))
    if banner:
        bw, bh = banner
        zb = zt - 7.0
        bt = fdm_pick(0.9, 1.2)
        parts.append(cyl_x(y, zb, fdm_pick(0.45, 0.6), x - 0.5, x + bw + 0.6, 10))
        cloth = box(x + 0.5, x + bw, y - bt / 2, y + bt / 2, zb - bh, zb)
        # swallow-tailed foot
        nc = 2.2 / math.sqrt(2)
        cloth = cloth - box(-nc, nc, y - bt, y + bt, -nc, nc).rotate((0, 45, 0)).translate((x + 0.5 + bw / 2, 0, zb - bh))
        parts.append(cloth)
        parts.append(eagle_relief(frame((x + 0.5 + bw / 2, y - bt / 2, zb - bh / 2 + 0.5), (1, 0, 0), (0, 0, 1)), bw - 1.2))
    return U(parts)


def saddle(x, y, z, ang=0.0, s_=1.0):
    """Wooden-tree steppe saddle: padded seat between a high pommel and cantle, side flaps, stirrups;
    scaled by s_ (stirrup straps and rings keep their printable thickness)."""
    s = Manifold.sphere(1.0, 16)
    k = fdm_pick(1.0, 1.6) / s_
    seat = Manifold.batch_hull([s.scale((1.6, 1.0, 0.8)).translate((sx, sy, 1.0)) for sx in (-0.4, 0.4) for sy in (-1.8, 1.8)])
    parts = [seat]
    for sy, hgt in ((-3.0, 3.6), (3.0, 3.0)):
        board = Manifold.batch_hull([s.scale((1.9, 0.5 * k, 0.6)).translate((0, sy, 0.8)), s.scale((1.1, 0.5 * k, 0.5)).translate((0, sy * 1.06, hgt))])
        parts.append(board)
    for sx in (-1, 1):
        flap = Manifold.batch_hull([s.scale((0.4 * k, 2.6, 0.6)).translate((sx * 1.9, 0, 0.9)), s.scale((0.4 * k, 2.2, 0.5)).translate((sx * 2.4, 0, 0.4))])
        parts.append(flap)
        sr = fdm_pick(0.36, 0.52) / s_
        parts.append(rod((sx * 2.2, 0, 0.8), (sx * 3.4, 0.6, 0.4), sr, 8))
        tor = Manifold.revolve(CrossSection.circle(sr, 8).translate((0.8, 0)), 16).rotate((0, 0, 0)).scale((1, 1.3, 0.6))
        parts.append(tor.translate((sx * 3.9, 0.6, 0.35)))
    return U(parts).scale((s_, s_, s_)).rotate((0, 0, ang)).translate((x, y, z))


def rope_coil(x, y, z, r=1.6, n=3):
    cr = fdm_pick(0.4, 0.55)
    return U([Manifold.revolve(CrossSection.circle(cr, 10).translate((r - i * 0.15, 0)), 24).translate((x, y, z + cr + i * cr * 1.6))
              for i in range(n)])


def saddle_blanket(x, y, z, w=5.0, d=4.0, ang=0.0):
    """Folded felt saddle blanket with a stitched border."""
    th = fdm_pick(0.7, 1.0)
    parts = [box(-w / 2, w / 2, -d / 2, d / 2, z - 0.1, z + th), box(-w / 2 + 0.3, w / 2 - 0.3, -d / 2 + 0.3, d / 2, z + th - 0.1, z + 2 * th)]
    parts.append(box(-w / 2 + 0.8, w / 2 - 0.8, -d / 2 + 0.8, d / 2 - 0.8, z + 2 * th - 0.1, z + 2 * th + 0.3))
    return U(parts).rotate((0, 0, ang)).translate((x, y, 0))


def bedroll(x, y, z, L, r=1.5, ang=0.0):
    """Rolled felt bedroll lying on z with two tie bands."""
    sg = config.seg(24)
    m = cyl_x(0, z + r, r, -L / 2, L / 2, sg)
    bw = fdm_pick(0.6, 1.0)
    for xb in (-L / 4, L / 4):
        m = m + cyl_x(0, z + r, r + 0.3, xb - bw / 2, xb + bw / 2, sg)
    for sx in (-1, 1):            # spiral end shown as a raised ring
        ring = Manifold.revolve(CrossSection.circle(fdm_pick(0.25, 0.4), 8).translate((r * 0.55, 0)), 20)
        m = m + ring.rotate((0, 90, 0)).translate((sx * L / 2, 0, z + r))
    return m.rotate((0, 0, ang)).translate((x, y, 0))


def chest(x, y, z, L, W, H, ang=0.0, motif="horse"):
    """Painted chest with a framed front panel carrying a horse or cloud-scroll relief; its front faces
    -Y before rotation by ang."""
    parts = [box(-L / 2, L / 2, -W / 2, W / 2, z - 0.1, z + H)]
    parts.append(box(-L / 2 - 0.3, L / 2 + 0.3, -W / 2 - 0.3, W / 2 + 0.3, z + H - 0.8, z + H))     # lid rim
    parts.append(box(-L / 2 + 0.5, L / 2 - 0.5, -W / 2 + 0.5, W / 2 - 0.5, z + H - 0.1, z + H + 0.5))
    fw = fdm_pick(0.5, 1.0)
    x0, x1, z0, z1 = -L / 2 + 0.5, L / 2 - 0.5, z + 0.6, z + H - 1.3
    for a, b, c, d in ((x0, x1, z0, z0 + fw), (x0, x1, z1 - fw, z1), (x0, x0 + fw, z0, z1), (x1 - fw, x1, z0, z1)):
        parts.append(box(a, b, -W / 2 - fdm_pick(0.35, 0.5), -W / 2 + 0.05, c, d))
    fr = frame((0, -W / 2, (z0 + z1) / 2), (1, 0, 0), (0, 0, 1))      # normal -Y
    if motif == "horse":
        parts.append(horse_relief(fr, min(L - 2.6, (z1 - z0 - 1.2) * 10.2 / 7.1)))
    else:
        parts.append(cloud_scroll(fr, L - 2.6))
    for xf in (-L / 2 + 0.6, L / 2 - 0.6):          # feet
        parts.append(box(xf - 0.5, xf + 0.5, -W / 2 - 0.2, W / 2 + 0.2, z - 0.1, z + 0.6))
    return U(parts).rotate((0, 0, ang)).translate((x, y, 0))


def bed(x, y, z, L, W, ang=0.0, rng=None):
    """Low painted bed along Y (L x W): frame, mattress, pillow, folded blanket and a headboard with a
    cloud scroll at the +Y end; rotated by ang about Z."""
    H = 3.2
    parts = [box(-W / 2, W / 2, -L / 2, L / 2, z - 0.1, z + H)]
    s = Manifold.sphere(1.0, 16)
    parts.append(Manifold.batch_hull([s.scale((0.8, 0.8, 0.7)).translate((sx * (W / 2 - 1.0), sy * (L / 2 - 1.2), z + H + 0.2))
                                      for sx in (-1, 1) for sy in (-1, 1)]))
    parts.append(Manifold.batch_hull([s.scale((0.9, 0.7, 0.6)).translate((sx * (W / 2 - 1.5), L / 2 - 2.4, z + H + 1.0)) for sx in (-1, 1)]))
    parts.append(box(-W / 2 + 0.2, W / 2 - 0.2, -L / 2 + 1.2, -L / 2 + 4.6, z + H + 0.6, z + H + 1.7))      # folded blanket
    hb = fdm_pick(1.0, 1.2)
    parts.append(box(-W / 2 - 0.2, W / 2 + 0.2, L / 2 - 0.1, L / 2 + hb, z - 0.1, z + H + 4.6))
    parts.append(box(-W / 2 - 0.2, W / 2 + 0.2, -L / 2 - hb, -L / 2 + 0.1, z - 0.1, z + H + 2.0))
    fr = frame((0, L / 2 - 0.1, z + H + 2.6), (1, 0, 0), (0, 0, 1))
    parts.append(cloud_scroll(fr, W - 1.4, turns=fdm_pick(1.0, 0.7)))
    fw = fdm_pick(0.5, 1.0)
    parts.append(box(-W / 2 - 0.35, -W / 2 + 0.05, -L / 2 + 0.6, L / 2 - 0.6, z + H - 1.0 - fw, z + H - 1.0))   # painted side rails
    parts.append(box(W / 2 - 0.05, W / 2 + 0.35, -L / 2 + 0.6, L / 2 - 0.6, z + H - 1.0 - fw, z + H - 1.0))
    return U(parts).rotate((0, 0, ang)).translate((x, y, 0))


def low_table(x, y, z, L, W, H=2.8, ang=0.0):
    """Low painted table with turned legs and an apron."""
    tt = fdm_pick(0.8, 1.0)
    parts = [box(-L / 2, L / 2, -W / 2, W / 2, z + H - tt, z + H)]
    lr = config.r_haft(0.55)
    for sx in (-1, 1):
        for sy in (-1, 1):
            parts.append(cyl(sx * (L / 2 - 0.9), sy * (W / 2 - 0.9), z - 0.1, lr, H, 10))
    parts.append(box(-L / 2 + 0.5, L / 2 - 0.5, -W / 2 + 0.5, W / 2 - 0.5, z + H - tt - 0.7, z + H - tt + 0.1))
    return U(parts).rotate((0, 0, ang)).translate((x, y, 0))


def bowl(x, y, z, r=1.0, h=0.8):
    b = cyl(x, y, z - 0.1, r * 0.7, h + 0.1, 16, r2=r)
    if not config.FDM:
        b = b - cyl(x, y, z + 0.35, r * 0.55, h, 16, r2=r - 0.3)
    return b


def pot_tripod(x, y, z, h=7.0, pot_r=1.6):
    """Three iron legs meeting over a hearth with a pot hung under the apex."""
    lr = config.r_haft(0.45)
    apex = (x, y, z + h)
    parts = []
    for a in (90.0, 210.0, 330.0):
        f = (x + 3.0 * math.cos(math.radians(a)), y + 3.0 * math.sin(math.radians(a)), z - 0.1)
        parts.append(rod(f, apex, lr, 10))
    zp = z + 1.2
    pot = cyl(x, y, zp, pot_r * 0.85, 2.4, 20, r2=pot_r)
    if not config.FDM:
        pot = pot - cyl(x, y, zp + 1.6, pot_r - 0.5, 2, 20)
    parts += [pot, rod(apex, (x, y, zp + 2.2), config.r_haft(0.35), 8)]
    return U(parts)


def hearth_ring(x, y, z, r, rng, n=8):
    """Ring of hearth stones round an ash bed with embers."""
    parts = [cyl(x, y, z - 0.1, r - 0.5, 0.45, 24)]
    for k in range(n):
        a = 2 * math.pi * k / n + rng.uniform(-0.1, 0.1)
        sr = rng.uniform(0.8, 1.1)
        parts.append(Manifold.sphere(1.0, 12).scale((sr * 1.2, sr, sr * 0.75)).rotate((0, 0, math.degrees(a))).translate(
            (x + r * math.cos(a), y + r * math.sin(a), z + 0.25)))
    for _ in range(4):
        ex, ey = rng.uniform(-r * 0.4, r * 0.4, 2)
        parts.append(rod((x + ex - 0.8, y + ey, z + 0.6), (x + ex + 0.8, y + ey + rng.uniform(-0.5, 0.5), z + 0.6), fdm_pick(0.4, 0.5), 8))
    return U(parts)


def felt_rug(x0, x1, y0, y1, z, motif=True):
    """Felt floor rug with a raised border and corner scrolls (resin) or a plain border (FDM)."""
    th = fdm_pick(0.6, 0.9)
    m = box(x0, x1, y0, y1, z - 0.1, z + th)
    bw = fdm_pick(0.65, 0.9)
    m = m + (box(x0 + 0.6, x1 - 0.6, y0 + 0.6, y1 - 0.6, z + th - 0.1, z + th + 0.3)
             - box(x0 + 0.6 + bw, x1 - 0.6 - bw, y0 + 0.6 + bw, y1 - 0.6 - bw, z, z + th + 1))
    if motif and min(x1 - x0, y1 - y0) > 8.0:
        fr = frame(((x0 + x1) / 2, (y0 + y1) / 2, z + th), (1, 0, 0), (0, 1, 0))
        m = m + cloud_scroll(fr, min(x1 - x0, y1 - y0) * 0.55)
    return m


def round_rug(x, y, z, r):
    th = fdm_pick(0.6, 0.9)
    bw = fdm_pick(0.5, 0.8)
    m = cyl(x, y, z - 0.1, r, th + 0.1, config.seg(48))
    return m + (cyl(x, y, z + th - 0.1, r - 0.5, 0.4, config.seg(48)) - cyl(x, y, z, r - 0.5 - bw, 2, config.seg(48)))


def quiver(x, y, z, L=7.0, lean=(0.0, 12.0, 0.0), az=0.0):
    """Quiver with arrow nocks and fletchings showing at the mouth, leaning lean (X, Y tilt in degrees)."""
    q = cyl(0, 0, 0, 0.9, L, 16, r2=1.1)
    parts = [q, cyl(0, 0, L - 0.6, 1.25, 0.6, 16), cyl(0, 0, 1.2, 1.15, 0.6, 16)]
    fr = fdm_pick(0.35, 0.5)
    for k in range(4):
        a = 2 * math.pi * k / 4 + 0.3
        p = (0.5 * math.cos(a), 0.5 * math.sin(a), L - 0.2)
        parts.append(rod(p, (p[0] * 1.2, p[1] * 1.2, L + 1.6), fr, 8))
        parts.append(Manifold.sphere(1.0, 8).scale((0.6, fdm_pick(0.25, 0.5), 0.9)).rotate((0, 0, math.degrees(a))).translate((p[0] * 1.2, p[1] * 1.2, L + 1.2)))
    return U(parts).rotate(lean).rotate((0, 0, az)).translate((x, y, z))


def bow(fr_o, fr_u, fr_v, L=9.0):
    """Recurved composite bow, strung, lying in the plane (fr_u along the bow, fr_v the belly side)."""
    o, u, v = (np.asarray(a, float) for a in (fr_o, fr_u, fr_v))
    br = fdm_pick(0.45, 0.55)
    pts = []
    for i in range(13):
        t = -1 + 2 * i / 12
        bulge = 1.3 * (1 - t * t) - 0.5 * max(0.0, abs(t) - 0.75) * 4
        pts.append(o + u * (t * L / 2) + v * bulge)
    parts = [rod(p, q, br, 8) for p, q in zip(pts[:-1], pts[1:])] + [Manifold.sphere(br, 8).translate(tuple(p)) for p in pts[1:-1]]
    parts.append(rod(pts[1], pts[-2], fdm_pick(0.36, 0.5), 8))
    return U(parts)
