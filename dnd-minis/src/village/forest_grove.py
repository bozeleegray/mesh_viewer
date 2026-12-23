"""Forest Treetop Village (#314): three ground-level 3-square pieces.

- Root Council Hall (#319, `forest_council_hall`, 3x3): a round hall grown inside giant roots. Base: moss
  plate; a round living-wood wall (outer radius 29.5 mm) with grain ridges, eight root pillars with
  buttress feet, and a pointed root arch over each of the eight bays, so the wall reads as a ring of
  arching roots; a lancet doorway at the front, four lancet windows; inside, a floor carved as the cut
  top of a stump (growth rings), a round council table on a root-footed stump pedestal with ring
  grooves and a leaf inlay, and five carved throne seats facing it (the head seat at the back is the
  largest). Canopy: separate print; a 45-degree cone of overlapping leaf shingles with a ring lip that
  drops inside the wall and a sprouting bud finial.
- Archery Range Lodge (#321, `forest_archery_lodge`, 3x1): an open-fronted lodge at the left end of a
  moss plate and a short range at the right. Base: plank-floored shell whose front is an arcade of three
  lancet openings between living-trunk posts, a lancet shooting window in the right end wall facing the
  targets, vertical log cladding, bow racks with hung bows on the back and left walls, a quiver barrel
  of arrows, a log bench, a fletcher's workbench and two quivers hung on pegs; on the range, a log
  shooting line, a tally post, a coiled straw target on a tripod stand and a straw-bale target, both
  stuck with arrows, and a basket of spent arrows. Roof: separate print; 45-degree gable roof with vkit lip rails,
  overlapping leaf shingles on both slopes and a branch ridge.
- Druid's Grove (#323, `forest_druid_circle`, 3x3): one piece of solid scenery. Moss plate; an ancient
  tree with buttress roots, a knot hollow and four spreading leafy limbs at the back of the ring, two
  young trees flanking it, six carved standing stones (forest_moonwell) completing the ring with an open
  entrance at the front, a central altar stone with cut runes, an offering bowl and two candles, a
  fairy ring of toadstools and a stepping-stone path.

Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.vkit import CLEAR, G, T, D, U, bevel_plate, box, cyl, cyl_x, cyl_y, floorboards, gable_roof, rod, \
    shell
from village.forest_small import _bark_trunk, _roots
from village.forest_moonwell import _chain, _leaf, _offering_bowl, _rock, _standing_stone, _toadstool

PH = 2.0                 # moss plate height (top surface)


# ------------------------------------------------------------------ shared helpers
def _moss_plate(hx, hy, rng, keep_out, n_tufts=40, n_leaves=26):
    """Plate (half-sizes hx, hy) with a 45-degree top bevel, moss tufts and (resin) fallen leaves, keeping
    clear of keep_out discs [(x, y, r)]."""
    plate = bevel_plate(-hx, hx, -hy, hy, PH, 0.6)

    def free(x, y, r):
        return all(math.hypot(x - a, y - b) > c + r for a, b, c in keep_out) and abs(x) < hx - r - 0.8 \
            and abs(y) < hy - r - 0.8
    tufts, leaves = [], []
    for _ in range(600):
        x, y = rng.uniform(-hx, hx), rng.uniform(-hy, hy)
        r = float(rng.uniform(1.0, 2.2))
        if free(x, y, r):
            tufts.append(Manifold.sphere(r, config.seg(16)).scale((1.0, 1.0, 0.45)).translate((x, y, PH - 0.1)))
        if len(tufts) >= n_tufts:
            break
    if not config.FDM:
        for _ in range(600):
            x, y = rng.uniform(-hx, hx), rng.uniform(-hy, hy)
            if free(x, y, 1.8):
                a = float(rng.uniform(0, 180))
                leaves.append(Manifold.sphere(1.0, config.seg(16)).scale((1.7, 0.85, 0.35)).rotate((0, 0, a))
                              .translate((x, y, PH - 0.05)))
            if len(leaves) >= n_leaves:
                break
    return U([plate] + tufts + leaves)


def _lancet(w, h, z0, R=None, n=10):
    """Outline (u, z) of a lancet (pointed) arch opening w wide and h tall from z0. The arcs have radius
    1.75 w, so the tangent at the apex is steeper than 45 degrees and the head prints without supports."""
    R = R or 1.75 * w
    rise = math.sqrt(R * R - (R - w / 2) ** 2)
    zs = z0 + h - rise
    phi = math.atan2(rise, R - w / 2)
    right = [(w / 2 - R + R * math.cos(t), zs + R * math.sin(t)) for t in np.linspace(0.0, phi, n)]
    left = [(-u, z) for u, z in reversed(right)]
    return [(-w / 2, z0), (w / 2, z0)] + right + left[1:]


def _lancet_prism(w, h, z0, y0, y1):
    """Lancet opening as a solid spanning y0..y1 (u along X)."""
    pts = _lancet(w, h, z0)
    cs = CrossSection([pts])
    return Manifold.extrude(cs, y1 - y0).rotate((90, 0, 0)).translate((0, y1, 0))


def _radial_cut(w, h, z0, ang, r_ref, r0, r1):
    """Lancet opening cut radially through a round wall: the outline is w wide at radius r_ref and scales
    with the radius, so the jambs are radial planes and leave no thin wedges. ang: direction (degrees from
    +X) the opening faces."""
    a = _lancet_prism(w * r0 / r_ref, h, z0, -r0 - 0.01, -r0)
    b = _lancet_prism(w * r1 / r_ref, h, z0, -r1, -r1 + 0.01)
    return Manifold.batch_hull([a, b]).rotate((0, 0, ang + 90.0))


def _leaf_shingle(p, d, n, L, W, t, lift=8.0):
    """Pointed leaf shingle lying on a surface: base at p, tip pointing along unit d (down-slope), face
    normal n. Tip lifted by `lift` degrees off the surface; a raised midrib on top."""
    sg = config.seg(16)
    blade = Manifold.batch_hull([cyl(0, 0, -t / 2, 1.0, t, sg).scale((L * 0.42, W / 2, 1.0)).translate((L * 0.45, 0, 0)),
                                 Manifold.sphere(t / 2, config.seg(12)).translate((L, 0, 0))])
    rib = rod((0.6, 0, t / 2 - 0.15), (L * 0.85, 0, t / 2 - 0.15), fdm_pick(0.35, 0.5), config.seg(8))
    lf = U([blade, rib]).rotate((0, -lift, 0))
    d = np.asarray(d, float)
    n = np.asarray(n, float)
    y = np.cross(n, d)
    M = np.hstack([np.stack([d, y, n], 1), np.asarray(p, float).reshape(3, 1)])
    return lf.transform(M)


def _leaf_cluster(c, rng, n=14, rad=4.0, size=(2.8, 3.8)):
    """Ball of leaves round point c: leaves pitched up 25-40 degrees, radiating from c."""
    out = [Manifold.sphere(rad * 0.45, config.seg(16)).translate(tuple(c))]
    for _ in range(n):
        yaw = float(rng.uniform(0, 360))
        rr = float(rng.uniform(0.2, 0.6)) * rad
        dz = float(rng.uniform(-0.3, 0.3)) * rad
        p = np.asarray(c, float) + np.array([rr * math.cos(math.radians(yaw)) * 0.5, rr * math.sin(math.radians(yaw)) * 0.5, dz])
        out.append(_leaf(p, yaw, float(rng.uniform(25, 40)), float(rng.uniform(*size))))
    return U(out)


# ------------------------------------------------------------------ Root Council Hall (#319)
R_W = 29.5               # hall wall outer radius
R_IN = R_W - T           # inner radius


def _root_pillar(ang, z_top, rng):
    """Giant root hugging the hall wall at angle ang (degrees): flared, buttressed foot on the plate,
    rising against the wall to z_top, with bark ridges."""
    c, s = math.cos(math.radians(ang)), math.sin(math.radians(ang))
    prof = [(36.0, PH - 0.2, 2.6), (34.0, PH + 2.5, 3.2), (32.2, PH + 8.0, 2.9), (31.3, PH + 16.0, 2.6),
            (31.0, PH + 26.0, 2.4), (30.9, z_top - 4.0, 2.2)]
    pts = [(r * c, r * s, z) for r, z, _ in prof]
    rs = [w for _, _, w in prof]
    parts = [_chain(pts, rs, config.seg(20))]
    # bark ridges up the outer face
    rr = config.r_haft(0.5)
    for da in (-0.6, 0.0, 0.6):
        rp = []
        for (r, z, w) in prof[1:]:
            off = w - rr + 0.35
            aa = math.radians(ang) + da * (w / r)
            rp.append(((r + off * math.cos(da)) * math.cos(aa), (r + off * math.cos(da)) * math.sin(aa), z))
        parts.append(_chain(rp, rr, config.seg(12)))
    # two buttress roots splaying sideways from the foot
    for side in (-1, 1):
        a2 = math.radians(ang + side * 14.0)
        tip = Manifold.sphere(1.0, config.seg(16)).scale((1.4, 1.4, 0.8)).translate((37.0 * math.cos(a2), 37.0 * math.sin(a2), PH - 0.1))
        root = Manifold.sphere(1.6, config.seg(16)).translate((33.0 * c, 33.0 * s, PH + 3.5))
        parts.append(Manifold.batch_hull([root, tip]))
    return U(parts)


def _root_arch(a0, a1, zs, z_apex, r=R_W + 0.7, n=18):
    """Pointed root rib running round the wall face from angle a0 to a1 (degrees): springs at zs at both
    ends and rises to z_apex at mid-bay (z = zs + H (1 - |u|)^0.55, a pointed crown)."""
    pts, rs = [], []
    for t in np.linspace(0.0, 1.0, n):
        u = 2 * t - 1
        a = math.radians(a0 + (a1 - a0) * t)
        z = zs + (z_apex - zs) * (1 - abs(u)) ** 0.55
        pts.append((r * math.cos(a), r * math.sin(a), z))
        rs.append(1.25 + 0.6 * abs(u))
    return _chain(pts, rs, config.seg(16))


def _throne(ang, rad, rng, scale=1.0):
    """Carved throne seat on the floor at radius rad, angle ang (degrees), facing the hall centre.
    Seat block, a tall back with a lancet head, a sunk lancet panel carrying a raised leaf, root-scroll
    arms on front posts, and root feet at the back."""
    sw, sd, zs = 7.0 * scale, 6.0, PH + 7.5
    hb = (20.0 if scale <= 1.0 else 24.0)
    seat = box(-sw / 2, sw / 2, -sd / 2, sd / 2, PH - 0.2, zs)
    # back: lancet-topped slab, 2.0 mm thick, behind the seat
    yb0, yb1 = sd / 2 - 0.4, sd / 2 + 2.0
    back = _lancet_prism(sw, hb, PH - 0.2, yb0, yb1)
    # carving on the front face: sunk lancet panel 0.6 deep with a raised leaf in it
    dp = fdm_min(0.6, 1.0)
    panel = _lancet_prism(sw - 2.6, hb - zs - 3.2 + PH, zs + 1.4, yb0 - 1, yb0 + dp)
    lz = zs + (hb + PH - zs) * 0.48
    leaf = Manifold.sphere(1.0, config.seg(20)).scale((1.3 * scale, 0.5, 3.4 * scale)).translate((0, yb0 + dp, lz))
    leaf = leaf ^ box(-5, 5, yb0 - 0.3, yb0 + dp + 0.1, 0, 100)
    vein = box(-fdm_pick(0.2, 0.35), fdm_pick(0.2, 0.35), yb0 - 1, yb0 + 0.25, lz - 2.6 * scale, lz + 2.6 * scale)
    # crest knob on the apex
    knob = Manifold.sphere(1.2 * scale, config.seg(16)).translate((0, (yb0 + yb1) / 2, PH - 0.2 + hb + 0.4))
    # arms: rods from the back to front posts ending in scroll knobs
    arms = []
    ra = config.r_haft(0.8)
    za = zs + 3.4
    for sx in (-1, 1):
        x = sx * (sw / 2 + 0.2)
        arms.append(rod((x, yb0 + 0.5, za), (x, -sd / 2 + 0.6, za), ra, config.seg(12)))
        arms.append(rod((x, -sd / 2 + 0.6, zs - 0.5), (x, -sd / 2 + 0.6, za), ra, config.seg(12)))
        arms.append(Manifold.sphere(ra * 1.5, config.seg(16)).translate((x, -sd / 2 + 0.3, za + 0.2)))
    # root feet splaying back from the base of the back
    feet = []
    for sx in (-1, 1):
        a = Manifold.sphere(1.3, config.seg(12)).translate((sx * sw * 0.35, yb1 - 0.4, PH + 2.0))
        b = Manifold.sphere(1.0, config.seg(12)).scale((1.0, 1.0, 0.6)).translate((sx * sw * 0.5, yb1 + 2.0, PH - 0.1))
        feet.append(Manifold.batch_hull([a, b]))
    th = D(U([seat, back, knob] + arms + feet), [panel, vein])
    th = U([th, leaf])
    # local front is -Y; turn so it faces the centre
    face = ang + 180.0
    return th.rotate((0, 0, face - 270.0)).translate((rad * math.cos(math.radians(ang)), rad * math.sin(math.radians(ang)), 0))


def _council_table(rng):
    """Round council table: a stump pedestal with root feet and a 45-degree flared top (radius 9.0 mm,
    top at PH + 12) cut with growth-ring grooves and a sunk leaf inlay."""
    sg = config.seg(64)
    zt = PH + 12.0
    rt, rp = 9.0, 3.4
    ped = _bark_trunk(0, 0, PH - 0.2, zt - (rt - rp) - 0.5, lambda z: rp + 1.2 * math.exp(-(z - PH) / 1.8), rng,
                      n_ridge=8, z_ridge=(PH + 1.0, zt - 6.0))
    feet = _roots(0, 0, rp, (20.0, 140.0, 260.0), rng, z_top=PH + 3.0, reach=3.0)
    top = U([cyl(0, 0, zt - (rt - rp) - 0.6, rp, (rt - rp) + 0.01, sg, r2=rt), cyl(0, 0, zt - 0.6, rt, 0.6, sg)])
    gw, gd = fdm_pick(0.6, 1.0), fdm_min(0.35, 0.6)
    grooves = [cyl(0, 0, zt - gd, r + gw / 2, 1, sg) - cyl(0, 0, zt - 1, r - gw / 2, 3, sg) for r in (2.6, 4.9, 7.4)]
    inlay = Manifold.sphere(1.0, config.seg(20)).scale((1.9, 0.9, 1.0)).translate((0, 0, zt))
    crack = box(-0.3, 0.3, 2.0, 8.0, zt - gd, zt + 1).rotate((0, 0, 35.0))
    return D(U([ped, feet, top]), grooves + [inlay, crack])


def _ring_floor(rng):
    """Hall floor: a disc 0.6 mm proud of the plate carved as the top of a felled stump, with growth-ring
    grooves and three radial checks."""
    sg = config.seg(96)
    zf = PH + 0.6
    floor = cyl(0, 0, PH - 0.2, R_IN + 0.2, zf - PH + 0.2, sg)
    gw, gd = fdm_pick(0.6, 1.0), fdm_min(0.3, 0.45)
    cuts = []
    for r in np.arange(4.0, R_IN - 1.5, 3.1):
        cuts.append(cyl(0, 0, zf - gd, r + gw / 2 + rng.uniform(-0.1, 0.1), 1, sg) - cyl(0, 0, zf - 1, r - gw / 2, 3, sg))
    for a in (25.0, 150.0, 260.0):
        cuts.append(box(-gw / 2, gw / 2, 10.0, R_IN - 2.0, zf - gd, zf + 1).rotate((0, 0, a)))
    return D(floor, cuts), zf


def forest_council_hall(seed=319):
    """Root Council Hall (3x3). Pieces: base, canopy."""
    rng = np.random.default_rng(seed)
    hx = 1.5 * G - 0.2
    z_w = PH + 36.0                      # wall top
    sg = config.seg(128)
    wall = cyl(0, 0, PH - 0.2, R_W, z_w - PH + 0.2, sg) - cyl(0, 0, PH - 1, R_IN, 60, sg)
    # wood grain on the outer face: vertical ridges 0.35 proud
    rr = fdm_pick(0.45, 0.55)
    grain = []
    for k in range(64):
        a = 2 * math.pi * (k + rng.uniform(-0.3, 0.3)) / 64
        za, zb = PH + rng.uniform(0.5, 4.0), z_w - rng.uniform(1.0, 6.0)
        pts = [((R_W + 0.35 - rr) * math.cos(a + 0.03 * math.sin(z * 0.3 + k)),
                (R_W + 0.35 - rr) * math.sin(a + 0.03 * math.sin(z * 0.3 + k)), z) for z in np.linspace(za, zb, 8)]
        grain.append(_chain(pts, rr, config.seg(8)))
    # eight root pillars between the bays; the front bay is centred on -90 degrees
    pillar_angs = [-90.0 + 22.5 + 45.0 * k for k in range(8)]
    pillars = [_root_pillar(a, z_w, rng) for a in pillar_angs]
    # FDM: no rib over the front bay; the door cut pares its crown to a 0.15 mm cap over the lancet head (#508)
    arches = [_root_arch(a, a + 45.0, PH + 17.0, z_w - 5.5) for a in pillar_angs
              if not (config.FDM and abs(a % 360.0 - 247.5) < 1.0)]
    # wall-top band: a root ring capping the wall
    band = cyl(0, 0, z_w - 3.0, R_W + 0.6, 2.3, sg) - cyl(0, 0, z_w - 3, R_IN, 5, sg)
    # openings: lancet door at the front (16 wide, 32 tall) and four lancet windows
    cuts = [_radial_cut(16.0, 32.0, PH + 0.4, -90.0, R_W, R_IN - 1.0, R_W + 4.0)]
    for a in (0.0, 180.0, 45.0, 135.0):
        cuts.append(_radial_cut(7.0, 13.0, PH + 15.0, a, R_W, R_IN - 1.0, R_W + 4.0))
    # window sills: short root ledges under each window (45-degree undersides)
    sills = []
    for a in (0.0, 180.0, 45.0, 135.0):
        c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
        sills.append(Manifold.batch_hull([Manifold.sphere(1.0, config.seg(12)).scale((1.2, 1.2, 1.2)).translate(((R_W + 0.9) * c + 3.0 * s, (R_W + 0.9) * s - 3.0 * c, PH + 14.4)),
                                          Manifold.sphere(1.0, config.seg(12)).scale((1.2, 1.2, 1.2)).translate(((R_W + 0.9) * c - 3.0 * s, (R_W + 0.9) * s + 3.0 * c, PH + 14.4))]))
    shell_ = D(U([wall, band] + grain + arches + sills), cuts)
    floor, zf = _ring_floor(rng)
    # door threshold root across the doorway
    sill = rod((-7.0, -R_W + 0.3, PH + 0.3), (7.0, -R_W + 0.3, PH + 0.3), 1.0, config.seg(12))
    table = _council_table(rng)
    thrones = [_throne(90.0, 17.5, rng, 1.15)] + [_throne(a, 16.5, rng) for a in (145.0, 35.0, -150.0, -30.0)]
    thrones = [t.translate((0, 0, zf - PH)) for t in thrones]
    # path stones to the door and a few toadstools by the roots
    path = [_rock(x, y, PH - 0.3, rx, ry, 1.0, rng, yaw=yaw) for x, y, rx, ry, yaw in
            ((0.5, -34.5, 2.6, 1.8, 10.0), (-1.2, -37.0, 2.2, 1.4, -15.0))]
    shrooms = [_toadstool(-33.5, -24.0, PH - 0.2, 2.2, 1.6), _toadstool(-31.5, -27.0, PH - 0.2, 1.5, 1.1),
               _toadstool(33.0, 26.0, PH - 0.2, 2.4, 1.6), _toadstool(26.0, -33.0, PH - 0.2, 1.8, 1.3)]
    keep = [(0, 0, 37.5), (-33, -25, 3.0), (33, 26, 2.5), (26, -33, 2.0)]
    plate = _moss_plate(hx, hx, rng, keep, n_tufts=20, n_leaves=14)
    base = U([plate, shell_, floor, sill, table] + pillars + thrones + path + shrooms) ^ box(-hx, hx, -hx, hx, -1, 200)

    # ---- canopy: 45-degree cone of leaf shingles, ring lip inside the wall, bud finial
    P = math.radians(45.0)
    tp = math.tan(P)
    tv = T / math.cos(P)
    r_e = R_W + 3.5

    def z_u(r):
        return z_w + (R_W - r) * tp
    sf = fdm_pick(0.9, 1.4)              # blunt eave: short horizontal soffit instead of a knife edge
    z_e = z_u(r_e) + sf                  # eave soffit (lowest point of the canopy)
    prof = [(0.0, z_u(0.0)), (r_e - sf / tp, z_e), (r_e, z_e), (r_e, z_u(r_e) + tv), (0.0, z_u(0.0) + tv)]
    cone = Manifold.revolve(CrossSection([prof]), config.seg(128))
    if cone.volume() <= 0:
        cone = Manifold.revolve(CrossSection([prof[::-1]]), config.seg(128))
    r_lo, r_hi = R_IN - CLEAR - 1.6, R_IN - CLEAR
    lip = cyl(0, 0, z_e, r_hi, z_u(r_lo) - z_e + 1.5, sg) - cyl(0, 0, z_e - 1, r_lo, 80, sg)
    lip = lip - Manifold.revolve(CrossSection([[(0.0, z_u(0.0) + tv), (r_e + 5, z_u(r_e + 5) + tv), (r_e + 5, 200), (0, 200)]]),
                                 config.seg(128))
    # leaf shingles in rows from the eave to the crown
    L, Wd, t = 6.2, 3.8, fdm_pick(0.9, 1.3)
    leaves = []
    s_len = r_e / math.cos(P)
    k = 0
    s = 2.2
    while s < s_len - 4.0:
        r = r_e - (s + L * 0.8) * math.cos(P)
        if r < 5.0:
            break
        n = max(5, int(2 * math.pi * r / (Wd * 0.82)))
        off = 0.5 * (k % 2)
        for j in range(n):
            phi = 2 * math.pi * (j + off + rng.uniform(-0.08, 0.08)) / n
            u = np.array([math.cos(phi), math.sin(phi), 0.0])
            dvec = u * math.cos(P) + np.array([0, 0, -math.sin(P)])
            nvec = u * math.sin(P) + np.array([0, 0, math.cos(P)])
            p = np.array([r * math.cos(phi), r * math.sin(phi), z_u(r) + tv]) - 0.25 * nvec
            Lk = L * float(rng.uniform(0.92, 1.08))
            leaves.append(_leaf_shingle(p, dvec, nvec, Lk, Wd * float(rng.uniform(0.92, 1.08)), t))
        s += 3.3
        k += 1
    z_top = z_u(0.0) + tv
    bud = Manifold.sphere(1.0, config.seg(24)).scale((4.6, 4.6, 4.4)).translate((0, 0, z_top - 1.2))
    sprout = _chain([(0, 0, z_top + 1.5), (0.6, 0.3, z_top + 4.5), (1.8, 0.6, z_top + 6.5), (3.2, 0.4, z_top + 7.2)],
                    [1.1, 0.9, 0.75, 0.65], config.seg(12))
    sprout_leaves = [_leaf((1.0, 0.4, z_top + 4.0), 150.0, 30.0, 2.6), _leaf((2.4, 0.5, z_top + 6.8), 10.0, 30.0, 2.4)]
    canopy = U([cone, lip, bud, sprout] + leaves + sprout_leaves) ^ box(-hx, hx, -hx, hx, z_e - 0.01, 300)
    return {"base": base, "canopy": canopy}


forest_council_hall.open_view = (("canopy",),)
forest_council_hall.open_el = 60.0


# ------------------------------------------------------------------ Archery Range Lodge (#321)
def _bow(x, y_wall, z0, length, rng, sgn=-1):
    """Unstrung-side view of a bow hung upright flat against a rack face at y_wall (the bow lies at
    y_wall + sgn * r): the limb bows out towards +X in the wall plane, its tips recurve back, a thicker
    leather-wrapped grip at mid-length, and the string runs straight between the tips."""
    rb = config.r_haft(fdm_pick(0.55, 0.7))
    rs = config.r_haft(fdm_pick(0.35, 0.6))
    y = y_wall + sgn * (rb - 0.25)          # sunk 0.25 mm into the rack rails
    pts = []
    for t in np.linspace(0.0, 1.0, 13):
        bulge = 2.8 * math.sin(math.pi * t) - 0.6 * (abs(2 * t - 1) ** 6)
        pts.append((x + bulge, y, z0 + length * t))
    limb = _chain(pts, rb, config.seg(12))
    grip = rod((x + 2.8, y, z0 + length / 2 - 1.6), (x + 2.8, y, z0 + length / 2 + 1.6), rb * 1.5, config.seg(12))
    string = rod((x - 0.6 + rs, y, z0 + 0.2), (x - 0.6 + rs, y, z0 + length - 0.2), rs, config.seg(12))
    return U([limb, grip, string])


def _arrow(a, b, rng):
    """Arrow shaft from a (point, buried) to b (nock) with three fletching vanes near the nock."""
    r = config.r_haft(fdm_pick(0.4, 0.6))
    a, b = np.asarray(a, float), np.asarray(b, float)
    shaft = rod(tuple(a), tuple(b), r, config.seg(12))
    d = (b - a) / np.linalg.norm(b - a)
    vt = fdm_pick(0.6, 1.2)
    vanes = []
    side = np.cross(d, (0, 0, 1.0))
    if np.linalg.norm(side) < 1e-6:
        side = np.array([1.0, 0, 0])
    side /= np.linalg.norm(side)
    up = np.cross(side, d)
    for k in range(3):
        ang = 2 * math.pi * k / 3
        v = math.cos(ang) * side + math.sin(ang) * up
        p0, p1 = b - d * 3.2, b - d * 0.6
        vanes.append(Manifold.batch_hull([Manifold.sphere(vt / 2, config.seg(12)).translate(tuple(p0 + v * r)),
                                          Manifold.sphere(vt / 2, config.seg(12)).translate(tuple(p1 + v * r)),
                                          Manifold.sphere(vt / 2, config.seg(12)).translate(tuple(p1 + v * (r + 1.0)))]))
    return U([shaft] + vanes)


def _coil_target(x, y, face_deg, rng):
    """Round coiled-straw target (radius 6.5) on a tripod, leaning back 12 degrees, its face turned to
    face_deg (direction it looks, degrees from +X). Coil rings and a bullseye; three arrows."""
    R, dep = 6.5, 3.6
    zc = PH + 3.4 + R
    sg = config.seg(48)
    boss = cyl_y(0, 0, R, 0.0, dep, sg)
    gw, gd = fdm_pick(0.5, 0.9), fdm_min(0.4, 0.6)
    rings = [cyl_y(0, 0, r + gw / 2, -1, gd, sg) - cyl_y(0, 0, r - gw / 2, -2, 2, sg) for r in fdm_pick((1.7, 3.3, 4.9), (2.2, 4.4))]
    boss = D(boss, rings)
    if not config.FDM:     # straw ends on the rim
        boss = D(boss, [box(-0.2, 0.2, 0.4, dep - 0.4, R - 0.35, R + 1).rotate((0, 360.0 * k / 40, 0)) for k in range(40)])
    eye = Manifold.sphere(1.0, config.seg(16)).scale((1.2, 0.5, 1.2))
    arrows = [_arrow((ax, 1.5, az), (ax + dx, -6.5, az + dz), rng) for ax, az, dx, dz in
              ((0.6, 0.4, 0.8, 1.2), (-2.8, 2.2, -0.9, 1.6), (3.1, -2.6, 1.4, -0.2))]
    tgt = U([boss, eye] + arrows).rotate((-12.0, 0, 0)).translate((0, 0, zc))
    # tripod: two front legs from the boss rim to the ground, one back leg
    rl = config.r_haft(0.7)
    legs = [rod((sx * 4.6, 1.6, zc - 3.6), (sx * 6.0, -1.0, PH - 0.2), rl, config.seg(10)) for sx in (-1, 1)]
    legs.append(rod((0, 3.6, zc + 3.0), (0, 9.5, PH - 0.2), rl, config.seg(10)))
    legs.append(rod((-5.3, 0.6, PH + 2.2), (5.3, 0.6, PH + 2.2), rl, config.seg(10)))
    t = U([tgt] + legs)
    return t.rotate((0, 0, face_deg + 90.0)).translate((x, y, 0))


def _bale_target(x, y, face_deg, rng):
    """Straw bale (12 x 5 x 9) on the ground with banding cords, straw grooves and a raised target disc
    with rings on its face; two arrows."""
    bw, bd, bh = 12.0, 5.0, 9.0
    bale = box(-bw / 2, bw / 2, 0.0, bd, PH - 0.2, PH + bh)
    gw = fdm_pick(0.35, 0.6)
    cuts = [box(-bw, bw, -1, bd + 1, z - gw / 2, z + gw / 2) for z in np.arange(PH + 1.2, PH + bh - 0.5, fdm_pick(1.4, 2.2))]
    bale = D(bale, [c ^ U([box(-bw, bw, -1, 0.35, -1, 40), box(-bw, bw, bd - 0.35, bd + 1, -1, 40),
                           box(-bw, -bw / 2 + 0.35, -1, bd + 1, -1, 40), box(bw / 2 - 0.35, bw, -1, bd + 1, -1, 40)]) for c in cuts])
    cords = [box(sx - 0.6, sx + 0.6, -0.3, bd + 0.3, PH - 0.2, PH + bh + 0.3) for sx in (-3.6, 3.6)]
    zc = PH + bh / 2 + 0.3
    sg = config.seg(40)
    disc = cyl_y(0, zc, 4.0, -0.6, 0.2, sg)
    gr = fdm_pick(0.45, 0.8)
    disc = D(disc, [cyl_y(0, zc, r + gr / 2, -2, -0.2, sg) - cyl_y(0, zc, r - gr / 2, -3, 1, sg) for r in fdm_pick((1.4, 2.8), (2.4,))])
    arrows = [_arrow((0.8, 1.6, zc + 0.6), (1.6, -6.0, zc + 1.6), rng), _arrow((-2.4, 1.6, zc - 1.2), (-3.6, -6.2, zc - 0.2), rng)]
    b = U([bale, disc] + cords + arrows)
    return b.rotate((0, 0, face_deg + 90.0)).translate((x, y, 0))


def _fletcher_bench(x0, x1, y0, y1, z, rng, h=7.0):
    """Fletcher's workbench: a plank top on four legs, a bundle of shafts lying on it, a glue pot, a
    fletching block with three finished arrows leaning on it."""
    t = fdm_pick(0.9, 1.2)
    lg = fdm_pick(1.0, 1.3)
    top = box(x0, x1, y0, y1, z + h - t, z + h)
    legs = [box(xx, xx + lg, yy, yy + lg, z - 0.1, z + h - t + 0.01) for xx in (x0 + 0.4, x1 - 0.4 - lg) for yy in (y0 + 0.4, y1 - 0.4 - lg)]
    sr = fdm_pick(0.4, 0.55)
    zt = z + h
    shafts = [cyl_x(y0 + 1.1 + k * 2 * sr * 0.95, zt + sr - 0.05, sr, x0 + 0.8, x0 + 6.8, config.seg(10)) for k in range(4)]
    shafts.append(cyl_x(y0 + 1.1 + 1.5 * 2 * sr * 0.95, zt + 2.6 * sr, sr, x0 + 0.8, x0 + 6.8, config.seg(10)))
    band = cyl_x(y0 + 1.1 + 1.5 * 2 * sr * 0.95, zt + 1.5 * sr, 2.6 * sr, x0 + 3.4, x0 + 4.2, config.seg(16)) ^ box(x0, x1, y0, y1, zt - 0.01, zt + 5)
    pot = cyl(x1 - 1.6, y1 - 1.4, zt - 0.01, 1.0, 1.4, config.seg(16)) - cyl(x1 - 1.6, y1 - 1.4, zt + 0.9, 0.6, 1, config.seg(16))
    blk = box(x1 - 3.4, x1 - 1.4, y0 + 0.6, y0 + 2.0, zt - 0.01, zt + 1.6)
    return U([top, pot, blk, band] + legs + shafts)


def _hung_quiver(x, y_wall, z_top, rng, L=7.0):
    """Leather quiver hung from a peg on a wall face y = y_wall (toward -y): a tube let 0.3 mm into
    the wall, a strap band, and three arrows standing out of its mouth."""
    r = 1.2
    y = y_wall - r + 0.3
    peg = box(x - 0.5, x + 0.5, y_wall - 2.0, y_wall + 0.1, z_top + 0.4, z_top + 1.4)
    tube = cyl(x, y, z_top - L, r, L, config.seg(20)) - cyl(x, y, z_top - 1.2, r - fdm_pick(0.5, 0.7), 2, config.seg(20))
    band = cyl(x, y, z_top - 2.2, r + 0.25, fdm_pick(0.6, 0.9), config.seg(20)) ^ box(x - 3, x + 3, y_wall - 3, y_wall, -50, 200)
    arrows = [_arrow((x + dx * 0.5, y + dy * 0.5, z_top - 1.6), (x + dx, y + dy, z_top + 3.2), rng)          # let into the solid below the mouth
              for dx, dy in ((0.0, -0.3), (-0.4, 0.2), (0.4, 0.2))]
    return U([peg, tube, band] + arrows)


def _tally_post(x, y, rng, h=13.0):
    """Range tally post: a round post with a board on top facing -y, scored with tally notches."""
    pr = fdm_pick(0.8, 1.0)
    post = cyl(x, y, PH - 0.2, pr, h, config.seg(16))
    zb = PH + h - 4.5
    bt = fdm_pick(0.9, 1.2)
    board = box(x - 2.6, x + 2.6, y - pr - bt + 0.3, y - pr + 0.3, zb, zb + 3.6)
    nw = fdm_pick(0.3, 0.45)
    board = D(board, [box(xx - nw / 2, xx + nw / 2, y - pr - bt - 0.1, y - pr - bt + 0.35, zb + 0.6, zb + 3.0)
                      for xx in np.arange(x - 1.8, x + 0.2, 0.8)] +
              [box(x - 2.0, x + 0.6, y - pr - bt - 0.1, y - pr - bt + 0.35, zb + 1.6, zb + 1.6 + nw)])   # five-bar gate
    return U([post, board])


def _arrow_basket(x, y, rng, r=2.0, h=3.6):
    """Wicker arrow basket on the ground (woven rings, open top) with spent arrows standing in it."""
    body = cyl(x, y, PH - 0.2, r * 0.85, h, config.seg(24), r2=r) - cyl(x, y, PH + 0.6, r * 0.85 - fdm_pick(0.6, 0.9), h + 1, config.seg(24), r2=r - fdm_pick(0.6, 0.9))
    gw = fdm_pick(0.25, 0.4)
    if not config.FDM:
        body = D(body, [cyl(x, y, zz, r + 1, gw, config.seg(24)) - cyl(x, y, zz - 1, r * 0.85 + (zz - PH) / h * r * 0.15 - 0.15, 3, config.seg(24))
                        for zz in np.arange(PH + 0.6, PH + h - 0.4, 0.9)])
    arrows = [_arrow((x + dx * 0.4, y + dy * 0.4, PH + 0.2), (x + dx, y + dy, PH + h + 4.5), rng)          # points let into the floor
              for dx, dy in ((0.5, 0.0), (-0.4, 0.4), (-0.2, -0.6), (0.3, 0.6))]
    return U([body] + arrows)


def forest_archery_lodge(seed=321):
    """Archery Range Lodge (3x1). Pieces: base, roof."""
    rng = np.random.default_rng(seed)
    hx, hy = 1.5 * G - 0.2, 0.5 * G - 0.2
    w, d = 44.0, 20.0
    cx = -37.9 + 0.9 + w / 2            # lodge centre x (left end)
    hw = PH + 34.0                       # eave height
    zf = PH + 0.6                        # plank floor
    sh = shell(w, d, hw, floor=zf)
    # front arcade: three lancet openings between living posts
    inner = w - 2 * T
    post = 3.4
    bay = (inner - 2 * post) / 3
    cuts = []
    for k in range(3):
        u = -inner / 2 + bay / 2 + k * (bay + post)
        cuts.append(_lancet_prism(bay, 31.0, zf, -d / 2 - 1, -d / 2 + T + 0.5).translate((u, 0, 0)))
    # shooting window in the right end wall, facing the range
    win = _lancet_prism(9.0, 14.0, zf + 13.0, -T - 0.5, 1).rotate((0, 0, 90)).translate((w / 2, 0, 0))
    cuts.append(win)
    sh = D(sh, cuts + [floorboards(w, d, zf, pitch=3.0)])
    # living-trunk posts: corners and the two arcade posts
    posts = []
    for (px, py, r) in ((-w / 2 + 0.6, -d / 2 + 0.6, 2.6), (w / 2 - 0.6, -d / 2 + 0.6, 2.6), (-w / 2 + 0.6, d / 2 - 0.6, 2.4),
                        (w / 2 - 0.6, d / 2 - 0.6, 2.4)):
        posts.append(_bark_trunk(px, py, PH - 0.2, hw, lambda z, r=r: r + 0.9 * math.exp(-(z - PH) / 2.5), rng, n_ridge=7))
    for k in range(2):
        u = -inner / 2 + (k + 1) * bay + k * post + post / 2
        posts.append(_bark_trunk(u, -d / 2 + 1.2, PH - 0.2, hw, lambda z: 1.9 + 0.8 * math.exp(-(z - PH) / 2.5), rng,
                                 n_ridge=6))
    # front beam: a branch along the arcade head
    beam = cyl_x(-d / 2 - 0.2, hw - 1.6, 1.7, -w / 2, w / 2, config.seg(16))
    # vertical log cladding on the back and left walls (half-round logs 0.9 proud), and right wall below the window
    logs = []
    for x in np.arange(-w / 2 + 3.2, w / 2 - 2.6, 2.6):
        logs.append(cyl(x, d / 2 - 0.4, PH - 0.2, 1.3, hw - PH - 0.6 - rng.uniform(0, 1.2), config.seg(12)))
    for y in np.arange(-d / 2 + 3.2, d / 2 - 2.6, 2.6):
        logs.append(cyl(-w / 2 + 0.4, y, PH - 0.2, 1.3, hw - PH - 0.6 - rng.uniform(0, 1.2), config.seg(12)))
        h_r = zf + 12.6 - PH if abs(y) < 5.5 else hw - PH - 0.6 - rng.uniform(0, 1.2)
        logs.append(cyl(w / 2 - 0.4, y, PH - 0.2, 1.3, h_r, config.seg(12)))
    # bow racks: two rails on the back wall inside face carrying three bows; one rail on the left wall with two
    yi = d / 2 - T
    rr = config.r_haft(0.6)
    racks = [box(-17.0, 3.0, yi - 1.2, yi + 0.1, z, z + 1.2) for z in (zf + 6.0, zf + 22.0)]
    racks += [box(x - 0.6, x + 0.6, yi - 1.2, yi + 0.1, zf - 0.1, zf + 23.2) for x in (-17.0, 3.0)]
    bows = [_bow(x, yi - 1.2, zf + 4.0, 21.0, rng) for x in (-13.0, -7.0, -1.0)]
    xi = -w / 2 + T
    racks += [box(xi - 0.1, xi + 1.2, -5.0, 5.0, z, z + 1.2) for z in (zf + 7.0, zf + 22.0)]
    side_bows = [_bow(0, 0, zf + 5.0, 20.0, rng, sgn=1).rotate((0, 0, -90.0)).translate((xi + 1.2, yy, 0)) for yy in (-2.2, 2.6)]
    # quiver barrel of arrows near the right wall, log bench under the bows
    qx, qy = 12.0, 3.0
    barrel = U([cyl(qx, qy, zf - 0.1, 2.9, 7.0, config.seg(24)) - cyl(qx, qy, zf + 5.5, 2.2, 3, config.seg(24))] +
               [cyl(qx, qy, z, 3.1, 0.8, config.seg(24)) for z in (zf + 1.0, zf + 5.2)])
    quiver = [_arrow((qx + dx, qy + dy, zf + 5.0), (qx + dx * 2.2, qy + dy * 2.2, zf + 15.5), rng) for dx, dy in
              ((0.8, 0.0), (-0.6, 0.7), (-0.3, -0.8), (0.2, 0.3))]
    bench = U([cyl_x(4.0, zf + 5.2, 1.9, -12.0, 2.0, config.seg(16)) ^ box(-13, 3, -10, 10, zf + 4.6, 50),
               cyl(-10.0, 4.0, zf - 0.1, 1.5, 4.8, config.seg(12)), cyl(0.0, 4.0, zf - 0.1, 1.5, 4.8, config.seg(12))])
    # fletcher's workbench by the shooting window, two quivers hung on pegs right of the bow rack
    fletch = _fletcher_bench(8.0, 17.0, -6.4, -1.8, zf, rng)
    hung = [_hung_quiver(x, yi, zf + 9.5, rng) for x in (6.6, 9.6)]
    lodge = U([sh, beam] + posts + logs + racks + bows + side_bows + [barrel, bench, fletch] + quiver + hung).translate((cx, 0, 0))
    # range: path stones, coiled target, straw bale, toadstools
    rx0 = cx + w / 2
    tg1 = _coil_target(28.5, -1.0, 180.0, rng)
    tg2 = _bale_target(20.0, 6.5, 180.0, rng)
    stones = [_rock(x, y, PH - 0.3, 1.8, 1.4, 0.9, rng, yaw=yaw) for x, y, yaw in ((rx0 + 3.0, -6.0, 15.0), (rx0 + 7.0, -8.5, -25.0))]
    shrooms = [_toadstool(35.5, 9.5, PH - 0.2, 1.9, 1.3), _toadstool(34.0, 10.6, PH - 0.2, 1.3, 0.9)]
    # range furniture: a log shooting line, a tally post, an arrow basket by the coiled target
    ll = cyl_y(12.0, PH + 0.5, fdm_pick(0.9, 1.1), -7.0, 9.0, config.seg(16))
    shrooms += [ll, _tally_post(22.0, -10.3, rng), _arrow_basket(34.0, -8.0, rng)]
    plate = _moss_plate(hx, hy, rng, [(28.5, 1.0, 9.0), (20.0, 8.0, 7.5), (35.0, 10.0, 2.5), (22.0, -10.3, 2.6),
                                      (34.0, -8.0, 3.0)] + [(12.0, y, 1.6) for y in np.arange(-7.0, 9.5, 2.0)] +
                        [(x, y, 2.2) for x in np.arange(cx - w / 2 - 2, cx + w / 2 + 2.5, 2.0) for y in np.arange(-d / 2 - 2, d / 2 + 2.5, 2.0)],
                        n_tufts=14, n_leaves=10)
    base = U([plate, lodge, tg1, tg2] + stones + shrooms) ^ box(-hx, hx, -hy, hy, -1, 200)

    # ---- roof: vkit gable roof (lip rails), leaf shingles over both slopes, branch ridge
    roof, info = gable_roof(w, d, hw, rng, pitch=45.0, kind="slate", oe=2.4, og=0.9, gable="plank")
    P = math.radians(45.0)
    tv = T / math.cos(P)
    Ye = d / 2 + 2.4
    Xe = w / 2 + 0.9
    sl = Ye / math.cos(P)
    L, Wd, t = 5.6, 3.6, fdm_pick(0.9, 1.3)
    leaves = []
    for s in (-1, 1):
        Dn = np.array([0.0, s * math.cos(P), -math.sin(P)])          # down-slope
        N = np.array([0.0, s * math.sin(P), math.cos(P)])
        k = 0
        a = sl - 1.0                                                    # distance from the eave along the slope
        while a > L * 0.8:                                              # tips end at the eave
            ycl = s * (Ye - a * math.cos(P))
            zcl = hw + (d / 2 - abs(ycl)) * math.tan(P) + tv + 0.55
            off = 0.5 * (k % 2)
            n = int((2 * Xe - 1.0) / (Wd * 0.85))
            for j in range(n + 1):
                x = -Xe + 0.8 + (j + off) * (2 * Xe - 1.6) / n
                if abs(x) > Xe - 0.8:
                    continue
                p = np.array([x + rng.uniform(-0.2, 0.2), ycl, zcl]) - 0.25 * N
                leaves.append(_leaf_shingle(p, Dn, N, L * float(rng.uniform(0.92, 1.08)), Wd, t))
            a -= 3.0
            k += 1
    r_top = info["ridge_top"]
    ridge = cyl_x(0, r_top + 0.2, 2.2, -Xe - 0.4, Xe + 0.4, config.seg(20))
    twigs = [_leaf((x, 0, r_top + 1.6), yaw, 30.0, 2.4) for x, yaw in ((-14.0, 60.0), (-13.0, 250.0), (9.0, 120.0), (10.0, 300.0))]
    roof = U([roof, ridge] + leaves + twigs) ^ box(-Xe - 0.5, Xe + 0.5, -Ye - 0.5, Ye + 0.5, 0, 200)
    roof = roof.translate((cx, 0, 0)) ^ box(-hx, hx, -hy, hy, 0, 200)
    return {"base": base, "roof": roof}


forest_archery_lodge.open_view = (("roof",),)


# ------------------------------------------------------------------ Druid's Grove (#323)
def _tree(x, y, rng, r0, h, limbs, n_leaf=14, rad=4.0, hollow=None):
    """Tree at (x, y): barked trunk of base radius r0 to height h with buttress roots, and limbs: list of
    polylines (relative to the trunk top) each ending in a leaf cluster; leaf clusters also part-way along
    longer limbs. hollow: (angle, z) of a knot hollow cut into the trunk."""
    def rz(z):
        return r0 * (0.72 + 0.28 * math.exp(-(z - PH) / 5.0)) * (1.0 - 0.25 * (z - PH) / h) + 0.9 * math.exp(-(z - PH) / 2.0)
    trunk = _bark_trunk(x, y, PH - 0.2, PH + h, rz, rng, n_ridge=max(8, int(r0 * 2.2)))
    roots = _roots(x, y, rz(PH + 2.0) - 0.4, [k * 360.0 / 6 + rng.uniform(-18, 18) for k in range(6)], rng,
                   z_top=PH + 0.7 * r0 + 2.5, reach=0.9 * r0 + 2.0)
    parts = [trunk, roots]
    top = np.array([x, y, PH + h])
    rt = rz(PH + h)
    for path in limbs:
        pts = [top + np.array([0, 0, -2.0])] + [top + np.asarray(p, float) for p in path]
        n = len(pts)
        rs = [rt * (1.0 - 0.62 * k / (n - 1)) for k in range(n)]
        parts.append(_chain([tuple(p) for p in pts], rs, config.seg(16)))
        parts.append(_leaf_cluster(pts[-1] + np.array([0, 0, 0.8]), rng, n=n_leaf, rad=rad))
        parts.append(_leaf_cluster((pts[-1] + pts[-2]) / 2 + np.array([0, 0, 1.2]), rng, n=n_leaf * 2 // 3, rad=rad * 0.8))
        if n > 3:
            for q in range(1, n - 2):
                parts.append(_leaf_cluster((pts[q] + pts[q + 1]) / 2 + np.array([0, 0, 1.5]), rng, n=n_leaf // 2, rad=rad * 0.7))
    t = U(parts)
    if hollow:
        a, z = hollow
        c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
        rr = rz(z)
        lip = Manifold.sphere(1.0, config.seg(24)).scale((2.6, 2.6, 3.8)).translate((x + (rr - 1.4) * c, y + (rr - 1.4) * s, z))
        hole = Manifold.sphere(1.0, config.seg(24)).scale((2.0, 2.0, 3.0)).translate((x + (rr + 0.6) * c, y + (rr + 0.6) * s, z))
        hole = hole + Manifold.sphere(1.0, config.seg(24)).scale((1.9, 1.9, 2.8)).translate((x + (rr - 1.6) * c, y + (rr - 1.6) * s, z - 0.3))
        t = D(U([t, lip]), [hole])
    return t


def _altar(rng):
    """Altar stone at the centre: a rough rectangular block (16 x 9, top flat at PH + 7.5) with a band of
    cut runes on the front face, an offering bowl of fruit and two candles on top."""
    zt = PH + 7.5
    j = lambda: float(rng.uniform(-0.35, 0.35))
    blk = Manifold.batch_hull([box(-8.0 + j(), 8.0 + j(), -4.4 + j(), 4.4 + j(), PH - 0.4, PH + 0.8),
                               box(-7.6 + j(), 7.6 + j(), -3.9 + j(), 3.9 + j(), zt - 1.6, zt - 0.6),
                               box(-7.0, 7.0, -3.4, 3.4, zt - 0.01, zt)])
    blk = D(blk, [box(-9, 9, -6, 6, zt - 0.25, zt + 1) - box(-6.6, 6.6, -3.0, 3.0, zt - 1, zt + 2)])  # worn top rim
    # foot stones
    feet = [_rock(sx * 7.2, sy * 3.6, PH - 0.4, 1.8, 1.4, 2.0, rng, yaw=float(rng.uniform(0, 90))) for sx, sy in
            ((-1, -1), (1, 1), (1, -0.6), (-1, 0.8))]
    # runes cut on the front (-Y) face: short vertical and slanted strokes
    gw, gd = fdm_pick(0.5, 0.9), fdm_min(0.5, 0.7)
    yf = -4.15
    zr = PH + 4.0
    runes = []
    for k, xk in enumerate(np.linspace(-5.0, 5.0, 6)):
        runes.append(box(xk - gw / 2, xk + gw / 2, yf - 3, yf + gd, zr - 1.4, zr + 1.4))
        sl = 1 if k % 2 else -1
        runes.append(box(-gw / 2, gw / 2, yf - 3, yf + gd, -0.8, 0.8).rotate((0, sl * 40.0, 0))
                     .translate((xk + 0.6 * sl, 0, zr + 0.5 - 0.6 * (k % 3))))
    blk = D(blk, runes)
    bowl = _offering_bowl(1.5, 0.3, rng).translate((0, 0, zt - PH))
    candles = []
    for cx_, cy_ in ((-4.6, 1.2), (-5.4, -1.6)):
        candles.append(cyl(cx_, cy_, zt - 0.2, 0.9, 3.4, config.seg(16)))
        candles.append(Manifold.sphere(1.0, config.seg(12)).scale((0.6, 0.6, 1.0)).translate((cx_, cy_, zt + 4.0)))
        candles.append(cyl(cx_, cy_, zt - 0.2, 1.3, 0.8, config.seg(16)))
    return U([blk, bowl] + feet + candles)


def forest_druid_circle(seed=323):
    """Druid's Grove (3x3). Pieces: base (one print; solid scenery)."""
    rng = np.random.default_rng(seed)
    hx = 1.5 * G - 0.2
    # ancient tree at the back of the ring, its limbs spreading over the circle and out to the corners
    tx, ty = 0.0, 27.0
    ancient = _tree(tx, ty, rng, 7.0, 30.0,
                    [[(-6, -2, 6), (-13, -4, 13), (-20, -8, 18), (-25, -12, 20)],
                     [(6, -2, 6), (13, -3, 12), (21, -7, 17), (26, -10, 19)],
                     [(-1, -5, 7), (-2, -11, 14), (-1, -17, 19), (1, -21, 22)],
                     [(1, 3, 6), (3, 6, 13), (5, 7, 18)]],
                    n_leaf=18, rad=5.0, hollow=(-90.0, PH + 11.0))
    young = [_tree(sx * 23.0, 17.0, rng, 2.6, 22.0, [[(sx * 2, -1, 5), (sx * 5, -2, 9)], [(-sx * 2, 1, 6), (-sx * 3, 3, 10)]],
                   n_leaf=12, rad=3.4) for sx in (-1, 1)]
    # standing stones completing the ring, an open entrance at the front
    ring_r = 27.5
    stones_at = [(-62.0, 12.0, 4.6), (-118.0, 12.5, 4.6), (-22.0, 17.0, 5.6), (-158.0, 16.0, 5.6), (14.0, 18.5, 5.8),
                 (166.0, 19.0, 5.8)]
    stones = []
    for a, h, wd in stones_at:
        x, y = ring_r * math.cos(math.radians(a)), ring_r * math.sin(math.radians(a))
        stones.append(_standing_stone(x, y, h, wd, 3.6, rng, math.degrees(math.atan2(-y, -x))))
    altar = _altar(rng)
    # fairy ring of toadstools round the altar
    shrooms = []
    for k in range(11):
        a = 2 * math.pi * (k + rng.uniform(-0.2, 0.2)) / 11
        if abs(math.degrees(a) - 270.0) < 18:
            continue
        r = 13.5 + rng.uniform(-0.6, 0.6)
        shrooms.append(_toadstool(r * math.cos(a), r * math.sin(a), PH - 0.2, float(rng.uniform(1.4, 2.4)), float(rng.uniform(1.0, 1.6))))
    shrooms += [_toadstool(-33.0, -33.0, PH - 0.2, 2.6, 1.8), _toadstool(-30.5, -34.5, PH - 0.2, 1.6, 1.1),
                _toadstool(33.5, -31.0, PH - 0.2, 2.2, 1.5)]
    # stepping stones in through the entrance
    path = [_rock(x, y, PH - 0.3, rx, ry, 1.0, rng, yaw=yaw) for x, y, rx, ry, yaw in
            ((0.6, -34.5, 2.8, 2.0, 12.0), (-0.8, -29.5, 2.6, 1.9, -18.0), (0.5, -24.5, 3.0, 1.8, 6.0), (-0.3, -19.5, 2.8, 1.9, -8.0))]
    # moss cushions on the plate inside the ring
    keep = [(0, 0, 10.0), (tx, ty, 13.0), (-23, 17, 7.0), (23, 17, 7.0), (0, -27, 5.0)]
    keep += [(ring_r * math.cos(math.radians(a)), ring_r * math.sin(math.radians(a)), wd * 0.6 + 1.0) for a, _, wd in stones_at]
    keep += [(13.5 * math.cos(2 * math.pi * k / 11), 13.5 * math.sin(2 * math.pi * k / 11), 2.4) for k in range(11)]
    keep += [(-32, -34, 3.5), (33.5, -31, 2.5)]
    plate = _moss_plate(hx, hx, rng, keep, n_tufts=48, n_leaves=34)
    base = U([plate, ancient, altar] + young + stones + shrooms + path) ^ box(-hx, hx, -hx, hx, -1, 200)
    return {"base": base}


FOREST_GROVE = {
    "forest_council_hall": ("Root Council Hall", (3, 3), forest_council_hall),
    "forest_archery_lodge": ("Archery Range Lodge", (3, 1), forest_archery_lodge),
    "forest_druid_circle": ("Druid's Grove", (3, 3), forest_druid_circle),
}
