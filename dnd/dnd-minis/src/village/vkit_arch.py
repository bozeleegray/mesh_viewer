"""Arch kit (#143): round, pointed and horseshoe arches with voussoirs, columns with bases and
capitals, arcades and barrel vaults, for vkit wall shells.

Face-local frame as in vkit: x = along the face, y = depth into the wall (0 = outer surface), z = up;
relief stands proud toward -y. An arch is given by its kind, centre u, sill z0, clear span w and clear
height h (sill to the crown of the opening).

  'round'      semicircular head on straight jambs (springing at z0 + h - w/2).
  'pointed'    equilateral pointed head (vkit.pointed_shape): two arcs of radius w; the tangent is 30
               degrees off vertical at the apex, so the head prints upright without supports at any
               span.
  'horseshoe'  a circle of radius R = (w/2) / cos(RETURN) whose lower part returns inward over the
               jambs by RETURN = 30 degrees: the return overhang stays inside 45 degrees.

Round and horseshoe crowns are horizontal for a short chord and print as a bridge, so their span is
limited to MAX_BRIDGE = 18 mm when printed upright (`check_span`); use a pointed arch above that.

Units mm, Z up, front = -Y."""
import math

from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.vkit import T, U, box, cyl, cyl_y, pointed_shape

MAX_BRIDGE = 18.0                 # largest round / horseshoe span printed upright
RETURN = math.radians(30.0)       # horseshoe return below the centre line
KINDS = ("round", "pointed", "horseshoe")


def check_span(kind, w, allow_wide=False):
    """Raise ValueError for a round or horseshoe span over MAX_BRIDGE (pointed arches have no limit)."""
    if kind not in KINDS:
        raise ValueError(kind)
    if kind != "pointed" and w > MAX_BRIDGE and not allow_wide:
        raise ValueError(f"{kind} arch span {w:.1f} mm exceeds {MAX_BRIDGE} mm: use a pointed arch")


def springing(kind, z0, w, h):
    """Height of the springing line: where the jambs end and the curved head begins."""
    if kind == "round":
        return z0 + h - w / 2
    if kind == "pointed":
        return z0 + h - w * math.sqrt(3) / 2
    R = (w / 2) / math.cos(RETURN)
    return z0 + h - R - R * math.sin(RETURN)


def _centre_h(z0, w, h):
    """Horseshoe circle radius and centre height."""
    R = (w / 2) / math.cos(RETURN)
    return R, z0 + h - R


def apex(kind, z0, w, h, grow=0.0):
    """Crown height of the arch outline offset outward by grow (the extrados when grow = ring)."""
    if kind == "round":
        return z0 + h + grow
    if kind == "horseshoe":
        return z0 + h + grow
    zs = springing(kind, z0, w, h)
    return zs + math.sqrt((w + grow) ** 2 - (w / 2) ** 2)


def arch_shape(kind, u, z0, w, h, y0, y1, grow=0.0, seg=None):
    """Solid arch outline extruded over y0..y1 (an opening cutter, or with grow > 0 the outer edge of
    a voussoir ring). grow offsets the outline outward; the arcs stay concentric."""
    seg = seg or config.seg(96)
    g = grow
    if kind == "pointed":
        return pointed_shape(u, z0, w, h, y0, y1, grow=g, seg=seg)
    zs = springing(kind, z0, w, h)
    jamb = box(u - w / 2 - g, u + w / 2 + g, y0, y1, z0, zs)
    if kind == "round":
        head = cyl_y(u, zs, w / 2 + g, y0, y1, seg)
    elif kind == "horseshoe":
        R, zc = _centre_h(z0, w, h)
        head = cyl_y(u, zc, R + g, y0, y1, seg)
    else:
        raise ValueError(kind)
    return U([jamb, head ^ box(u - w - g - 1, u + w + g + 1, y0 - 1, y1 + 1, z0, z0 + h + g + 1)])


def arch_cut(kind, u, z0, w, h, t=T, allow_wide=False, seg=None):
    """Opening cutter through a wall of thickness t (3 mm past both faces)."""
    check_span(kind, w, allow_wide)
    return arch_shape(kind, u, z0, w, h, -3.0, t + 3.0, seg=seg)


def _joint(cx, cz, ang, r0, r1, y0, y1, gw):
    """Radial joint groove from radius r0 to r1 about (cx, cz) at ang degrees above +x."""
    b = box(r0, r1, y0, y1, -gw / 2, gw / 2)
    return b.rotate((0, -ang, 0)).translate((cx, 0, cz))


def voussoirs(kind, u, z0, w, h, ring=2.4, y0=-0.6, y1=0.3, n=None, key=True, imposts=True, seg=None):
    """Face-local voussoir ring round an arch opening: a band `ring` mm wide standing proud from y0
    to y1 (y1 inside the wall), split into wedge stones by radial joint grooves 0.4 mm deep and 0.3 mm
    wide (resin; the FDM ring is plain, as the kit's FDM faces are). n stones (odd, so a stone sits on the crown; default about 2.8 mm each
    at mid-ring). key: a keystone 0.3 mm prouder than the ring, 0.2 mm past it at the crown. imposts:
    impost blocks under the springing on both sides."""
    seg = seg or config.seg(96)
    zs = springing(kind, z0, w, h)
    outer = arch_shape(kind, u, z0, w, h, y0, y1, grow=ring, seg=seg)
    inner = arch_shape(kind, u, z0 - 1.0, w, h + 1.0, y0 - 1.0, y1 + 1.0, seg=seg)
    zcut = zs
    if kind == "horseshoe":
        R, zc = _centre_h(z0, w, h)
        zcut = zc - (R + ring) * math.sin(RETURN)
    band = (outer - inner) ^ box(u - w - ring - 2, u + w + ring + 2, y0 - 1, y1 + 1, zcut, z0 + h + ring + 5)
    gw = 0.3
    gy0, gy1 = y0 - 0.1, y0 + 0.4
    cuts = []
    if kind == "pointed":
        rm = w + ring / 2
        m = n // 2 if n else max(2, int(round((math.pi / 3) * rm / 2.8)))
        for k in range(1, m + 1):
            a = 60.0 * k / (m + 0.5)
            cuts.append(_joint(u + w / 2, zs, 180.0 - a, w - 0.5, w + ring + 0.5, gy0, gy1, gw))
            cuts.append(_joint(u - w / 2, zs, a, w - 0.5, w + ring + 0.5, gy0, gy1, gw))
    else:
        if kind == "round":
            cx, cz, r_in, a0, span = u, zs, w / 2, 0.0, 180.0
        else:
            cx, cz, r_in = u, zc, R
            a0, span = -math.degrees(RETURN), 180.0 + 2 * math.degrees(RETURN)
        if n is None:
            n = max(5, int(round(math.radians(span) * (r_in + ring / 2) / 2.8)))
            n += (n + 1) % 2
        for k in range(1, n):
            cuts.append(_joint(cx, cz, a0 + span * k / n, r_in - 0.5, r_in + ring + 0.5, gy0, gy1, gw))
    parts = [band if config.FDM else band - U(cuts)]   # FDM: plain ring (0.4 mm joint steps read as thin)
    za_in, za_out = apex(kind, z0, w, h), apex(kind, z0, w, h, ring)
    if key:
        kw = fdm_min(1.1, 1.3)
        kb = box(u - kw, u + kw, y0 - 0.3, y1, za_in - 0.2, za_out + 0.2)
        if kind == "pointed":   # follow the pointed apex: no ledge under the key
            kb = kb - arch_shape(kind, u, z0 - 1.0, w, h + 1.0, y0 - 2, y1 + 2, seg=seg)
        parts.append(kb)
    if imposts:
        zi = zcut if kind == "horseshoe" else zs
        iw = fdm_min(1.2, 1.2)
        for s in (-1, 1):
            xa, xb = sorted((u + s * (w / 2 - 0.01), u + s * (w / 2 + iw)))
            if kind == "horseshoe":
                xa, xb = sorted((u + s * (w / 2 - 0.01), u + s * (R + ring)))
            parts.append(box(xa, xb, y0 - 0.2, y1, zi - 1.4, zi))
    return U(parts)


def column(x, y, z0, z1, r, base=True, capital=True, cap_out=0.6, seg=None):
    """Free-standing column from z0 to z1, shaft radius r. base: square plinth (1.0 mm, 1.2 mm FDM;
    r + 1.0 half width), a torus band (r + 0.6; 0.8 mm, 1.1 mm FDM) and a 45-degree chamfer to the
    shaft. capital: a 45-degree echinus flaring by cap_out, a circle-to-square transition whose corners
    rise at 45 degrees, and a square abacus slab (0.6 mm, 1.0 mm FDM) flat-topped at z1 (carries a
    lintel, a floor or an arch springing)."""
    seg = seg or config.seg(48)
    r = fdm_min(r, 0.6)
    parts = []
    zb = z0
    pb = fdm_pick(1.0, 1.2)                       # plinth height
    if base:
        tr = fdm_pick(0.8, 1.1)                   # torus band height
        parts.append(box(x - r - 1.0, x + r + 1.0, y - r - 1.0, y + r + 1.0, z0, z0 + pb))
        parts.append(cyl(x, y, z0 + pb - 0.01, r + 0.6, tr, seg))
        parts.append(cyl(x, y, z0 + pb + tr - 0.02, r + 0.6, 0.6, seg, r2=r))
        zb = z0 + pb + tr + 0.5
    zt = z1
    if capital:
        ro = r + cap_out
        hs = fdm_pick(0.6, 1.0)                   # square slab on top of the abacus transition
        ha = ro * (math.sqrt(2) - 1) + 0.05       # circle-to-square transition: corners rise at 45 degrees
        za = z1 - hs - ha
        ze = za - cap_out
        parts.append(cyl(x, y, ze, r, cap_out + 0.01, seg, r2=ro))
        parts.append(Manifold.batch_hull([cyl(x, y, za, ro, 0.01, seg), box(x - ro, x + ro, y - ro, y + ro, z1 - hs - 0.01, z1 - hs)]))
        parts.append(box(x - ro, x + ro, y - ro, y + ro, z1 - hs - 0.02, z1))
        zt = ze + 0.01
    parts.append(cyl(x, y, zb - 0.01, r, zt - zb + 0.02, seg))
    return U(parts)


def bays(L, n):
    """Centres of n equal bays across a face of length L (face-local u)."""
    return [-L / 2 + (k + 0.5) * L / n for k in range(n)]


def arcade(L, z0, z1, n, w, h, kind="round", t=T, ring=2.4, columns=False, col_r=1.2, seg=None, allow_wide=False):
    """Face-local arcade wall: a slab L long, t thick, from z0 to z1 with n arched openings of span w
    and clear height h (sill at z0) centred in equal bays, voussoir rings on the outer face, and with
    columns=True an engaged column on the outer face of every pier between bays (its capital at the
    springing). Returns the wall with the openings cut; place it with vkit.on_face."""
    us = bays(L, n)
    wall = box(-L / 2, L / 2, 0.0, t, z0, z1)
    cuts = [arch_cut(kind, u, z0, w, h, t, allow_wide=allow_wide, seg=seg) for u in us]
    adds = [voussoirs(kind, u, z0, w, h, ring=ring, seg=seg, imposts=not columns) for u in us]
    if columns:
        zs = springing(kind, z0, w, h)
        for k in range(1, n):
            xm = -L / 2 + k * L / n
            adds.append(column(xm, -col_r * 0.4, z0, zs, col_r, seg=seg))
    return U([wall - U(cuts)] + adds) - U(cuts)


def barrel_vault(x0, x1, yc, span, z_spring, t=T, kind="pointed", allow_wide=False, seg=None):
    """Barrel vault running along X from x0 to x1 over a clear span centred on y = yc, springing at
    z_spring, shell thickness t. The default pointed intrados prints upright without supports; a
    round intrados is limited to MAX_BRIDGE like a round arch. Sit it on walls or an arcade."""
    if kind == "horseshoe":
        raise ValueError("barrel_vault: round or pointed")
    check_span(kind, span, allow_wide)
    rise = span / 2 if kind == "round" else span * math.sqrt(3) / 2
    z0 = z_spring - 1.0
    outer = arch_shape(kind, 0.0, z0, span, rise + 1.0, x0, x1, grow=t, seg=seg)
    inner = arch_shape(kind, 0.0, z0 - 1.0, span, rise + 2.0, x0 - 1, x1 + 1, seg=seg)
    v = (outer - inner) ^ box(-span, span, x0, x1, z_spring, z_spring + rise + 2 * t + 5)
    return v.rotate((0, 0, -90)).translate((0, yc, 0))
