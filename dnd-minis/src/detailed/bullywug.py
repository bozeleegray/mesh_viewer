"""Bullywug, Medium, 25 mm base: a squat frog-folk warrior standing guard in the shallows, a crude
hafted spear planted butt-down at its right side and a hide-and-wicker shield raised on its left arm.

Realism pass: the skin is now a toad's, displaced into the surface instead of stuck-on balls. A
jittered, domain-warped Voronoi pass lays low, flattened warts of very mixed sizes sunk into the skin
(a faint moat round each), densest and largest over the back, head and the outer limbs, thinning down
the flanks, with smaller warts and fine granules between them and a low lumpy swell under it all; the
pale belly, throat and vocal sac carry only fine granules, the eyes, lips and tympana stay clean.
Elongated kidney-shaped parotoid glands with pores sit behind the eyes, and broken, tapering
dorsolateral folds run from them down the back to the hips. Limbs are seamless swept elliptical
sections (a heavy thigh bellying a third of the way down, a calf belly behind the shin, a slim
forearm) instead of cone chains with ball joints.

Body: a pot-bellied, hunch-shouldered trunk on bent frog legs (heavy thighs splayed out and forward, the
knees out over the feet, the shanks folding back to long tarsi) ending in long webbed feet: four splayed,
tapering two-jointed toes with flattened adhesive disc pads, an inner metatarsal tubercle and scalloped
webbing between the toes lying on the mud. A small back hump, shoulder blades and a sacral bump. Arms:
the right hand wrapped round the spear shaft at chest height, the left gripping the shield's handle bar,
the shield also strapped to the forearm.

Head: wide, flat and frog-like, set straight onto the shoulders with no neck. A broad, rounded snout and
a wide toad mouth: a fine lip line running right round the front under an overhanging upper lip, nearly
straight across the snout and curving down behind the eyes to fleshy mouth corners, the lower jaw set
back under it, and an inflated vocal sac bulging under the chin. Bulging eyes on raised turrets with a
heavy upper lid, a thin lower lid and a horizontal pupil; nostrils on raised rims at the snout tip; a big
rimmed tympanum disc behind each eye under a supratympanic fold.

Gear: a twisted rope belt with a knot, a hide loincloth hanging in soft pipe folds to a ragged hem in
front and a shorter flap behind, a woven-reed baldric from the right shoulder to the left hip with a
hanging bone charm, the spear (`kobold.forged_spear`: crooked shaft, grain, knots, rawhide lashing,
forged leaf blade), and a round shield of hide stretched over a wicker frame: a slightly irregular
outline, the hide domed and sagging between six unevenly spaced spokes that show through it as ridges,
bound to a withy rim by thongs wrapped over it at uneven intervals, a stitched patch, and a scallop shell
lashed on off-centre as the boss; on its back the wicker spokes and a handle bar on two posts. Earth
base: a reed and cattail clump on a mud hummock (`lizardfolk.reed_clump_ops`), a notched lily pad with
radial veins, a snail shell, pebbles.

Engraved HP 11 (SRD 5.1 Bullywug).

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.ndimage import gaussian_filter
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, field_from_ops, frame, rot_matrix
from detailed.biped import grip_ops, lerp, rays_points, rope_ops, strap, tube
from detailed.canine import _basis, _n, _smoothstep
from detailed.ghoul import _flap, _Seg
from detailed.giant_frog import _rcyl, _torus
from detailed.kobold import catmull, forged_spear
from detailed.lizardfolk import reed_clump_ops
from detailed.membrane import membrane_ops, polyline

META = {"name": "Bullywug", "diam": 25.0, "size": "M", "height": 21.0, "color": (110, 138, 84)}
TAGS = {"category": "monster", "race": "bullywug", "creature_type": "humanoid", "role": "warrior",
        "weapons": ["spear"], "gear": ["hide shield", "scallop shell", "rope belt", "baldric", "bone charm",
                                       "reed bed", "lily pad", "snail shell"],
        "armor": "none", "features": ["loincloth", "warts", "parotoid glands", "webbed feet", "bulging eyes",
                                      "throat sac", "wide mouth", "tympanum"],
        "pose": "standing guard"}

INFO = {}


def _rf(r):
    return config.r_feature(r)


# ------------------------------------------------------------------ limbs
def _leg_ops(hip, knee, ankle, disp, amp):
    """Frog leg as swept elliptical sections: a heavy thigh splayed out and forward to the knee, bellying a
    third of the way down; the shank folding back to the ankle with a calf belly behind the shin; a low
    kneecap. Consecutive sections close in ellipsoidal caps, so the joints need no balls."""
    th = knee - hip
    sh = ankle - knee
    ops = [("add", Displace(_Seg(hip, knee, (0, -0.3, 1.0), [(0.0, 1.55, 1.6, 0.0), (0.35, 1.65, 1.8, 0.15),
                                                             (0.7, 1.22, 1.28, 0.06), (1.0, 0.9, 0.92, 0.0)]), disp, amp), 0.6),
           ("add", Displace(_Seg(knee, ankle, (0, -1.0, -0.6), [(0.0, 0.92, 0.95, 0.0), (0.3, 0.98, 1.12, -0.2),
                                                               (0.7, 0.72, 0.76, -0.06), (1.0, 0.6, 0.6, 0.0)]), disp, amp), 0.4)]
    kf = _n(np.cross(np.cross(th, sh), th))  # kneecap faces away from the fold
    if kf @ (sh - th) > 0:
        kf = -kf
    ops.append(("add", Ellipsoid(knee + kf * 0.45, (0.7, 0.55, 0.75), _basis(th, kf)), 0.35))
    # outer thigh muscle: a long low mass along the outside of the thigh
    out = _n(np.array([np.sign(hip[0] + 1e-9), 0.0, 0.3]))
    ops.append(("add", Displace(Ellipsoid(lerp(hip, knee, 0.42) + out * 0.55, (1.0, 0.9, 1.7), _basis(th, out)), disp, amp), 0.6))
    return ops


def _webbed_foot(ops, ankle, fwd, g, s=1.0):
    """Long webbed frog foot from the ankle: a tarsus down to the heel, a sole, an inner metatarsal
    tubercle, four splayed, tapering two-jointed toes with flattened adhesive disc pads, and scalloped
    webbing between them lying on the ground."""
    fw = _n(np.array([fwd[0], fwd[1], 0.0]))
    sd = np.cross(fw, (0, 0, 1.0))
    up = np.array([0, 0, 1.0])
    a = np.asarray(ankle, float)
    inner = -np.sign(a[0]) * np.array([1.0, 0, 0])
    heel = np.array([a[0], a[1], g + 0.55]) - fw * 0.2
    ball = np.array([a[0], a[1], g + 0.45]) + fw * 1.7 * s
    ops.append(("add", _Seg(a, heel, fw, [(0.0, 0.62, 0.62, 0.0), (1.0, 0.55, 0.5, 0.0)]), 0.3))
    ops.append(("add", Ellipsoid(lerp(heel, ball, 0.5), np.array([0.92, 1.45, 0.45]) * s, _basis(up, fw)), 0.35))  # sole
    tub = lerp(heel, ball, 0.55) + inner * 0.75 * s + np.array([0, 0, -0.05])
    ops.append(("add", Ellipsoid(tub, (0.42, 0.62, 0.32), _basis(up, fw)), 0.15))  # inner metatarsal tubercle
    toes = []
    r = config.fdm_pick(0.34, 0.5) * s
    pr = config.fdm_pick(0.44, 0.58) * s
    for j, (ang, ln) in enumerate(((-44.0, 2.2), (-15.0, 2.9), (13.0, 3.2), (39.0, 2.5))):
        t = math.radians(ang)
        dv = _n(fw * math.cos(t) + sd * math.sin(t))
        ln *= s
        p0 = ball + dv * 0.3
        k1 = p0 + dv * ln * 0.55 + up * 0.1
        tip = p0 + dv * ln - up * 0.12
        ops.append(("add", _Seg(p0, k1, up, [(0.0, r * 1.3, r * 1.05, 0.0), (0.5, r * 1.02, r * 0.88, 0.0),
                                            (1.0, r * 1.0, r * 0.9, 0.02)]), 0.12))
        ops.append(("add", _Seg(k1, tip, up, [(0.0, r * 0.98, r * 0.88, 0.0), (1.0, r * 0.8, r * 0.72, 0.0)]), 0.06))
        ops.append(("add", Ellipsoid(tip + dv * 0.15 - up * 0.04, (pr, pr * 1.08, pr * 0.55), _basis(up, dv)), 0.07))  # disc pad
        toes.append([p0, k1, tip])
    t_web = config.fdm_pick(0.6, 1.0)
    for A, B in zip(toes[:-1], toes[1:]):
        ops += membrane_ops(polyline([q - up * 0.1 for q in A]), polyline([q - up * 0.1 for q in B]),
                            t_web, nu=8, nv=4, scallop=config.fdm_pick(0.4, 0.32), sag=0.0, hint=(0, 0, 1))
    return ops


def _arm_ops(sh, el, wr, disp, amp):
    """Lean arm as swept elliptical sections: a deltoid-capped upper arm, a forearm swelling below the
    elbow and slimming to the wrist."""
    fr = (0, -1.0, 0.2)
    ops = [("add", Displace(_Seg(sh, el, fr, [(0.0, 1.0, 1.0, 0.0), (0.3, 0.92, 0.96, 0.06), (1.0, 0.64, 0.66, 0.0)]),
                            disp, amp), 0.45),
           ("add", Displace(_Seg(el, wr, fr, [(0.0, 0.66, 0.68, 0.0), (0.3, 0.76, 0.72, 0.04), (1.0, 0.5, 0.45, 0.0)]),
                            disp, amp), 0.3)]
    ops.append(("add", Ellipsoid(sh + _n(el - sh) * 0.35, (1.05, 0.95, 1.05), _basis(el - sh, (0, -1, 0))), 0.4))  # deltoid
    return ops


# ------------------------------------------------------------------ shield
def hide_shield(f, c, nrm, up, R=4.1, seed=0):
    """Round hide-and-wicker shield centred at c facing nrm: hide stretched over a wicker frame, domed
    and sagging between six unevenly spaced spokes that ridge it, a slightly irregular outline bound to a
    withy rim by thongs wrapped over it at uneven intervals, a stitched patch, a scallop-shell boss lashed
    on off-centre; on the back the spokes and a handle bar on two posts. Returns the handle centre and axis."""
    rng = np.random.default_rng(seed + 31)
    n = _n(nrm)
    u = _n(np.asarray(up, float) - n * (np.asarray(up, float) @ n))
    v = np.cross(n, u)
    th = config.fdm_pick(0.5, 0.6)  # hide half thickness
    dome = 0.6
    ph = rng.uniform(0, 2 * math.pi, 3)
    spokes = np.array([2 * math.pi * j / 6 + 0.3 + rng.uniform(-0.18, 0.18) for j in range(6)])
    rid, sag = config.fdm_pick((0.2, 0.22), (0.25, 0.2))

    def Rof(phi):
        return R * (1 + 0.035 * np.sin(3 * phi + ph[0]) + 0.025 * np.sin(5 * phi + ph[1]) + 0.012 * np.sin(8 * phi + ph[2]))

    def zs_of(r, phi):
        q = np.clip(r / Rof(phi), 0.0, 1.0)
        dp = np.full(np.shape(r), 1e3)
        for s_ in spokes:
            dph = phi - s_
            al = r * np.cos(dph)
            dp = np.minimum(dp, np.where(al > 0, np.abs(r * np.sin(dph)), r))
        ridge = rid * np.exp(-(dp / 0.38) ** 2) * _smoothstep(0.1, 0.3, q)
        sg = sag * np.sin(math.pi * q) * (1 - np.exp(-(dp / 1.0) ** 2))
        return dome * (1 - q * q) + ridge - sg

    def fn(X, Y, Z):
        px, py, pz = X - c[0], Y - c[1], Z - c[2]
        x = px * u[0] + py * u[1] + pz * u[2]
        y = px * v[0] + py * v[1] + pz * v[2]
        z = px * n[0] + py * n[1] + pz * n[2]
        r = np.sqrt(x * x + y * y) + 1e-9
        phi = np.arctan2(y, x)
        zs = zs_of(r, phi)
        dslab = np.abs(z - zs) / 1.15 - th
        dr = r - Rof(phi)
        rr = th * 0.8
        q1, q2 = dslab + rr, dr + rr
        return np.sqrt(np.maximum(q1, 0) ** 2 + np.maximum(q2, 0) ** 2) + np.minimum(np.maximum(q1, q2), 0) - rr

    e = R * 1.1 + dome + 1.5
    hide = Func(fn, c - e, c + e)
    f.add(hide if config.FDM else Displace(hide, lambda X, Y, Z, nz=Noise3(0.55, seed + 33), nw=Noise3(1.4, seed + 35): 0.035 * nz(X, Y, Z) + 0.06 * nw(X, Y, Z), 0.1), k=0.0)
    L = lambda r, phi, z: c + r * (math.cos(phi) * u + math.sin(phi) * v) + n * z  # noqa: E731
    # withy rim: a bundle of withies round the edge, thickness varying a little
    rm = config.fdm_pick(0.58, 0.72)
    rim = []
    for phi in np.linspace(0, 2 * math.pi, 61):
        rim.append(L(float(Rof(phi)) - 0.12, phi, -0.05))
    nz_r = Noise3(1.2, seed + 34)
    rr_ = [rm * (1 + 0.12 * float(nz_r(*p))) for p in rim]
    rr_[-1] = rr_[0]
    tube(f, rim, rr_, k=0.12)
    # thongs wrapped over the rim at uneven intervals, hugging it and slanting as they wrap
    rt = config.fdm_pick(_rf(0.15), 0.5)
    a = rng.uniform(0, 0.4)
    while a < 2 * math.pi - 0.25:
        pts = []
        for i, ga in enumerate(np.linspace(-1.75, 1.75, 9)):  # round the rim's cross-section, front to back
            ai = a + 0.12 * i / 8
            Ra = float(Rof(ai)) - 0.12
            rr = rm + rt * 0.35
            pts.append(L(Ra + rr * math.sin(ga), ai, -0.05 + rr * math.cos(ga)))
        Ra = float(Rof(a)) - 0.12
        r_in = Ra - rm - 0.35
        pts.insert(0, L(r_in, a - 0.02, float(zs_of(np.array(r_in), np.array(a - 0.02))) + th * 0.55))
        tube(f, pts, rt, k=0.05)
        a += config.fdm_pick(rng.uniform(0.34, 0.6), rng.uniform(0.6, 0.9))
    # stitched hide patch on the lower part of the face
    pa_ph, pa_r = math.pi + 0.35, R * 0.55
    pc = L(pa_r, pa_ph, float(zs_of(np.array(pa_r), np.array(pa_ph))) + th)
    Mp = np.stack([math.cos(pa_ph + 1.2) * u + math.sin(pa_ph + 1.2) * v,
                   np.cross(n, math.cos(pa_ph + 1.2) * u + math.sin(pa_ph + 1.2) * v), n], 1)
    pt_ = config.fdm_pick(0.1, 0.3)
    f.add(Box(pc - n * 0.12, (0.85, 0.65, pt_ + 0.1), 0.2, Mp @ rot_matrix(0, 0, 8)), k=0.15)
    if not config.FDM:
        for sgn in (-1, 1):
            for t in np.linspace(-0.65, 0.65, 5):
                q = pc + Mp @ (rot_matrix(0, 0, 8) @ np.array([t, sgn * 0.68, pt_ - 0.02]))
                f.sub(Cone(q - Mp[:, 1] * 0.14, q + Mp[:, 1] * 0.14, 0.06), k=0.02)
    # scallop-shell boss lashed on a little above and left of centre: a low fan-shaped valve, radial ribs
    # separated by grooves, a scalloped lower edge, two ears at the hinge
    bc = c + u * 0.35 + v * 0.3
    tilt = 0.25
    uu = math.cos(tilt) * u + math.sin(tilt) * v
    vv = np.cross(n, uu)
    base_z = dome + th - 0.15
    hinge = bc - uu * 1.2 + n * base_z
    Ms = np.stack([vv, uu, n], 1)
    sh_c = bc + uu * 0.15 + n * base_z
    ax_s = (1.6, 1.42, 0.62)
    f.add(Ellipsoid(sh_c, ax_s, Ms), k=0.2)
    nr = config.fdm_pick(11, 6)
    for j in range(nr + 1):
        ang = math.radians(-66 + 132 * j / nr)
        d = math.cos(ang) * uu + math.sin(ang) * vv
        gp = []
        for t in np.linspace(0.35, 2.75, 7):
            p = hinge + d * t
            loc = Ms.T @ (p - sh_c)
            zz = ax_s[2] * math.sqrt(max(1 - (loc[0] / ax_s[0]) ** 2 - (loc[1] / ax_s[1]) ** 2, 0.0))
            if zz <= 0.05:
                break
            gp.append(sh_c + Ms[:, 0] * loc[0] + Ms[:, 1] * loc[1] + n * (zz + 0.02))
        if len(gp) > 1:
            if config.FDM:  # FDM: low ribs, mostly sunk into the valve
                if 0 < j < nr:
                    tube(f, [q - n * 0.38 for q in gp], 0.5, k=0.15)
            else:
                tube(f, gp, 0.1, k=0.03, op="sub")  # groove between ribs
    for sg in (-1, 1):  # hinge ears
        f.add(Box(hinge + vv * sg * 0.55 + n * 0.12, (0.45, 0.3, 0.24), 0.12, Ms), k=0.1)
    # lashing: two thongs crossing the hinge to holes in the hide
    for sg in (-1, 1):
        a0 = hinge + vv * sg * 1.05 - uu * 0.25
        sk = config.fdm_pick(0.0, 0.3)  # FDM: the thicker thong pressed down onto the hide and shell
        tube(f, [a0 - n * (0.1 + sk), hinge + uu * 0.25 + n * (0.42 - sk), hinge + vv * -sg * 0.95 + uu * 0.85 + n * (0.05 - sk)],
             rt, k=config.fdm_pick(0.05, 0.12))
    # back: the wicker spokes and a handle bar on two posts
    rs = config.fdm_pick(0.34, 0.5)
    for s_ in spokes:
        pts = [L(rr, s_, float(zs_of(np.array(rr), np.array(s_))) - th - rs * 0.5) for rr in np.linspace(0.3, float(Rof(s_)) - 0.3, 5)]
        tube(f, pts, rs, k=0.1)
    hc = c - n * (th + 1.0)
    for sg in (-1, 1):
        f.add(Cone(c + n * (dome * 0.3) + u * sg * 1.3, hc + u * sg * 1.3, config.r_haft(0.45)), k=0.1)
    f.add(Cone(hc - u * 1.5, hc + u * 1.5, config.r_haft(0.45)), k=0.1)
    return hc, u


# ------------------------------------------------------------------ head
def _head_ops(hc, disp, amp):
    """Wide flat frog head on the shoulders: cranium, broad snout, a lower jaw set back under the lip, an
    inflated vocal sac, eye turrets."""
    P = lambda q: hc + np.asarray(q, float)  # noqa: E731
    ops = [("add", Displace(Ellipsoid(P((0, 0.6, 0.35)), (3.15, 2.8, 1.85)), disp, amp), 1.1),   # cranium
           ("add", Displace(Ellipsoid(P((0, -1.75, 0.05)), (2.75, 1.95, 1.4), rot_matrix(-6, 0, 0)), disp, amp), 0.7),  # snout
           ("add", Ellipsoid(P((0, -0.85, -0.95)), (2.85, 2.4, 1.0)), 0.5),  # lower jaw, set back under the upper lip
           ("add", Ellipsoid(P((0, -1.4, -2.0)), (2.0, 1.6, 1.25), rot_matrix(-12, 0, 0)), 0.35)]  # vocal sac
    for sx in (-1, 1):
        ops.append(("add", Displace(Sphere(P((sx * 1.75, -0.95, 1.7)), 1.28), disp, amp), 0.55))  # eye turret
        ops.append(("add", Ellipsoid(P((sx * 2.6, 0.55, -0.45)), (0.75, 1.1, 0.8)), 0.5))  # jaw hinge / cheek
    return ops


def _head_details(f, hc, rng):
    """Toad mouth (a fine lip line under an overhanging upper lip, curving down at the corners to fleshy
    mouth corners), eyes with lids and horizontal pupils, nostrils on raised rims, rimmed tympana under
    supratympanic folds. Returns the eye centres, lip line points and tympanum centres."""
    P = lambda q: hc + np.asarray(q, float)  # noqa: E731
    up = np.array([0, 0, 1.0])
    # ---- the gape: nearly straight across the snout, curving down behind the eyes to the corners
    lip = []
    for a in np.radians(np.linspace(186, 354, 33)):
        s = abs(math.cos(a))  # 0 at the front, 1 at the sides
        z = -0.32 - 0.12 * s * s - 0.62 * float(_smoothstep(0.72, 1.0, s))
        d = np.array([math.cos(a), math.sin(a), 0.0])
        q = f.surface_point(P((0, -0.4, z)), d, t_max=5.0)
        if q is not None:
            lip.append((q, d))
    pts = [q for q, _d in lip]
    rg = config.fdm_pick(0.13, 0.3)
    # upper lip: a soft rolled overhang just above the line, all along it
    # (FDM: a broad low roll set well back, so the lip above the wider groove stays a solid lip)
    ru, lo_, bk = config.fdm_pick((0.26, 0.2, 0.12), (0.55, 0.45, 0.45))
    for (a_, da), (b_, db) in zip(lip[:-1], lip[1:]):
        if np.linalg.norm(b_ - a_) < 1.2:
            f.add(Cone(a_ + up * lo_ - da * bk, b_ + up * lo_ - db * bk, ru), k=config.fdm_pick(0.18, 0.3))
    go = config.fdm_pick(0.0, 0.18)  # FDM: the wide groove rides higher out of the skin, a shallow lip line
    for (a_, da), (b_, db) in zip(lip[:-1], lip[1:]):
        if np.linalg.norm(b_ - a_) < 1.2:
            f.sub(Cone(a_ + da * go - up * 0.02, b_ + db * go - up * 0.02, rg), k=config.fdm_pick(0.04, 0.1))
    for (q, d) in (lip[0], lip[-1]):  # fleshy mouth corners, the line tucking into a crease
        f.add(Ellipsoid(q + np.array([0, 0.25, -0.22]) - d * 0.12, (0.42, 0.62, 0.42), rot_matrix(-25, 0, 0)), k=0.22)
        f.sub(Sphere(q + np.array([0, -0.05, 0.0]), rg * 1.3), k=0.05)
    eyes = []
    tymps = []
    for sx in (-1, 1):
        # ---- eye: a ball bulging out of the turret, heavy upper lid, thin lower lid, horizontal pupil
        ne = _n(np.array([sx * 0.55, -0.6, 0.6]))
        tc = P((sx * 1.75, -0.95, 1.7))
        ec = tc + ne * 0.55
        f.sub(Sphere(ec + ne * 0.3, 0.98), k=0.1)
        f.add(Sphere(ec, 0.95), k=0.03)
        M = _basis(ne, up)  # columns: across, up, out
        f.add(Ellipsoid(ec + M @ np.array([0, 0.5, 0.2]), (0.95, 0.45, 0.62), M), k=0.12)  # upper lid
        if not config.FDM:
            f.add(Ellipsoid(ec + M @ np.array([0, -0.55, 0.25]), (0.8, 0.22, 0.45), M), k=0.08)  # lower lid
            pc = ec + ne * 0.93
            f.sub(Cone(pc - M[:, 0] * 0.35, pc + M[:, 0] * 0.35, 0.07), k=0.02)  # horizontal pupil
        eyes.append(ec)
        # ---- nostrils on raised rims at the snout tip
        q = f.surface_point(P((sx * 0.45, -2.4, 0.3)), _n((sx * 0.2, -0.7, 0.7)), t_max=4.0)
        if q is not None:
            f.add(Sphere(q - np.array([0, 0, 0.08]), config.fdm_pick(0.3, 0.45)), k=0.1)
            f.sub(Sphere(q + np.array([0, -0.05, 0.18]), config.fdm_pick(0.14, 0.25)), k=0.04)
        # ---- tympanum disc behind the eye
        nt = _n(np.array([sx * 1.0, 0.25, 0.1]))
        q = f.surface_point(P((sx * 0.5, 0.35, 0.2)), nt, t_max=5.0)
        if q is not None:
            tymps.append(q)
            Mt = _basis(nt, up)
            f.add(Ellipsoid(q - nt * 0.12, (0.85, 0.85, 0.28), Mt), k=0.12)  # tympanic ring
            f.sub(Ellipsoid(q + nt * 0.24, (0.62, 0.62, 0.3), Mt), k=0.05)  # drum
            if not config.FDM:
                f.add(Sphere(q - nt * 0.02, 0.16), k=0.04)  # papilla
            # supratympanic fold: from behind the eye over the drum and down toward the shoulder
            fold = [P((sx * 2.0, 0.0, 1.45)), q + up * 1.0 + nt * 0.05,
                    q + up * 0.55 + np.array([0, 1.0, 0]), q + np.array([0, 1.6, -0.9])]
            fp = []
            for p in catmull(fold, 3):
                s_ = f.surface_point(p - nt * 1.2, nt + up * 0.3, t_max=3.0)
                if s_ is not None:
                    fp.append(s_)
            rf = config.fdm_pick(0.26, 0.5)
            tube(f, fp, [rf * (0.7 + 0.3 * math.sin(math.pi * i / max(len(fp) - 1, 1))) if not config.FDM else rf
                         for i in range(len(fp))], k=0.15)
    return eyes, pts, tymps


# ------------------------------------------------------------------ skin
def _toad_skin(f, H, hc, eyes, lip, tymps, glands, seed, gear=(), band=0.45):
    """Toad skin displaced into the surface: low flattened warts of mixed sizes sunk into the skin (each
    with a faint moat), smaller warts and fine granules between them and a low lumpy swell, all laid by a
    domain-warped jittered Voronoi so nothing repeats. Warts are densest on the back, head and outer
    limbs, thin down the flanks, stop at the feet, and leave the belly, throat and vocal sac with fine
    granules only; the eyes stay smooth, the lips, tympana and parotoids wart-free."""
    idx = np.nonzero(np.abs(f.d) < band)
    I = np.stack(idx, 1)
    X = f.lo + f.h * I.astype(np.float64)
    # region weights from the normals of a blurred copy of the field: the raw gradient flips across the
    # medial axis of every crease, which would tear the relief there
    Db = gaussian_filter(np.clip(f.d, -2.0, 2.0), 0.45 / f.h)
    G = np.zeros_like(X)
    for k in range(3):
        ip, im = I.copy(), I.copy()
        ip[:, k] = np.minimum(ip[:, k] + 2, f.n[k] - 1)
        im[:, k] = np.maximum(im[:, k] - 2, 0)
        G[:, k] = Db[tuple(ip.T)] - Db[tuple(im.T)]
    del Db
    N = G / (np.linalg.norm(G, axis=1, keepdims=True) + 1e-9)
    x, y, z = X[:, 0], X[:, 1], X[:, 2]
    ss = _smoothstep
    # ---- regions
    wb = ss(-0.1, -0.55, N[:, 1]) * ss(H + 6.2, H + 7.4, z) * ss(hc[2] - 0.2, hc[2] - 1.0, z) * ss(3.7, 2.5, np.abs(x))
    dors = np.clip(np.maximum(np.maximum(N[:, 1], N[:, 2]), 0.85 * np.abs(N[:, 0])), 0.0, 1.0)
    dens = (0.3 + 0.7 * dors) * (1 - wb) * ss(H + 1.3, H + 2.4, z)
    d_eye = np.min([np.linalg.norm(X - e, axis=1) for e in eyes], axis=0)
    calm = ss(1.0, 1.25, d_eye)
    keep = ss(1.35, 1.8, d_eye)
    if tymps:
        d_t = np.min([np.linalg.norm(X - t, axis=1) for t in tymps], axis=0)
        keep *= ss(0.85, 1.25, d_t)
        calm *= ss(0.6, 0.8, d_t)
    if len(lip):
        d_l, _ = cKDTree(catmull(lip, 4)).query(X)
        keep *= ss(0.3, 0.65, d_l)
        calm *= ss(0.12, 0.3, d_l)
    if len(gear):  # under the belt and baldric
        gp = np.asarray(gear, float)
        dense = np.concatenate([np.linspace(a_, b_, 6) for a_, b_ in zip(gp[:-1], gp[1:]) if np.linalg.norm(b_ - a_) < 3.0])
        d_g, _ = cKDTree(dense).query(X)
        keep *= ss(0.75, 1.3, d_g)
    for gc, gax, gM in glands:  # parotoids: pores, not warts
        loc = (X - gc) @ gM
        e = np.sqrt(np.sum((loc / np.asarray(gax)) ** 2, axis=1))
        keep *= ss(0.85, 1.2, e)
    # ---- domain warp so the cells are irregular, not a lattice of round bumps
    wa, wb2, wc = Noise3(0.9, seed + 41), Noise3(0.9, seed + 42), Noise3(0.9, seed + 43)
    W = np.stack([wa(x, y, z), wb2(x, y, z), wc(x, y, z)], 1)

    def sites(Xq, sp, jit, salt, k=6):
        """The k nearest jittered-grid sites: offsets (n, k, 3) and a random value per site (n, k)."""
        lo, hi = Xq.min(0) - sp, Xq.max(0) + sp
        gr = [np.arange(lo[j], hi[j], sp) for j in range(3)]
        Gs = np.stack(np.meshgrid(*gr, indexing="ij"), -1).reshape(-1, 3)
        r_ = np.random.default_rng(salt)
        Gs += r_.uniform(-jit, jit, Gs.shape) * sp
        hv = r_.uniform(0, 1, len(Gs))
        _d, i = cKDTree(Gs).query(Xq, k=k)
        return Xq[:, None, :] - Gs[i], hv[i]

    def warts(sp, jit, frac, r0, r1, a0, a1, salt, moat=0.0):
        """Max over the nearest sites of a flat-topped, steep-sided, oval dome, so the relief is continuous
        where cells meet; a site is a wart where its random value is under frac * density (soft edge)."""
        rel, hv = sites(X + W * 0.35 * sp, sp, jit, salt)
        h2 = (hv * 7.31) % 1.0
        h3 = (hv * 13.17) % 1.0
        rw = (r0 + (r1 - r0) * h2) * sp
        # oval: stretch along a per-site direction
        ang = h3 * math.pi
        ax_ = np.stack([np.cos(ang), np.sin(ang), np.cos(ang * 1.7)], -1)
        ax_ /= np.linalg.norm(ax_, axis=2, keepdims=True)
        along = np.sum(rel * ax_, 2)
        across2 = np.maximum(np.sum(rel * rel, 2) - along ** 2, 0.0)
        el = 1.0 + 0.45 * h3
        q = np.sqrt((along / el) ** 2 + across2) / rw
        prof = np.clip(1 - q * q, 0, 1) ** 0.6  # flat top, steep sides
        a = a0 + (a1 - a0) * h2
        on = ss(frac * dens[:, None] + 0.04, frac * dens[:, None] - 0.04, hv)
        hgt = on * (a * prof - moat * a * np.exp(-((q - 1.05) / 0.18) ** 2))
        return hgt.max(1) + np.minimum(hgt.min(1), 0.0)

    sw = Noise3(1.6, seed + 44)
    swell = 0.06 * sw(x, y, z)
    if config.FDM:
        h_w = warts(1.8, 0.42, 0.85, 0.32, 0.44, 0.15, 0.27, seed + 45, moat=0.1)
        h = calm * (keep * h_w + swell * (0.4 + 0.6 * (1 - wb)))
    else:
        h_L = warts(1.15, 0.42, 0.9, 0.28, 0.46, 0.1, 0.24, seed + 45, moat=0.1)
        h_M = warts(0.6, 0.42, 0.8, 0.3, 0.42, 0.05, 0.09, seed + 46, moat=0.06)
        rel, _hv = sites(X, 0.3, 0.4, seed + 47)
        dg = np.linalg.norm(rel, axis=2) / (0.48 * 0.3)
        gran = 0.035 * (np.clip(1 - dg * dg, 0, 1) ** 0.5).max(1) - 0.012
        h = calm * (keep * (np.maximum(h_L, h_M)) + gran * (0.7 + 0.3 * wb) + swell * (0.4 + 0.6 * (1 - wb)))
    f.d[idx] = (f.d[idx] - h).astype(np.float32)


# ------------------------------------------------------------------ build
def build(seed=11):
    rng = np.random.default_rng(seed)
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(0.1)
    g = H + 0.05
    Z = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 28.5), h)
    n1 = Noise3(0.9, seed + 1)

    def skin(X, Y, Z_):
        return 0.035 * n1(X, Y, Z_)

    AMP = 0.04

    # --------------------------------------------------------------- trunk
    pelvis, belly, chest = Z(0, 1.0, 7.8), Z(0, -0.4, 10.0), Z(0, 0.1, 13.0)
    hc = Z(0, -0.6, 16.9)
    ops = [("add", Displace(Ellipsoid(pelvis, (2.6, 2.2, 1.9)), skin, AMP), 0.0),
           ("add", Displace(Ellipsoid(belly, (3.0, 2.7, 2.6), rot_matrix(-8, 0, 0)), skin, AMP), 1.0),  # pot belly
           ("add", Displace(Ellipsoid(chest, (3.2, 2.3, 2.2)), skin, AMP), 1.0),
           ("add", Displace(Ellipsoid(Z(0, 1.4, 13.6), (2.8, 1.4, 1.8), rot_matrix(-15, 0, 0)), skin, AMP), 0.7),  # back hump
           ("add", Ellipsoid(Z(0, 2.6, 8.6), (1.3, 0.8, 1.0)), 0.6)]  # sacral bump
    sh = {sx: Z(sx * 3.0, 0.3, 14.0) for sx in (-1, 1)}
    for sx in (-1, 1):
        ops.append(("add", Displace(Sphere(sh[sx], 1.1), skin, AMP), 0.6))
        ops.append(("add", Ellipsoid(Z(sx * 1.5, 1.95, 13.4), (1.1, 0.5, 1.2), rot_matrix(-15, 0, sx * 10)), 0.4))  # shoulder blades
        ops.append(("add", Ellipsoid(Z(sx * 2.4, -0.4, 8.6), (0.8, 1.4, 1.2)), 0.6))  # flank
    ops += _head_ops(hc, skin, AMP)

    # --------------------------------------------------------------- legs
    legs = {}
    for sx in (-1, 1):
        hip, knee, ankle = Z(sx * 2.0, 1.2, 7.3), Z(sx * 4.3, -1.6, 5.4), Z(sx * 4.0, 1.8, 1.4)
        ops += _leg_ops(hip, knee, ankle, skin, AMP)
        _webbed_foot(ops, ankle, (sx * 0.38, -1.0, 0), g, s=1.0)
        legs[sx] = (hip, knee, ankle)

    # --------------------------------------------------------------- arms
    # right: hand round the spear shaft at chest height
    B = Z(-7.4, -3.4, 0.25)
    d_sp = _n((0.13, 0.13, 1.0))
    rh = config.r_haft(0.42)
    grip_c = B + d_sp * 12.2
    o_r = _n(np.array([-1.0, 0.35, 0.0]) - d_sp * (np.array([-1.0, 0.35, 0.0]) @ d_sp))
    elR = Z(-6.2, 1.3, 10.0)
    wrR = grip_c + o_r * (rh + 0.55)
    wrR = wrR - _n(wrR - elR) * 0.9
    ops += _arm_ops(sh[-1], elR, wrR, skin, AMP)
    # left: hand on the shield's handle bar behind the shield
    S_c = Z(4.7, -4.6, 11.1)
    S_n = _n((0.3, -1.0, 0.05))
    th = config.fdm_pick(0.5, 0.6)
    hb_c = S_c - S_n * (th + 1.0)
    wrL = hb_c - S_n * (rh + 0.55)
    elL = Z(5.7, 0.7, 10.0)
    ops += _arm_ops(sh[1], elL, wrL, skin, AMP)
    f.apply_ops(ops)

    # --------------------------------------------------------------- head features
    eyes, lip, tymps = _head_details(f, hc, rng)

    # --------------------------------------------------------------- parotoid glands behind the eyes
    glands = []
    for sx in (-1, 1):
        o = hc + np.array([sx * 0.8, 1.0, 0.5])
        dd = _n(np.array([sx * 0.8, 0.75, 0.62]))
        q = f.surface_point(o, dd, t_max=6.0)
        if q is None:
            continue
        nq = dd
        lg = _n(np.array([sx * 0.3, 1.0, -0.55]) - nq * (np.array([sx * 0.3, 1.0, -0.55]) @ nq))
        M = np.stack([lg, np.cross(nq, lg), nq], 1)
        ax = (1.85, 0.78, 0.55)
        c = q - nq * 0.18
        gl = Ellipsoid(c, ax, M)
        f.add(gl if config.FDM else Displace(gl, lambda X, Y, Z_, nz=Noise3(0.5, seed + 50 + sx): 0.04 * nz(X, Y, Z_), 0.05), k=0.35)
        f.add(Ellipsoid(c + lg * 0.75 - np.cross(nq, lg) * 0.12, (0.85, 0.55, 0.45), M), k=0.3)  # kidney lobe
        glands.append((c, ax, M))

    # --------------------------------------------------------------- dorsolateral folds: tapering, broken
    for sx in (-1, 1):
        path = catmull([hc + np.array([sx * 2.0, 1.7, 0.6]), Z(sx * 2.05, 2.1, 14.8), Z(sx * 1.85, 2.6, 12.5),
                        Z(sx * 1.95, 2.4, 10.0), Z(sx * 1.9, 2.4, 8.2)], 5)
        pts = []
        for p in path:
            o = np.array([0, 0.3, p[2]])
            dd = _n(p - o)
            q = f.surface_point(o, dd, t_max=8.0)
            if q is not None:
                pts.append((q - dd * 0.12, dd))
        r0 = config.fdm_pick(0.32, 0.5)
        nseg = len(pts) - 1
        gaps = set() if config.FDM else {int(nseg * 0.33) + sx, int(nseg * 0.68)}
        for i, ((a_, _), (b_, _)) in enumerate(zip(pts[:-1], pts[1:])):
            if i in gaps or np.linalg.norm(b_ - a_) > 2.0:
                continue
            t0, t1 = i / nseg, (i + 1) / nseg
            ra = r0 * (0.65 + 0.35 * math.sin(math.pi * t0)) if not config.FDM else r0
            rb = r0 * (0.65 + 0.35 * math.sin(math.pi * t1)) if not config.FDM else r0
            f.add(Cone(a_, b_, max(ra, _rf(0.2)), max(rb, _rf(0.2))), k=0.25)

    # --------------------------------------------------------------- belt and baldric paths (before the skin pass,
    # which keeps its warts clear of them so no slivers open along the strap edges)
    belt_c = Z(0, 0.4, 8.7)
    belt = rays_points(f, [(belt_c, (math.cos(a), math.sin(a), 0.0)) for a in np.radians(np.arange(0, 360, 12))], off=-0.05, t_max=6.0)
    rays = []
    for t in np.linspace(0, 1, 9):
        z = 14.6 - 6.0 * t
        x = -2.3 + 4.6 * t
        rays.append((Z(x * 0.3, 0.3, z), _n((x, -1.0, 0))))
    for t in np.linspace(1, 0, 9):
        z = 14.6 - 6.0 * t
        x = -2.3 + 4.6 * t
        rays.append((Z(x * 0.3, 0.6, z), _n((x, 1.0, 0.1))))
    rp = rays_points(f, rays, off=-0.05, t_max=6.0)
    gear = [p for p, _nn in belt] + [p for p, _nn in rp]

    # --------------------------------------------------------------- toad skin
    _toad_skin(f, H, hc, eyes, lip, tymps, glands, seed, gear=gear)
    if not config.FDM:  # gland pores on the parotoids
        for c, ax, M in glands:
            for _ in range(7):
                lp_ = M @ np.array([rng.uniform(-0.7, 0.7) * ax[0], rng.uniform(-0.45, 0.45) * ax[1], 0.0])
                q = f.surface_point(c + lp_, M[:, 2], t_max=2.0)
                if q is not None:
                    f.sub(Sphere(q, 0.13), k=0.03)

    # --------------------------------------------------------------- spear and right hand
    T = B + d_sp * 22.0
    forged_spear(f, B, T, seed, blade=4.3)
    for op, p, k in grip_ops(grip_c, d_sp, o_r, rh, s=1.15):
        f.apply(p, op, k)
    u_, v_, w_ = frame(d_sp, up=o_r)
    for kf in range(4):  # flattened fingertip pads peeping round the shaft
        z = -0.62 * 1.15 * 1.5 + 0.62 * 1.15 * kf
        rad = math.cos(math.radians(240)) * v_ + math.sin(math.radians(240)) * u_
        p0 = grip_c + w_ * z + (rh + 0.4) * rad
        pr = config.fdm_pick(0.36, 0.5)
        f.add(Ellipsoid(p0, (pr, pr * 1.1, pr * 0.7), _basis(rad, w_)), k=0.06)

    # --------------------------------------------------------------- shield and left hand
    hcen, hax = hide_shield(f, S_c, S_n, (0.0, 0.1, 1.0), seed=seed)
    for op, p, k in grip_ops(hcen, hax, -S_n, config.r_haft(0.45), s=1.15):
        f.apply(p, op, k)
    tube(f, [lerp(elL, wrL, 0.35), S_c - S_n * th + np.array([0.9, 0.0, -1.4])], 0.55, k=0.25)  # arm strap to the shield

    # --------------------------------------------------------------- belt, loincloth, baldric
    loop = [p for p, _nn in belt] + [belt[0][0]]
    if config.FDM:
        tube(f, loop, 0.55, k=0.06)
    else:
        for op, p, k in rope_ops(loop, _rf(0.38), twist=3.2):
            f.apply(p, op, k)
    kn = f.surface_point(belt_c, (0.7, -1.0, 0), t_max=6.0)
    if kn is not None:  # knot with two short hanging ends
        f.add(Sphere(kn + _n((0.7, -1.0, 0)) * 0.3, 0.7), k=0.15)
        for dx in (-0.3, 0.35):
            tube(f, [kn + np.array([dx, -0.35, -0.3]), kn + np.array([dx * 1.4, -0.6, -1.2]),
                     kn + np.array([dx * 1.6 + 0.1, -0.55, -2.2])], [_rf(0.34), _rf(0.32), _rf(0.3)], k=0.05)
    # hide loincloth: a front flap in soft pipe folds to a ragged hem, a shorter flap behind
    tk = config.fdm_pick(0.95, 1.1)
    ftop = f.surface_point(belt_c + np.array([0, 0, -0.35]), (0, -1.0, 0), t_max=6.0)
    if ftop is not None:
        f.add(_flap(ftop + np.array([0, -0.05, 0]), np.array([1.0, 0, 0]), np.array([0, -1.0, 0]), 3.7, 1.25, 2.0, tk,
                    config.fdm_pick(0.36, 0.22), 2.6, seed + 7, cup=0.1, lean=0.16, jag=config.fdm_pick(0.45, 0.2)), k=0.12)
    rtop = f.surface_point(belt_c + np.array([0, 0, -0.35]), (0, 1.0, 0), t_max=6.0)
    if rtop is not None:
        f.add(_flap(rtop + np.array([0, 0.05, 0]), np.array([1.0, 0, 0]), np.array([0, 1.0, 0]), 2.6, 1.5, 1.7, tk,
                    config.fdm_pick(0.22, 0.18), 2.0, seed + 9, cup=0.1, lean=0.2, jag=config.fdm_pick(0.4, 0.2)), k=0.12)
    # woven baldric from the right shoulder over the chest and back to the left hip
    if len(rp) > 6:
        strap(f, rp, config.fdm_pick(0.95, 1.2), 0.38, closed=True, rivets=0)
        if not config.FDM:  # weave: chevron nicks across the band
            for (a_, na), (b_, nb) in zip(rp[:-1], rp[1:]):
                L = float(np.linalg.norm(b_ - a_))
                if L < 1e-6 or L > 3.0:
                    continue
                M = _basis(b_ - a_, _n(na + nb))
                for t in np.arange(0.2, 1.0, 0.45 / L):
                    q = lerp(a_, b_, t) + _n(na + nb) * 0.3
                    f.sub(Cone(q - M[:, 0] * 0.5, q + M[:, 0] * 0.5, 0.06), k=0.02)
        # bone charm hanging from the baldric at the chest
        p, nv = rp[3]
        a1 = p + nv * 0.25 + np.array([0, 0, -0.9])
        tube(f, [p + nv * 0.2, a1], _rf(0.14), k=0.03)
        b1 = a1 + np.array([0.15, -0.05, -1.1])
        f.add(Cone(a1, b1, _rf(0.22)), k=0.04)
        for q in (a1, b1):
            f.add(Sphere(q, _rf(0.3)), k=0.04)

    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25)).astype(np.float32)
    top = max(ec[2] for ec in eyes) + 0.95
    INFO["crown"] = float(top - H)
    m_body = f.to_manifold()

    # --------------------------------------------------------------- ground: reeds, lily pad, snail, pebbles
    gops = reed_clump_ops(np.array([-6.9, 6.0]), H, seed)
    lp = np.array([4.6, -7.2])
    pad_t = config.fdm_pick(0.6, 1.0)
    lily = _rcyl(np.array([lp[0], lp[1], H - 0.3]), np.array([lp[0], lp[1], H + pad_t + 0.25]), 2.7, 0.25)
    gops.append(("add", lily, 0.0))
    a_n = math.radians(205)
    dn = np.array([math.cos(a_n), math.sin(a_n), 0.0])
    gops.append(("sub", Box(np.array([lp[0], lp[1], H]) + dn * 1.9, (1.6, 0.18 + config.fdm_pick(0.0, 0.2), 1.2), 0.0,
                            _basis((0, 0, 1), dn)), 0.0))  # notch to the centre
    gops.append(("sub", Cone(np.array([lp[0], lp[1], H]) + dn * 0.6, np.array([lp[0], lp[1], H]) + dn * 2.9, 0.2,
                             config.fdm_pick(0.55, 0.75)), 0.05))
    if not config.FDM:
        for j in range(11):  # radial veins
            a = a_n + math.radians(20 + 320 * j / 10)
            dd = np.array([math.cos(a), math.sin(a), 0.0])
            ztop = H + pad_t + 0.25
            gops.append(("sub", Cone(np.array([lp[0], lp[1], ztop]) + dd * 0.4, np.array([lp[0], lp[1], ztop]) + dd * 2.4, 0.07), 0.02))
    # snail shell: a coiled whorl on a short foot
    sc = np.array([8.3, 2.6, H + 0.55])
    gops.append(("add", Ellipsoid(sc + np.array([0.0, -0.4, -0.25]), (0.6, 1.5, 0.4)), 0.2))  # foot
    for i in range(14):
        a = 0.55 * i
        r = 0.95 * math.exp(-0.085 * i)
        gops.append(("add", Sphere(sc + np.array([0.0, 0.35, 0.8]) + np.array([0.0, math.cos(a) * r, math.sin(a) * r]) * 0.75,
                                   _rf(0.75 * math.exp(-0.09 * i))), 0.12))
    gops.append(("add", Cone(sc + np.array([0, -1.6, 0.1]), sc + np.array([0.15, -2.1, 0.7]), _rf(0.18)), 0.05))  # eye stalks
    gops.append(("add", Cone(sc + np.array([0, -1.6, 0.1]), sc + np.array([-0.2, -2.1, 0.65]), _rf(0.18)), 0.05))
    for (x, y, r) in [(-9.2, -4.6, 0.8), (-2.8, -9.4, 0.6), (9.6, -3.0, 0.65), (2.0, 9.6, 0.75), (7.6, 6.4, 0.55),
                      (0.4, -8.8, 0.45)]:
        gops.append(("add", Ellipsoid((x, y, H - 0.1), (r, r * 0.85, r * 0.6), rot_matrix(0, 0, x * 13)), 0.2))
    gf = field_from_ops(gops, config.vox(0.12), pad=0.8)
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(gf.grid()[2], gf.d.shape)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + gf.to_manifold() + m_body


def measure_height(m):
    """Top of the eye turrets above the base top (the spear rises higher)."""
    return INFO.get("crown")


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bullywug.py",
#  "items": [
#   {"id": "detail:bullywug", "name": "Bullywug", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 21.0, "preview": "dnd-minis/previews/detail/bullywug.jpg", "hp": 11, "armor_class": 15, "challenge": 0.25, "stat_block": "Bullywug (Monster Manual 2014)", "engraved": "HP 11",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning", "piercing"],
#     "environment": ["swamp", "water"],
#     "features": ["bulging eyes", "loincloth", "parotoid glands", "throat sac", "tympanum", "warts", "webbed feet", "wide mouth"],
#     "gear": ["baldric", "bone charm", "hide shield", "lily pad", "reed bed", "rope belt", "scallop shell", "snail shell"],
#     "pose": ["standing guard"],
#     "race": ["bullywug"],
#     "role": ["warrior"],
#     "weapons": ["spear"]}}
#  ]}
# ///
