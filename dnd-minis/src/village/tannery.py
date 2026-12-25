"""Rustic Town Tannery (#155, set #146). A tanning yard on a packed-earth slab with a row of four sunken,
plank-rimmed tanning vats along the front, hide drying frames with stretched, laced hides and a hide over a
drying pole in the middle, and a lean-to work shed at the back with a scraping (fleshing) beam, a stack of
oak bark for the tan liquor and a lime barrel. Builder returns {piece_name: Manifold} in assembled position
and is registered in buildings.BUILDINGS."""
import math

import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.vkit import (CLEAR, G, T, D, U, _slope_xf, box, clapboard_texture, cyl, cyl_x, cyl_y, prism, rod,
                          roof_rows, stone_texture)

BASE = 6.0          # packed-earth slab; deep enough to sink the vats 3 mm into it


def _ell(x, y, z, rx, ry, rz, seg=24):
    return Manifold.sphere(1.0, config.seg(seg)).scale((rx, ry, rz)).translate((x, y, z))


def _earth(x0, x1, y0, y1, z, rng, holes=(), n=90):
    """Packed-earth top: shallow scuffs and a scatter of pebbles (resin only)."""
    if config.FDM:
        return [], []
    cuts, adds = [], []
    for _ in range(n):
        x, y = rng.uniform(x0 + 1, x1 - 1), rng.uniform(y0 + 1, y1 - 1)
        if any(a0 - 1 < x < a1 + 1 and b0 - 1 < y < b1 + 1 for a0, a1, b0, b1 in holes):
            continue
        if rng.uniform() < 0.6:
            cuts.append(_ell(x, y, z, rng.uniform(0.8, 1.8), rng.uniform(0.6, 1.4), 0.22, 16))
        else:
            adds.append(_ell(x, y, z - 0.1, rng.uniform(0.4, 0.75), rng.uniform(0.35, 0.6), 0.35, 12))
    return cuts, adds


def _cobbles(x0, x1, y0, y1, z, rng):
    """Cobbled floor under the shed: rows of rounded setts standing a little proud of the earth."""
    out = []
    step = fdm_pick(2.6, 3.2)
    for j, y in enumerate(np.arange(y0 + step / 2, y1 - step / 2 + 0.01, step)):
        off = (j % 2) * step / 2
        for x in np.arange(x0 + step / 2 + off, x1 - step / 2 + 0.01, step):
            rx = step * 0.42 + rng.uniform(-0.15, 0.1)
            ry = step * 0.40 + rng.uniform(-0.15, 0.1)
            out.append(_ell(x + rng.uniform(-0.15, 0.15), y + rng.uniform(-0.15, 0.15), z - 0.2,
                            rx, ry, fdm_pick(0.55, 0.7), 16))
    return out


# ------------------------------------------------------------------ vats
def _vats(xs, y0, y1, z0, depth, rng):
    """Row of square tanning pits sunk into the slab. Returns (cuts, adds): the pit voids above the liquor
    and the plank coping round each pit, the liquor surface ripples, a hide half-sunk in one pit and the
    plunging pole leaning in another."""
    cuts, adds = [], []
    rim_w, rim_h = fdm_min(1.0, 1.4), fdm_min(0.7, 1.0)
    for k, (a, b) in enumerate(xs):
        lev = z0 - depth + (0.0, 0.6, -0.3, 0.3)[k % 4]     # liquor level differs from pit to pit
        cuts.append(box(a, b, y0, y1, lev, z0 + 1))
        # plank coping: four boards round the pit mouth, the long ones overlapping the short
        cop = [box(a - rim_w, b + rim_w, y0 - rim_w, y0, z0 - 0.05, z0 + rim_h),
               box(a - rim_w, b + rim_w, y1, y1 + rim_w, z0 - 0.05, z0 + rim_h),
               box(a - rim_w, a, y0, y1, z0 - 0.05, z0 + rim_h * 0.8),
               box(b, b + rim_w, y0, y1, z0 - 0.05, z0 + rim_h * 0.8)]
        if not config.FDM:  # board joints and corner pegs
            cop = [D(c, [box(a + (b - a) * 0.5 - 0.15, a + (b - a) * 0.5 + 0.15, y0 - 2, y1 + 2, z0 + rim_h - 0.2, z0 + 2)])
                   for c in cop]
            cop += [cyl(x, y, z0 + rim_h - 0.1, 0.35, 0.3, 12) for x in (a - rim_w / 2, b + rim_w / 2)
                    for y in (y0 - rim_w / 2, y1 + rim_w / 2)]
        adds += cop
        # revetment boards on the pit walls above the liquor (vertical grooves)
        if not config.FDM:
            for x in np.arange(a + 1.8, b - 0.5, 1.8):
                for y in (y0, y1):
                    cuts.append(box(x - 0.15, x + 0.15, y - 0.25, y + 0.25, lev, z0 + 1))
            for y in np.arange(y0 + 1.8, y1 - 0.5, 1.8):
                for x in (a, b):
                    cuts.append(box(x - 0.25, x + 0.25, y - 0.15, y + 0.15, lev, z0 + 1))
        # sluggish ripples / scum on the liquor
        if not config.FDM:
            for _ in range(3):
                adds.append(_ell(rng.uniform(a + 1.5, b - 1.5), rng.uniform(y0 + 1.5, y1 - 1.5), lev,
                                 rng.uniform(0.8, 1.5), rng.uniform(0.6, 1.2), 0.18, 12) ^ box(a, b, y0, y1, lev - 1, lev + 1))
        if k == 1:  # a hide being worked, one fold sticking up out of the liquor
            ht = fdm_min(0.8, 1.2)
            cx, cy = (a + b) / 2, (y0 + y1) / 2
            fold = prism([(cy - 2.6, lev - 0.5), (cy - 1.6, lev + 2.4), (cy + 0.2, lev + 2.9), (cy + 2.2, lev + 1.6),
                          (cy + 2.6, lev - 0.5)], cx - 3.0, cx - 3.0 + ht)
            fold2 = prism([(cy - 2.0, lev - 0.5), (cy - 0.4, lev + 1.6), (cy + 1.8, lev - 0.5)], cx + 0.8, cx + 0.8 + ht)
            flat = box(a + 0.6, b - 0.6, cy - 2.6, cy + 2.6, lev - 0.3, lev + 0.25)
            adds += [U([fold, fold2, flat]) ^ box(a, b, y0, y1, lev - 1, z0 + 5)]
    return cuts, adds


def _plunge_pole(p_bot, p_top):
    """Long tanner's pole with a hook at its lower end, leaning across a pit."""
    rh = config.r_haft(0.55)
    pole = rod(p_bot, p_top, rh)
    d = np.asarray(p_top, float) - np.asarray(p_bot, float)
    d /= np.linalg.norm(d)
    hook_tip = np.asarray(p_bot, float) + np.array([0, 0, 1.8]) - d * 1.0
    return U([pole, rod(p_bot, tuple(hook_tip), rh), Manifold.sphere(rh, 12).translate(tuple(map(float, p_bot)))])


# ------------------------------------------------------------------ hides
def _hide_outline(cx, cz, rx, rz, rng, n=72):
    """Outline (x, z) of a flayed hide stretched flat: an oval body with four leg flaps on the diagonals,
    a neck at the top and a short tail at the bottom, and a slightly ragged edge."""
    pts = []
    for t in np.linspace(0, 2 * math.pi, n, endpoint=False):
        r = 1.0
        for ang, amp, wid in ((45, 0.20, 16), (135, 0.20, 16), (225, 0.24, 15), (315, 0.24, 15),
                              (90, 0.08, 20), (270, 0.10, 10)):
            da = (math.degrees(t) - ang + 180) % 360 - 180
            r += amp * math.exp(-(da / wid) ** 2)
        for ang in (68, 112, 248, 292):  # waisting between the flaps
            da = (math.degrees(t) - ang + 180) % 360 - 180
            r -= 0.06 * math.exp(-(da / 14) ** 2)
        r *= 1.0 + rng.uniform(-0.015, 0.015)
        pts.append((cx + rx * r * math.cos(t) / 1.18, cz + rz * r * math.sin(t) / 1.18))
    return pts


def _xz_plate(pts, y0, y1):
    """Polygon in the XZ plane, extruded through y in [y0, y1]."""
    cs = CrossSection([[(float(x), float(z)) for x, z in pts]])
    if cs.area() < 0:
        cs = CrossSection([[(float(x), float(z)) for x, z in pts[::-1]]])
    return Manifold.extrude(cs, float(y1 - y0)).rotate((90, 0, 0)).translate((0, float(y1), 0))


def _drying_frame(xa, xb, y, z0, h, rng, yaw=0.0, pivot=(0.0, 0.0)):
    """Upright hide stretching frame in the XZ plane: two posts dug into the yard, top and bottom rails
    pegged through them, and a hide laced into the opening by cords running out to the frame.
    yaw rotates the finished frame about the vertical axis through pivot (x, y)."""
    p = fdm_min(1.8, 2.0)
    ht = fdm_min(0.8, 1.2)
    rh = config.r_haft(0.42)
    posts = [box(x - p / 2, x + p / 2, y - p / 2, y + p / 2, z0 - 0.5, z0 + h) for x in (xa, xb)]
    zt, zb = z0 + h - 2.2, z0 + 2.6
    rails = [box(xa - 1.6, xb + 1.6, y - p / 2 + 0.2, y + p / 2 - 0.2, zt - 1.6, zt),
             box(xa - 1.0, xb + 1.0, y - p / 2 + 0.2, y + p / 2 - 0.2, zb, zb + 1.6)]
    pegs = [] if config.FDM else [cyl(x, y + p / 2 - 0.3, zz, 0.35, 0.6, 12) for x in (xa, xb)
                                  for zz in (zt - 0.8, zb + 0.8)]
    feet = [prism([(y - 2.4, z0 - 0.05), (y + 2.4, z0 - 0.05), (y + p / 2, z0 + 2.4), (y - p / 2, z0 + 2.4)],
                  x - p / 2, x + p / 2) for x in (xa, xb)]  # rammed-earth collars / chocks round each post foot
    ix0, ix1, iz0, iz1 = xa + p / 2, xb - p / 2, zb + 1.6, zt - 1.6
    cx, cz = (ix0 + ix1) / 2, (iz0 + iz1) / 2
    rx, rz = (ix1 - ix0) / 2 - 1.2, (iz1 - iz0) / 2 - 1.1
    pts = _hide_outline(cx, cz, rx, rz, rng)
    # keep the stretched hide inside the opening with a clear gap for the lacing
    pts = [(min(max(x, ix0 + 1.3), ix1 - 1.3), min(max(z, iz0 + 1.2), iz1 - 1.2)) for x, z in pts]
    hide = _xz_plate(pts, y - ht / 2, y + ht / 2)
    if not config.FDM:  # backbone line and a few stretch creases on the flesh side
        hide = D(hide, [box(cx - 0.15, cx + 0.15, y - ht / 2 - 0.1, y - ht / 2 + 0.2, cz - rz * 0.8, cz + rz * 0.8)] +
                 [rod((cx + s * 1.5, y - ht / 2, cz + dz), (cx + s * rx * 0.55, y - ht / 2, cz + dz + s * 0.0 + 1.2 * np.sign(dz)), 0.17, 8)
                  .translate((0, 0.05, 0)) for s in (-1, 1) for dz in (-2.5, 2.5)])
    # lacing: cords from holes round the hide edge out to the nearest frame member
    laces = []
    for i in range(3, len(pts), 5):
        x, z = pts[i]
        dl, dr, dbt, dtp = x - ix0, ix1 - x, z - iz0, iz1 - z
        m = min(dl, dr, dbt, dtp)
        if m == dl:
            tgt, ins = (ix0 - 0.6, z), (x + 0.8, z)
        elif m == dr:
            tgt, ins = (ix1 + 0.6, z), (x - 0.8, z)
        elif m == dbt:
            tgt, ins = (x, iz0 - 0.6), (x, z + 0.8)
        else:
            tgt, ins = (x, iz1 + 0.6), (x, z - 0.8)
        laces.append(rod((ins[0], y, ins[1]), (tgt[0], y, tgt[1]), rh, 10))
    fr = U(posts + rails + pegs + feet + [hide] + laces)
    if yaw:
        fr = fr.translate((-pivot[0], -pivot[1], 0)).rotate((0, 0, yaw)).translate((pivot[0], pivot[1], 0))
    return fr


def _drying_pole(xa, xb, y, z0, h, rng):
    """Drying pole on two forked posts with a hide hung over it, hair side out, the flaps hanging down
    either side with ragged leg ends."""
    rp = config.r_haft(1.0)
    rr = config.r_haft(0.8)
    ht = fdm_min(0.8, 1.2)
    parts = []
    for x in (xa, xb):
        parts.append(cyl(x, y, z0 - 0.5, rp, h + 0.5, config.seg(20)))
        for s in (-1, 1):  # the fork
            parts.append(rod((x, y, z0 + h - 0.6), (x, y + s * 1.6, z0 + h + 2.0), config.r_haft(0.6)))
        parts.append(_ell(x, y, z0, 1.8, 1.8, 0.8, 16))
    zp = z0 + h + rr * 0.6
    parts.append(cyl_x(y, zp, rr, xa - 2.0, xb + 2.0, config.seg(20)))
    # the hide: a shell over the pole and two flaps
    hx0, hx1 = xa + 2.4, xb - 2.4
    shell = cyl_x(y, zp, rr + ht, hx0, hx1, config.seg(28)) - cyl_x(y, zp, rr - 0.05, hx0 - 1, hx1 + 1, config.seg(28))
    parts.append(shell ^ box(hx0 - 1, hx1 + 1, y - 5, y + 5, zp, zp + 5))
    for s in (-1, 1):
        yy = y + s * (rr + ht / 2)
        drop = [(hx0, zp + 0.6)]
        n = 9
        for i in range(n + 1):
            f = i / n
            xi = hx0 + (hx1 - hx0) * f
            dz = 9.0 + 3.2 * math.exp(-((f - 0.18) / 0.1) ** 2) + 3.2 * math.exp(-((f - 0.82) / 0.1) ** 2) + rng.uniform(-0.4, 0.4)
            drop.append((xi, zp - dz))
        drop.append((hx1, zp + 0.6))
        parts.append(_xz_plate(drop, yy - ht / 2, yy + ht / 2))
    return U(parts)


# ------------------------------------------------------------------ shed contents
def _scraping_beam(x_lo, x_hi, y, z0, z_hi, rng):
    """Fleshing beam: a barked half-log sloping from the floor up to waist height, its raised end on a
    pair of splayed legs, a hide thrown over the top end and a two-handled fleshing knife lying on it."""
    L = math.hypot(x_hi - x_lo, z_hi - z0)
    ang = math.degrees(math.atan2(z_hi - z0, x_hi - x_lo))
    r = 2.2
    ht = fdm_min(0.8, 1.2)
    # local frame: beam axis along +x from 0 to L at z = r (resting on z = 0)
    beam = cyl_x(0, r, r, 0, L, config.seg(32))
    if not config.FDM:  # bark ridges on the underside, worn smooth on top where the hides are worked
        for a in np.linspace(110, 250, 6):
            g = box(0.8, L - 0.8, -0.17, 0.17, r - 0.3, r + 0.5).rotate((a + rng.uniform(-5, 5), 0, 0)).translate((0, 0, r))
            beam = beam - g
    hx0, hx1 = L - 10.0, L - 1.5
    shell = cyl_x(0, r, r + ht, hx0, hx1, config.seg(32)) - cyl_x(0, r, r - 0.05, hx0 - 1, hx1 + 1, config.seg(32))
    shell = shell ^ box(hx0 - 1, hx1 + 1, -9, 9, r, r + 6)
    flaps = []
    for s in (-1, 1):
        yy = s * (r + ht / 2)
        pts = [(hx0, r + 0.1)]
        for i in range(8):
            f = i / 7
            pts.append((hx0 + (hx1 - hx0) * f, r - 3.0 - 1.4 * math.sin(f * math.pi * 1.5) - rng.uniform(0, 0.6)))
        pts.append((hx1, r + 0.1))
        flaps.append(_xz_plate(pts, yy - ht / 2, yy + ht / 2))
    # fleshing knife: curved blade across the beam with a handle at each end
    kx = hx0 + 3.0
    bt = fdm_min(0.7, 1.1)
    blade = (cyl_x(0, r, r + ht + 1.4, kx - bt / 2, kx + bt / 2, config.seg(32)) -
             cyl_x(0, r, r + ht - 0.15, kx - 1, kx + 1, config.seg(32))) ^ box(kx - 1, kx + 1, -9, 9, r + 0.4, r + 9)
    rh = config.r_haft(0.5)
    ka = math.radians(62)
    hnd = []
    for s in (-1, 1):
        py = s * (r + ht + 0.7) * math.sin(ka)
        pz = r + (r + ht + 0.7) * math.cos(ka)
        hnd.append(rod((kx, py, pz), (kx, py + s * 3.0, pz - 1.2), rh))
    piece = U([beam, shell, blade] + flaps + hnd)
    piece = piece.rotate((0, -ang, 0)).translate((x_lo, y, z0 - 0.4))
    # splayed legs under the raised end, and a chock at the foot
    ex = x_lo + (L - 2.5) * math.cos(math.radians(ang))
    ez = z0 - 0.4 + (L - 2.5) * math.sin(math.radians(ang))
    rl = config.r_haft(0.8)
    legs = [rod((ex, y + s * 0.6, ez + 0.6), (ex + 1.2, y + s * 3.4, z0 - 0.3), rl) for s in (-1, 1)]
    legs.append(rod((ex + 0.6, y - 2.6, z0 + 2.0), (ex + 0.6, y + 2.6, z0 + 2.0), config.r_haft(0.5)))
    chock = box(x_lo - 1.0, x_lo + 1.2, y - 2.0, y + 2.0, z0 - 0.05, z0 + 1.2)
    return U([piece, chock] + legs)


def _bark_stack(x0, x1, y0, y1, z0, rng):
    """Stack of curled oak-bark slabs (for grinding into tan) laid along X in staggered courses, convex
    side up, with a few loose pieces leaning on the front."""
    out = []
    ro = fdm_pick(1.7, 1.9)
    ri = ro - fdm_min(0.75, 1.2)
    pitch = 2 * ro - 0.25
    z = z0 + 0.0
    ny = int((y1 - y0) // pitch)
    for layer in range(4):
        n = ny - layer // 2
        off = (layer % 2) * pitch / 2 + (layer // 2) * pitch / 2
        for j in range(n):
            yc = y0 + ro + off + j * pitch
            if yc + ro > y1 + 0.01:
                break
            a = x0 + rng.uniform(0, 1.6)
            b = x1 - rng.uniform(0, 1.6)
            sl = cyl_x(yc, z, ro, a, b, config.seg(20)) - cyl_x(yc, z - 0.05, ri, a - 1, b + 1, config.seg(20))
            sl = sl ^ box(a - 1, b + 1, yc - ro - 1, yc + ro + 1, z, z + ro + 1)
            if not config.FDM:  # cracks across the bark
                sl = D(sl, [box(x - 0.15, x + 0.15, yc - 3, yc + 3, z + ro - 0.35, z + ro + 1)
                            for x in np.arange(a + rng.uniform(1.5, 3), b - 1, rng.uniform(2.5, 4.0))])
            out.append(sl)
        # a flat layer of bark plates as the bed for the next course (ties the course together)
        out.append(box(x0 + 0.6, x1 - 0.6, y0 + off * 0.5, y1 - 0.2, z + ro - 0.55, z + ro + fdm_min(0.45, 0.8)))
        z += ro + fdm_min(0.45, 0.8) - 0.1
    # bed of bark chips under the stack
    out.append(box(x0 - 0.6, x1 + 0.6, y0 - 0.6, y1 + 0.2, z0 - 0.05, z0 + 0.5))
    # loose slabs leaning on the stack front
    for k, x in enumerate(np.linspace(x0 + 3.0, x1 - 3.0, 3)):
        sl = cyl_x(0, 0, ro, -3.0, 3.0, config.seg(20)) - cyl_x(0, -0.05, ri, -4, 4, config.seg(20))
        sl = (sl ^ box(-4, 4, -ro - 1, ro + 1, 0, ro + 1)).rotate((0, 0, 90)).rotate((-62, 0, 0))
        out.append(sl.translate((x, y0 - 1.0, z0 + 2.8)))
    return U(out), z


def _leather_pile(x, y, z0, rng):
    """Three finished, folded leathers on a low pallet."""
    pal = [box(x - 4.4, x + 4.4, y + s * 2.6 - 0.7, y + s * 2.6 + 0.7, z0 - 0.05, z0 + 0.9) for s in (-1, 1)]
    pal.append(box(x - 4.6, x + 4.6, y - 3.6, y + 3.6, z0 + 0.9, z0 + 0.9 + fdm_min(0.8, 1.1)))
    z = z0 + 0.9 + fdm_min(0.8, 1.1)
    out = pal
    for k in range(3):
        h = 1.3
        dx, dy = rng.uniform(-0.6, 0.6), rng.uniform(-0.5, 0.5)
        sl = Manifold.batch_hull([box(x - 3.9 + dx, x + 3.9 + dx, y - 3.0 + dy, y + 3.0 + dy, z - 0.05, z + 0.4),
                                  box(x - 3.5 + dx, x + 3.5 + dx, y - 2.7 + dy, y + 2.7 + dy, z, z + h)])
        if not config.FDM:  # fold line
            sl = D(sl, [box(x - 5, x + 5, y + dy - 0.15, y + dy + 0.15, z + h - 0.25, z + h + 1)])
        out.append(sl)
        z += h - 0.05
    return U(out)


# ------------------------------------------------------------------ detail pass
def _hand_cart(x, y, z0, rng):
    """Two-wheeled handcart loaded with curled bark slabs: a plank bed with low sides, spoked wheels on an
    axle, shafts running out to the front and a prop leg."""
    w = fdm_min(0.8, 1.1)
    zb = z0 + 3.6
    bed = box(x - 4.0, x + 4.0, y - 2.4, y + 2.4, zb, zb + 2.2) - box(x - 4.0 + w, x + 4.0 - w, y - 2.4 + w, y + 2.4 - w, zb + 0.8, zb + 3)
    parts = [bed]
    for _ in range(6):
        a = rng.uniform(-20, 20)
        sl = cyl_x(0, 0, 1.1, -2.2, 2.2, 16) ^ box(-3, 3, -2, 2, 0.2, 2)         # solid curved bark segment
        parts.append((sl.translate((0, 0, -0.2))).rotate((0, 0, a)).translate((x + rng.uniform(-1.6, 1.6), y + rng.uniform(-0.8, 0.8), zb + 0.75 + 0.55 * _)))
    R = 3.0
    tw = fdm_min(0.8, 1.1)
    sp = config.r_haft(0.4)
    for sy in (-1, 1):
        yw = y + sy * (2.4 + tw / 2 + 0.1)
        rim = cyl_y(x, z0 + R - 0.2, R, yw - tw / 2, yw + tw / 2, config.seg(40)) - cyl_y(x, z0 + R - 0.2, R - fdm_min(0.7, 1.0), yw - 1, yw + 1, config.seg(40))
        parts += [rim, cyl_y(x, z0 + R - 0.2, 0.8, yw - tw / 2 - 0.2, yw + tw / 2 + 0.2, 16)]
        for k in range(6):
            a = math.radians(30 + 60 * k)
            parts.append(rod((x, yw, z0 + R - 0.2), (x + (R - 0.5) * math.cos(a), yw, z0 + R - 0.2 + (R - 0.5) * math.sin(a)), sp, 8))
    parts.append(cyl_y(x, z0 + R - 0.2, config.r_haft(0.5), y - 3.6, y + 3.6, 12))
    rh = config.r_haft(0.5)
    for sy in (-1, 1):
        parts.append(rod((x - 3.6, y + sy * 1.8, zb + 0.3), (x - 9.5, y + sy * 1.6, z0 + 1.0), rh, 10))
    parts.append(rod((x - 3.6, y, zb + 0.1), (x - 3.9, y, z0 - 0.2), rh, 10))       # prop leg
    return U(parts)


def _raw_hides(x, y, z0, rng):
    """Pallet of raw hides waiting for the pits: folded, slightly uneven hides stacked on a slatted pallet."""
    parts = [box(x - 3.6, x + 3.6, y - 2.6, y + 2.6, z0 - 0.1, z0 + 1.0)]
    if not config.FDM:
        parts[0] = D(parts[0], [box(x - 4, x + 4, yy - 0.2, yy + 0.2, z0 + 0.6, z0 + 1.2) for yy in (y - 1.3, y, y + 1.3)])
    t = fdm_pick(0.8, 1.1)
    z = z0 + 0.95
    for k in range(4):
        dx, dy, a = rng.uniform(-0.5, 0.5), rng.uniform(-0.4, 0.4), rng.uniform(-8, 8)
        hide = Manifold.batch_hull([box(-3.2, 3.2, -2.2, 2.2, 0, 0.01), box(-3.0, 3.0, -2.0, 2.0, t, t + 0.01)])
        lip = cyl_y(-3.0, t * 0.5, t * 0.5 + 0.15, -2.0, 2.0, 16)                 # a rolled fold along one edge
        parts.append(U([hide, lip]).rotate((0, 0, a)).translate((x + dx, y + dy, z)))
        z += t - 0.05
    return U(parts)


def _carry_pole(x, y0, y1, z0):
    """Carrying pole resting across the rims of two lime-water buckets, with rope loops to the handles."""
    w = fdm_pick(0.6, 1.0)
    parts = []
    for y in (y0, y1):
        b = cyl(x, y, z0 - 0.1, 1.4, 3.0, 24, r2=1.7) - cyl(x, y, z0 + 0.8, 1.4 - w + 0.1, 3, 24, r2=1.7 - w)
        parts += [b, cyl(x, y, z0 + 0.8, 1.6 - w, 1.6, 24),
                  cyl(x, y, z0 + 2.0, 1.75, fdm_pick(0.4, 0.7), 24) - cyl(x, y, z0, 1.7 - w, 4, 24)]
    zy = z0 + 3.3
    parts.append(rod((x, y0 - 1.8, zy), (x, y1 + 1.8, zy), config.r_haft(0.6), 12))
    for y, s_ in ((y0, -1), (y1, 1)):
        for sx in (-1, 1):
            parts.append(rod((x, y + s_ * 1.2, zy), (x + sx * 1.3, y, z0 + 2.8), config.r_haft(0.4), 8))
    return U(parts)


# ------------------------------------------------------------------ builder
def tannery(seed=155):
    """Tanning yard with a work shed. Packed-earth slab (scuffs, pebbles) with a cobbled floor under the
    shed. Along the front a row of four plank-rimmed tanning pits is sunk 3 mm into the slab, the liquor at
    slightly different levels; a hide lies half-sunk in the second pit and a hooked plunging pole leans in
    the third. The yard holds two hide stretching frames (posts, pegged rails, a laced hide in each) and a
    drying pole on forked posts with a hide hung over it. At the back a lean-to shed on posts with knee
    braces, its back wall boards on a fieldstone plinth, shelters a fleshing beam with a hide and a
    two-handled fleshing knife, a stack of curled oak bark, a lime barrel and a pallet of finished leathers.
    Two pieces: yard and roof (the removable 45-degree shingle lean-to)."""
    from village.buildings import barrel   # deferred: buildings imports this module at its end

    rng = np.random.default_rng(seed)
    w = 2 * G - 8.0                     # the set's standard 4 mm inset each side
    d = 3 * G - 8.0
    x0, x1, y0, y1 = -w / 2, w / 2, -d / 2, d / 2
    z0 = BASE
    big = 300

    # ---- shed geometry (back of the lot)
    ys = 13.0                            # front posts of the shed
    zf = z0 + 34.0                       # front beam top
    slope = lambda y: zf + (y - ys)      # 45-degree roof underside

    # ---- base, vats, earth and cobbles
    base = box(x0, x1, y0, y1, 0, z0)
    vy0, vy1 = y0 + 3.0, y0 + 12.0
    gap = 1.9
    vw = (w - 3.4 - 3 * gap) / 4
    vxs = [(x0 + 1.7 + k * (vw + gap), x0 + 1.7 + k * (vw + gap) + vw) for k in range(4)]
    vcuts, vadds = _vats(vxs, vy0, vy1, z0, 3.0, rng)
    holes = [(a - 1.4, b + 1.4, vy0 - 1.4, vy1 + 1.4) for a, b in vxs] + [(x0, x1, ys - 1.0, y1)]
    ecuts, eadds = _earth(x0, x1, y0, y1, z0, rng, holes=holes)
    base = D(base, vcuts + ecuts)
    parts = [base] + vadds + eadds
    if not config.FDM:
        parts += _cobbles(x0 + 0.4, x1 - 0.4, ys - 0.5, y1 - T - 0.2, z0, rng)
    # worn path of flat stepping stones from the front edge to the shed, between the frames
    for k, yy in enumerate(np.arange(vy1 + 3.0, ys - 1.0, 4.2)):
        xx = 4.5 + rng.uniform(-0.8, 0.8)
        parts.append(_ell(xx, yy, z0 - 0.2, 1.9, 1.5, 0.55, 16))
    # plunging pole leaning in the third pit, its top on the coping
    a3, b3 = vxs[2]
    parts.append(_plunge_pole(((a3 + b3) / 2 - 1.0, (vy0 + vy1) / 2, z0 - 2.6), (b3 + 1.5, vy1 + 6.0, z0 + 0.4)))
    parts.append(box(b3 + 0.5, b3 + 2.6, vy1 + 5.0, vy1 + 7.2, z0 - 0.05, z0 + 0.6))  # a stone the pole rests on

    # ---- hide frames and drying pole in the yard
    parts.append(_drying_frame(x0 + 2.2, x0 + 19.0, -14.5, z0, 22.0, rng))
    parts.append(_drying_frame(-8.0, 9.0, 0.0, z0, 22.0, np.random.default_rng(seed + 7), yaw=-90.0, pivot=(0.5, 0.0))
                 .translate((14.0, -2.0, 0)))
    parts.append(_drying_pole(x0 + 2.0, x0 + 17.0, 4.0, z0, 15.0, rng))

    # ---- shed frame: back wall boards on a stone plinth, corner posts, front beam, end ties, knee braces
    zb = slope(y1 - T)
    plinth = z0 + 6.0
    bw = box(x0, x1, y1 - T, y1, 0, zb)
    tex = U([stone_texture(w, 0, plinth, rng, quoins=False), clapboard_texture(w, plinth, zb, rng)])
    bw = bw + (tex.rotate((0, 0, 180)).translate((0, y1, 0)) ^ box(x0, x1, y1 - T, y1 + 2, -1, zb + 1))
    p = 3.0
    posts = [box(x - p / 2, x + p / 2, ys, ys + p, z0 - 0.1, zf) for x in (x0 + p / 2, x1 - p / 2)]
    posts += [box(x - p / 2, x + p / 2, y1 - T - p, y1 - T, z0 - 0.1, zb) for x in (x0 + p / 2, x1 - p / 2)]
    pads = [box(x - p / 2 - 0.8, x + p / 2 + 0.8, ys - 0.8, ys + p + 0.8, z0 - 0.05, z0 + 1.0) for x in (x0 + p / 2, x1 - p / 2)]
    beam = box(x0, x1, ys, ys + p, zf - 3.2, zf)
    ties = [box(x - p / 2, x + p / 2, ys, y1 - T, zf - 3.2, zf - 0.4) for x in (x0 + p / 2, x1 - p / 2)]
    braces = []
    bl = 7.0 * math.sqrt(2)
    for s in (-1, 1):
        br = box(0, bl, ys, ys + p, -0.8, 0.8).rotate((0, -45, 0))
        if s > 0:
            br = br.mirror((1, 0, 0))
        braces.append(br.translate((s * (w / 2 - p), 0, zf - 10.0)))
        for ya, sy in ((ys + p, 1), (y1 - T - p, -1)):
            bb = box(0, bl, -0.8, 0.8, -0.8, 0.8).rotate((0, -45, 0)).rotate((0, 0, 90 if sy > 0 else -90))
            braces.append(bb.translate((s * (w / 2 - p / 2), ya, zf - 10.0)))
    grain = [] if config.FDM else [box(x0, x1, ys - 0.1, ys + 0.15, z, z + 0.25) for z in (zf - 2.2, zf - 1.0)]
    frame = D(U([bw] + posts + pads + [beam] + ties + braces), grain)
    under = prism([(ys - 10, -10), (y1 + 10, -10), (y1 + 10, slope(y1 + 10)), (ys - 10, slope(ys - 10))], -big, big)
    parts.append(frame ^ under)
    # hide hooks on the back wall with a rolled hide hanging from one
    iy1 = y1 - T
    for x in (-14.0, -8.0):
        parts.append(rod((x, iy1 + 0.2, z0 + 24.0), (x, iy1 - 2.2, z0 + 25.2), config.r_haft(0.45)))
    roll = cyl(-14.0, iy1 - 2.4, z0 + 9.0, fdm_pick(1.7, 1.9), 14.6, config.seg(20))
    parts += [roll, rod((-14.0, iy1 - 2.3, z0 + 23.4), (-14.0, iy1 - 2.4, z0 + 25.0), config.r_haft(0.45))]
    parts += [box(-14.0 - 2.4, -14.0 + 2.4, iy1 - 4.6, iy1 - 0.1, z0 - 0.05, z0 + 0.8)]  # the roll stands on a board

    # ---- shed contents
    parts.append(_scraping_beam(x0 + 4.0, x0 + 24.0, ys + 7.0, z0, z0 + 11.0, rng))
    stack, _ = _bark_stack(3.0, 18.4, ys + 9.5, iy1 - 0.3, z0, rng)
    parts.append(stack)
    parts.append(barrel(14.0, ys + 4.6, z0 - 0.05, r=3.4, h=9.0))
    parts.append(_leather_pile(-12.0, iy1 - 5.0, z0, rng) - box(-big, big, iy1, big, -big, big))
    # ---- detail pass: a handcart of bark between the pits and the left frame, raw hides on a pallet and a
    # carrying pole with two buckets in the front right of the yard
    r3 = np.random.default_rng(seed + 11)
    parts += [_hand_cart(-8.0, vy1 + 4.6, z0, r3), _raw_hides(10.0, vy1 + 5.0, z0, r3), _carry_pole(18.2, vy1 + 2.6, vy1 + 9.0, z0)]
    building = U(parts)

    # ---- roof: lean-to slab on the 45-degree plane, eaves overhang, shingle rows, locating rail
    tv = T / math.cos(math.radians(45))
    ye0, ye1 = ys - 2.6, y1 + 1.0
    xe = w / 2 + 2.0
    sf = 0.9
    k = T * math.sqrt(0.5)
    slab = prism([(ye0, slope(ye0) + sf), (ye0 + sf, slope(ye0) + sf), (ye1, slope(ye1)), (ye1 - k, slope(ye1) + k),
                  (ye0, slope(ye0) + tv)], -xe, xe)
    Dir = np.array([0, math.cos(math.radians(45)), math.sin(math.radians(45))])
    N = np.array([0, -math.sin(math.radians(45)), math.cos(math.radians(45))])
    X = np.cross(Dir, N)
    rows = roof_rows(2 * xe, (ye1 - ye0) / math.cos(math.radians(45)) - T, "shingle", np.random.default_rng(seed + 1))
    rows = _slope_xf(rows, np.array([0, ye0, slope(ye0) + tv]), X, Dir, N)
    rail = box(x0 + p + 0.5, x1 - p - 0.5, ys + p + CLEAR, ys + p + CLEAR + 1.6, zf - 3, slope(ys + p + 2.5) + 1)
    rail = rail ^ prism([(ys - 10, -10), (y1 + 10, -10), (y1 + 10, slope(y1 + 10) + tv), (ys - 10, slope(ys - 10) + tv)],
                        -big, big)
    rail = rail - U([box(x - p / 2 - CLEAR, x + p / 2 + CLEAR, -big, big, -big, big) for x in (x0 + p / 2, x1 - p / 2)])
    roof = U([slab, rows, rail])
    return {"yard": building, "roof": roof}


TANNERY = {
    "rustic_tannery": ("Tannery", (2, 3), tannery),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/tannery.py",
#  "items": [
#   {"id": "village:rustic_tannery", "name": "Tannery", "kind": "building", "grid_w": 2, "grid_h": 3, "preview": "dnd-minis/previews/village/rustic_tannery.jpg", "function": "tannery",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}}
#  ]}
# ///
