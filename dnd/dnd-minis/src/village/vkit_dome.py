"""Dome, conical roof, spire and onion-cap kit (#137) for village buildings. Solids of revolution built from
(r, z) profiles with Manifold.revolve: hemispherical, pointed (ogival), onion and conical domes; octagonal
spires with corner ribs; drums with arched windows; lanterns; finials; and the plug that seats a removable
dome in a drum bore. Every profile flares outward at no more than 45 degrees from vertical, so each dome
prints upright on its plug without supports. Units mm, Z up."""
import math

import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village.capital_houses import win
from village.vkit import CLEAR, D, U, _ccw, box, cyl, opening_cut


def _height(kind, R, H=None):
    """Dome height above the springing: H if given, else the default for the kind (hemi R, pointed 1.35 R,
    onion 1.9 R, cone 1.5 R)."""
    if kind == "hemi":
        return R
    if H is not None:
        return H
    return {"pointed": 1.35, "onion": 1.9, "cone": 1.5}[kind] * R


def profile(kind, R, H=None, n=24):
    """Outer silhouette as a list of (r, z) tuples from (R, 0) up to (0, top), z relative to the springing.
    kind: "hemi", "pointed", "onion" or "cone"; R: base radius; H: height (default per kind, ignored for
    "hemi"); n: points on curved profiles. Raises ValueError for an unknown kind or a profile that flares
    below 45 degrees."""
    if kind == "hemi":
        pts = [(R * math.cos(t), R * math.sin(t)) for t in np.linspace(0, math.pi / 2, n)]
        pts[-1] = (0.0, R)
    elif kind == "pointed":
        H = _height(kind, R, H)
        rho = (R * R + H * H) / (2 * R)
        c = R - rho
        theta_max = math.asin(H / rho)
        pts = [(c + rho * math.cos(t), rho * math.sin(t)) for t in np.linspace(0, theta_max, n)]
        pts[-1] = (0.0, H)
    elif kind == "onion":
        H = _height(kind, R, H)
        pts = [(R * (1 - u) ** 1.2 * (1 + 3.2 * u), H * u) for u in np.linspace(0, 1, n)]
        pts[-1] = (0.0, H)
    elif kind == "cone":
        H = _height(kind, R, H)
        pts = [(R, 0.0), (0.0, H)]
    else:
        raise ValueError(f"unknown dome kind {kind!r}")
    for (r1, z1), (r2, z2) in zip(pts, pts[1:]):
        if r2 > r1 and (r2 - r1) > (z2 - z1) + 1e-9:
            raise ValueError(f"{kind} profile flares below 45 degrees")
    return pts


def dome_solid(kind, x, y, z0, R, H=None, seg=None):
    """Solid dome of revolution. kind, R, H: as profile(); (x, y, z0): centre of the springing circle;
    seg: revolve segments (default config.seg(96))."""
    pts = [(0.0, 0.0)] + profile(kind, R, H)
    return Manifold.revolve(CrossSection([_ccw(pts)]), seg or config.seg(96)).translate((x, y, z0))


def octagonal_spire(x, y, z0, R, H, ribs=True):
    """Eight-sided spire. (x, y, z0): centre of the base; R: circumradius of the octagon (one flat face
    toward -Y); H: height; ribs: add a rib along each corner."""
    base = CrossSection.circle(R, 8).rotate(22.5)
    a = fdm_pick(0.3, 0.9)                       # half-width of the blunt apex (FDM: a 1.8 mm tip)
    body = Manifold.batch_hull([Manifold.extrude(base, 0.8).translate((0, 0, z0)),   # 0.8 mm vertical foot band
                                box(-a, a, -a, a, z0 + H - 0.01, z0 + H)]).translate((x, y, 0))
    parts = [body, Manifold.sphere(fdm_pick(0.6, 1.2), 16).translate((x, y, z0 + H))]   # apex knob
    if ribs:
        rr = fdm_pick(0.45, 0.6)
        for k in range(8):
            a = math.radians(22.5 + 45 * k)
            p = (x + R * math.cos(a), y + R * math.sin(a), z0 + 0.3)
            q = (x, y, z0 + H - 0.4)
            parts.append(Manifold.batch_hull([Manifold.sphere(rr, 12).translate(p),
                                              Manifold.sphere(rr, 12).translate(q)]))
    return U(parts)


def drum(x, y, z0, R, h, t=2.4, windows=8, win_w=3.4, win_h=6.5, win_z=None, cornice=True):
    """Windowed drum with an open bore. (x, y, z0): centre of the base; R: outer radius; h: height;
    t: wall thickness; windows: number of arched windows; win_w, win_h: window size; win_z: window sill
    height (default z0 + 0.25 h); cornice: add the cornice band on a cove at the top."""
    zt = z0 + h
    zw = win_z if win_z is not None else z0 + 0.25 * h
    seg = config.seg(96)
    body = cyl(0, 0, z0, R, h, seg)
    cuts, sills, pilasters = [], [], []
    for k in range(windows):
        a = 360.0 / windows * (k + 0.5)
        cuts.append(opening_cut(win("arch", 0.0, zw, win_w, win_h), t=t).translate((0, -R, 0)).rotate((0, 0, a)))
        sills.append(box(-win_w / 2 - 0.5, win_w / 2 + 0.5, -R - fdm_pick(0.8, 1.1), -R + 0.6, zw - fdm_pick(0.8, 1.2), zw).rotate((0, 0, a)))
        pilasters.append(box(-1.0, 1.0, -R - fdm_pick(0.7, 1.1), -R + 0.6, zw - 3.0, zt - 1.6).rotate((0, 0, a + 180.0 / windows)))
    bands = []
    if cornice:
        bands.append(Manifold.revolve(CrossSection([_ccw([(R - 0.5, zt - 2.6), (R, zt - 2.6), (R + 1.0, zt - 1.6),
                                                          (R + 1.0, zt), (R - 0.5, zt)])]), seg))
    result = D(U([body] + sills + pilasters + bands), cuts + [cyl(0, 0, z0 - 1, R - t, h + 2, seg)])
    return result.translate((x, y, 0))


def seat_plug(x, y, z, r_bore, depth=3.0):
    """Plug that drops into a drum bore. (x, y): bore axis; z: top of the drum; r_bore: bore radius;
    depth: plug length. Returns (plug, cavity); the caller subtracts the cavity (a 45-degree cone, so the
    plug prints on its bottom face without supports) from the union of plug and dome."""
    rp = r_bore - CLEAR
    plug = cyl(x, y, z - depth, rp, depth + 0.01, config.seg(96))
    rc = rp - 2.0
    cavity = Manifold.revolve(CrossSection([_ccw([(0.0, -0.01), (rc, -0.01), (0.0, rc)])]),
                              config.seg(96)).translate((x, y, z - depth))
    return plug, cavity


def lantern(x, y, z0, r=3.2, h=6.0, openings=4):
    """Lantern with blind arched openings and a cap. (x, y, z0): centre of the base; r: radius; h: height
    of the shaft; openings: number of arched openings. The lantern's top (where a finial goes) is at
    z0 + h + 3.0."""
    lan = cyl(0, 0, z0, r, h, config.seg(48))
    cuts = [opening_cut(win("arch", 0.0, z0 + 1.6, fdm_pick(1.8, 2.0), 3.6), t=fdm_pick(-1.8, -2.4))
            .translate((0, -r, 0)).rotate((0, 0, 360.0 / openings * k)) for k in range(openings)]
    lan = D(lan, cuts)
    cap = Manifold.revolve(CrossSection([_ccw([(0, z0 + h), (r + 0.6, z0 + h), (r + 0.6, z0 + h + fdm_pick(0.6, 1.2)),
                                               (r * 0.5, z0 + h + 3.0), (0.0, z0 + h + 3.0)])]), config.seg(48))
    return U([lan, cap]).translate((x, y, 0))


def finial(x, y, z, kind="ball_spike", s=1.0):
    """Finial standing on z at (x, y). kind: "ball_spike" or "orbs" (stacked orbs on a stem); s: scale."""
    if kind == "ball_spike":
        ball = Manifold.sphere(0.9 * s, config.seg(24)).translate((x, y, z + 0.6 * s))
        spike = cyl(x, y, z + 0.8 * s, fdm_pick(0.5, 0.6), 3.0 * s, config.seg(16))
        return U([ball, spike])
    if kind == "orbs":
        stem = cyl(x, y, z - 0.4, fdm_pick(0.5, 0.6), 2.6 * s, config.seg(16))
        o1 = Manifold.sphere(fdm_pick(0.8, 0.9) * s, config.seg(16)).translate((x, y, z + 1.4 * s))
        o2 = Manifold.sphere(fdm_pick(0.6, 0.7) * s, config.seg(16)).translate((x, y, z + 2.6 * s))
        return U([stem, o1, o2])
    raise ValueError(f"unknown finial kind {kind!r}")


def ribs(x, y, z0, R, kind, H=None, n=8, w=None):
    """Raised ribs over a dome. (x, y, z0): centre of the springing circle; R, kind, H: as dome_solid;
    n: number of ribs; w: rib width (default fdm_pick(1.0, 1.3))."""
    top = _height(kind, R, H)
    w = w or fdm_pick(1.0, 1.3)
    outer = dome_solid(kind, 0, 0, 0, R, top).scale(((R + 0.6) / R, (R + 0.6) / R, (top + 0.6) / top))
    inner = dome_solid(kind, 0, 0, 0, R, top).scale(((R - 0.5) / R, (R - 0.5) / R, (top - 0.5) / top))
    shell = (outer - inner) ^ box(-3 * R, 3 * R, -3 * R, 3 * R, 0.3, 0.86 * top)
    rs = [shell ^ box(-w / 2, w / 2, 0, 3 * R, -1, 3 * top).rotate((0, 0, 360.0 / n * k)) for k in range(n)]
    return U(rs).translate((x, y, z0))


def dome_cap(x, y, zt, r_bore, R, kind="hemi", H=None, n_ribs=0, lantern_r=None, lantern_h=6.0,
             finial_kind="ball_spike", plug_depth=3.0):
    """Complete removable dome seated on a drum. (x, y): drum axis; zt: top of the drum; r_bore: drum bore
    radius; R: dome radius; kind, H: as dome_solid; n_ribs: number of ribs (0 for none); lantern_r,
    lantern_h: lantern radius (None for no lantern) and shaft height; finial_kind: finial kind or None;
    plug_depth: plug length. Parts: plug, 45-degree foot flare, dome, ribs, lantern and finial."""
    plug, cavity = seat_plug(0, 0, zt, r_bore, plug_depth)
    parts = [plug]
    if R > r_bore:
        z0 = zt + (R - r_bore)
        parts.append(Manifold.revolve(CrossSection([_ccw([(0.0, zt - 0.01), (r_bore, zt - 0.01), (R, z0),
                                                          (0.0, z0)])]), config.seg(96)))
    else:
        z0 = zt
    parts.append(dome_solid(kind, 0, 0, z0, R, H))
    if n_ribs > 0:
        parts.append(ribs(0, 0, z0, R, kind, H, n=n_ribs))
    top = z0 + _height(kind, R, H)
    if lantern_r:
        parts.append(lantern(0, 0, top - 1.2, lantern_r, lantern_h))
        ftop = top - 1.2 + lantern_h + 3.0
    else:
        ftop = top - 0.2
    if finial_kind:
        parts.append(finial(0, 0, ftop, finial_kind))
    return D(U(parts), [cavity]).translate((x, y, 0))
