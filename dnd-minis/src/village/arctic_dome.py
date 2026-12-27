"""Arctic Village (#188): two buildings on snow plates, built on the shared kit (village/arctic_kit.py).

  arctic_snow_dome  Snow-Block Dome House (#189, 2x2): a ring wall of snow blocks under a removable
                    spiral-coursed dome with an ice-pane skylight, a low vaulted entrance tunnel,
                    a snow-block windbreak, and inside a sleeping platform with furs, a stone oil
                    lamp and a cooking pot. Pieces: base, dome (lifts off the ring lip).
  arctic_hide_tent  Hide Tent (#192, 1x1): a conical hide cover tied with crossing pole tips,
                    stitched panel seams, a tied-back door flap, stones weighting the hem, over a
                    base with a hearth and furs, a pot on a pole tripod, firewood, a lamp and a bowl. Pieces: base, cover (lifts off the ring lip).

Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.arctic_kit import SP, flat_rod, fur, snow_cap, snow_plate, stitch_seam
from village.desert_kit import dome_cavity, lip_dims, lip_gap, ring_lip, xprism
from village.desert_water import _course_grooves
from village.vkit import D, U, box, cyl, cyl_x, rod
from village.vkit_fit import make_room
from village.vkit_terrain import engrave_key

G = 25.4


def _ext_y(cs, y0, y1):
    """Extrude an (x, z) cross-section along Y from y0 to y1."""
    return Manifold.extrude(cs, y1 - y0).rotate((90, 0, 0)).translate((0, y1, 0))


def _vault_cs(hw, zc, zb):
    return CrossSection.square((2 * hw, zc - zb)).translate((-hw, zb)) + \
        CrossSection.circle(hw, config.seg(48)).translate((0, zc))


# ================================================================== #189 Snow-Block Dome House
DX, DY = 0.0, 4.0
RO, RI = 19.0, 16.2
RD = RO + 1.0              # dome eave radius (1 mm overhang so the wall outside the lip groove is >= 2.3 mm)
ZS = SP + 7.0
CZ = 15.0                  # dome vertical semi-axis
TW_O, TW_I = 6.5, 4.3      # tunnel half-widths
TUN_ZO = SP + 11.4 - TW_O  # outer vault arc centre
TUN_ZI = SP + 9.0 - TW_I   # inner vault arc centre


def _ellipsoid(ro, cz):
    e = Manifold.sphere(1, config.seg(96)).scale((ro, ro, cz)).translate((DX, DY, ZS))
    return e ^ box(DX - ro - 1, DX + ro + 1, DY - ro - 1, DY + ro + 1, ZS, ZS + cz + 1)


def _tunnel(rng):
    outer = _ext_y(_vault_cs(TW_O, TUN_ZO, SP - 0.3), -24.0, -12.0)
    outer = outer - _ellipsoid(RD + 0.4, CZ + 0.4)       # butts against the dome with a gap
    gw = fdm_pick(0.5, 0.8)
    d = fdm_pick(0.35, 0.6)
    ocs = _vault_cs(TW_O, TUN_ZO, SP - 0.3)
    cuts = []
    rr = fdm_pick(0.3, 0.45)
    for k, y in enumerate(np.arange(-24.0 + 3.0, -14.0, 3.0)):
        cuts.append(_ext_y(ocs.offset(1.0) - ocs.offset(-d), y, y + gw))
        for a in ((22.5, 67.5, 112.5, 157.5) if k % 2 == 0 else (45.0, 90.0, 135.0)):
            px = TW_O * math.cos(math.radians(a))
            pz = TUN_ZO + TW_O * math.sin(math.radians(a))
            cuts.append(rod((px, y + gw, pz), (px, y + 3.0, pz), rr, config.seg(8)))
    return D(outer, cuts)


def _bench():
    poly = [(DY - 2.0, SP - 0.1), (DY + 30, SP - 0.1), (DY + 30, SP + 5.0), (DY, SP + 5.0), (DY - 2.0, SP + 3.0)]
    return xprism(CrossSection([poly]), DX - 25, DX + 25) ^ cyl(DX, DY, SP - 0.1, RI + 0.2, 5.1, config.seg(96))


def _interior(rng):
    zb = SP + 5.0
    parts = [_bench(),
             fur(-9.5, -2.0, 4.5, 12.0, zb, rng), fur(1.5, 8.5, 5.0, 11.5, zb, rng),
             cyl_x(DY + 12.5, zb + 1.3, 1.4, DX - 4.0, DX + 4.0, config.seg(20))]
    lx, ly = -6.0, -1.0
    parts.append(box(lx - 1.5, lx + 1.5, ly - 1.5, ly + 1.5, SP - 0.1, SP + 2.0))
    R = fdm_pick(2.4, 2.6)
    dish = cyl(lx, ly - 1.5, SP + 1.9, R, 1.2, config.seg(32)) ^ box(lx - 4, lx + 4, ly - 1.5, ly + 4, SP, SP + 4)
    dish = dish - cyl(lx, ly - 0.3, SP + 2.6, fdm_pick(0.9, 1.0), 1.0, config.seg(24))
    parts.append(dish)
    px, py = lx + 5.0, ly + 0.5
    pot = cyl(px, py, SP - 0.1, 1.8, 2.3, config.seg(32)) - cyl(px, py, SP + 1.7, 1.2, 1.0, config.seg(24))
    parts.append(pot)
    return U(parts)


def _windbreak():
    cx, cy, R = 8.0, -18.0, 8.0
    parts = []
    pitch = 4.0 / R
    for k in range(3):
        z0 = SP - 0.2 + k * 2.0
        for j in range(4):
            a = math.radians(-35 + math.degrees(pitch) * (j + 0.5 * (k % 2)))
            if math.degrees(a) > 50:
                continue
            x, y = cx + R * math.cos(a), cy + R * math.sin(a)
            b = box(-2.1, 2.1, -1.0, 1.0, z0, z0 + 2.2).rotate((0, 0, math.degrees(a) + 90)).translate((x, y, 0))
            parts.append(b)
            if k == 2:
                parts.append(snow_cap(x, y, z0 + 2.2 - 0.1, 1.7, 0.9, 0.5))
    return U(parts)


def _skylight(dome, rng):
    """Recessed ice pane with a frame of four snow blocks on the front of the dome."""
    h = 6.0
    r = RD * math.sqrt(1 - (h / CZ) ** 2)
    nz, ny = h / CZ ** 2, r / RD ** 2
    th = math.degrees(math.atan2(nz, ny))               # surface normal elevation
    P = (DX, DY - r, ZS + h)

    def place(m):
        return m.rotate((-th, 0, 0)).translate(P)
    pw, ph_ = 6.0, 5.0
    tp = fdm_pick(1.2, 1.4)
    pocket = box(-pw / 2, pw / 2, -4.0, 0.8 + tp, -ph_ / 2, ph_ / 2)
    pane = box(-pw / 2 - 0.3, pw / 2 + 0.3, 0.8, 0.8 + tp + 0.4, -ph_ / 2 - 0.3, ph_ / 2 + 0.3)
    bw = 1.5
    frame = [box(-pw / 2 - bw, -pw / 2 + 0.01, -0.6, 2.6, -ph_ / 2 - bw, ph_ / 2 + bw),
             box(pw / 2 - 0.01, pw / 2 + bw, -0.6, 2.6, -ph_ / 2 - bw, ph_ / 2 + bw),
             box(-pw / 2, pw / 2, -0.6, 2.6, ph_ / 2 - 0.01, ph_ / 2 + bw),
             box(-pw / 2, pw / 2, -0.6, 2.6, -ph_ / 2 - bw, -ph_ / 2 + 0.01)]
    d = D(dome, [place(pocket)])
    return U([d, place(pane)] + [place(f) for f in frame])


def _helix_cuts():
    rr = fdm_pick(0.3, 0.55)
    dep = fdm_pick(0.15, 0.25)                 # groove depth below the surface
    pitch = fdm_pick(2.6, 4.0)

    def surf(h, t, d=0.0):
        """Point on the dome surface (centre of a groove cut d deep) at height h above the springing and azimuth t."""
        r = RD * math.sqrt(max(0.0, 1 - (h / CZ) ** 2))
        n = np.array([r / RD ** 2 * math.cos(t), r / RD ** 2 * math.sin(t), h / CZ ** 2])
        n /= np.linalg.norm(n)
        c = np.array([DX + r * math.cos(t), DY + r * math.sin(t), ZS + h]) + n * (rr - dep)
        return tuple(c)

    def rad(h):
        return RD * math.sqrt(max(0.0, 1 - (h / CZ) ** 2))
    pts = []
    dt = 2 * math.pi / 60
    t = 0.0
    while True:
        h = pitch * t / (2 * math.pi)
        if h >= CZ or rad(h) < 3.0:
            break
        pts.append(surf(h, t))
        t += dt
    cuts = [rod(a, b, rr, config.seg(8)) for a, b in zip(pts[:-1], pts[1:])]
    cuts += [Manifold.sphere(rr, config.seg(8)).translate(a) for a in pts]
    if config.FDM:
        return cuts                            # FDM: course lines only (head joints add thin flanks)
    k = 0
    while True:
        hk = pitch * k
        if hk + pitch >= CZ or rad(hk + pitch) < 6.5:
            break
        rm = rad(hk + pitch / 2)
        n = max(3, int(2 * math.pi * rm / 5.0))
        for j in range(n):
            a = 2 * math.pi * (j + 0.5 * (k % 2)) / n
            cuts.append(rod(surf(hk + 0.35, a), surf(hk + pitch - 0.35, a), rr, config.seg(8)))
        k += 1
    return cuts


def _dome(rng):
    outer = _ellipsoid(RD, CZ)
    # 45-degree cone cavity (base r 12 at the bed, apex 3 mm under the crown); the annulus from r 12 to the
    # wall is the flat bottom face on the bed, so no ceiling overhangs
    cav = dome_cavity(DX, DY, ZS, CZ - 3.0)
    groove = ring_lip(RI, ZS, grow=lip_gap()).translate((DX, DY, 0))
    d = D(outer, [cav, groove] + _helix_cuts())
    d = _skylight(d, rng)
    key = (Manifold.sphere(1, config.seg(96)).scale((RD + 0.3, RD + 0.3, CZ + 0.3)).translate((DX, DY, ZS))
           ^ cyl(DX, DY, ZS + CZ - 2.0, 6.0, 5.0, config.seg(48)))
    return U([d, key])


# ------------------------------------------------------------------ detail pass (dome house yard)
def _sled(x, y, rot=0.0):
    """Small sled on the snow, long axis along X before rotation: two runners curling up at the front,
    four stanchions, slatted cross bars and a hide bundle lashed on with two cords; a harpoon lies on it."""
    rr = fdm_pick(0.5, 0.6)
    L = 11.0
    parts = []
    for sy in (-1, 1):
        yy = sy * 2.2
        parts.append(rod((-L / 2, yy, SP + rr - 0.1), (L / 2 - 1.6, yy, SP + rr - 0.1), rr, 12))
        parts.append(rod((L / 2 - 1.6, yy, SP + rr - 0.1), (L / 2, yy, SP + 2.0), rr, 12))           # curled tip
        for xs in (-L / 2 + 1.2, -1.2, 1.6, L / 2 - 2.6):
            sw = fdm_pick(0.4, 0.6)
            parts.append(box(xs - sw, xs + sw, yy - sw, yy + sw, SP + 0.4, SP + 2.4))
    bt = fdm_pick(0.6, 1.0)
    for xs in np.linspace(-L / 2 + 1.0, L / 2 - 2.2, 6):
        parts.append(box(xs - 0.5, xs + 0.5, -2.7, 2.7, SP + 2.3, SP + 2.3 + bt))
    bundle = Manifold.sphere(1.0, config.seg(20)).scale((3.4, 2.0, 1.4)).translate((-0.6, 0, SP + 3.3 + bt))
    for xs in (-2.2, 1.0):
        band = Manifold.sphere(1.0, config.seg(20)).scale((3.4, 2.0, 1.4)).translate((-0.6, 0, SP + 3.3 + bt))
        band = (band.scale((1.0, 1.12, 1.12)).translate((0, 0, -(SP + 3.3 + bt) * 0.12)) ^
                box(xs - fdm_pick(0.35, 0.6), xs + fdm_pick(0.35, 0.6), -5, 5, 0, 30))
        parts.append(band)
    parts.append(bundle)
    parts.append(rod((-L / 2 + 0.6, 1.2, SP + 2.8 + bt), (L / 2 - 1.0, 1.6, SP + 3.0 + bt), config.r_haft(0.45), 10))   # harpoon shaft
    parts.append(Manifold.batch_hull([Manifold.sphere(0.5, 10).translate((L / 2 - 1.0, 1.6, SP + 3.0 + bt)),
                                      Manifold.sphere(fdm_pick(0.2, 0.4), 8).translate((L / 2 + 0.6, 1.7, SP + 3.1 + bt))]))
    return U(parts).rotate((0, 0, rot)).translate((x, y, 0))


def _block_stack(x, y, rot=0.0):
    """Spare snow blocks cut and stacked (three, two) with a bone snow knife stuck upright in the snow."""
    parts = []
    bw, bd, bh = 4.0, 2.6, 2.4
    for row, n in enumerate((3, 2)):
        for k in range(n):
            xs = (k - (n - 1) / 2) * (bw + 0.15)
            z = SP - 0.1 + row * (bh - 0.05)
            b = box(xs - bw / 2, xs + bw / 2, -bd / 2, bd / 2, z, z + bh)
            parts.append(b)
    kt = fdm_pick(0.6, 1.0)
    blade = Manifold.batch_hull([box(4.2, 4.2 + kt, -0.9, 0.9, SP - 0.3, SP + 0.01),
                                 box(4.2, 4.2 + kt, -0.6, 0.4, SP + 5.0, SP + 5.01)])
    handle = box(4.0, 4.4 + kt, -0.55, 0.55, SP + 5.0, SP + 7.6)
    return U(parts + [blade, handle]).rotate((0, 0, rot)).translate((x, y, 0))


@make_room(("dome", "base"))
def snow_dome(seed=189):
    rng = np.random.default_rng(seed)
    keep = U([cyl(DX, DY, 0, 21.0, 40, config.seg(64)), box(-8.0, 8.0, -27.0, -10.0, 0, 40),
              cyl(8.0, -18.0, 0, 9.0, 40, config.seg(48))])
    plate = snow_plate(G, rng, keep)
    sg = config.seg(128)
    ring = cyl(DX, DY, SP - 0.3, RO, ZS - SP + 0.3, sg) - cyl(DX, DY, SP - 1, RI, ZS - SP + 3, sg)
    ring = D(ring, [c.translate((DX, DY, 0)) for c in _course_grooves(RO, SP - 0.6, ZS, rng)])
    house = U([ring, _tunnel(rng)])
    # doorway through the ring wall (flat-topped, 0.8 mm below the lip) and the full vault outside it
    icut = _ext_y(_vault_cs(TW_I, TUN_ZI, SP), -30.0, -9.0)
    clip = icut ^ box(-10, 10, -40, 0, 0, ZS - 1.4)
    outside = icut - cyl(DX, DY, 0, RO, 40, sg)
    house = D(house, [clip, outside])
    lip = ring_lip(RI, ZS).translate((DX, DY, 0))
    wb = _windbreak()
    drifts = [snow_cap(sx * 7.8, -23.3, SP - 0.1, 2.4, 1.6, 1.4) for sx in (-1, 1)]
    yard = [_sled(-17.0, -19.6, rot=8.0), _block_stack(15.4, 19.6, rot=-40.0)]   # detail pass
    base = U([plate, house, lip, _interior(rng), wb] + drifts + yard)
    base = base ^ box(-G, G, -G, G, 0, 200)
    base = engrave_key(base, "arctic_snow_dome", 2 * G, 2 * G)
    return {"base": base, "dome": _dome(rng) ^ box(-G, G, -G, G, 0, 200)}


# ================================================================== #192 Hide Tent
RB = 10.3                  # cover outer radius at the hem
HT = 25.0                  # cone height to the apex (above the plate)
HTOP = 22.0                # cover top (smoke hole ring)
LIP_RI = 7.3               # locating ring lip inner radius


def _tc():
    return fdm_pick(1.2, 1.4)


HS = 1.2                   # vertical hem band height (the cone starts above it)
SL = RB / (HT - HS)        # cone slope (radius per mm of height)


def _ro(h):
    """Cover outer surface radius at height h above the plate."""
    return RB if h < HS else RB - SL * (h - HS)


def _rc(h, off=0.0):
    return _ro(h) + off


def _az(a, r, z):
    return (r * math.cos(math.radians(a)), r * math.sin(math.radians(a)), SP + z)


def _cone(off, h1, z0=0.0):
    """Revolved cover profile: vertical hem band, then the cone, horizontally offset by off, up to h1."""
    pts = [(0.0, SP + z0 - 0.1), (max(RB + off, 0.0), SP + z0 - 0.1), (max(RB + off, 0.0), SP + HS),
           (max(_ro(h1) + off, 0.0), SP + h1), (0.0, SP + h1)]
    out = []
    for p in pts:
        if not out or abs(p[0] - out[-1][0]) > 1e-9 or abs(p[1] - out[-1][1]) > 1e-9:
            out.append(p)
    return Manifold.revolve(CrossSection([out]), config.seg(96))


def _wedge(u0, u1, z0, z1):
    pts = [(0, 0)] + [(30 * math.cos(math.radians(u0 + (u1 - u0) * i / 3)),
                       30 * math.sin(math.radians(u0 + (u1 - u0) * i / 3))) for i in range(4)]
    return Manifold.extrude(CrossSection([pts]), z1 - z0).translate((0, 0, z0))


def _flap(a1, a2, z_lo, z_hi, tf):
    """Triangular hide panel lying on the cone between azimuths a1..a2: bottom z_lo, free edge
    sloping from z_hi at a1 to z_lo at a2 (stair-stepped slices, smoothed by the rolled edge)."""
    n = 12
    shell = _cone(tf - 0.2, HT - 1.0) - _cone(-0.5, HT)
    parts, edge = [], []
    for i in range(n):
        u0, u1 = a1 + (a2 - a1) * i / n, a1 + (a2 - a1) * (i + 1) / n + 0.4
        zt = z_lo + (z_hi - z_lo) * (1 - (i + 0.5) / n)
        parts.append(shell ^ _wedge(u0, u1, SP + z_lo, SP + zt))
    for i in range(n + 1):
        u = a1 + (a2 - a1) * i / n
        zt = z_lo + (z_hi - z_lo) * (1 - i / n)
        edge.append(_az(u, _rc(zt, tf * 0.5), zt))
    re = fdm_pick(0.8, 0.85)
    # roll the free edge, and hem the bottom and door-side edges
    edge += [_az(a1 + (a2 - a1) * i / n, _rc(z_lo, tf * 0.5), z_lo) for i in range(n, -1, -1)]
    edge += [_az(a1, _rc(z_lo + (z_hi - z_lo) * i / 6, tf * 0.5), z_lo + (z_hi - z_lo) * i / 6) for i in range(0, 7)]
    edge = [p for i, p in enumerate(edge) if i == 0 or np.linalg.norm(np.subtract(p, edge[i - 1])) > 1e-6]
    parts += [rod(p, q, re, config.seg(10)) for p, q in zip(edge[:-1], edge[1:])]
    parts += [Manifold.sphere(re, config.seg(10)).translate(p) for p in edge]
    return U(parts)


def _cover(rng):
    t = _tc()
    cover = _cone(0.0, HTOP) - _cone(-1.08 * t, HTOP + 1.0)
    if not config.FDM:
        cover = cover - cyl(0, 0, SP + HTOP - 2.0, 0.5, 3.0, config.seg(16))
    # door: triangular opening at the front, 7 mm wide at the hem, apex at SP + 14
    dw = 3.5
    tri = CrossSection([[(-dw * 1.03, SP - 0.3), (dw * 1.03, SP - 0.3), (0, SP + 14.0 + 0.3)]])
    cover = cover - _ext_y(tri, -20.0, 0.0)
    parts = [cover]
    # hide-panel seams along the generators, skipping the door sector
    rs = fdm_pick(0.6, 1.0)
    for a in [a for a in range(0, 360, 45) if a != 270]:
        h0, h1 = 2.0, 20.0
        p0 = _az(a, _rc(h0, 0.0), h0)
        p1 = _az(a, _rc(h1, 0.0), h1)
        nrm = np.array([math.cos(math.radians(a)), math.sin(math.radians(a)), SL])
        parts.append(stitch_seam(p0, p1, rs, 8, normal=nrm))
    ring_pts = [_az(a, _rc(10.0, 0.0), 10.0) for a in np.linspace(0, 360, 73)]
    parts += [flat_rod(p, q, rs, fdm_pick(0.35, 0.5), (math.cos(math.radians(a)), math.sin(math.radians(a)), SL))
              for a, p, q in zip(np.linspace(0, 360, 73), ring_pts[:-1], ring_pts[1:])]
    # poles: eight straight rods just outside the cone, crossing above the top and splaying beyond
    pr = fdm_pick(0.6, 0.8)
    off = 0.4
    for k in range(8):
        a = 22.5 + 45.0 * k
        p0 = _az(a, _ro(HS) + off + SL * HS, 0.0)
        p1 = _az(a, _ro(HS) + off - SL * (30.0 - HS), 30.0)   # negative radius: the far side
        parts.append(rod(p0, p1, pr, config.seg(12)))
    lr = 1.4
    ringm = Manifold.revolve(CrossSection.circle(fdm_pick(0.5, 0.6), config.seg(12)).translate((lr, 0)), config.seg(32))
    parts.append(ringm.translate((0, 0, SP + 24.3)))
    # tied-back flap right of the door, its roll, and a tie cord from a toggle on the cover
    tf = fdm_pick(1.0, 1.2)
    a1, a2 = 291.0, 332.0
    parts.append(_flap(a1, a2, 3.2, 13.0, tf))
    zc = 7.0
    ta = a1 - 11.0
    parts.append(rod(_az(ta, _rc(zc, -0.3), zc), _az(ta, _rc(zc, 1.6), zc), 0.8, config.seg(10)))
    cr = fdm_pick(0.7, 0.8)
    rcd = _rc(zc, tf + cr * 0.6)
    arc = a1 + 20 - ta
    tor = Manifold.revolve(CrossSection.circle(cr, config.seg(12)).translate((rcd, 0)), config.seg(48), arc)
    parts.append(tor.rotate((0, 0, ta)).translate((0, 0, SP + zc)))
    # snow patches on the windward (+Y) lower slope
    beta = math.degrees(math.atan2(1.0, SL))
    for az, h, a_, b_ in ((80.0, 4.0, 2.2, 1.5), (108.0, 7.0, 1.8, 1.3), (95.0, 11.0, 1.6, 1.2)):
        e = Manifold.sphere(1.0, config.seg(16)).scale((a_, b_, 0.5))
        parts.append(e.rotate((0, beta, 0)).rotate((0, 0, az)).translate(_az(az, _rc(h, 0.0), h)))
    return U(parts)


def _hem_stones(rng):
    parts = []
    slots = []
    for k in range(8):
        c = 45.0 * k
        if abs(((c - 270.0 + 180) % 360) - 180) < 40:
            continue
        slots += [c - 8.0, c + 8.0] if c in (45.0, 90.0, 135.0) else [c]
    for a in slots:
        r = rng.uniform(1.3, 1.8)
        rr = r
        c, s_ = math.cos(math.radians(a)), math.sin(math.radians(a))
        while rr > 0.8 and max(abs((RB + 0.25 + rr) * c), abs((RB + 0.25 + rr) * s_)) + rr > 12.65:
            rr -= 0.05
        R = RB + 0.25 + rr
        z0 = SP - 0.15
        st = Manifold.sphere(1.0, config.seg(16)).scale((rr, r, 0.6 * r)).rotate((0, 0, a)).translate((R * c, R * s_, z0))
        parts += [st, snow_cap(R * c, R * s_, z0 + 0.6 * r - 0.1, rr * 0.6, r * 0.6, 0.45)]
    return U(parts)


def _tent_fittings():
    """A pot hung from a pole tripod over the hearth, a stack of firewood, a stone oil lamp and a
    bowl beside it, all inside the ring lip and well under the cone (inner radius about 5 mm at
    10 mm up)."""
    out = []
    lr = config.r_haft(0.45)
    apex = (0.0, 0.0, SP + 10.0)
    for a in (30.0, 150.0, 270.0):
        f = (3.6 * math.cos(math.radians(a)), 3.6 * math.sin(math.radians(a)), SP - 0.1)
        out.append(rod(f, apex, lr, config.seg(10)))
    out.append(rod(apex, (0.0, 0.0, SP + 4.6), config.r_haft(0.35), config.seg(10)))
    pot = cyl(0, 0, SP + 2.0, 1.5, 2.6, config.seg(24), r2=1.3)
    if not config.FDM:                     # FDM: solid pot, lamp and bowl (their rims are sub-line)
        pot = pot - cyl(0, 0, SP + 3.8, 0.6, 2, config.seg(24))
    bw = fdm_pick(0.6, 0.9)
    out += [pot, box(-1.45, 1.45, -bw / 2, bw / 2, SP + 4.4, SP + 4.4 + bw)]                # bail across the rim
    sr = fdm_pick(0.5, 0.6)
    for k, (y, z) in enumerate(((-1.6, sr), (-0.6, sr), (-1.1, 2.5 * sr))):                 # firewood
        out.append(cyl_x(y, SP + z - 0.05, sr, -6.0, -3.4, config.seg(12)))
    lamp = cyl(4.6, -1.4, SP - 0.1, 1.3, 0.9, config.seg(20), r2=1.5)
    bowl = cyl(3.4, 3.2, SP - 0.1, 1.1, 1.0, config.seg(20), r2=1.4)
    if not config.FDM:
        lamp = lamp - cyl(4.6, -1.4, SP + 0.5, 0.6, 1, config.seg(20))
        bowl = bowl - cyl(3.4, 3.2, SP + 0.5, 0.55, 1, config.seg(20))
    out += [lamp, bowl, cyl(4.6, -0.95, SP + 0.4, fdm_pick(0.35, 0.45), 0.8, config.seg(10))]     # lamp, bowl, wick
    return out


@make_room(("base", "cover"))
def hide_tent(seed=192):
    rng = np.random.default_rng(seed)
    plate = snow_plate(12.7, rng, cyl(0, 0, 0, 12.0, 10, config.seg(64)), drifts=2, rocks=0)
    hs = fdm_pick(0.8, 1.0)
    parts = [plate, cyl(0, 0, SP - 0.1, 1.8, 0.5, config.seg(24))]
    for k in range(6):
        a = math.radians(60 * k + 10)
        parts.append(Manifold.sphere(hs, config.seg(14)).scale((1, 1, 0.8)).translate((2.7 * math.cos(a), 2.7 * math.sin(a), SP + 0.3)))
    parts += _tent_fittings()
    parts += [fur(-4.3, -0.4, 1.5, 4.3, SP, rng), fur(0.4, 4.3, 1.5, 4.3, SP, rng),
              ring_lip(LIP_RI, SP).translate((0, 0, 0)), _hem_stones(rng)]
    base = U(parts) ^ box(-12.7, 12.7, -12.7, 12.7, 0, 200)
    return {"base": base, "cover": _cover(rng) ^ box(-12.7, 12.7, -12.7, 12.7, 0, 200)}


ARCTIC_DOME = {
    "arctic_snow_dome": ("Snow-Block Dome House", (2, 2), snow_dome),
    "arctic_hide_tent": ("Hide Tent", (1, 1), hide_tent),
}

snow_dome.open_view = (("dome",),)
hide_tent.open_view = (("cover",),)


# /// mesh_viewer
# {"path": "dnd-minis/src/village/arctic_dome.py",
#  "items": [
#   {"id": "village:arctic_hide_tent", "name": "Hide Tent", "kind": "building", "grid_w": 1, "grid_h": 1, "preview": "dnd-minis/previews/village/arctic_hide_tent.jpg", "function": "hide_tent",
#    "tags": {
#     "environment": ["arctic"],
#     "set": ["arctic"]}},
#   {"id": "village:arctic_snow_dome", "name": "Snow-Block Dome House", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/arctic_snow_dome.jpg", "function": "snow_dome",
#    "tags": {
#     "environment": ["arctic"],
#     "set": ["arctic"]}}
#  ]}
# ///
