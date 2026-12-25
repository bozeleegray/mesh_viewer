"""Lizardfolk, Medium, 25 mm base: a scaled reptilian warrior striding out of the reeds, a stone-headed
wooden war club cocked back over its right shoulder and a turtle-shell shield braced on its left forearm.

Body: an upright, slightly forward-leaning torso on plantigrade legs and a thick tail that sweeps back
and curls round on the base (it doubles as a third support). Limbs are swept elliptical sections with
a radius profile (`ghoul._Seg`), not tubes with ball joints: a heavy thigh with the outer thigh muscle
bulging over a blunt knee, a calf bulging behind the shin and a slim ankle; a deltoid-capped upper arm,
an elbow, a forearm swelling below it and slimming to the wrist. Feet: a heel pad and long sole, four
splayed knuckled toes of tapering phalanges with a transverse scute over every joint and a curved,
tapering talon, transverse scutes over the instep, a dewclaw. Hands: the club hand closes round the
haft with four knuckled fingers slanting across it, tendons fanning over the back of the hand, a scute
over every phalanx, talons hooking into the wood and a thumb locked over the index finger; the shield
hand is a knuckled, taloned hand (`ghoul._hand`) closed behind the shield. Head: crocodilian, with a
flat cranial table rimmed by bony ridges and bosses, a heavy bony brow ridge over a lidded slit-pupil
eye with a boss behind it, a long narrow snout ending in a bulbous rostrum with nostrils on raised
bosses, a narrower lower jaw tucked under a grooved lip line, labial scales, long interlocking teeth
(the big fourth tooth in a notch), a rimmed tympanum. Crest: keeled, lens-section scutes standing out
of the dorsal midline, tallest and backswept on the neck (growth striations on resin), low down the
back, then a double row along the tail that merges into one on its last third; two pairs of big keeled
nuchal osteoderms on the neck.

Skin: regional scalation laid out in the frame of the body axis (`Spine`: arc length, angle and a row
coordinate following the curve from the nape to the tail tip), so rows and columns follow the body:
big domed, keeled osteoderms in paired rows down the back (smaller and narrower on the neck),
continuing as ringed whorls of rectangular scales round the tail, keeled on top, fading into granules
at the tip; broad, transverse, shingled belly scutes on the chest and belly with faint longitudinal
divisions, small rounded scutes on the throat; small domed granules with scattered enlarged keeled
tubercles on the flanks and limbs; fine granules on the head, hands, feet and the tail tip.

Gear: a hide loincloth (a front flap and a rear flap over the right buttock, cloth sheets falling in
soft pipe folds to a ragged, tongued hem; thong stitches on resin) on a twisted rope belt with a knot
and hanging tails; a necklace of curved teeth with beads between; a hide wrap on the club forearm; the
club (a slightly crooked, swelling root-wood haft with wavy grain grooves swirling round knots and
knot holes, a rope-bound grip, a flared knob pommel, a knapped stone lashed into the split crown with
crossing cords and a binding, and croc teeth set in pitch in two rows down the head); a domed
turtle-shell shield (vertebral, costal and marginal scutes with growth rings, a lashed rim cord and a
hanging feather-and-bead charm). Earth base with a reed bed on a mud hummock, a fish skeleton and
pebbles.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Func, OpList, Sphere, field_from_ops, frame, rot_matrix
from detailed.biped import lerp, rays_points, rope_ops, strap, tube
from detailed.canine import FlatCone, _basis, _n, _smoothstep, _tip
from detailed.ghoul import _flap, _hand, _Seg
from detailed.human import Diff, Inter, Plane
from detailed.kobold import capsule_w, catmull

def _perp(v, e):
    v = np.asarray(v, float)
    return _n(v - e * (v @ e))


def rot_axis(v, ax, deg):
    """Rodrigues rotation of v about the unit axis ax by deg."""
    t = math.radians(deg)
    v = np.asarray(v, float)
    return v * math.cos(t) + np.cross(ax, v) * math.sin(t) + ax * (ax @ v) * (1 - math.cos(t))


META = {"name": "Lizardfolk", "diam": 25.0, "size": "M", "height": 31.0, "color": (112, 136, 96)}
TAGS = {"category": "monster", "race": "lizardfolk", "creature_type": "humanoid", "role": "warrior",
        "weapons": ["club"], "gear": ["turtle shell shield", "necklace", "rope belt", "reed bed", "fish skeleton"],
        "armor": "none", "features": ["loincloth", "scales", "claws", "tail", "crest"],
        "pose": "striding"}
HEAD_TOP = None
INFO = {}


# ------------------------------------------------------------------ head
def head_ops(c, R):
    """Crocodilian / monitor head masses, local -Y forward: a flat skull table, a long tapering snout
    ending in a slightly bulbous rostrum, a separate, narrower lower jaw tucked under the overhanging
    upper jaw, jaw-closing muscles behind the eyes and a small gular pouch. Returns (body ops, info)."""
    C = np.asarray(c, float)
    P = lambda q: C + R @ np.asarray(q, float)
    E = lambda q, rad, rr=None: Ellipsoid(P(q), rad, R if rr is None else R @ rr)
    body = [("add", E((0, 0.65, 0.3), (1.7, 1.85, 1.3)), 0.0),  # braincase
            ("add", E((0, 0.2, 0.8), (1.4, 1.9, 0.62)), 0.5),  # flat skull table
            ("add", E((0, -2.3, 0.05), (1.0, 2.75, 0.64), rot_matrix(-4, 0, 0)), 0.7),  # upper jaw / snout
            ("add", E((0, -4.2, 0.05), (0.8, 0.7, 0.58)), 0.35),  # rostrum
            ("add", E((0, -1.85, -0.84), (0.88, 2.65, 0.4)), 0.18),  # lower jaw, narrower, under the lip
            ("add", E((0, 0.55, -0.7), (1.55, 1.3, 1.0)), 0.55)]  # jaw muscles
    for sx in (-1, 1):
        body.append(("add", E((sx * 1.2, 0.8, -0.65), (0.5, 1.0, 0.7)), 0.3))  # angular bone at the jaw hinge
    body.append(("add", E((0, 0.1, -1.5), (0.62, 1.2, 0.8), rot_matrix(-20, 0, 0)), 0.5))  # gular pouch
    info = {"head": (P((0, 0.6, 0.2)), P((0, -4.2, -0.2)), 1.9), "crown": P((0, 1.0, 1.4)),
            "nape": P((0, 2.1, 0.4)), "throat": P((0, 0.0, -2.0))}
    return body, info


def head_details(f, c, R):
    """Head features traced onto the finished skin: lip line and jaw groove, interlocking teeth,
    labial scales, raised nostrils, brow ridge, eye with lids and slit pupil, tympanum."""
    C = np.asarray(c, float)
    P = lambda q: C + R @ np.asarray(q, float)
    up, fw = R @ np.array([0, 0, 1.0]), R @ np.array([0, -1.0, 0])
    rf = config.r_feature
    for sx in (-1, 1):
        sd = R @ np.array([sx * 1.0, 0, 0])
        # ---- lip line: where the upper jaw overhangs the lower
        ys = np.linspace(-4.55, 0.9, 16)
        lip = []
        for y in ys:
            z = -0.5 + 0.18 * max(0.0, (y + 0.4) / 1.3) ** 1.5  # rises a little toward the jaw hinge
            q = f.surface_point(P((0, y, z)), sd, t_max=3.0)
            if q is not None:
                lip.append((y, q))
        for (_y0, a), (_y1, b) in zip(lip[:-1], lip[1:]):
            f.sub(Cone(a + sd * 0.05, b + sd * 0.05, config.fdm_pick(0.1, 0.13)), k=0.04)
        Lp = np.array([q for _y, q in lip])
        Ly = np.array([y for y, _q in lip])
        at = lambda y: np.array([np.interp(y, Ly, Lp[:, k]) for k in range(3)])
        # ---- labial scales: short vertical grooves above the lip (resin only)
        if not config.FDM:
            for y in np.arange(-4.2, 0.0, 0.5):
                q = at(y)
                f.sub(Cone(q + up * 0.12 + sd * 0.02, q + up * 0.5 - sd * 0.06, 0.06), k=0.02)
        # ---- teeth: upper row hanging over the lower jaw, lower row interlocking up outside the lip
        n_up = config.fdm_pick(8, 4)
        for j, y in enumerate(np.linspace(-4.35, -0.65, n_up)):
            q = at(y)
            ln = (0.78 if j in (1, 4) else 0.56) * config.fdm_pick(1.0, 1.1)
            f.add(Cone(q + up * 0.12 - sd * 0.1, q - up * ln + sd * 0.2 + fw * 0.04, rf(0.16), _tip(0.07)), k=0.04)
        n_lo = config.fdm_pick(7, 3)
        lo_y = np.linspace(-4.35, -0.65, n_up)
        for j, y in enumerate(0.5 * (lo_y[:-1] + lo_y[1:])[:n_lo] if not config.FDM else (-3.85, -2.3, -1.2)):
            q = at(y)
            ln = (0.7 if j == 0 else 0.45) * config.fdm_pick(1.0, 1.2)  # the big fourth tooth sits in a notch
            f.add(Cone(q - up * 0.18 + sd * 0.02, q + up * ln + sd * 0.16, rf(0.16), _tip(0.07)), k=0.04)
        # ---- nostrils on raised bosses at the tip of the snout
        q = f.surface_point(P((sx * 0.36, -4.3, -0.1)), up, t_max=2.5)
        if q is not None:
            f.add(Ellipsoid(q - up * 0.05, (0.3, 0.42, 0.24), R), k=0.12)
            f.sub(Sphere(q + up * 0.16 - fw * 0.04, config.fdm_pick(0.15, 0.24)), k=0.05)
        # ---- eye under a raised supraorbital ridge
        ne = _n(R @ np.array([sx * 1.0, -0.3, 0.45]))
        q = f.surface_point(P((sx * 0.3, -0.85, 0.45)), ne, t_max=3.0)
        if q is not None:
            f.add(Ellipsoid(q + up * 0.5 - ne * 0.1 - fw * 0.05, (0.5, 0.34, 1.05), _basis(fw, up)), k=0.18)  # bony brow ridge
            f.add(Ellipsoid(q + up * 0.6 - ne * 0.25 - fw * 0.55, (0.26, 0.22, 0.36), _basis(fw, up)), k=0.12)  # boss behind the eye
            f.sub(Sphere(q + ne * 0.1, 0.48), k=0.08)  # socket
            ec = q - ne * 0.2
            f.add(Sphere(ec, config.fdm_pick(0.42, 0.46)), k=0.03)  # eyeball
            if not config.FDM:
                f.add(Ellipsoid(ec + up * 0.3 + ne * 0.12, (0.26, 0.24, 0.48), _basis(fw, up)), k=0.08)  # upper lid
                f.add(Ellipsoid(ec - up * 0.32 + ne * 0.1, (0.22, 0.2, 0.42), _basis(fw, up)), k=0.08)  # lower lid
                f.sub(Cone(ec + ne * 0.42 + up * 0.28, ec + ne * 0.42 - up * 0.28, 0.05), k=0.02)  # slit pupil
        # ---- tympanum: a round, rimmed eardrum behind the eye above the jaw hinge
        nt = _n(R @ np.array([sx * 1.0, 0.25, 0.1]))
        q = f.surface_point(P((sx * 0.4, 1.3, 0.05)), nt, t_max=3.0)
        if q is not None:
            Mt = _basis(nt, up)
            f.add(Ellipsoid(q - nt * 0.12, (0.7, 0.64, 0.26), Mt), k=0.12)  # rim
            f.sub(Ellipsoid(q + nt * 0.24, (0.5, 0.46, 0.32), Mt), k=0.05)  # drum
            f.add(Ellipsoid(q + up * 0.62 - nt * 0.05, (0.3, 0.75, 0.22), _basis(nt, fw)), k=0.15)  # squamosal ridge above
    # ---- cranial table: raised bony rims along its edges, with a few bosses behind
    for sx in (-1, 1):
        a = f.surface_point(P((sx * 0.85, -0.3, 0.3)), up, t_max=3.0)
        b = f.surface_point(P((sx * 1.05, 1.35, 0.3)), up, t_max=3.0)
        if a is not None and b is not None and not config.FDM:
            f.add(Cone(a - up * 0.08, b - up * 0.05, rf(0.24), rf(0.3)), k=0.15)
        for y in (1.6, 2.15):
            q = f.surface_point(P((sx * 0.45, y, 0.2)), _n(up + R @ np.array([sx * 0.3, 0.3, 0])), t_max=3.0)
            if q is not None:
                f.add(Ellipsoid(q - up * 0.05, (0.32, 0.4, 0.2), _basis(up, fw)), k=0.1)
                if not config.FDM:
                    f.add(Ellipsoid(q + up * 0.08, (rf(0.12), 0.32, 0.12), _basis(up, fw)), k=0.06)
    # ---- a low median ridge down the snout and small knobs on the skull table
    a, b = f.surface_point(P((0, -0.6, 0)), up, t_max=3.0), f.surface_point(P((0, -3.6, 0)), up, t_max=3.0)
    if a is not None and b is not None:
        f.add(Cone(a - up * 0.12, b - up * 0.12, rf(0.3), rf(0.25)), k=0.25)


# ------------------------------------------------------------------ skin
def _voronoi(X, sp, jit, salt):
    """Jittered-grid Voronoi: (gap to the second-nearest site, offset from the nearest site, a random
    value in [0, 1) per site)."""
    lo, hi = X.min(0) - sp, X.max(0) + sp
    g = [np.arange(lo[k], hi[k], sp) for k in range(3)]
    G = np.stack(np.meshgrid(*g, indexing="ij"), -1).reshape(-1, 3)
    rng = np.random.default_rng(salt)
    G += rng.uniform(-jit, jit, G.shape) * sp
    hv = rng.uniform(0, 1, len(G))
    d, i = cKDTree(G).query(X, k=2)
    return d[:, 1] - d[:, 0], X - G[i[:, 0]], hv[i[:, 0]]


class Spine:
    """Body axis from the back of the head down the neck and torso to the tail tip, densely sampled, with
    a frame at every sample (tangent T pointing tailward, dorsal D, lateral L), the arc length S, the
    body radius R and a row coordinate (arc length over the local scute pitch), so scales can be laid
    in rows and columns that follow the body curve."""

    def __init__(self, ctrl, n_tail_ctrl, R_fn, back, pitch_fn):
        P = catmull(ctrl, 14)
        seg = np.linalg.norm(np.diff(P, axis=0), axis=1)
        keep = np.r_[True, seg > 1e-6]
        P = P[keep]
        S = np.r_[0.0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
        T = np.gradient(P, axis=0)
        T /= np.linalg.norm(T, axis=1, keepdims=True)
        # dorsal: the torso's back on the neck and trunk, turning to straight up along the tail
        s_root = S[np.argmin(np.linalg.norm(P - np.asarray(ctrl[-n_tail_ctrl], float), axis=1))]
        w = _smoothstep(s_root - 1.0, s_root + 2.5, S)[:, None]
        hint = (1 - w) * np.asarray(back, float) + w * np.array([0, 0, 1.0])
        D = hint - T * np.sum(hint * T, 1, keepdims=True)
        D /= np.linalg.norm(D, axis=1, keepdims=True)
        self.P, self.S, self.T, self.D, self.L = P, S, T, D, np.cross(T, D)
        self.s_root = s_root
        self.R = np.array([R_fn(s, s_root) for s in S])
        ps = np.array([pitch_fn(s, s_root, r) for s, r in zip(S, self.R)])
        self.ps = ps
        self.sig = np.r_[0.0, np.cumsum(np.diff(S) / (0.5 * (ps[1:] + ps[:-1])))]
        self.tree = cKDTree(P)

    def s_of(self, p):
        return float(self.S[self.tree.query(np.asarray(p, float))[1]])

    def coords(self, X):
        _d, i = self.tree.query(X)
        rel = X - self.P[i]
        a = np.einsum("ij,ij->i", rel, self.T[i])
        s = self.S[i] + a
        xd = np.einsum("ij,ij->i", rel, self.D[i])
        xl = np.einsum("ij,ij->i", rel, self.L[i])
        th = np.arctan2(xl, xd)
        r = np.hypot(xd, xl)
        sig = self.sig[i] + a / self.ps[i]
        return s, th, r, sig, self.R[i]


def _grid(sg, tg, amp, gw_v, gw_u, u_depth=1.0, shingle=0.0, keel=0.0, dome=0.0, vary=0.3, salt=0, oval=0.0):
    """Scutes in rows (sg: row coordinate, increasing tailward) and aligned columns (tg), in cell units.
    gw_v / gw_u: groove widths (fractions of the cell) of the transverse and the longitudinal grooves,
    u_depth the depth of the longitudinal grooves relative to the transverse ones (the corners round
    off in proportion); shingle raises each scute toward its hind edge so it overlaps the next row,
    keel adds a median ridge rising toward the hind edge, dome rounds the scute; every scute differs a
    little in height (vary). Returns the outward height."""
    iv, iu = np.floor(sg), np.floor(tg)
    cv = 2 * (sg - iv) - 1  # -1..1 across the cell
    cu = 2 * (tg - iu) - 1
    hs = np.sin(iv * 12.9898 + iu * 78.233 + salt * 3.7) * 43758.5453
    hs = hs - np.floor(hs)
    sv = _smoothstep(1.0, 1.0 - 2 * gw_v, np.abs(cv))
    su = _smoothstep(1.0, 1.0 - 2 * gw_u, np.abs(cu))
    corner = _smoothstep(1.0, 0.82, (np.abs(cu) ** 4 + np.abs(cv) ** 4) ** 0.25)
    plate = sv * (1 - u_depth * (1 - su)) * (1 - u_depth * (1 - corner))
    if oval:  # oval, domed scutes (osteoderms) instead of flat tiles
        e = np.sqrt(cu * cu + cv * cv * 0.8)
        plate = plate * (1 - oval) + oval * np.clip(1 - e ** 2.5, 0, 1) ** 0.6
    var = 1 + vary * (hs - 0.5) * 2
    h = amp * plate * var
    h += shingle * 0.5 * (cv + 1) * plate
    h += keel * np.exp(-(cu / 0.34) ** 2) * (0.3 + 0.35 * (cv + 1)) * plate * var
    h += dome * (1 - cu * cu) * (1 - cv * cv) * var
    return h - 0.55 * amp


def scale_pass(f, sp, w_limb, w_head, w_fine, seed, band=0.45):
    """Regional scalation. On the trunk, in the spine's row / column frame: big keeled osteoderms in
    paired rows down the neck and back (smaller on the neck), continuing as ringed whorls of
    rectangular scales round the tail, keeled on top; broad transverse belly scutes in rows following
    the body curve on the belly and chest, smaller ones on the throat; small granules on the flanks
    with scattered enlarged keeled tubercles. Limbs: granules with a few tubercles. Head, hands, feet
    and the tail tip: fine granules."""
    idx = np.nonzero(np.abs(f.d) < band)
    X = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    s, th, r, sig, R = sp.coords(X)
    wl, wh, wf = w_limb(X), w_head(X), w_fine(X)
    w_tr = (1 - wl) * (1 - wh)
    # ---- granules and tubercles (everywhere; the trunk patterns blend over them)
    sp_g, sp_f = config.fdm_pick((0.5, 0.42), (0.85, 0.8))
    gap, rel, hv = _voronoi(X, sp_g, 0.38, seed + 1)
    dome = np.clip(1 - (np.linalg.norm(rel, axis=1) / (0.62 * sp_g)) ** 2, 0, 1) ** 0.5
    gran = 0.075 * dome * _smoothstep(0.0, 0.25 * sp_g, gap) - 0.04  # domed granules
    gap, rel, hv = _voronoi(X, sp_f, 0.38, seed + 2)
    dome = np.clip(1 - (np.linalg.norm(rel, axis=1) / (0.62 * sp_f)) ** 2, 0, 1) ** 0.5
    fine = 0.055 * dome * _smoothstep(0.0, 0.25 * sp_f, gap) - 0.03
    sp_t = config.fdm_pick(1.25, 1.6)
    gap, rel, hv = _voronoi(X, sp_t, 0.3, seed + 3)
    rr = np.linalg.norm(rel, axis=1) / (0.42 * sp_t)
    tub = (hv < 0.32) * np.clip(1 - rr * rr, 0, 1) ** 0.7 * 0.11 * (1 + 0.4 * np.exp(-((rel @ np.array([0, 0, 1.0])) / 0.12) ** 2))
    h_gran = gran * (1 - wf) + fine * wf + tub * (1 - wf) * (0.55 + 0.45 * w_tr)
    # ---- trunk regions
    s_neck, s_root = sp.s_neck, sp.s_root
    a_d = th * r                          # arc from the dorsal midline
    a_v = np.sign(th) * (np.pi - np.abs(th)) * r  # arc from the ventral midline
    on_neck = 1 - _smoothstep(s_neck - 0.6, s_neck + 0.6, s)
    on_tail = _smoothstep(s_root - 0.4, s_root + 0.9, s)
    # dorsal osteoderms: rows on sig, columns paired either side of the midline
    pa = np.clip(0.42 * r, 0.62, 1.05) * config.fdm_pick(1.0, 1.25)
    h_back = _grid(sig, a_d / pa, config.fdm_pick(0.1, 0.15), 0.16, 0.16, 1.0, shingle=0.03,
                   keel=config.fdm_pick(0.13, 0.16), dome=0.0, vary=0.35, salt=1, oval=0.85)
    hb = 1.05 + 1.35 * (1 - on_neck)  # half width of the osteoderm field: narrow on the neck
    w_back = _smoothstep(hb + 0.7, hb - 0.1, np.abs(a_d)) * (1 - on_tail)
    # tail whorls: rings of rectangular scales all round, keeled on top, fading into granules at the tip
    n_col = config.fdm_pick(14, 10)
    h_tail = _grid(sig, th / (2 * np.pi) * n_col, config.fdm_pick(0.1, 0.15), 0.15, 0.13, 0.8, shingle=0.035,
                   keel=config.fdm_pick(0.1, 0.13) * _smoothstep(1.6, 0.6, np.abs(th)), vary=0.25, salt=2)
    w_tail = on_tail * _smoothstep(config.fdm_pick(0.75, 1.05), config.fdm_pick(1.05, 1.4), R)
    # belly and throat scutes: broad, transverse, shingled rows with faint longitudinal divisions
    pv = np.where(on_neck > 0.5, config.fdm_pick(0.44, 0.8), config.fdm_pick(0.8, 1.05))
    pu = np.where(on_neck > 0.5, config.fdm_pick(0.5, 0.9), config.fdm_pick(1.0, 1.25))
    sig_b = s / pv
    h_belly = _grid(sig_b, a_v / pu, config.fdm_pick(0.1, 0.15), 0.13, 0.1, 0.5, shingle=config.fdm_pick(0.06, 0.07),
                    vary=0.15, salt=3)
    h_throat = _grid(sig_b, a_v / pu, config.fdm_pick(0.08, 0.13), 0.16, 0.16, 1.0, vary=0.3, salt=4, oval=0.5)
    h_belly = h_throat * on_neck + h_belly * (1 - on_neck)
    half = np.where(on_neck > 0.5, 1.25, 1.9)
    w_belly = _smoothstep(half + 0.5, half - 0.2, np.abs(a_v)) * (1 - on_tail) * _smoothstep(-0.2, 0.6, s)
    w_back = np.minimum(w_back, 1 - w_belly)
    h_trunk = h_back * w_back + h_belly * w_belly + h_gran * (1 - w_back - w_belly)
    h_trunk = h_tail * w_tail + h_trunk * (1 - w_tail)
    h = h_trunk * w_tr + h_gran * (1 - w_tr)
    f.d[idx] = (f.d[idx] - h).astype(np.float32)


# ------------------------------------------------------------------ limbs
def _seg(a, b, front, prof, k):
    return ("add", _Seg(a, b, front, prof), k)


def leg_ops(J, sx):
    """Muscular reptile leg as swept elliptical sections: a heavy thigh, the knee, a calf bulging
    behind the shin, a slim ankle."""
    hip, knee, ank = (np.asarray(p, float) for p in J)
    fr = np.array([0.15 * sx, -1.0, 0.0])
    ops = [_seg(hip, knee, fr, [(0.0, 2.0, 2.05, 0.1), (0.22, 2.15, 2.25, 0.15), (0.55, 1.85, 1.95, 0.1),
                                (0.85, 1.35, 1.35, 0.05), (1.0, 1.15, 1.18, 0.05)], 0.75),
           _seg(knee, ank, -fr * 0.2 + np.array([0, -1.0, 0]), [(0.0, 1.12, 1.15, 0.0), (0.18, 1.2, 1.35, -0.25),
                                                                 (0.45, 1.05, 1.15, -0.2), (0.8, 0.78, 0.8, -0.03),
                                                                 (1.0, 0.75, 0.78, 0.0)], 0.35)]
    # knee: a blunt cap in front; the outer thigh muscle bulging over it
    kf = _n(np.cross(np.cross(knee - hip, fr), knee - hip))
    if kf @ fr < 0:
        kf = -kf
    ops.append(("add", Ellipsoid(knee + kf * 0.55, (0.75, 0.55, 0.8), _basis(ank - hip, kf)), 0.35))
    ops.append(("add", Ellipsoid(lerp(hip, knee, 0.55) + np.array([sx * 0.7, 0.2, 0]), (0.9, 1.3, 2.0),
                                 _basis(knee - hip, (sx, 0, 0))), 0.6))
    return ops


def arm_ops(J, front):
    """Arm as swept elliptical sections: a deltoid-capped upper arm, a forearm swelling below the elbow
    and slimming to the wrist."""
    sh, el, wr = (np.asarray(p, float) for p in J)
    ops = [_seg(sh, el, front, [(0.0, 1.45, 1.4, 0.0), (0.25, 1.35, 1.38, 0.08), (0.6, 1.1, 1.2, 0.1),
                                (1.0, 0.85, 0.85, 0.0)], 0.6),
           _seg(el, wr, front, [(0.0, 0.88, 0.88, 0.0), (0.25, 1.02, 0.98, 0.05), (0.6, 0.82, 0.76, 0.02),
                                (1.0, 0.62, 0.52, 0.0)], 0.35)]
    ops.append(("add", Ellipsoid(el - _bend(sh, el, wr) * -0.25, (0.6, 0.6, 0.7), _basis(wr - sh, front)), 0.35))  # elbow
    return ops


def _bend(a, j, b):
    return _n(np.asarray(j, float) - 0.5 * (np.asarray(a, float) + np.asarray(b, float)))


def toe_ops(base, d, up, lens, r, talon):
    """Knuckled toe or finger lying along d: tapering phalanges as swept sections, a transverse scute
    across the top of each, and a curved, tapering talon. Returns (body ops, post ops)."""
    p = np.asarray(base, float)
    d = _n(d)
    side = _n(np.cross(d, up))
    body, post = [], []
    tilts = (0.18, -0.05, -0.16)
    for i, L in enumerate(lens):
        dd = _n(d + up * tilts[min(i, 2)])
        q = p + dd * L
        rr = r * (1.0 - 0.13 * i)
        body.append(_seg(p, q, up, [(0.0, rr * 1.12, rr * 1.02, 0.03), (0.5, rr * 0.9, rr * 0.82, 0.0),
                                    (1.0, rr * 1.0, rr * 0.92, 0.02)], 0.08))
        uu = _perp(up, dd)
        post.append(("add", Ellipsoid(lerp(p, q, 0.55) + uu * rr * 0.7, (rr * 0.98, config.fdm_pick(0.16, 0.3), L * 0.4),
                                      np.stack([np.cross(uu, dd), uu, dd], 1)), 0.06))
        p = q
    # talon: a keratin hook curving down, flattened a little, tapering to a point
    dt = _n(d + up * -0.1)
    pts = [p]
    for i in range(4):
        dt = _n(rot_axis(dt, side, -(14 + 6 * i)))
        pts.append(pts[-1] + dt * talon / 4)
    r0 = config.r_feature(r * 0.78)
    for i in range(4):
        ra = r0 + (_tip(0.07) - r0) * (i / 4) ** 1.6
        rb = r0 + (_tip(0.07) - r0) * ((i + 1) / 4) ** 1.6
        post.append(("add", Cone(pts[i], pts[i + 1], ra, rb), 0.05 if i == 0 else 0.0))
    return body, post


def foot_ops(ankle, fwd, ground, s=1.0):
    """Plantigrade reptile foot: heel pad, long sole, four splayed knuckled toes with scutes over every
    joint and curved talons, transverse scutes over the instep, a dewclaw. Returns (body, post ops)."""
    fw = _n(np.array([fwd[0], fwd[1], 0.0]))
    sd = np.cross(fw, (0, 0, 1))
    up = np.array([0, 0, 1.0])
    a = np.asarray(ankle, float)
    g = ground
    M = _basis(up, fw)
    body = [("add", Ellipsoid(np.array([a[0], a[1], g + 0.72]) - fw * 0.1, np.array([1.15, 1.7, 0.78]) * s, M), 0.6),
            ("add", Ellipsoid(np.array([a[0], a[1], g + 0.55]) + fw * 1.5 * s, np.array([1.3, 1.25, 0.55]) * s, M), 0.45)]
    post = []
    ball = np.array([a[0], a[1], g]) + fw * 2.0 * s
    r = config.fdm_pick(0.4, 0.5) * s
    for x in (-0.75, -0.25, 0.25, 0.75):
        dv = _n(fw + sd * x * 0.5)
        ln = (1.0 - 0.18 * abs(x) - (0.08 if x < -0.5 else 0.0)) * s
        st = ball + sd * x * 0.62 * s + up * (r * 0.95) - dv * 0.3
        b_, p_ = toe_ops(st, dv, up, [ln * 0.75, ln * 0.6, ln * 0.45], r, 0.85 * s)
        body += b_
        post += p_
    # transverse scutes over the instep: broad plates in a row from the toes back toward the ankle
    for j in range(4):
        t = 1.6 - 0.45 * j
        c0 = np.array([a[0], a[1], g]) + fw * t * s
        q = c0 + up * (1.02 + 0.4 * (1.6 - t) / 1.6)
        post.append(("add", Box(q, ((0.8 - 0.04 * j) * s, 0.26, config.fdm_pick(0.12, 0.22)), r=config.fdm_pick(0.1, 0.2),
                                R=_basis(_n(up * 0.9 + fw * 0.45), fw)), 0.08))
    dw = np.array([a[0], a[1], g + 0.95]) - sd * 0.95 * s + fw * 0.35
    post.append(("add", Cone(dw, dw - sd * 0.45 + fw * 0.2 + np.array([0, 0, -0.35]), config.r_feature(0.25), _tip(0.08)), 0.05))
    return body, post


def club_grip(c, axis, out, rh):
    """Scaly clawed hand closed round a haft of radius rh at c, the back of the hand toward `out`: a
    flat back with tendon ridges, four knuckled fingers (tapering swept phalanges, index thickest,
    little finger shortest) curled round the haft and slanting across it, a transverse scute over every
    phalanx, a curved talon hooking into the wood at each tip, and a two-jointed thumb locked over the
    index finger. Returns (body ops, post ops)."""
    c = np.asarray(c, float)
    u, v, w = frame(axis, up=out)
    rf0 = config.fdm_pick(0.36, 0.5)
    M = np.stack([u, v, w], 1)
    ring = lambda z, a, r: c + w * z + r * (math.cos(a) * v + math.sin(a) * u)
    radial = lambda a: math.cos(a) * v + math.sin(a) * u
    body = [("add", Ellipsoid(c + v * (rh + 0.5) + w * 0.15, (0.78, 0.36, 1.25), M), 0.22),  # back of the hand
            ("add", Ellipsoid(c + v * (rh + 0.2) + u * (rh + 0.2) - w * 0.45, (0.42, 0.42, 0.9), M), 0.22)]  # heel of the palm
    for zt in (-0.75, -0.25, 0.25, 0.75):  # metacarpal tendons fanning over the back of the hand to the knuckles
        body.append(("add", Cone(c + v * (rh + 0.72) + w * (0.25 * zt - 0.6) - u * 0.25, c + v * (rh + 0.62) + w * (zt * 1.05 + 0.25) - u * 0.55,
                                 config.fdm_pick(0.14, 0.4)), 0.12))
    post = []
    for kf, (zf, sc, a_end) in enumerate(((1.15, 1.0, 230), (0.38, 0.98, 236), (-0.38, 0.94, 232), (-1.1, 0.84, 222))):
        rf = rf0 * sc
        rr = rh + rf * 0.95
        js = [math.radians(x) for x in (-35, 55, 140, a_end)]
        sl = lambda a: zf - 0.12 * (a - js[0])  # fingers slant a little across the haft
        pts = [ring(sl(a), a, rr + (0.12 if i == 0 else 0.0)) for i, a in enumerate(js)]
        for i in range(3):
            r0 = rf * (1.0 - 0.1 * i)
            am = 0.5 * (js[i] + js[i + 1])
            body.append(_seg(pts[i], pts[i + 1], radial(am), [(0.0, r0 * 1.12, r0 * 1.05, 0.03), (0.5, r0 * 0.9, r0 * 0.82, 0.0),
                                                              (1.0, r0 * 1.0, r0 * 0.94, 0.03)], 0.08))
            ax_p = _n(pts[i + 1] - pts[i])
            dv = _perp(radial(am), ax_p)
            post.append(("add", Ellipsoid(lerp(pts[i], pts[i + 1], 0.5) + dv * r0 * 0.72,
                                          (r0 * 0.95, config.fdm_pick(0.14, 0.28), np.linalg.norm(pts[i + 1] - pts[i]) * 0.36),
                                          np.stack([np.cross(dv, ax_p), dv, ax_p], 1)), 0.05))
        # knuckle: a low boss over the first joint, not a ball
        body.append(("add", Ellipsoid(pts[0] + radial(js[0]) * rf * 0.35, (rf * 1.0, rf * 0.75, rf * 1.0), M), 0.12))
        # talon: hooks on round the haft and digs in
        tp = pts[-1]
        tg = _n(-math.sin(js[-1]) * v + math.cos(js[-1]) * u - w * 0.12)
        inward = -radial(js[-1])
        q = [tp]
        dt = tg
        for i in range(3):
            dt = _n(dt + inward * 0.35)
            q.append(q[-1] + dt * 0.28 * sc)
        rt0 = config.r_feature(rf * 0.75)
        for i in range(3):
            ra = rt0 + (_tip(0.07) - rt0) * (i / 3) ** 1.5
            rb = rt0 + (_tip(0.07) - rt0) * ((i + 1) / 3) ** 1.5
            post.append(("add", Cone(q[i], q[i + 1], ra, rb), 0.04 if i == 0 else 0.0))
    # thumb: wraps the other way round the haft, over the index finger
    t0 = ring(1.4, math.radians(-60), rh + 0.5)
    t1 = ring(1.35, math.radians(-112), rh + 0.36)
    t2 = ring(0.98, math.radians(-155), rh + 0.36)
    rt = config.fdm_pick(0.34, 0.5)
    body.append(_seg(t0, t1, radial(math.radians(-85)), [(0.0, rt * 1.2, rt * 1.1, 0.0), (1.0, rt, rt * 0.92, 0.0)], 0.15))
    body.append(_seg(t1, t2, radial(math.radians(-140)), [(0.0, rt, rt * 0.92, 0.0), (1.0, rt * 0.88, rt * 0.8, 0.0)], 0.08))
    body.append(("add", Ellipsoid(ring(1.1, math.radians(-30), rh + 0.38), (0.4, 0.36, 0.62), M), 0.22))  # thenar pad
    tgt = _n(t2 - t1)
    post.append(("add", Cone(t2, t2 + tgt * 0.35 - radial(math.radians(-165)) * 0.12, config.r_feature(rt * 0.75), _tip(0.08)), 0.04))
    return body, post


# ------------------------------------------------------------------ crest
class Scute(Func):
    """Keeled crest scute: a flat, tapering, round-tipped blade (2-D round cone from `base`, half width
    r0, to `tip`, half width r1, in the plane of the blade axis and `side`) with a lens-shaped cross
    section: t0 thick along its midline at the root, thinning to t1 at the tip and to `edge` at the
    front and back edges."""

    def __init__(self, base, tip, r0, r1, t0, t1, edge, side, rr=0.15):
        self.b0, self.b1 = np.asarray(base, float), np.asarray(tip, float)
        self.r0, self.r1, self.t0, self.t1, self.edge, self.rr = (float(v) for v in (r0, r1, t0, t1, edge, rr))
        self.M = _basis(self.b1 - self.b0, side)
        self.L = float(np.linalg.norm(self.b1 - self.b0))
        r = max(self.r0, self.t0)
        super().__init__(self._d, np.minimum(self.b0, self.b1) - r, np.maximum(self.b0, self.b1) + r)

    def _d(self, X, Y, Z):
        dx, dy, dz = X - self.b0[0], Y - self.b0[1], Z - self.b0[2]
        M = self.M
        qa = M[0, 0] * dx + M[1, 0] * dy + M[2, 0] * dz
        qb = M[0, 1] * dx + M[1, 1] * dy + M[2, 1] * dz
        qc = M[0, 2] * dx + M[1, 2] * dy + M[2, 2] * dz
        L, r0, r1 = self.L, self.r0, self.r1
        h = np.clip(qc / L, 0.0, 1.0)
        rw = r0 + (r1 - r0) * h
        d2 = np.sqrt(qb ** 2 + (qc - h * L) ** 2) - rw
        tc = self.t0 + (self.t1 - self.t0) * h
        e = np.clip(np.abs(qb) / np.maximum(rw, 1e-6), 0.0, 1.0)
        ht = 0.5 * np.maximum(tc + (self.edge - tc) * e * e, self.edge)
        da = (np.abs(qa) - ht) * 0.85  # the lens flanks are sloped: keep the bound conservative
        rr = self.rr
        q0, q1 = d2 + rr, da + rr
        return np.sqrt(np.maximum(q0, 0) ** 2 + np.maximum(q1, 0) ** 2) + np.minimum(np.maximum(q0, q1), 0) - rr


# ------------------------------------------------------------------ gear
def toothed_club(f, B, ax, side, length=12.0, seed=0):
    """Wooden war club from the pommel B along ax: a slightly crooked, swelling root-wood haft with
    wavy grain, knots and knot holes, a rope-bound grip and a flared knob pommel; a knapped stone
    lashed into the split crown with crossing cords and a binding, and croc teeth set in pitch in two
    rows down the flanks of the head. Returns the grip centre and the tip."""
    ax = _n(ax)
    sd = _n(np.asarray(side, float) - ax * (np.asarray(side, float) @ ax))
    nn = np.cross(ax, sd)
    rng = np.random.default_rng(seed + 7)
    rh = config.r_haft(0.62)
    ts = np.linspace(0, 1, 12)
    bend = lambda t: sd * 0.28 * math.sin(math.pi * t * 1.2) + nn * 0.18 * math.sin(2.3 * math.pi * t)
    ctr = lambda t: B + ax * length * t + bend(t)
    prof = np.array([1.0, 1.0, 1.0, 1.0, 1.08, 1.25, 1.5, 1.78, 2.0, 2.15, 2.15, 1.85]) * rh
    rad = lambda t: float(np.interp(t, ts, prof))
    f.add(Ellipsoid(B - ax * 0.05, (rh * 1.3, rh * 1.3, rh * 0.8), _basis(ax, sd)), k=0.15)  # flared knob pommel
    f.add(Ellipsoid(B + ax * 0.5, (rh * 1.25, rh * 1.25, 0.4), _basis(ax, sd)), k=0.15)  # pommel collar
    tube(f, [ctr(t) for t in ts], prof, k=0.25)
    T = ctr(1.0)
    f.add(Ellipsoid(T - ax * 0.25, (rh * 1.85, rh * 1.85, rh * 1.1), _basis(ax, sd)), k=0.4)  # split crown seat
    # burls and knots, one with a knot hole
    knots = ((0.42, 3.6, 0.38), (0.62, 1.4, 0.45), (0.74, 4.0, 0.4), (0.55, 5.4, 0.32))
    for j, (t, a, s) in enumerate(knots):
        d = math.cos(a) * sd + math.sin(a) * nn
        q = f.surface_point(ctr(t), d, t_max=4.0)
        if q is None:
            continue
        f.add(Ellipsoid(q - d * 0.15, (rad(t) * s * 1.1, rad(t) * s * 1.6, rad(t) * s * 0.9), _basis(d, ax)), k=0.2)
        if j in (1, 3) and not config.FDM:
            f.sub(Sphere(q + d * (rad(t) * s * 0.75), 0.26), k=0.08)  # knot hole
    # wood grain: shallow wavy grooves running along the haft and swirling round the knots
    n_g = config.fdm_pick(16, 9)
    rg = config.fdm_pick(0.065, 0.11)
    for g in range(n_g):
        a0 = 2 * math.pi * g / n_g + rng.uniform(-0.1, 0.1)
        pts = []
        for t in np.linspace(0.33, 0.97, 22):
            a = a0 + 0.12 * math.sin(t * 9.0 + g * 1.7)
            for kt, ka, ks in knots:  # deflect around the knots
                da = (a - ka + math.pi) % (2 * math.pi) - math.pi
                w = math.exp(-((t - kt) / 0.06) ** 2) * math.exp(-(da / 0.5) ** 2)
                a += 0.45 * w * (1 if da >= 0 else -1)
            q = f.surface_point(ctr(t), math.cos(a) * sd + math.sin(a) * nn, t_max=4.0)
            if q is not None:
                pts.append(q)
        for p0, p1 in zip(pts[:-1], pts[1:]):
            f.sub(Cone(p0, p1, rg), k=0.03)
    # rope-bound grip
    grip = B + ax * 2.3
    for op, p, k in rope_ops([B + ax * 0.8, B + ax * 3.9], config.fdm_pick(0.33, 0.62), twist=2.6):
        f.apply(p, op, k)
    # a river stone wedged into the split crown and lashed down with crossing cords
    st_c = T + ax * (rh * 1.35)
    Ms = _basis(ax, sd) @ rot_matrix(0, 0, 25)
    stone = Ellipsoid(st_c, (rh * 2.8, rh * 2.2, rh * 1.75), Ms)
    for da, dt, cut in ((0.3, 0.9, 0.8), (2.4, 0.5, 0.78), (4.3, 0.8, 0.8), (1.4, -0.3, 0.84), (3.4, -0.2, 0.82),
                        (5.3, 0.3, 0.8), (0.9, 3.0, 0.72), (3.9, 2.0, 0.75)):  # knapped facets
        d = _n(math.cos(da) * sd + math.sin(da) * nn + ax * dt)
        e = np.abs(Ms.T @ d)
        reach = 1.0 / np.sqrt(np.sum((e / (rh * np.array([2.8, 2.2, 1.75]))) ** 2))  # ellipsoid extent along d
        stone = Inter(stone, Plane(st_c + d * reach * cut, d), k=0.04)
    f.add(stone, k=0.1)
    for a0 in (0.0, math.pi / 2):  # two cords over the top, crossing on the crown
        d0 = math.cos(a0) * sd + math.sin(a0) * nn
        arc = []
        for t in np.linspace(-1, 1, 11):
            ang = t * math.pi * 0.62
            q = f.surface_point(st_c - ax * 0.2, _n(math.sin(ang) * d0 + math.cos(ang) * ax), t_max=4.5)
            if q is not None:
                q = q - _n(q - st_c) * 0.05
                if not arc or np.linalg.norm(q - arc[-1]) > 0.05:
                    arc.append(q)
        if len(arc) > 3:
            for op, p, k in rope_ops(arc, config.fdm_pick(0.3, 0.5), twist=2.4):
                f.apply(p, op, k)
    # binding round the head below the stone, holding the cords
    for t0 in (0.9, 0.95):
        ring = rays_points(f, [(ctr(t0), math.cos(a) * sd + math.sin(a) * nn) for a in np.linspace(0, 2 * math.pi, 18, endpoint=False)], t_max=4.0)
        ring = [p for p, _nv in ring]
        if len(ring) > 8:
            for op, p, k in rope_ops(ring + ring[:1], config.fdm_pick(0.3, 0.5), twist=2.0):
                f.apply(p, op, k)
    # croc teeth set edge-out in two rows down the flanks of the head, in pitch, raking toward the tip
    n_t = config.fdm_pick(5, 4)
    for side in (1, -1):
        for j in range(n_t):
            t = 0.6 + 0.26 * j / (n_t - 1)
            a = (0.0 if side > 0 else math.pi) + 0.35 * math.sin(j * 1.9)
            d = math.cos(a) * sd + math.sin(a) * nn
            q = f.surface_point(ctr(t), d, t_max=4.0)
            if q is None:
                continue
            ln = (0.95 + 0.25 * ((j * 3 + (side > 0)) % 3) / 2) * config.fdm_pick(1.0, 1.15)
            f.add(Ellipsoid(q, (0.42, 0.3, 0.16), _basis(d, ax)), k=0.12)  # pitch
            mid = q + _n(d + ax * 0.15) * ln * 0.55
            tip = mid + _n(d + ax * 0.6) * ln * 0.5
            f.add(Cone(q - d * 0.3, mid, config.r_feature(0.33), config.r_feature(0.22)), k=0.05)
            f.add(Cone(mid, tip, config.r_feature(0.22), _tip(0.08)), k=0.02)
    return grip, T


def turtle_shield(f, c, nrm, up, R_xy=(4.3, 5.2), dome=1.9, seed=0):
    """Domed turtle-shell shield centred at c, facing nrm: shell of ~1 mm, scute grooves with growth
    rings, marginal scutes round the rim, a lashing cord along the rim and a hanging charm."""
    nrm = _n(nrm)
    upv = _n(np.asarray(up, float) - nrm * (np.asarray(up, float) @ nrm))
    sdv = np.cross(upv, nrm)
    M = np.stack([sdv, upv, nrm], 1)  # local x: side, y: up, z: out
    L = lambda q: np.asarray(c, float) + M @ np.asarray(q, float)
    a, b = R_xy
    th = config.fdm_pick(1.15, 1.3)
    outer = Ellipsoid(L((0, 0, 0)), (a, b, dome), M)
    inner = Ellipsoid(L((0, 0, -th)), (a - th * 0.7, b - th * 0.7, dome), M)
    shell = Inter(Diff(outer, inner, k=0.1), Plane(L((0, 0, -0.35)), -nrm), k=0.15)
    f.add(shell, k=0.1)
    f.add(Inter(Ellipsoid(L((0, 0, -0.2)), (a + 0.25, b + 0.25, 0.75), M), Plane(L((0, 0, -0.55)), -nrm), k=0.1), k=0.15)  # thick rim
    # scute pattern: projected onto the dome along -nrm
    def on_dome(x, y, lift=0.0):
        p = f.surface_point(L((x, y, -0.2)), nrm, t_max=dome + 1.5)
        return None if p is None else p + nrm * lift
    gr = config.fdm_pick(0.12, 0.17)
    ys = (-b * 0.62, -b * 0.22, b * 0.22, b * 0.62)
    lines = []
    # vertebral scutes: a central column of hexagons
    hw = a * 0.28
    for y0, y1 in zip((-b * 0.9,) + ys, ys + (b * 0.9,)):
        lines.append([(-hw, y0 + 0.2), (-hw * 1.15, (y0 + y1) / 2), (-hw, y1 - 0.2)])
        lines.append([(hw, y0 + 0.2), (hw * 1.15, (y0 + y1) / 2), (hw, y1 - 0.2)])
    for y in ys:
        lines.append([(-hw, y - 0.2), (0, y + 0.25), (hw, y - 0.2)])
    # costal scutes: from the vertebral column out to the margin
    for sx in (-1, 1):
        for y in (-b * 0.45, 0.0, b * 0.45):
            lines.append([(sx * hw * 1.1, y), (sx * a * 0.55, y + 0.15), (sx * a * 0.78, y + 0.1)])
    # margin: an inner oval and radial ticks to the rim (marginal scutes)
    oval = [(a * 0.8 * math.cos(t), b * 0.84 * math.sin(t)) for t in np.linspace(0, 2 * math.pi, 29)]
    lines.append(oval)
    for t in np.linspace(0, 2 * math.pi, 17)[:-1]:
        lines.append([(a * 0.8 * math.cos(t), b * 0.84 * math.sin(t)), (a * 0.98 * math.cos(t), b * 0.98 * math.sin(t))])
    for ln in lines:
        P = []
        for x, y in ln:
            p = on_dome(x, y)
            if p is not None:
                P.append(p)
        for p0, p1 in zip(P[:-1], P[1:]):
            f.sub(Cone(p0, p1, gr), k=0.04)
    if not config.FDM:  # growth rings inside the vertebral and costal scutes
        cen = [(0, (y0 + y1) / 2) for y0, y1 in zip((-b * 0.9,) + ys, ys + (b * 0.9,))]
        cen += [(sx * a * 0.5, y) for sx in (-1, 1) for y in (-b * 0.22, b * 0.22)]
        for cx, cy in cen:
            for rr in (0.45, 0.8):
                ring = [on_dome(cx + rr * 0.9 * math.cos(t), cy + rr * 0.75 * math.sin(t)) for t in np.linspace(0, 2 * math.pi, 13)]
                ring = [p for p in ring if p is not None]
                for p0, p1 in zip(ring[:-1], ring[1:]):
                    f.sub(Cone(p0, p1, 0.06), k=0.02)
    # lashing cord round the rim: short stitches over the edge
    for t in np.linspace(0, 2 * math.pi, 23)[:-1]:
        p0 = L(((a + 0.05) * math.cos(t), (b + 0.05) * math.sin(t), -0.15))
        p1 = on_dome((a - 0.45) * math.cos(t), (b - 0.45) * math.sin(t), lift=-0.05)
        if p1 is not None:
            f.add(Cone(p0, p1, config.r_feature(0.2)), k=0.06)
    # charm: cord from the lower rim, a bead and a feather
    a0 = L((a * 0.35, -b * 0.95, 0.3))
    a1 = a0 - upv * 1.6 + nrm * 0.25
    tube(f, [a0, a1], config.r_feature(0.18), k=0.03)
    f.add(Sphere(a1, config.r_feature(0.38)), k=0.04)
    q0, q1 = a1 - upv * 0.2, a1 - upv * 2.4 + sdv * 0.35 + nrm * 0.25
    f.add(FlatCone(q0, q1, 0.45, config.r_feature(0.2), config.fdm_pick(0.85, 1.05), side=sdv, rr=0.15), k=0.05)
    tube(f, [q0, q1 + upv * 0.2], config.r_feature(0.15), k=0.03)  # quill
    return L((0, 0, -th))


# ------------------------------------------------------------------ ground
def _blade_ops(pts, w0, w1, t, face, k=0.06):
    """Strap leaf along pts: flat blade tapering from half width w0 to w1, broad side facing `face`."""
    P = catmull(pts, 4)
    n = len(P)
    ws = [w0 + (w1 - w0) * (i / (n - 1)) ** 1.3 for i in range(n)]
    ops = []
    for i in range(n - 1):
        tg = P[i + 1] - P[i]
        side = np.cross(tg, face)
        if np.linalg.norm(side) < 1e-6:
            side = np.cross(tg, (1.0, 0, 0))
        ops.append(("add", FlatCone(P[i], P[i + 1], ws[i], ws[i + 1], t, side=side, rr=min(0.15, t * 0.3)), k))
    return ops


def reed_clump_ops(c, H, seed):
    """Reed bed: tapering, gently bowed stems, some topped by cattail heads with a spike, others
    ending in fine points; strap leaves sheathing the stems and arching out, one bent over."""
    rng = np.random.default_rng(seed + 5)
    rf = config.r_feature
    c = np.array([c[0], c[1], H], float)
    ops = [("add", Ellipsoid(c + np.array([0, 0, -0.35]), (2.6, 2.1, 0.75), rot_matrix(0, 0, 30)), 0.3)]  # mud hummock
    t_leaf = config.fdm_pick(0.72, 1.1)
    stems = [((0.5, 1.0), 9.4, True), ((-0.6, -0.1), 8.0, True), ((1.2, -0.7), 6.6, False),
             ((-1.3, 1.3), 7.3, False), ((0.1, -1.4), 5.4, True), ((-1.7, -0.9), 4.8, False)]
    for j, ((dx, dy), ln, cattail) in enumerate(stems):
        b0 = c + np.array([dx, dy, -0.3])
        lean_r = _n(np.array([dx * 0.07 + rng.uniform(-0.08, 0.08), dy * 0.05 + rng.uniform(-0.05, 0.1), 1.0]))
        bow = _n(np.cross(lean_r, (0, 0, 1)) + np.array([0, 0, 1e-3])) * rng.uniform(-0.5, 0.5)
        pts = [b0 + lean_r * ln * t + bow * (t * t) for t in (0.0, 0.35, 0.7, 1.0)]
        P = catmull(pts, 4)
        m = len(P)
        r_tip = rf(0.3)
        rs = [rf(0.58) + (r_tip - rf(0.58)) * i / (m - 1) for i in range(m)]
        for i in range(m - 1):
            ops.append(("add", Cone(P[i], P[i + 1], rs[i], rs[i + 1]), 0.05))
        ax = _n(P[-1] - P[-2])
        if cattail:  # brown velvet head just below the tip, a bare spike above
            h0 = P[-1] - ax * (1.3 + 0.2 * (j % 2))
            hl = 2.0 + 0.4 * rng.uniform()
            ops.append(("add", Cone(h0 - ax * hl, h0 - ax * 0.25, rf(0.72), rf(0.7)), 0.1))
            ops.append(("add", Cone(h0 - ax * 0.3, h0, rf(0.6), rf(0.3)), 0.08))  # rounded shoulder
            ops.append(("add", Cone(h0, h0 + ax * 1.3, rf(0.3), rf(0.3)), 0.05))
        # sheathing leaves from the stem foot
        for kk in range(2 if j < 4 else 1):
            a = rng.uniform(0, 2 * math.pi) if kk else math.atan2(dy, dx) + 0.6
            o = np.array([math.cos(a), math.sin(a), 0.0])
            rad = np.array([c[0], c[1], 0.0]) / np.linalg.norm(c[:2])
            if o @ rad > 0.0:  # keep the leaves over the base: swing outward ones round
                o = _n(o - rad * (o @ rad + 0.2))
            ll = rng.uniform(5.5, 8.0)
            droop = kk == 1 and j in (0, 3)
            zz = np.array([0, 0, 1.0])
            lp = [b0, b0 + zz * ll * 0.35 + o * 0.15, b0 + zz * ll * 0.68 + o * ll * 0.2,
                  b0 + zz * ll * (0.62 if droop else 0.9) + o * ll * (0.5 if droop else 0.38)]
            if droop:  # bent over, tip hanging
                lp.append(lp[-1] + o * ll * 0.15 - zz * ll * 0.22)
            for q in lp:  # stay over the base
                rq = np.linalg.norm(q[:2])
                if rq > 10.6:
                    q[:2] *= 10.6 / rq
            ops += _blade_ops(lp, rf(0.75), rf(0.3), t_leaf, face=o)
    return ops


# ------------------------------------------------------------------ model
def build(seed=313):
    global HEAD_TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.11, 0.115))  # FDM: coarser scales need no finer grid
    Z = lambda x, y, z: np.array([x, y, H + z], float)
    g = H + 0.05
    ops = []
    lean = rot_matrix(14, 0, 0)
    pc = Z(0, 0.9, 13.8)
    tor = lambda q: pc + lean @ np.asarray(q, float)
    # ---- torso: broad, deep chest, leaning forward a little
    ops += [("add", Ellipsoid(tor((0, 0, 0)), (2.9, 2.3, 2.2), lean), 0.0),  # pelvis
            ("add", Ellipsoid(tor((0, -0.35, 3.0)), (2.75, 2.25, 2.4), lean), 1.3),  # belly
            ("add", Ellipsoid(tor((0, -0.3, 6.5)), (3.55, 2.6, 2.8), lean), 1.4),  # chest
            ("add", Ellipsoid(tor((0, 0.9, 7.3)), (3.3, 2.0, 2.4), lean), 1.2)]  # upper back
    sh = {sx: tor((sx * 3.9, 0.1, 8.0)) for sx in (-1, 1)}
    for sx in (-1, 1):
        ops.append(("add", Sphere(sh[sx], 1.55), 1.0))  # shoulders
        ops.append(("add", Ellipsoid(tor((sx * 1.7, -2.1, 7.0)), (1.65, 0.8, 1.35), lean @ rot_matrix(10, 0, sx * 14)), 0.8))  # pectorals
    neck0 = tor((0, -0.2, 9.0))
    hc = Z(0.2, -3.4, 27.4)
    hR = rot_matrix(-6, 0, 8)
    neck1 = hc + hR @ np.array([0, 1.4, -0.6])
    ops.append(("add", Cone(neck0, neck1, 1.95, 1.55), 0.9))
    hb, hinfo = head_ops(hc, hR)
    ops += hb
    # ---- legs: plantigrade, left foot leading
    legs = {1: [tor((2.15, 0.1, -0.4)), Z(2.9, -2.4, 7.8), Z(3.0, -1.4, 2.0)],
            -1: [tor((-2.15, 0.1, -0.4)), Z(-2.9, 0.6, 7.6), Z(-3.1, 2.4, 2.0)]}
    fwd = {1: (0.12, -1.0, 0), -1: (-0.18, -1.0, 0)}
    post = []
    for sx, J in legs.items():
        ops += leg_ops(J, sx)
        b_, c_ = foot_ops(J[2], fwd[sx], g, s=1.0)
        ops += b_
        post += c_
    # ---- tail: thick at the root, sweeping back and curling round to its left on the base
    tail_ctrl = [tor((0, 1.9, -0.6)), Z(0.3, 5.2, 9.6), Z(1.4, 7.6, 4.6), Z(3.4, 8.6, 1.45), Z(6.2, 7.6, 1.0), Z(8.3, 5.0, 0.95), Z(8.9, 2.2, 0.9)]
    tail_pts = catmull(tail_ctrl, 6)
    n = len(tail_pts)
    tr = [max(2.1 * (1 - i / (n - 1)) ** 0.85, config.r_haft(0.0) + 0.1) for i in range(n)]
    for i in range(n - 1):
        ops.append(("add", Cone(tail_pts[i], tail_pts[i + 1], tr[i], tr[i + 1]), 0.6 if i < 4 else 0.15))
    # ---- arms: right hand cocks the club back over the shoulder, left forearm braced behind the shield
    arms = {-1: [sh[-1], Z(-6.8, 0.2, 16.4), Z(-6.4, -2.6, 19.4)],
            1: [sh[1], Z(6.6, -1.2, 16.6), Z(4.2, -4.1, 16.0)]}
    for sx, J in arms.items():
        ops += arm_ops(J, np.array([0.0, -1.0, 0.3]))
    # club grip: the hand's body goes in before the skin pass so it is scaled too
    el_r, wr_r = arms[-1][1], arms[-1][2]
    ax_c = _n(np.array([0.18, 0.62, 0.77]))
    o_r = _n(np.array([-1.0, -0.3, 0.2]) - ax_c * (np.array([-1.0, -0.3, 0.2]) @ ax_c))
    rh = config.r_haft(0.62)
    grip_c = wr_r + _n(wr_r - el_r) * 0.9 - o_r * (rh + 0.55)
    hops, hpost = club_grip(grip_c, ax_c, o_r, rh)
    ops += hops
    post += hpost
    f = field_from_ops(ops, h, pad=2.5)
    # ---- regional scales, laid out in the frame of the body axis
    L_tail = np.r_[0.0, np.cumsum(np.linalg.norm(np.diff(tail_pts, axis=0), axis=1))]

    def R_fn(s_, s_root):
        if s_ < s_root:
            return 2.6
        return float(np.interp(s_ - s_root, L_tail, tr))

    def pitch_fn(s_, s_root, R_):
        if s_ < s_root:
            return lerp(0.72, 1.0, float(_smoothstep(-0.5, 1.0, s_ - s_neck_est)))
        return float(np.clip(0.5 * R_, 0.42, 1.0)) * config.fdm_pick(1.0, 1.25)

    spine_ctrl = [neck1, lerp(neck0, neck1, 0.5), neck0, tor((0, 0.3, 6.5)), tor((0, 0.15, 3.2)), tor((0, 0.6, 0.4))]
    s_neck_est = float(np.sum(np.linalg.norm(np.diff(np.array(spine_ctrl[:3]), axis=0), axis=1))) + 0.6
    sp = Spine(spine_ctrl + tail_ctrl, len(tail_ctrl), R_fn, lean @ np.array([0, 1.0, 0]), pitch_fn)
    sp.s_neck = sp.s_of(lerp(neck0, tor((0, 0.3, 6.5)), 0.4))
    limb_caps = [(legs[sx][0] + np.array([sx * 0.6, 0, -0.6]), legs[sx][1], 2.0) for sx in (-1, 1)] \
        + [(legs[sx][1], legs[sx][2], 1.6) for sx in (-1, 1)] \
        + [(legs[sx][2], legs[sx][2] + _n(np.array([*fwd[sx][:2], 0.0])) * 3.5 + np.array([0, 0, -1.2]), 1.6) for sx in (-1, 1)] \
        + [(arms[sx][0] + _n(arms[sx][1] - arms[sx][0]) * 0.8, arms[sx][1], 1.5) for sx in (-1, 1)] \
        + [(arms[sx][1], arms[sx][2], 1.2) for sx in (-1, 1)]
    head_cap = [hinfo["head"]]
    fine = [hinfo["head"]] + [(legs[sx][2] + np.array([0, 0, 1.0]), legs[sx][2] + _n(np.array([*fwd[sx][:2], 0.0])) * 4.0 + np.array([0, 0, -1.5]), 1.5) for sx in (-1, 1)] \
        + [(lerp(arms[sx][1], arms[sx][2], 0.75), arms[sx][2] + _n(arms[sx][2] - arms[sx][1]) * 2.0, 1.0) for sx in (-1, 1)] \
        + [(tail_pts[int(n * 0.8)], tail_pts[-1], 1.2)]
    scale_pass(f, sp, lambda X: capsule_w(X, limb_caps), lambda X: capsule_w(X, head_cap), lambda X: capsule_w(X, fine), seed)
    head_details(f, hc, hR)
    for op, p, k in post:
        f.apply(p, op, k)
    # ---- crest: keeled scutes standing out of the dorsal midline, tallest and backswept on the nape and
    # neck, low down the back, then a double row along the tail that merges into one on the last third
    rng = np.random.default_rng(seed + 11)
    t_bl = config.fdm_pick(0.82, 1.08)

    crest = []  # placed first, added after: a scute leaning back over the next station would catch its ray

    def crest_scute(q, outw, tg, hh, step, lat, lean_b):
        crest.append((q, outw, tg, hh, step, lat, lean_b))

    def add_scute(q, outw, tg, hh, step, lat, lean_b):
        tip = q + _n(outw + tg * lean_b) * hh + lat * rng.uniform(-0.06, 0.06)
        r0 = step * 0.5 + 0.28 * hh
        t0 = config.fdm_pick(0.95, 1.2) + 0.06 * min(hh, 1.6)
        f.add(Scute(q - outw * 0.45 - tg * step * 0.1, tip, r0, config.fdm_pick(0.36, 0.5), t0, t_bl, t_bl,
                    side=tg + lat * rng.uniform(-0.1, 0.1), rr=0.1), k=0.18)
        if not config.FDM and hh > 0.9:  # growth striations down each face of the taller scutes
            for sg in (-1, 1):
                for o in (-0.22, 0.2):
                    a0 = q + outw * 0.15 + tg * (o * step) + lat * sg * (t0 * 0.42)
                    f.sub(Cone(a0, lerp(a0, tip, 0.7) + lat * sg * (-0.12), 0.06), k=0.02)
    sig_s = 0.5
    while True:  # neck and back: one per osteoderm row, on the midline
        s_ = float(np.interp(sig_s, sp.sig, sp.S))
        if s_ > sp.s_root - 0.3:
            break
        i = int(np.searchsorted(sp.S, s_))
        p, tg, outw, lat = sp.P[i], sp.T[i], sp.D[i], sp.L[i]
        u = s_ / sp.s_root
        q = f.surface_point(p, outw, t_max=5.0)
        if q is not None and s_ > 0.25:
            hh = float(np.interp(u, (0.0, 0.12, 0.3, 0.5, 1.0), (0.95, 1.3, 1.05, 0.8, 0.7))) * (1 + rng.uniform(-0.1, 0.1))
            crest_scute(q, outw, tg, hh, sp.ps[i], lat, 0.45 + 0.35 * u)
        sig_s += 1.0
    n_col = config.fdm_pick(14, 10)
    s_end = sp.S[-1]
    while True:  # tail: paired, on the two dorsal-most columns, merging into one row
        s_ = float(np.interp(sig_s, sp.sig, sp.S))
        if s_ > s_end - 1.5:
            break
        i = int(np.searchsorted(sp.S, s_))
        p, tg, D_, L_ = sp.P[i], sp.T[i], sp.D[i], sp.L[i]
        u = (s_ - sp.s_root) / (s_end - sp.s_root)
        if sp.R[i] < config.fdm_pick(0.7, 0.85):
            break
        hh = float(np.interp(u, (0.0, 0.15, 0.5, 1.0), (0.9, 1.2, 0.85, 0.55))) * (1 + rng.uniform(-0.08, 0.08))
        sides = (0.0,) if u > 0.45 else (-1.0, 1.0)
        for sg in sides:
            ang = sg * math.pi / n_col
            d = _n(math.cos(ang) * D_ + math.sin(ang) * L_)
            q = f.surface_point(p, d, t_max=5.0)
            if q is None:
                continue
            outw = _n(D_ + d * 0.6)
            crest_scute(q, outw, tg, hh * (0.85 if sg else 1.0), sp.ps[i], _n(np.cross(tg, outw)), 0.6 + 0.3 * u)
        sig_s += 1.0
    for c_ in crest:
        add_scute(*c_)
    # nuchal shield: two pairs of big keeled osteoderms on the back of the neck
    for sg in (-1, 1):
        for j, sv in enumerate((0.45, 0.85)):
            s_ = sp.s_neck * sv + 0.2
            i = int(np.searchsorted(sp.S, s_))
            p, tg, D_, L_ = sp.P[i], sp.T[i], sp.D[i], sp.L[i]
            d = _n(D_ + L_ * sg * 0.55)
            q = f.surface_point(p, d, t_max=5.0)
            if q is None:
                continue
            Mo = np.stack([_n(np.cross(tg, d)), d, tg], 1)
            sz = 0.6 - 0.1 * j
            f.add(Ellipsoid(q - d * 0.12, (sz, 0.3, sz * 1.1), Mo), k=0.12)
            f.add(Ellipsoid(q + d * 0.08 + tg * 0.1, (config.fdm_pick(0.2, 0.32), 0.22, sz * 0.85), Mo), k=0.1)  # keel
    # ---- hands and the club
    B = grip_c - ax_c * 2.3
    grip, tip = toothed_club(f, B, ax_c, (1.0, -0.2, 0.1), length=12.0, seed=seed)
    # hide wrap on the club forearm
    e0, e1 = arms[-1][1], arms[-1][2]
    axw = _n(e1 - e0)
    uu = _n(np.cross(axw, (0.2, 0.3, 1.0)))
    vv = np.cross(axw, uu)
    for t in (0.55, 0.78):
        c0 = lerp(e0, e1, t)
        rg = rays_points(f, [(c0, math.cos(a) * uu + math.sin(a) * vv) for a in np.radians(np.arange(0, 360, 30))], t_max=3.0)
        if len(rg) > 6:
            strap(f, rg, 0.9, 0.35, closed=True)
    # shield on the left forearm; the clawed hand closes on the strap behind it
    el, wr = arms[1][1], arms[1][2]
    fa = _n(wr - el)
    hl = OpList()
    _hand(hl, wr, fa, np.array([0, 1.0, 0.0]), s=1.25, spread=10.0, curl=38.0, talon=0.9, thumb_curl=30.0)
    for op, p, k in hl.ops:
        f.apply(p, op, k)
    sh_c = lerp(el, wr, 0.55) + np.array([0.3, -2.4, 0.9])
    back = turtle_shield(f, sh_c, (0.32, -1.0, 0.08), (0.05, 0.1, 1.0), seed=seed)
    tube(f, [lerp(el, wr, 0.3) - np.array([0, 0.5, 0]), back + np.array([0, 0.2, 0])], 0.6, k=0.25)  # strap to the forearm
    # ---- hide loincloth on a rope belt, necklace of teeth and beads
    belt_c = tor((0, 0.0, 1.1))
    belt = rays_points(f, [(belt_c, (math.cos(a), math.sin(a), 0.0)) for a in np.radians(np.arange(0, 360, 12))], off=-0.05, t_max=7.0)
    th = config.fdm_pick(0.9, 1.3)
    # front flap: a hide sheet falling from under the belt in soft folds to a ragged, tongued hem
    ftop = f.surface_point(belt_c + np.array([0, 0, -0.4]), (0, -1.0, 0), t_max=7.0)
    hide = []
    if ftop is not None:
        hide.append(_flap(ftop + np.array([0, -0.05, 0]), np.array([1.0, 0, 0]), np.array([0, -1.0, 0]), 4.9, 1.55, 2.05, th,
                          config.fdm_pick(0.32, 0.25), 2.2, seed + 7, cup=0.07, lean=0.12, jag=config.fdm_pick(0.45, 0.3)))
    # rear flap over the right buttock, beside the tail root
    rtop = f.surface_point(belt_c + np.array([-1.5, 0, -0.4]), _n((-0.45, 1.0, 0)), t_max=7.0)
    if rtop is not None:
        hide.append(_flap(rtop, _n((1.0, 0.45, 0)), _n((-0.45, 1.0, 0)), 3.9, 1.0, 1.3, th,
                          config.fdm_pick(0.28, 0.22), 1.6, seed + 9, cup=0.12, lean=0.18, jag=config.fdm_pick(0.4, 0.3)))
    for hd in hide:
        f.add(hd, k=0.12)
    if not config.FDM:  # stitched hide: a row of thong stitches down the front flap's left edge
        for j in range(5):
            q = f.surface_point(ftop + np.array([1.25, -1.5, -0.6 - 0.75 * j]), (0, -1.0, 0), t_max=3.0) if ftop is not None else None
            if q is not None:
                f.add(Ellipsoid(q, (0.14, 0.12, 0.3), _basis((0, 0, 1), (0, -1, 0))), k=0.03)
    loop = [p for p, _n_ in belt] + [belt[0][0]]
    for op, p, k in rope_ops(loop, config.fdm_pick(0.42, 0.6), twist=3.2):
        f.apply(p, op, k)
    kn = f.surface_point(belt_c, (-0.6, -1.0, 0))
    if kn is not None:
        f.add(Sphere(kn + _n((-0.6, -1.0, 0)) * 0.3, 0.75), k=0.15)
        for dx in (-0.35, 0.35):
            for op, p, k in rope_ops([kn + np.array([dx, -0.3, -0.3]), kn + np.array([dx * 1.5, -0.65, -2.8])], config.r_feature(0.36)):
                f.apply(p, op, k)
    neck_c = lerp(neck0, neck1, 0.15)
    nl = rays_points(f, [(neck_c, _n((math.cos(a) * 1.0, -0.2 + math.sin(a) * 0.95, -0.5 + 0.2 * math.sin(a))))
                         for a in np.radians(np.arange(195, 346, 10))], off=0.1, t_max=6.0)
    if len(nl) > 2:
        for op, p, k in rope_ops([p for p, _n_ in nl], config.fdm_pick(0.32, 0.55), twist=3.0):
            f.apply(p, op, k)
        mid = len(nl) // 2
        for i, (p, nv) in enumerate(nl[1:-1], start=1):
            down = _n(np.array([0, 0, -1.0]) + nv * 0.6)
            if (i - mid) % 3:  # beads, two between each tooth
                f.add(Sphere(p + nv * 0.12 + down * 0.15, config.r_feature(0.34)), k=0.04)
                continue
            ln = 0.9 + 0.25 * ((i * 7) % 3) / 2 + (0.4 if i == mid else 0.0)
            m1 = p + down * ln * 0.55 + nv * 0.12
            t1 = m1 + _n(down + nv * 0.7) * ln * 0.5
            f.add(Cone(p + down * 0.1, m1, config.r_feature(0.42), config.r_feature(0.33)), k=0.04)
            f.add(Cone(m1, t1, config.r_feature(0.33), _tip(0.18)), k=0.02)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    top = f.surface_point(hc + hR @ np.array([0, 0.5, 0.25]), (0, 0, 1))
    HEAD_TOP = float(top[2] - H) if top is not None else None
    m_body = f.to_manifold()
    # ---- ground: a clump of reeds and cattails, a fish skeleton, pebbles
    gops = reed_clump_ops(np.array([-7.3, 5.6]), H, seed)
    rng = np.random.default_rng(seed)
    # fish skeleton: skull, spine, ribs, tail fin
    f0, f1 = np.array([2.4, -8.6, H + 0.35]), np.array([7.6, -6.2, H + 0.35])
    fd = _n(f1 - f0)
    fs = np.cross((0, 0, 1.0), fd)
    gops.append(("add", Ellipsoid(f0 - fd * 0.4 + np.array([0, 0, 0.15]), (1.1, 0.75, 0.55), _basis(fd, (0, 0, 1))), 0.15))  # skull
    gops.append(("add", Cone(f0, f1, config.r_feature(0.33)), 0.1))
    for t in np.linspace(0.15, 0.7, 5):
        p = lerp(f0, f1, t)
        for sg in (-1, 1):
            gops.append(("add", Cone(p, p + fs * sg * (1.2 - 0.6 * t) - fd * 0.35 + np.array([0, 0, -0.1]), config.r_feature(0.3)), 0.05))
    for sg in (-1, 1):
        gops.append(("add", FlatCone(f1, f1 + fd * 1.3 + fs * sg * 0.75, 0.4, 0.35, config.fdm_pick(0.72, 1.0), side=(0, 0, 1.0), rr=0.15), 0.1))
    for (x, y, r) in [(-9.0, -5.2, 0.9), (-8.0, -7.0, 0.6), (9.4, -3.4, 0.7), (1.0, 9.8, 0.75), (-3.8, -9.6, 0.6)]:
        gops.append(("add", Ellipsoid((x, y, H - 0.1), (r, r * 0.85, r * 0.6), rot_matrix(0, 0, x * 13)), 0.2))
    gf = field_from_ops(gops, config.vox(0.12), pad=0.8)
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(gf.grid()[2], gf.d.shape)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    INFO["club_tip"] = tip
    return base + gf.to_manifold() + m_body


def measure_height(m):
    """Crown of the head above the base top (crest spines excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, INFO, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/lizardfolk.py",
#  "items": [
#   {"id": "detail:lizardfolk", "name": "Lizardfolk", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/lizardfolk.jpg", "hp": 22, "armor_class": 13, "challenge": 0.5, "stat_block": "Lizardfolk (SRD 5.1)", "engraved": "HP 22",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning", "piercing"],
#     "environment": ["forest", "jungle", "swamp"],
#     "features": ["claws", "crest", "loincloth", "scales", "tail"],
#     "gear": ["fish skeleton", "necklace", "reed bed", "rope belt", "turtle shell shield"],
#     "pose": ["striding"],
#     "race": ["lizardfolk"],
#     "role": ["warrior"],
#     "weapons": ["club"]}}
#  ]}
# ///
