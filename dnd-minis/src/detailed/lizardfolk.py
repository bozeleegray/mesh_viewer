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

from scipy.spatial import cKDTree
import numpy as np

from detailed.biped import lerp
from detailed.canine import FlatCone, _basis, _n, _smoothstep, _tip
from detailed.ghoul import _Seg
from detailed.kobold import catmull
from detailkit import config
from detailkit import rustmodel
from detailkit.sdf import Box, Cone, Ellipsoid, Func, Sphere, rot_matrix

META = {"name": "Lizardfolk", "diam": 25.0, "size": "M", "height": 31.0, "color": (112, 136, 96)}
TAGS = {"category": "monster", "race": "lizardfolk", "creature_type": "humanoid", "role": "warrior",
        "weapons": ["club"], "gear": ["turtle shell shield", "necklace", "rope belt", "reed bed", "fish skeleton"],
        "armor": "none", "features": ["loincloth", "scales", "claws", "tail", "crest"],
        "pose": "striding"}
INFO = {}


def build():
    return rustmodel.build("lizardfolk", INFO)  # dnd-models/src/models/lizardfolk.rs


# used by other Python models

def _perp(v, e):
    v = np.asarray(v, float)
    return _n(v - e * (v @ e))


def rot_axis(v, ax, deg):
    """Rodrigues rotation of v about the unit axis ax by deg."""
    t = math.radians(deg)
    v = np.asarray(v, float)
    return v * math.cos(t) + np.cross(ax, v) * math.sin(t) + ax * (ax @ v) * (1 - math.cos(t))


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


def measure_height(m):
    """Crown of the head above the base top (crest spines excluded)."""
    return INFO["head_top"]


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
