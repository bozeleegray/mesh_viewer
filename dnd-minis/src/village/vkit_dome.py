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
from village.vkit import D, U, _ccw, box, cyl, opening_cut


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
