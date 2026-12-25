"""Coastal Fishing Village (#251): Breakwater Light (#270) and Smugglers' Cave (#271).
Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
Water base from swamp.py; barrels from buildings.py; crates from swamp_water.py; hanging lanterns from
swamp_tavern.py; rope coils from swamp_walks.py; the rowing boat from coast_yard.py; lip and groove from
desert_kit.py. Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.coast_harbor import _bollard
from village.coast_yard import rowing_boat
from village.desert_kit import lip, lip_gap
from village.swamp import WATER, water_plate
from village.swamp_tavern import _lantern
from village.swamp_walks import _coil
from village.swamp_water import _crate
from village.vkit import G, D, U, box, cyl, cyl_y, prism, rod


def _largest(m):
    """The largest connected body of m (drops rubble slivers cut loose by the split or the mouth)."""
    parts = m.decompose()
    return max(parts, key=lambda p: p.volume()) if parts else m


def _hull(*parts):
    return Manifold.batch_hull(list(parts))


def _barrel(x, y, z, r=3.4, h=9.0):
    from village.buildings import barrel        # late import: buildings.py imports this module
    return barrel(x, y, z, r=r, h=h)


_SPH = {}


def _sphere():
    k = config.seg(14)
    if k not in _SPH:
        _SPH[k] = Manifold.sphere(1.0, k)
    return _SPH[k]


def _stone(cx, cy, cz, rx, ry, rz, rng, yaw=None):
    """Rounded rubble stone: hull of five jittered flattened spheres in a box of half-size rx, ry, rz."""
    s = _sphere()
    pts = []
    for _ in range(5):
        a, b, c = rx * rng.uniform(0.45, 0.65), ry * rng.uniform(0.45, 0.65), rz * rng.uniform(0.5, 0.7)
        pts.append(s.scale((a, b, c)).translate((rng.uniform(-1, 1) * (rx - a), rng.uniform(-1, 1) * (ry - b),
                                                 rng.uniform(-1, 1) * (rz - c))))
    m = Manifold.batch_hull(pts)
    return m.rotate((0, 0, rng.uniform(0, 180) if yaw is None else yaw)).translate((cx, cy, cz))


def _slab(cx, cy, cz, rx, ry, rz, rng, yaw=0.0):
    """Angular rock slab: hull of six jittered, randomly tilted small boxes in a box of half-size
    rx, ry, rz, so faces break at irregular angles like weathered bedrock."""
    pts = []
    for _ in range(6):
        a, b, c = rx * rng.uniform(0.25, 0.45), ry * rng.uniform(0.25, 0.45), rz * rng.uniform(0.3, 0.5)
        q = box(-a, a, -b, b, -c, c).rotate((rng.uniform(-20, 20), rng.uniform(-20, 20), rng.uniform(0, 90)))
        pts.append(q.translate((rng.uniform(-1, 1) * (rx - a), rng.uniform(-1, 1) * (ry - b), rng.uniform(-1, 1) * (rz - c))))
    return Manifold.batch_hull(pts).rotate((0, 0, yaw)).translate((cx, cy, cz))


def _wash(pts, rw, rh):
    """Swash line on the water: low rounded ridge through the plan points pts (x, y)."""
    nub = _sphere().scale((rw / 2, rw / 2, rh))
    return U([_hull(nub.translate((a[0], a[1], WATER - 0.05)), nub.translate((b[0], b[1], WATER - 0.05)))
              for a, b in zip(pts[:-1], pts[1:])])


# ================================================================== Breakwater Light (#270)
BW_Z = 12.5         # crest path top
BW_YT = 5.6         # half-width of the crest path
BW_YB = 11.6        # half-width of the mound at the water


def _bw_profile():
    """Mound cross-section in (y, z): toe at the water, about 60-degree flanks, flat crest."""
    return [(-BW_YB, 0.0), (BW_YB, 0.0), (BW_YT + 0.6, BW_Z - 0.8), (BW_YT, BW_Z), (-BW_YT, BW_Z), (-BW_YT - 0.6, BW_Z - 0.8)]


def _bw_core(x0, x1):
    return prism(_bw_profile(), x0, x1)


def _bw_flank(y):
    """Height of the flank surface at plan offset |y| from the axis."""
    y = abs(y)
    if y <= BW_YT:
        return BW_Z
    return max(WATER, (BW_YB - y) / (BW_YB - BW_YT - 0.6) * (BW_Z - 0.8))


def _armour(x0, x1, rng, keep=None, round_end=None):
    """Armour stones bedded into both flanks between x0 and x1 (clipped to that slab so the ends stay
    flat): three staggered courses per flank, large at the toe and smaller toward the crest. round_end:
    (xc, R) also lays a fan of stones round a semicircular head of radius R centred at x = xc."""
    stones = []
    rows = [(BW_YB - 1.2, 2.4, 2.2), (BW_YB - 3.4, 2.1, 2.0), (BW_YT + 1.4, 1.8, 1.7)]
    for sy in (-1, 1):
        for k, (yo, r, rz) in enumerate(rows):
            x = x0 - rng.uniform(0, r)
            while x < x1 + r:
                rx = r * rng.uniform(0.85, 1.25)
                cz = _bw_flank(yo) - rz * 0.35
                stones.append(_stone(x + rx, sy * (yo + rng.uniform(-0.4, 0.4)), cz, rx, r * 0.9, rz, rng))
                x += 2 * rx * rng.uniform(0.8, 0.95)
    if round_end is not None:
        xc, R = round_end
        for k, (yo, r, rz) in enumerate(rows):
            n = int(math.pi * yo / (1.8 * r)) + 1
            for a in np.linspace(-90, 90, n):
                ca, sa = math.cos(math.radians(a)), math.sin(math.radians(a))
                cz = _bw_flank(yo) - rz * 0.35
                stones.append(_stone(xc + yo * ca, yo * sa, cz, r * rng.uniform(0.9, 1.2), r * 0.9, rz, rng, yaw=a))
    m = U(stones)
    if keep is not None:
        m = m ^ keep
    return m


def _cap_stones(x0, x1, rng):
    """Crest path of rough capstones: slabs with 0.4 mm joints, tops jittered by up to 0.3 mm."""
    cuts = []
    x = x0
    while x < x1 - 0.5:
        ln = rng.uniform(4.5, 7.0)
        cuts.append(box(x - 0.2, x + 0.2, -BW_YT - 1, BW_YT + 1, BW_Z - 0.4, BW_Z + 1))
        if not config.FDM:
            ys = rng.uniform(-1.6, 1.6)
            cuts.append(box(x, min(x + ln, x1), ys - 0.2, ys + 0.2, BW_Z - 0.4, BW_Z + 1))
        x += ln
    return cuts


def _bw_water(nx, rng, x0, x1):
    """Water plate with swash lines along both toes of the mound and a few breaking wave crests on the
    seaward side (-Y)."""
    plate = water_plate(nx, 1, rng)
    rw, rh = fdm_min(0.8, 1.1), fdm_pick(0.35, 0.45)
    hy = G / 2 - 1.0
    lines = []
    for sy, offs in ((-1, (1.0, 2.6)), (1, (1.0,))):
        for o in offs:
            xs = np.arange(x0 + 0.8, x1 - 0.7, 2.0)
            ph = rng.uniform(0, 2 * math.pi)
            pts = [(x, sy * min(hy, BW_YB + o + 0.35 * math.sin(x * 0.7 + ph))) for x in xs]
            lines.append(_wash(pts, rw, rh))
    return U([plate] + lines)


def _iron_light(x, y, z):
    """Small harbor light on an iron post standing on a stone plinth at z: a flanged foot, a tapering
    post with two climbing rungs, a gallery ring on a 45-degree collar, a glazed lantern with four
    bars, a conical cap and a ball vent."""
    sg = config.seg(32)
    pr = fdm_pick(1.0, 1.1)
    parts = [cyl(x, y, z - 0.1, 3.4, 2.2, sg, r2=3.0),                     # plinth drum
             cyl(x, y, z + 2.0, 2.0, 0.8, sg),                              # foot flange
             cyl(x, y, z + 2.6, pr * 1.3, 15.0, config.seg(16), r2=pr)]     # post
    zt = z + 17.4
    rr = config.r_haft(0.45)
    for zr, s in ((z + 7.0, 1), (z + 11.0, -1)):                            # climbing rungs
        parts.append(rod((x, y, zr), (x, y + s * 2.4, zr), rr, config.seg(12)))
    parts.append(_hull(cyl(x, y, zt - 2.2, pr, 0.01, sg), cyl(x, y, zt - 0.01, pr + 2.2, 0.01, sg)))  # collar
    parts.append(cyl(x, y, zt - 0.02, 3.0, fdm_pick(0.8, 1.3), sg))          # gallery
    gl = 1.9
    parts.append(cyl(x, y, zt + 0.7, gl, 4.0, sg))                           # glass
    if not config.FDM:
        for a in (0.0, 90.0, 180.0, 270.0):
            c, s_ = math.cos(math.radians(a)), math.sin(math.radians(a))
            parts.append(cyl(x + gl * c, y + gl * s_, zt + 0.7, config.r_haft(0.4), 4.0, config.seg(12)))
    parts.append(cyl(x, y, zt + 4.6, 2.5, fdm_pick(0.6, 1.1), sg))           # cap rim
    parts.append(cyl(x, y, zt + 5.1, 2.5, 2.0, sg, r2=0.6))                  # conical cap
    parts.append(_sphere().scale((0.9,) * 3).translate((x, y, zt + 7.3)))   # vent ball
    # a handrail ring round the gallery would be too fine to print: four stanchion stubs instead
    if not config.FDM:
        for a in (45.0, 135.0, 225.0, 315.0):
            c, s_ = math.cos(math.radians(a)), math.sin(math.radians(a))
            parts.append(cyl(x + 2.5 * c, y + 2.5 * s_, zt + 0.7, 0.35, 1.6, config.seg(8)))
    return U(parts)


def _bw_segment(rng, L=2 * G):
    """Straight breakwater segment, L long and 1 square wide, centred on the origin. Both ends are cut
    flat on the same profile, so segments butt end to end in any number (and the head on the east)."""
    hx = L / 2
    water = _bw_water(L / G, rng, -hx + 0.2, hx - 0.2)
    slab = box(-hx + 0.2, hx - 0.2, -G / 2 + 0.2, G / 2 - 0.2, 0, 40)
    core = _bw_core(-hx + 0.2, hx - 0.2)
    armour = _armour(-hx + 0.2, hx - 0.2, rng, keep=slab)
    body = D(U([core, armour]), _cap_stones(-hx + 3.0, hx - 0.5, rng))
    # a bollard and a mooring ring on the harbor (+Y) side; wrack on a stone
    adds = [_bollard(-hx + 9.0, BW_YT - 2.2, BW_Z), _coil(hx - 10.0, 1.4, BW_Z - 0.1, 2.8, turns=3)]
    return U([water, body] + adds)


def _bw_head(rng):
    """Breakwater head, 1 square, centred on the origin: the mound ends in a round head armoured all
    round, with a stone plinth and the iron light on the crest. Its west end matches the segment."""
    h = G / 2
    x0 = -h + 0.2
    xc = 0.0
    water = _bw_water(1, rng, x0, h - 0.2)
    # core: the straight profile to xc, then a revolved head
    core = _bw_core(x0, xc)
    cs = CrossSection([[(0.0, 0.0), (BW_YB, 0.0), (BW_YT + 0.6, BW_Z - 0.8), (BW_YT, BW_Z), (0.0, BW_Z)]])
    head = Manifold.revolve(cs, config.seg(64)).translate((xc, 0, 0)) ^ box(xc, h, -G, G, -1, 40)
    keep = box(x0, h - 0.2, -h + 0.2, h - 0.2, 0, 40)
    armour = _armour(x0, xc, rng, keep=keep, round_end=(xc, BW_YB))
    body = D(U([core, head, armour ^ keep]), _cap_stones(x0 + 2.5, xc - 4.0, rng))
    # swash round the head too
    rw, rh = fdm_min(0.8, 1.1), fdm_pick(0.35, 0.45)
    pts = [(xc + (BW_YB + 1.0) * math.cos(a), (BW_YB + 1.0) * math.sin(a)) for a in np.radians(np.arange(-85, 86, 12))]
    pts = [(min(px, h - 1.0), max(-h + 1.0, min(h - 1.0, py))) for px, py in pts]
    adds = [_wash(pts, rw, rh), _iron_light(xc + 1.0, 0.0, BW_Z)]
    return U([water, body] + adds)


def coast_breakwater(seed=270):
    """Breakwater with a harbor light, 3x1 in two modular pieces: a 2-square straight segment and a
    1-square round head. The rubble mound stands 12.5 mm above the water base: armour stones in three
    courses on each flank, a capstone path along the crest, swash lines along both toes and round the
    head. The head carries a stone plinth with a small iron light (post, rungs, gallery, glazed lantern,
    conical cap). Both ends of a segment are cut flat on one profile, so segments chain to any length."""
    rng = np.random.default_rng(seed)
    seg = _bw_segment(rng).translate((-G / 2, 0, 0))
    head = _bw_head(np.random.default_rng(seed + 1)).translate((G, 0, 0))
    return {"segment": seg, "head": head}


# ================================================================== Smugglers' Cave (#271)
SC_LZ = 7.0         # rock ledge (landing) floor inside the cave
SC_ZS = 38.0        # split height between the base and the removable cliff top
SC_CH = (-16.0, 16.0, -1.0, 17.2)     # chamber plan box (the lid lip runs round it at the split)
SC_CHX = -3.0       # the water channel runs inside x < SC_CHX; the ledge lies east of it
SC_HP = G - 0.2     # plate half-size


def _crag(x0, x1, y0, y1, z_top, rng, faces=("front", "right", "back", "left"), tier=5.0, step=0.3, split=None, lim=G - 0.2):
    """Stratified rock mass over the plan box x0..x1, y0..y1 up to z_top: a core with rounded rubble
    boulders bedded along each chosen face in tiers about `tier` mm high, each tier set back `step` mm
    so the face reads as weathered bedding planes, and flattened slabs strewn over the top."""
    st, core = [], []
    k = 0
    z = 0.4
    while z < z_top - 1.0:
        rz = max(1.4, min(tier * rng.uniform(0.42, 0.55), (z_top - z) / 2 + 0.4))
        if split is not None and z < split - 0.5 and z + 2 * rz * 0.88 > split - 2.0:
            rz = (split - z) / 2 - 0.15             # end a tier just under the split: no stone straddles it
            zn = split
        else:
            zn = z + 2 * rz * 0.88
        sb = k * step
        core.append(box(x0 + (sb if "left" in faces else 0), x1 - (sb if "right" in faces else 0),
                        y0 + (sb if "front" in faces else 0), y1 - (sb if "back" in faces else 0),
                        0.0 if k == 0 else z - 0.2, z_top if zn >= z_top - 1.0 else zn))
        for face in faces:
            if face in ("front", "back"):
                a0, a1 = x0 + sb, x1 - sb
            else:
                a0, a1 = y0 + sb, y1 - sb
            u = a0 - rng.uniform(0, 3.0)
            while u < a1 + 2.0:
                ru = rng.uniform(3.2, 7.0)
                rn = rng.uniform(fdm_pick(1.5, 2.1), 2.6)
                c = u + ru
                off = sb - rn * 0.1
                if face == "front":
                    p = (c, y0 + off, ru, rn)
                elif face == "back":
                    p = (c, y1 - off, ru, rn)
                elif face == "left":
                    p = (x0 + off, c, rn, ru)
                else:
                    p = (x1 - off, c, rn, ru)
                if abs(p[0]) + p[2] * 0.75 <= lim and abs(p[1]) + p[3] * 0.75 <= lim:     # no slivers cut by the plate edge
                    st.append(_slab(p[0], p[1], z + rz, p[2], p[3], rz, rng, yaw=rng.uniform(-8, 8)))
                u += 2 * ru * rng.uniform(0.7, 0.85)
        z = zn
        k += 1
    core = U(core)
    for _ in range(int((x1 - x0) * (y1 - y0) / 60)):
        r = rng.uniform(2.5, 4.5)
        st.append(_slab(rng.uniform(x0 + 2, x1 - 2), rng.uniform(y0 + 2, y1 - 2), z_top - 0.8, r, r * 0.8, rng.uniform(1.5, 2.2), rng))
    return U([core] + st)


def _cave_rock(rng):
    """The whole rock outcrop (before the chamber and mouth are cut), clipped to the plate: the main
    crag across the back of the tile and two lower wings running forward round the cove."""
    m = SC_HP - 2.8
    main = _crag(-m, m, -7.0, m, 47.0, rng, split=SC_ZS)
    wl = _crag(-m, -17.0, -m, -5.0, 24.0, rng, faces=("front", "right", "left"))
    wr = _crag(18.5, m, -m + 3.0, -5.0, 17.0, rng, faces=("front", "left", "right"))
    clip = box(-SC_HP, SC_HP, -SC_HP, SC_HP, -0.5, 80)
    return U([main, wl, wr]) ^ clip


def _chamber_cut(rng):
    """Cave chamber: straight-sided through the split (so the lid lifts off it), its floor the ledge at
    SC_LZ, with the water channel cut down to the water along the west and out through the mouth.
    Rock bulges are added back inside afterwards (_chamber_bulges)."""
    cx0, cx1, cy0, cy1 = SC_CH
    ch = box(cx0, cx1, cy0, cy1, SC_LZ, SC_ZS + 1.0)
    chan = U([box(cx0, SC_CHX, cy0, cy1 - 3.0, WATER, SC_LZ + 1.0),
              box(-14.0, SC_CHX, -SC_HP - 1, cy0 + 1.0, WATER, SC_LZ + 1.0)])
    return ch + chan


def _chamber_bulges(rng):
    """Boulders bulging from the chamber walls below the split, so the cave walls are rough."""
    cx0, cx1, cy0, cy1 = SC_CH
    st = []
    for z in (SC_LZ + 2.5, SC_LZ + 9.0, SC_LZ + 15.5, SC_LZ + 21.5):
        for x in np.arange(cx0 + 3.0, cx1 - 2.0, 6.5):
            st.append(_slab(x + rng.uniform(-1, 1), cy1 + 0.4, z, rng.uniform(2.4, 3.4), fdm_pick(1.6, 2.3), rng.uniform(2.2, 3.0), rng, yaw=0))
        for y in np.arange(cy0 + 4.0, cy1 - 2.0, 6.5):
            for xs in (cx0 - 0.4, cx1 + 0.4):
                st.append(_slab(xs, y + rng.uniform(-1, 1), z, fdm_pick(1.6, 2.3), rng.uniform(2.4, 3.4), rng.uniform(2.2, 3.0), rng, yaw=0))
    keep = box(cx0 - 3, cx1 + 3, cy0 + 1.5, cy1 + 3, SC_LZ - 0.5, SC_ZS)
    return U(st) ^ keep


def _mouth_cut(rng):
    """Cave mouth through the front rock: an irregular arch over the channel and the end of the
    ledge, 30 mm clear above the water, its crown below the split so a rock lintel stays on the base."""
    s = _sphere()
    prof = [(9.0, 1.0, -5.0, WATER), (8.6, 1.0, -4.5, 18.0), (6.5, 3.5, -5.5, 28.5), (3.0, 2.0, -4.0, 32.6)]
    # extruded straight along Y, so the jambs meet the chamber wall square instead of at a grazing angle
    m = Manifold.batch_hull([s.scale((rx, 0.01, rz)).translate((x, y, z)) for rx, rz, x, z in prof for y in (-16.0, 2.0)])
    return m


def _landing_stage(rng):
    """Hidden landing stage: a plank deck along the ledge edge, overhanging the channel on two rows of
    piles from the water, with a mooring post and a ladder down to the water at its north end."""
    F = SC_LZ + 0.6
    x0, x1 = SC_CHX - 5.5, SC_CHX + 1.0
    y0, y1 = 0.0, 13.6
    dt = fdm_min(1.2, 1.4)
    deck = box(x0, x1, y0, y1, F - dt, F)
    cuts = [box(x0 - 1, x1 + 1, y - 0.17, y + 0.17, F - 0.3, F + 1) for y in np.arange(y0 + 2.6, y1 - 0.5, 2.6)]
    deck = D(deck, cuts)
    pr = fdm_pick(0.9, 1.0)
    piles = [cyl(x0 + 1.0, y, WATER - 0.2, pr, F - WATER + 1.4, config.seg(16)) for y in (y0 + 1.0, (y0 + y1) / 2, y1 - 1.0)]
    # 45-degree knee braces from the piles to the deck underside keep the overhang self-supporting
    braces = [rod((x0 + 1.0, y, F - 4.6), (x0 + 1.0, y, F - dt), config.r_haft(0.5), config.seg(12)) for y in (y0 + 1.0, y1 - 1.0)]
    stringers = box(x0, x0 + 1.6, y0, y1, F - dt - 1.0, F - dt + 0.1)
    post = cyl(x0 + 1.0, y0 + 1.0, F - 0.1, 0.95, 4.2, config.seg(16))
    lad = []
    rr = config.r_haft(0.45)
    for y in (y1 - 4.4, y1 - 1.6):
        lad.append(rod((x0 - 0.4, y, WATER - 0.2), (x0 - 0.4, y, F + 1.2), config.r_haft(0.5), config.seg(12)))
    for z in np.arange(WATER + 1.4, F, 1.8):
        lad.append(rod((x0 - 0.4, y1 - 4.4, z), (x0 - 0.4, y1 - 1.6, z), rr, config.seg(12)))
    lad.append(box(x0 - 0.8, x0 + 0.2, y1 - 4.6, y1 - 1.4, F - dt, F - 0.2))     # cleat joining the ladder to the deck
    return U([deck, stringers, post] + piles + braces + lad)


def _contraband(rng):
    """Contraband on the ledge: barrels (one with a lantern on it), crates in a stack, a rope coil and a
    pile of sacks under a tarpaulin."""
    F = SC_LZ
    parts = [_barrel(11.6, 13.2, F - 0.1, r=3.2, h=8.6), _barrel(5.2, 13.4, F - 0.1, r=3.2, h=8.6),
             _barrel(11.8, 6.6, F - 0.1, r=3.2, h=8.6),
             _crate(5.0, 6.4, F - 0.1, 6.0, rot=6.0), _crate(5.2, 6.4, F - 0.1 + 5.1, 5.2, rot=-10.0),
             _crate(10.6, 1.6, F - 0.1, 5.4, rot=-4.0),
             _coil(2.0, 1.6, F - 0.1, 2.6, turns=3)]
    # lantern standing on the north-east barrel: its finial rests in a dish on the lid
    zt = F - 0.1 + 8.6
    parts.append(_lantern(11.6, 13.2, zt + 7.0, drop=0.2) + cyl(11.6, 13.2, zt - 0.1, 1.7, fdm_pick(0.6, 1.1), config.seg(20)))
    # tarpaulin over a sack pile: a lumpy hull with a draped hem
    s = _sphere()
    tarp = Manifold.batch_hull([s.scale((3.0, 2.6, 2.4)).translate((-0.5 + dx, 11.8 + dy, F + 0.6))
                                for dx, dy in ((-1.0, -0.8), (1.2, 0.4), (0.0, 1.4))]) ^ box(-6, 6, 8, 18, F - 0.1, 20)
    parts.append(tarp)
    return U(parts)


def _sea_rocks(rng):
    """Two rocks standing out of the water in front of the cove, with swash round them."""
    out = []
    rw, rh = fdm_min(0.8, 1.1), fdm_pick(0.35, 0.45)
    for (x, y, r, h) in ((10.0, -18.0, 4.2, 9.0), (-20.0, -20.5, 3.0, 5.5)):
        out.append(_stone(x, y, WATER + h * 0.3, r, r * 0.8, h * 0.6, rng) ^ box(-SC_HP, SC_HP, -SC_HP, SC_HP, WATER - 0.5, 40))
        out.append(_stone(x + r * 0.7, y + 1.0, WATER + 0.6, r * 0.55, r * 0.5, 1.8, rng))
        pts = [(x + (r + 1.6) * math.cos(a), y + (r + 1.3) * math.sin(a)) for a in np.radians(np.arange(0, 361, 30))]
        pts = [(max(-SC_HP + 0.8, min(SC_HP - 0.8, px)), max(-SC_HP + 0.8, min(SC_HP - 0.8, py))) for px, py in pts]
        out.append(_wash(pts, rw, rh))
    return U(out)


def coast_smugglers_cave(seed=271):
    """Hidden sea cave, 2x2. A stratified rock outcrop fills the back of the tile with low rock wings
    running forward on both sides of a small cove; an irregular arched mouth 30 mm clear above the
    water opens into a chamber. Inside, a water channel runs in from the mouth along the west wall to
    a rock ledge 7 mm up, where a hidden plank landing stage on piles (with a mooring post and a
    ladder down to the water) serves a small rowing boat. Contraband stands on the ledge: barrels (one
    with a lantern), stacked crates, a rope coil and a tarpaulin-covered pile. Two sea rocks with swash
    stand in the cove. Pieces: base (water, rock to 38 mm, everything inside) and a removable cliff top
    whose underside groove locates on a lip round the chamber."""
    rng = np.random.default_rng(seed)
    water = water_plate(2, 2, rng)
    rock = _cave_rock(rng)
    chamber = _chamber_cut(rng)
    mouth = _mouth_cut(rng)
    rock = D(rock, [chamber, mouth]) + (_chamber_bulges(rng) - mouth)
    cx0, cx1, cy0, cy1 = SC_CH
    base_rock = _largest(rock ^ box(-50, 50, -50, 50, -1, SC_ZS))
    top_rock = _largest(rock ^ box(-50, 50, -50, 50, SC_ZS, 90))
    lipm = lip(cx0, cx1, cy0, cy1, SC_ZS)
    groove = lip(cx0, cx1, cy0, cy1, SC_ZS, grow=lip_gap())
    # the lid closes the chamber: a slab over the chamber opening, joined to the rock round it
    cap = box(cx0 - 0.5, cx1 + 0.5, cy0 - 0.5, cy1 + 0.5, SC_ZS, SC_ZS + 3.0)
    top = D(U([top_rock, cap]), [groove])
    boat = rowing_boat(L=15.0, W=6.2, h=3.2, oars=False).rotate((0, 0, 90)).translate((-9.4, 7.0, WATER - 0.8))
    inside = [_landing_stage(rng), _contraband(rng), boat]
    base = U([water, base_rock, lipm, _sea_rocks(rng)] + inside) ^ box(-G, G, -G, G, 0, 100)
    return {"base": base, "cliff": top}


coast_smugglers_cave.open_view = (("cliff",),)
coast_smugglers_cave.open_el = 62.0


COAST_ROCKS = {
    "coast_breakwater": ("Breakwater Light", (3, 1), coast_breakwater),
    "coast_smugglers_cave": ("Smugglers' Cave", (2, 2), coast_smugglers_cave),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/coast_rocks.py",
#  "items": [
#   {"id": "village:coast_breakwater", "name": "Breakwater Light", "kind": "building", "grid_w": 3, "grid_h": 1, "preview": "dnd-minis/previews/village/coast_breakwater.jpg", "function": "coast_breakwater",
#    "tags": {
#     "environment": ["coast"],
#     "set": ["coastal"]}},
#   {"id": "village:coast_smugglers_cave", "name": "Smugglers' Cave", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/coast_smugglers_cave.jpg", "function": "coast_smugglers_cave",
#    "tags": {
#     "environment": ["caves", "coast"],
#     "set": ["coastal"]}}
#  ]}
# ///
