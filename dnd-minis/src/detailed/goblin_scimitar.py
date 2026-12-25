"""Goblin (scimitar) (#51), Small, 25 mm base: a lean, wiry goblin in a hunched fighting crouch, knees
flexed, weight over the forward left foot and the right heel raised, trunk pitched forward and head
thrust out, a forged scimitar cocked back over the right shoulder and a battered round shield pushed
forward on the left arm.

Head: a sloping forehead over a heavy, scowling brow ridge; deep-set eyes with upper and lower lids
and bags beneath; a long hooked nose with a hump on the bridge and flared nostrils; high cheekbones over
hollow cheeks; a wide, thin-lipped mouth over an underbite, two uneven lower fangs (one broken) jutting
past the upper lip and a small upper fang. Wrinkles: forehead creases, frown furrows, crow's feet,
nasolabial folds and creases at the mouth corners; warts on the nose, cheek and brow. Long ears swept
back and out, tapering to a point, with real cartilage: a rolled helix rim, the scapha groove inside
it, an antihelix ridge forking at its root, a deep concha bowl, a tragus and a small lobe; notches in
the rims, and the right ear torn.

Body: lean and sinewy; limbs are swept elliptical sections with a radius profile (imp `_Limb`), not tubes
and ball joints, and the toes are waisted, knuckled phalanges curling down to hooked claws. Ribs show under taut skin on the flanks and front with a costal arch and a
sternal furrow; clavicles with hollows above them; stringy three-headed deltoids, thin biceps and
triceps, knobbly elbows, forearm tendons and wrist bones; a little pot belly with a navel; scapulae
and a row of vertebra knobs along the hunched back; a stringy neck with sternocleidomastoid cords.
Legs: lean thighs with quadriceps and hamstrings, knees whose patella and condyles stay inside the limb's
silhouette (flattened condyles, a fuller lower thigh and upper calf) instead of ball joints,
a tibial crest, lean calves and Achilles tendons. Long-toed feet: heel, instep with extensor tendons,
four long toes with raised knuckles gripping the rock and hooked nails; cloth wraps spiralling round
the ankles and lower shins, a loose tail on the left. Hands: knuckled three-segment fingers with pointed nails
wrapped round the scimitar grip, the thumb over the index finger.

Gear: a ragged hide half-vest over the left shoulder and chest, its hem cut in uneven tongues, with a
stitched seam and a stitched patch, the hide thinning toward its cut edges; a riveted iron pauldron on
the left shoulder; a hide breech-wrap with a ragged hem and a hide flap hanging behind; a belt with a
buckle, a flapped pouch on a belt loop and a tied sack; cloth wraps spiralling round the sword forearm.
Scimitar: a curved, distally tapered blade of lenticular section (thick squared spine, convex faces) with a ground bevel
along the cutting edge, widening toward a clipped point whose false edge is also bevelled, a narrow
fuller near the spine (a smooth groove in the blade section), nicks in the edge; a crossguard with knobbed quillons (one curling
toward the blade, one toward the pommel) and a langet; a leather-wrapped grip curving to a beaked pommel
with a peened tang. Round plank shield (goblin kit, thicker planks, no chips on the top edge) with
grain, an iron rim, a dented boss, a bite and a split, and an arrow stub. Rocky base.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Sphere, frame, rot_matrix
from detailed.biped import grad, lerp, rays_points, strap, tube
from detailed.bugbear import Drape, _perp, _seg_ell
from detailed.canine import FlatCone, _basis, _n, _tip
from detailed.goblin import battered_shield, layer, member, pauldron, skin_pass, texture
from detailed.human import Diff, Union, fist_ops, two_bone
from detailed.imp import _Limb, _digit
from detailed.orc_warrior import _poly_sdf

META = {"name": "Goblin (scimitar)", "diam": 25.0, "size": "S", "height": 19.0, "color": (118, 130, 92)}
TAGS = {"category": "monster", "race": "goblin", "creature_type": "humanoid", "role": "warrior",
        "weapons": ["scimitar"], "gear": ["round shield", "pauldron", "pouch", "sack", "belt"], "armor": "hide",
        "features": ["pointed ears", "fangs", "warts", "hunched"], "pose": "crouching"}
HEAD_TOP = None
HEAD_C = None
SWORD_C = None
CRANIUM = ((0, 0.45, 0.3), (1.95, 2.0, 1.7))  # long, low skull: the forehead slopes back


class Flap(Drape):
    """Hanging hide flap (bugbear Drape) whose ragged hem has tongues of amplitude `rag` (Drape: 0.8 mm),
    so the tongues stay broad enough to print."""

    def __init__(self, *args, rag=0.45, **kw):
        super().__init__(*args, **kw)
        self.rag_amp = float(rag)

    def _d(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x = X - self.x0
        ys, s = self._ys(x, Z)
        e = 0.03
        gx = (self._ys(x + e, Z)[0] - self._ys(x - e, Z)[0]) / (2 * e)
        gz = (self._ys(x, Z + e)[0] - self._ys(x, Z - e)[0]) / (2 * e)
        dp = np.abs(Y - ys) / np.sqrt(1.0 + gx ** 2 + gz ** 2) - self.t / 2
        dx = np.abs(x) - (self.h0 + (self.h1 - self.h0) * s)
        hem = self.z1 + self.rag_amp * self.rag(x / 1.1, 3.0)
        dz = np.maximum(hem - Z, Z - self.z0)
        rr = 0.3 * self.t
        q0, q1, q2 = dp + rr, dx + rr, dz + rr
        out = np.sqrt(np.maximum(q0, 0) ** 2 + np.maximum(q1, 0) ** 2 + np.maximum(q2, 0) ** 2)
        return out + np.minimum(np.maximum(np.maximum(q0, q1), q2), 0) - rr


# ------------------------------------------------------------------ head
def ear_ops(P, R, sx, torn=False):
    """Long goblin ear swept back and out from the side of the skull to a point. A flat cartilage leaf
    (thick at the root) with a rolled helix rim along the upper edge, a smaller rim on the lower edge,
    the scapha groove inside the helix, an antihelix ridge forking at its root, a deep concha bowl, a
    tragus and a small lobe. Notches (more on a torn ear) are cut from the ear alone, so never from the
    skull. Returns ops."""
    rf = config.r_feature
    b0 = P((sx * 1.75, 0.45, 0.0))
    tip = P((sx * 4.8, 2.85, 2.1 - (0.4 if torn else 0.0)))  # swept back, a little drooped
    e = _n(tip - b0)
    Lr = float(np.linalg.norm(tip - b0))
    n = _perp(R @ np.array([sx * 0.5, -1.0, 0.45]), e)  # front face
    sd = _n(np.cross(n, e))
    if sd @ (R @ np.array([0, 0, 1.0])) < 0:
        sd = -sd  # sd: toward the upper (helix) edge
    t = config.fdm_pick(1.1, 1.2)
    r0, r1 = 1.0, rf(0.13)
    hw = lambda u: r0 + (r1 - r0) * u
    M = np.stack([sd, n, e], 1)
    W = lambda u, s=0.0, z=0.0: b0 + e * u * Lr + sd * s + n * z
    leaf = [FlatCone(b0, tip, r0, r1, t, side=sd, rr=0.3 * t),
            Ellipsoid(W(0.28, -0.2), (0.95, t * 0.5, 0.32 * Lr), M)]  # fuller lower edge (convex)
    rim = [W(u, hw(u) * 0.97 - 0.1, t * 0.2) for u in np.linspace(0.02, 0.93, 12)]
    rr = [rf(0.27 - 0.1 * u) for u in np.linspace(0.02, 0.93, 12)]
    for i in range(len(rim) - 1):  # rolled helix along the upper edge
        leaf.append(Cone(rim[i], rim[i + 1], rr[i], rr[i + 1]))
    low = [W(u, -(hw(u) + 0.2 * math.sin(math.pi * min(u / 0.56, 1.0))) * 0.97 + 0.08, t * 0.15) for u in np.linspace(0.05, 0.6, 6)]
    for a, b in zip(low[:-1], low[1:]):  # thinner rim on the lower edge
        leaf.append(Cone(a, b, rf(0.2)))
    cuts = []
    dep = config.fdm_pick(0.24, 0.14)  # cupped blade: a shallow bowl down the front face, narrowing to the tip
    ca, cb = 0.85, 0.3  # one smooth tapered cut along the blade, so the bowl has no beads
    cuts.append(Cone(W(0.17, hw(0.17) * 0.1, t * 0.5 + ca - dep), W(0.74, hw(0.74) * 0.05, t * 0.5 + cb - dep * 0.35), ca, cb))
    if not config.FDM:
        for u0, u1 in ((0.22, 0.5), (0.5, 0.78)):  # scapha: a soft groove inside the helix
            cuts.append(Cone(W(u0, hw(u0) - 0.42, t * 0.5 + 0.12), W(u1, hw(u1) - 0.32, t * 0.5 + 0.12), 0.16, 0.12))
    cuts.append(Ellipsoid(W(0.16, -0.12, t * 0.5 + 0.33), (0.5, 0.42, 0.55), M))  # concha bowl
    notch = [(0.4, -1, 0.22)] + ([(0.36, 1, 0.34), (0.74, 1, 0.24)] if torn else [(0.55, 1, 0.24)])
    if config.FDM:  # FDM: one broad bite out of the torn ear; small notches leave lips under 1.0 mm
        notch = [(0.4, 1, 0.45)] if torn else []
    for u, side, r in notch:
        edge = hw(u) + (0.2 * math.sin(math.pi * min(u / 0.56, 1.0)) if side < 0 else 0.0)
        cuts.append(Sphere(W(u, side * (edge + r * config.fdm_pick(0.35, 0.05))), r))
    ear = Diff(Union(leaf, k=0.12), Union(cuts, k=0.0), k=0.08)
    ops = [("add", Ellipsoid(b0 - e * 0.15, (0.75, 0.6, 0.7), M), 0.35),  # root blended into the skull
           ("add", ear, 0.2)]
    # antihelix: a ridge from above the concha out along the middle of the ear, its root forked (crura)
    ops.append(("add", Cone(W(0.27, 0.02, t * 0.45), W(0.7, hw(0.7) - 0.62, t * 0.4), 0.2, 0.15), 0.08))
    ops.append(("add", Cone(W(0.27, 0.02, t * 0.45), W(0.17, 0.42, t * 0.42), 0.18, 0.15), 0.08))
    ops.append(("add", Ellipsoid(W(0.06, -0.2, t * 0.5 - 0.02), (0.24, 0.14, 0.2), M), 0.12))  # tragus, a flattened flap
    ops.append(("add", Ellipsoid(W(0.1, -0.95, -0.05), (0.38, t * 0.5, 0.35), M), 0.15))  # lobe
    return ops


def head_ops(c, R):
    """Goblin head (local -Y forward). Returns (body ops, detail ops, ear ops)."""
    C = np.asarray(c, float)
    P = lambda q: C + R @ np.asarray(q, float)
    E = lambda q, rad, Rl=None: Ellipsoid(P(q), rad, R if Rl is None else R @ Rl)
    rf = config.r_feature
    body = [("add", E(*CRANIUM), 0.0),
            ("add", E((0, 1.45, 0.1), (1.55, 1.15, 1.35)), 0.5),  # occiput
            ("add", E((0, -0.85, 0.65), (1.55, 1.0, 0.8), rot_matrix(-32, 0, 0)), 0.6),  # sloping forehead
            ("add", E((0, -1.55, 0.4), (1.65, 0.5, 0.36)), 0.35),  # heavy brow ridge
            ("add", E((0, -1.3, -0.5), (1.3, 0.95, 0.85)), 0.45),  # midface
            ("add", E((0, -1.9, -0.95), (0.9, 0.55, 0.32)), 0.3),  # upper lip over the muzzle
            ("add", E((0, -1.2, -1.3), (1.12, 1.1, 0.55)), 0.45),  # lower jaw, narrowing to the chin
            ("add", E((0, -2.05, -1.5), (0.85, 0.5, 0.3)), 0.3),  # underbite: the jaw juts past the lip
            ("add", E((0, -2.1, -1.8), (0.5, 0.38, 0.3)), 0.25)]  # chin
    for sx in (-1, 1):
        body.append(("add", E((sx * 0.72, -1.78, 0.42), (0.62, 0.38, 0.3), rot_matrix(0, -sx * 18, 0)), 0.2))  # brow bosses
        body.append(("add", E((sx * 1.15, -1.25, -0.22), (0.6, 0.55, 0.4)), 0.3))  # cheekbones
        body.append(("add", E((sx * 1.2, -0.4, -1.1), (0.4, 0.55, 0.45)), 0.35))  # jaw angles
    det = []
    for sx in (-1, 1):
        det.append(("sub", Sphere(P((sx * 0.72, -2.0, 0.04)), 0.36), 0.28))  # deep eye sockets under the brow
        det.append(("sub", E((sx * 1.3, -1.45, -0.78), (0.32, 0.25, 0.32)), 0.25))  # hollow cheeks
        ec = (sx * 0.72, -1.8, 0.0)
        det.append(("add", Sphere(P(ec), 0.26), 0.02))  # eyes
        det.append(("add", E((ec[0], ec[1] - 0.02, 0.11), (0.36, 0.29, 0.2), rot_matrix(0, -sx * 14, 0)), 0.08))  # hooded upper lids, angry tilt
        det.append(("add", E((ec[0], ec[1] + 0.01, -0.14), (0.33, 0.27, 0.13)), 0.07))  # lower lids
        det.append(("add", E((sx * 0.78, -1.78, -0.36), (0.38, 0.2, 0.13)), 0.08))  # bags under the eyes
        if not config.FDM:
            det.append(("sub", Sphere(P((sx * 0.7, -2.07, -0.01)), 0.08), 0.02))  # pupils
    # long hooked nose: a hump on the bridge, the tip hooking down over the mouth, flared wings
    nr = config.fdm_pick(0.04, 0.2)  # FDM: a thicker nose
    det += [("add", Cone(P((0, -1.95, 0.3)), P((0, -2.7, -0.1)), 0.3 + nr, 0.3 + nr), 0.15),
            ("add", Sphere(P((0, -2.48, 0.02)), 0.32), 0.1),  # hump
            ("add", Cone(P((0, -2.7, -0.1)), P((0, -3.25, -0.55)), 0.31 + nr, 0.3 + nr), 0.1),
            ("add", Cone(P((0, -3.25, -0.55)), P((0, -3.12, -0.95)), 0.3 + nr, 0.26 + nr), 0.08),  # hook
            ("add", Cone(P((0, -3.05, -0.92)), P((0, -2.45, -0.85)), 0.22, 0.18), 0.1)]  # septum
    for sx in (-1, 1):
        det.append(("add", E((sx * 0.28, -2.6, -0.7), (0.24, 0.34, 0.22)), 0.1))  # nostril wings
        det.append(("sub", E((sx * 0.2, -2.75, -0.9), (0.08, 0.1, 0.07)), 0.03))  # nostrils
    # wide, thin-lipped mouth with downturned corners over the underbite
    hw = 1.25
    mouth = lambda x, dy=0.0, dz=0.0: P((x, -2.28 + 0.6 * (x / hw) ** 2 + dy, -1.13 - 0.14 * (x / hw) ** 2 + dz))
    xs = np.linspace(-hw, hw, 9)
    for a, b in zip(xs[:-1], xs[1:]):
        det.append(("sub", Cone(mouth(a), mouth(b), config.fdm_pick(0.11, 0.15)), 0.05))  # mouth slit
    for a, b in zip(xs[1:-2], xs[2:-1]):
        det.append(("add", Cone(mouth(a, -0.04, 0.18), mouth(b, -0.04, 0.18), 0.15), 0.08))  # thin upper lip
        det.append(("add", Cone(mouth(a, -0.14, -0.21), mouth(b, -0.14, -0.21), 0.16), 0.08))  # lower lip, pushed forward
    # uneven fangs: a long lower fang on the left, a broken one on the right, a small upper fang
    for x, ln, brk in ((0.58, 0.6, False), (-0.62, 0.42, True)):
        b = mouth(x, -0.16, -0.25)
        tp = b + R @ np.array([x * 0.12, -0.18, ln])
        det.append(("add", Cone(b, tp, rf(0.21), rf(0.17) * 0.85 if brk else _tip(0.15)), 0.05))
    det.append(("add", Cone(mouth(-0.3, -0.05, 0.12), mouth(-0.32, -0.1, -0.22), rf(0.14), _tip(0.06)), 0.03))
    ears = []
    for sx in (-1, 1):
        ears += ear_ops(P, R, sx, torn=(sx < 0))
    return body, det, ears


def head_wrinkles(f, c, R, seed):
    """Creases cut along the surface (rays from the head centre): forehead creases, frown furrows, crow's
    feet, nasolabial folds, creases at the mouth corners; warts on the nose, cheek and brow."""
    C = np.asarray(c, float)

    def groove(dirs, r=0.08, depth=0.03):
        pts = [p for p, _n_ in rays_points(f, [(C, R @ _n(d)) for d in dirs], t_max=5.0)]
        if len(pts) > 1:
            tube(f, [p + (p - C) / np.linalg.norm(p - C) * depth for p in pts], r, k=0.03, op="sub")
    if config.FDM:
        return
    for j, z in enumerate((0.62, 0.8, 0.98)):  # forehead creases, wavering
        groove([(x, -1.0, z + 0.05 * math.sin(4 * x + j)) for x in np.linspace(-0.6 + 0.1 * j, 0.6 - 0.05 * j, 7)])
    for sx in (-1, 1):
        groove([(sx * 0.14, -1.0, 0.36), (sx * 0.17, -1.0, 0.5), (sx * 0.21, -1.0, 0.64)], r=0.08)  # frown furrows
        for dz in (-0.14, 0.0, 0.14):  # crow's feet
            groove([(sx * 0.82, -0.62, 0.02 + dz * 0.3), (sx * 0.95, -0.42, 0.02 + dz)], r=0.07)
        groove([(sx * 0.22, -1.0, -0.33), (sx * 0.32, -1.0, -0.45), (sx * 0.43, -1.0, -0.6), (sx * 0.52, -1.0, -0.72)], r=0.09)  # nasolabial
        groove([(sx * 0.66, -0.85, -0.62), (sx * 0.7, -0.85, -0.76), (sx * 0.7, -0.85, -0.92)], r=0.07)  # mouth-corner creases
    for q, r in (((0.13, -1.0, -0.12), 0.12), ((-0.55, -0.7, -0.35), 0.15), ((0.5, -0.9, 0.38), 0.11), ((-0.6, -0.3, 0.55), 0.13),
                 ((0.75, -0.55, -0.62), 0.12)):
        p = f.surface_point(C, R @ _n(q), t_max=5.0)
        if p is not None:
            f.add(Sphere(p - _n(p - C) * r * 0.45, r), k=0.05)  # warts, half sunk


def head_top(c, R):
    cz = np.asarray(c, float) + R @ np.array(CRANIUM[0], float)
    return float(cz[2] + math.sqrt(sum((R[2, i] * r) ** 2 for i, r in enumerate(CRANIUM[1]))))


# ------------------------------------------------------------------ body
def nape_ops(L, P):
    """Back of the neck: the trapezius rising from the upper back into the base of the skull, a pair of
    splenius cords either side of the nuchal furrow and a low occipital ridge, so the head sits on a
    muscled nape rather than a stalk. L: trunk frame, P: head-local point map."""
    fp = config.fdm_pick
    ops = [("add", Cone(L.p((0, 0.85, 4.35)), P((0, 1.2, -0.75)), 0.85, 0.6), 0.5),  # nape
           ("add", Ellipsoid(P((0, 1.55, -0.35)), (1.05, 0.32, 0.3)), 0.35)]  # occipital ridge
    for sx in (-1, 1):
        ops.append(("add", Cone(L.p((sx * 0.55, 0.95, 4.2)), P((sx * 0.5, 1.35, -0.55)), fp(0.3, 0.5), fp(0.26, 0.5)), 0.25))  # splenius
        ops.append(("add", Cone(L.p((sx * 1.7, 0.35, 4.3)), P((sx * 0.35, 1.25, -0.85)), fp(0.4, 0.5), fp(0.3, 0.5)), 0.4))  # upper trapezius
    if not config.FDM:
        ops.append(("sub", Cone(L.p((0, 1.15, 4.45)), P((0, 1.42, -0.8)), 0.1, 0.09), 0.1))  # nuchal furrow
    return ops


def torso_ops(L):
    """Lean goblin trunk in the local frame L (x left, -y forward, z up from the pelvis). Returns (ops,
    clothing shells [(centre, radii, R, k)])."""
    R = L.R
    parts = [((0, 0.15, 0.0), (1.7, 1.25, 1.15), 0.0),  # pelvis
             ((0, -0.4, 1.35), (1.45, 1.2, 1.1), 0.75),  # small pot belly
             ((0, -0.05, 2.95), (1.85, 1.4, 1.6), 0.75),  # ribcage
             ((0, 0.6, 3.85), (1.75, 1.15, 1.05), 0.65)]  # hunched upper back
    shells = [(L.p(q), np.array(r), R, k) for q, r, k in parts]
    ops = [("add", Ellipsoid(c_, r_, R_), k) for c_, r_, R_, k in shells]
    for sx in (-1, 1):
        ops += [("add", L.ell((sx * 0.82, -1.08, 3.72), (0.88, 0.36, 0.58)), 0.35),  # thin pectorals
                ("add", L.cone((sx * 0.3, 0.5, 4.7), (sx * 2.0, 0.3, 4.35), 0.55, 0.36), 0.45),  # trapezius
                ("add", L.ell((sx * 1.05, 1.3, 3.45), (0.8, 0.32, 1.05), rot_matrix(0, sx * 10, sx * 12)), 0.3),  # scapulae
                ("add", L.ell((sx * 1.55, -0.25, 1.4), (0.45, 0.9, 0.85)), 0.5)]  # obliques over the hips
    ops.append(("sub", L.cone((0, 1.58, 1.3), (0, 1.62, 4.0), 0.12), 0.12))  # spinal furrow
    return ops, shells


class _Ops(list):
    """Op list with the OpList `add` method, so the imp's digit and claw helpers can fill it."""

    def add(self, p, k):
        self.append(("add", p, k))


def arm_ops(S, E, W):
    """Thin, sinewy arm built from swept elliptical sections (imp `_Limb`) with a radius profile instead of
    tubes meeting in ball joints: a stringy three-headed deltoid over the shoulder, a thin biceps belly on
    the flexion side and the triceps behind, narrowing to the elbow; a knobbly elbow (olecranon and
    epicondyles); the brachioradialis and flexor mass high on the forearm wasting to a flattened, bony
    wrist with the ulnar styloid."""
    S, E, W = (np.asarray(j, float) for j in (S, E, W))
    ua, fa = E - S, W - E
    fl_u = _perp(fa, ua)  # flexion side of the upper arm
    fl_f = _perp(-ua, fa)
    out_f = _n(np.cross(fa, fl_f))
    side = _n(np.cross(ua, fl_u))
    fwd = np.array([0, -1.0, 0])
    fp = config.fdm_pick
    k = fp(1.0, 1.12)  # FDM: a little fuller so the wrist stays above the 1.0 mm minimum
    up_prof = [(0.0, 0.5 * k, 0.5 * k, 0.0), (0.18, 0.47 * k, 0.48 * k, 0.02), (0.48, 0.37 * k, 0.43 * k, 0.07),
               (0.8, 0.3 * k, 0.31 * k, 0.02), (1.0, 0.34 * k, 0.3 * k, -0.04)]
    fa_prof = [(0.0, 0.34 * k, 0.31 * k, -0.02), (0.22, 0.4 * k, 0.36 * k, 0.05), (0.55, 0.31 * k, 0.28 * k, 0.03),
               (0.88, 0.27 * k, 0.19 * k, 0.0), (1.0, 0.29 * k, 0.21 * k, 0.0)]
    return [("add", _Limb(S, E, fl_u, up_prof), 0.22),
            ("add", _Limb(E, W, fl_f, fa_prof), 0.18),
            ("add", _seg_ell(S, E, 0.13, (0.4, 0.36, 0.8), _perp(fwd, ua) * 0.26, up=fwd), 0.12),  # deltoid, front head
            ("add", _seg_ell(S, E, 0.12, (0.4, 0.38, 0.85), _perp((np.sign(S[0]), 0, 0.3), ua) * 0.12, up=fwd), 0.14),  # middle head
            ("add", _seg_ell(S, E, 0.15, (0.38, 0.34, 0.8), -_perp(fwd, ua) * 0.26, up=fwd), 0.12),  # rear head
            ("add", Ellipsoid(E - fl_u * 0.27 + _n(ua) * 0.05, (0.2, 0.22, 0.27), _basis(-fl_u, ua)), 0.08),  # olecranon
            ("add", Sphere(E + side * 0.27 - fl_u * 0.04, 0.15), 0.07),  # epicondyles
            ("add", Sphere(E - side * 0.27 - fl_u * 0.04, 0.15), 0.07),
            ("add", _seg_ell(E, W, 0.25, (0.27, 0.25, 0.65), out_f * 0.16 + fl_f * 0.08, up=fl_f), 0.12),  # brachioradialis
            ("add", Sphere(W - out_f * 0.24 - fl_f * 0.04, 0.13), 0.05)]  # ulnar styloid


def leg_ops(Hp, K, A, side):
    """Thin goblin leg from swept elliptical sections with a radius profile (no ball joints): a lean
    quadriceps belly high on the front of the thigh with the teardrop vastus medialis above the knee,
    hamstrings behind; a knobbly knee (kneecap, femoral condyles, tibial tuberosity); a shin whose calf
    belly sits high behind and wastes to a thin ankle, with a sharp tibial crest down the front and the
    malleoli. Returns (ops, shin front direction)."""
    Hp, K, A = (np.asarray(j, float) for j in (Hp, K, A))
    kf = _perp(K - (Hp + A) / 2, A - Hp)  # the way the knee points
    tf = _perp(kf, K - Hp)
    sf = _perp(kf, A - K)
    sd = _n(np.cross(A - K, sf)) * side
    k = config.fdm_pick(1.0, 1.08)
    th_prof = [(0.0, 0.92 * k, 0.88 * k, 0.0), (0.3, 0.82 * k, 0.86 * k, 0.1), (0.65, 0.64 * k, 0.66 * k, 0.06),
               (0.9, 0.52 * k, 0.5 * k, 0.0), (1.0, 0.52 * k, 0.47 * k, -0.02)]
    sh_prof = [(0.0, 0.5 * k, 0.48 * k, 0.0), (0.24, 0.45 * k, 0.62 * k, -0.15), (0.55, 0.37 * k, 0.45 * k, -0.08),
               (0.86, 0.27 * k, 0.29 * k, 0.0), (1.0, 0.31 * k, 0.29 * k, 0.0)]
    rf = config.r_feature
    return [("add", _Limb(Hp, K, tf, th_prof), 0.3),
            ("add", _Limb(K, A, sf, sh_prof), 0.22),
            ("add", _seg_ell(Hp, K, 0.78, (0.36, 0.32, 0.52), tf * 0.16 + _n(np.cross(K - Hp, tf)) * side * 0.24, up=tf), 0.14),  # vastus medialis
            ("add", Ellipsoid(K + kf * 0.34, (0.24, 0.27, 0.2), _basis(kf, A - K)), 0.12),  # kneecap
            ("add", Ellipsoid(K + sd * 0.25 - kf * 0.05, (0.2, 0.3, 0.17), _basis(sd, A - K)), 0.16),  # femoral condyles
            ("add", Ellipsoid(K - sd * 0.25 - kf * 0.05, (0.2, 0.3, 0.17), _basis(sd, A - K)), 0.16),
            ("add", Sphere(lerp(K, A, 0.14) + sf * 0.28, 0.15), 0.12),  # tibial tuberosity
            ("add", Cone(lerp(K, A, 0.17) + sf * 0.27, lerp(K, A, 0.85) + sf * 0.16, rf(0.13), rf(0.11)), 0.1),  # tibial crest
            ("add", Sphere(A + sd * 0.24, 0.17), 0.06),  # malleoli
            ("add", Sphere(A - sd * 0.24 - sf * 0.03, 0.16), 0.06)], sf


def foot_ops(A, fwd, ground, side, heel_lift=0.0, s=1.0, shin=(0, 0, 1.0)):
    """Long-toed goblin foot: heel, a long instep with extensor tendons, the Achilles tendon, and four long
    toes of waisted phalanges with knuckle swellings (imp `_digit`), raised at the first knuckle and curling
    down so the hooked claws dig into the ground. side: +1 left, -1 right (the big toe on the inside).
    Returns (body ops, detail ops)."""
    A = np.asarray(A, float)
    fw = _n(np.array([fwd[0], fwd[1], 0.0]))
    sd = np.cross((0, 0, 1.0), fw) * side  # toward the inside of the foot
    up = np.array([0, 0, 1.0])
    g = ground
    heel = np.array([*(A[:2] - fw[:2] * 0.5 * s), g + 0.36 + heel_lift])
    ball = np.array([*(A[:2] + fw[:2] * 1.65 * s), g + 0.32])
    M = _basis(up, fw)
    ops = [("add", Ellipsoid(heel, np.array([0.42, 0.5, 0.38]) * s, M), 0.25),  # heel
           ("add", _Limb(A, ball + up * 0.05, up, [(0.0, 0.38 * s, 0.34 * s, 0.0), (0.45, 0.5 * s, 0.3 * s, 0.0),
                                                   (1.0, 0.62 * s, 0.28 * s, 0.0)]), 0.3),  # instep, widening
           ("add", Ellipsoid(ball, (0.7 * s, 0.42 * s, 0.32 * s), M), 0.2),  # ball of the foot
           ("add", Cone(A + _n(shin) * 1.1 - fw * 0.3, heel + up * 0.15 - fw * 0.05, 0.2, 0.24), 0.15)]  # Achilles tendon
    det = _Ops()
    rt = config.fdm_pick(0.29, 0.5)
    toes = ((0.42, -12, 1.5, 1.1), (0.14, -3, 1.6, 1.0), (-0.15, 7, 1.45, 0.94), (-0.42, 17, 1.2, 0.88))  # (offset, splay, length, girth)
    for x, ang, ln, gth in toes:
        a = math.radians(ang)
        d = _n(fw * math.cos(a) - sd * math.sin(a))
        root = ball + sd * x * s + fw * 0.05
        root[2] = g + max(rt * gth, config.fdm_pick(0.29, 0.5)) + 0.04
        L_ = ln * s
        d0 = _n(d + up * 0.32)  # raised first knuckle
        ax = _n(np.cross(up, d))  # positive curl bends the toe down
        det.append(("add", Ellipsoid(root, (0.28 * gth, 0.3, 0.26), _basis(up, d)), 0.12))  # metatarsal head
        _digit(det, root, d0, ax, [L_ * 0.4, L_ * 0.33, L_ * 0.27], rt * gth, 24.0, 0.42 * s, claw_curl=55.0, dorsal=up)
        if not config.FDM:  # extensor tendon from the ankle to the knuckle
            det.append(("add", Cone(lerp(A, ball, 0.3) + up * 0.22, root + up * 0.2 - d * 0.1, 0.09, 0.08), 0.08))
    return ops, list(det)


def grip_hand_ops(c, axis, out, rh, thumb_end=1, a1=250.0):
    """Goblin hand gripping a bar of radius rh at c: back of the hand toward `out`, long three-segment
    fingers (four on resin, three on FDM) with knuckles wrapped round the bar, pointed nails, the thumb
    over the index finger at the `thumb_end` (+1 / -1 along axis) end. Returns ops."""
    c = np.asarray(c, float)
    u, v, w = frame(axis, up=out)
    nf = config.fdm_pick(4, 3)
    rf = config.fdm_pick(0.3, 0.5)
    sp = config.fdm_pick(0.56, 0.98)
    Mh = np.stack([u, v, w], 1)
    ops = [("add", Ellipsoid(c + v * (rh + 0.5), (0.75, 0.45, nf * sp * 0.55 + 0.15), Mh), 0.25)]
    rr = rh + rf * 0.95
    ring = lambda z, a, r=rr: c + w * z + r * (math.cos(a) * v + math.sin(a) * u)
    for kf in range(nf):
        z = (kf - (nf - 1) / 2) * sp
        a0, j1, j2, ae = (math.radians(q) for q in (-35, 55, 140, a1))
        ops.append(("add", Sphere(ring(z, a0, rr + 0.12), rf * 1.18), 0.1))  # knuckle
        for p, q in ((a0, j1), (j1, j2), (j2, ae)):
            ops.append(("add", Cone(ring(z, p), ring(z, q), rf), 0.06))
        for q in (j1, j2):
            ops.append(("add", Sphere(ring(z, q, rr + 0.04), rf * 1.1), 0.05))  # finger joints
        tp = ring(z, ae)
        tg = -math.sin(ae) * v + math.cos(ae) * u
        inward = -(math.cos(ae) * v + math.sin(ae) * u)
        ops.append(("add", Cone(tp, tp + tg * 0.32 + inward * 0.12, config.r_feature(0.24), _tip(0.07)), 0.04))  # nail
        if not config.FDM:  # tendon over the back of the hand
            ops.append(("add", Cone(c + v * (rh + 0.9) + w * z * 0.5, ring(z, a0, rr + 0.25), 0.1), 0.08))
    zt = thumb_end * ((nf - 1) / 2 * sp + 0.25)
    t0 = c + v * (rh + 0.35) + u * (rh + 0.35) + w * (zt - thumb_end * 0.35)
    t1 = c + v * 0.05 - u * (rh + 0.4) + w * (zt + thumb_end * 0.1)
    ops.append(("add", Cone(t0, t1, 0.36, 0.3), 0.12))  # thumb over the index finger
    ops.append(("add", Sphere(lerp(t0, t1, 0.45) + _n(lerp(t0, t1, 0.45) - c) * 0.12, 0.3), 0.06))  # thumb knuckle
    ops.append(("add", Cone(t1, t1 - u * 0.25 - v * 0.15 + w * thumb_end * 0.05, config.r_feature(0.22), _tip(0.07)), 0.04))
    return ops


# ------------------------------------------------------------------ scimitar
def _pl_dist(px, py, V):
    """Distance from 2-D points to the open polyline V (n, 2)."""
    d2 = np.full(px.shape, np.inf)
    for (ax, ay), (bx, by) in zip(V[:-1], V[1:]):
        ex, ey = bx - ax, by - ay
        wx, wy = px - ax, py - ay
        t = np.clip((wx * ex + wy * ey) / (ex * ex + ey * ey + 1e-12), 0.0, 1.0)
        dx, dy = wx - ex * t, wy - ey * t
        d2 = np.minimum(d2, dx * dx + dy * dy)
    return np.sqrt(d2)


class ScimitarBlade(Func):
    """Curved blade in the frame (O; a along the blade, b toward the cutting edge, n through the faces).
    Outline V; the half thickness is a lens: thin (te / 2) at the cutting edge and the false edge, rising
    convexly to the squared spine, whose thickness tapers from T0 at the guard to T1 at the tip; a ground
    bevel (slope bev) along both edges leaves a crease where it meets the convex face."""

    def __init__(self, O, M, V, edges, width, L, T0, T1, te, bev, fuller=None):
        self.fuller = fuller  # (spine polyline, centre offset, half width, depth, end a): a smooth groove
        self.O, self.M = np.asarray(O, float), np.asarray(M, float)
        self.V, self.edges = np.asarray(V, float), [np.asarray(e, float) for e in edges]
        self.wa, self.wv = width
        self.L, self.T0, self.T1, self.te, self.bev = L, T0, T1, te, bev
        lo2, hi2 = self.V.min(0) - 0.2, self.V.max(0) + 0.2
        corners = [self.O + self.M[:, 0] * a + self.M[:, 1] * b + self.M[:, 2] * c
                   for a in (lo2[0], hi2[0]) for b in (lo2[1], hi2[1]) for c in (-T0, T0)]
        super().__init__(self._d, np.min(corners, 0), np.max(corners, 0))

    def _d(self, X, Y, Z):
        dx, dy, dz = X - self.O[0], Y - self.O[1], Z - self.O[2]
        M = self.M
        a = M[0, 0] * dx + M[1, 0] * dy + M[2, 0] * dz
        b = M[0, 1] * dx + M[1, 1] * dy + M[2, 1] * dz
        n = M[0, 2] * dx + M[1, 2] * dy + M[2, 2] * dz
        a, b = np.broadcast_arrays(a, b)
        d2 = _poly_sdf(a, b, self.V)
        s = np.minimum.reduce([_pl_dist(a, b, e) for e in self.edges])
        W = np.interp(a, self.wa, self.wv)
        Tb = (self.T0 + (self.T1 - self.T0) * np.clip(a / self.L, 0, 1)) / 2
        x = np.clip(s / (0.8 * W), 0, 1)
        lens = self.te / 2 + (Tb - self.te / 2) * (1 - (1 - x) ** 2)
        half = np.minimum(lens, self.te / 2 + self.bev * s)
        if self.fuller is not None:  # fuller: a smooth gaussian groove running parallel to the spine
            sp, c, w, dep, a1 = self.fuller
            ds = _pl_dist(a, b, sp)
            ramp = np.clip(a / 0.6, 0, 1) * np.clip((a1 - a) / 1.2, 0, 1)
            half = half - dep * ramp * np.exp(-((ds - c) / w) ** 2)
        dn = np.abs(n) - half
        return np.maximum(d2, dn * 0.85)


def scimitar(f, hc, axis, edge, seed, L=7.2):
    """Forged scimitar gripped at hc, the blade along `axis` curving back toward the spine, its cutting edge
    toward `edge`. Returns the blade root."""
    ax = _n(axis)
    eb = _perp(edge, ax)
    nn = np.cross(ax, eb)
    M = np.stack([ax, eb, nn], 1)
    O = hc + ax * 1.5  # blade root, just above the guard
    Wd = lambda a, b, z=0.0: O + ax * a + eb * b + nn * z
    rf = config.r_feature
    # ---- outline: spine, clipped false edge, point, convex cutting edge
    cb_, ce_ = config.fdm_pick((1.75, 1.8), (1.3, 1.9))  # FDM keeps the earlier, gentler outline (#502 thin audit)
    cl = lambda a: -cb_ * (np.clip(a, 0, None) / L) ** ce_  # centre line bends back toward the spine
    w0_, w1_, wp_ = config.fdm_pick((0.5, 0.58, 1.7), (0.52, 0.45, 1.3))
    we = lambda u: w0_ + w1_ * np.clip((u - 0.05) / 0.75, 0, 1) ** wp_  # narrow at the guard, flaring to the yelman
    ac = 0.7 * L
    tip = np.array([L, cl(L) - 0.28])
    spine = [np.array([a, cl(a) - 0.4]) for a in np.linspace(-0.1, ac, 12)]
    false = [spine[-1], np.array([0.5 * (ac + L), 0.5 * (spine[-1][1] + tip[1]) + 0.07]), tip]
    edge_pts = []
    for a in np.linspace(-0.1, L, 34):
        u = a / L
        if u <= 0.8:
            bb = cl(a) + we(u)
        else:
            q = min((u - 0.8) / 0.2, 1.0)
            bb = cl(a) - 0.28 + (we(0.8) + 0.28) * math.sqrt(max(0.0, 1 - q ** 1.7))
        edge_pts.append(np.array([a, bb]))
    edge_pts[-1] = tip
    V = spine + false[1:-1] + edge_pts[::-1]
    wa = np.linspace(0, L, 30)
    wv = np.maximum([we(min(a / L, 0.8)) + 0.4 for a in wa], 0.3)
    T0, T1 = config.fdm_pick(1.0, 1.35), config.fdm_pick(0.82, 1.15)
    te = config.fdm_pick(0.72, 1.02)
    ful = None if config.FDM else (np.array(spine), 0.3, 0.11, 0.09, 0.6 * L)
    bl = ScimitarBlade(O, M, V, [np.array(edge_pts[2:]), np.array(false)], (wa, wv), L, T0, T1, te, 0.5, fuller=ful)
    f.add(bl, k=0.0)
    rt_ = config.fdm_pick(0.3, 0.52)  # a slightly rounded point (FDM: well rounded), not a knife tip
    f.add(Sphere(Wd(L - rt_ * 0.85, cl(L) - 0.15), rt_), k=0.15)
    for u, r in ((0.33, 0.22), (0.58, 0.2)) if not config.FDM else ((0.45, 0.38),):  # nicks in the edge
        a = u * L
        # a notch cut through the full thickness of the edge (a sphere left a round pit on the edge flat)
        f.sub(Ellipsoid(Wd(a, cl(a) + we(u) + r * 0.35), (r * 1.3, r, 1.2), M), k=0.02)
    # ---- crossguard: a bar across the blade root, knobbed quillons curling toward the blade (edge side)
    # and toward the pommel (spine side), and a langet over the blade
    gt = config.fdm_pick(0.45, 0.6)
    f.add(Box(Wd(-0.28, 0.1), (0.26, 0.85, gt), 0.12, M), k=0.06)
    rq = rf(0.36)
    f.add(Cone(Wd(-0.28, 0.85), Wd(-0.05, 1.2), rq, rq * 0.95), k=0.06)
    f.add(Ellipsoid(Wd(0.02, 1.28), (0.32, 0.3, max(gt, rf(0.36))), M), k=0.06)
    f.add(Cone(Wd(-0.28, -0.65), Wd(-0.5, -0.95), rq, rq * 0.95), k=0.06)
    f.add(Ellipsoid(Wd(-0.55, -1.02), (0.32, 0.3, max(gt, rf(0.36))), M), k=0.06)
    f.add(Box(Wd(0.18, 0.1), (0.32, 0.4, T0 / 2 + 0.1), 0.1, M), k=0.05)  # langet
    # ---- grip: curving toward the edge at the pommel, spiral leather wrap, beaked pommel, peened tang
    rg = config.r_haft(0.42)
    gp = [Wd(-0.45 - 2.6 * t, 0.12 + 0.35 * t * t) for t in np.linspace(0, 1, 6)]
    tube(f, gp, [rg * 0.95, rg, rg, rg, rg * 0.95, rg * 0.9], k=0.04)
    n_turn = 6
    pts = [Wd(-0.45 - 2.6 * t, 0.12 + 0.35 * t * t) + (rg + 0.02) * (math.cos(2 * math.pi * n_turn * t) * eb + math.sin(2 * math.pi * n_turn * t) * nn)
           for t in np.linspace(0.02, 0.98, n_turn * 10)]
    tube(f, pts, rf(0.16), k=0.03)
    pc = Wd(-3.25, 0.55)
    f.add(Ellipsoid(pc, (0.42, 0.5, config.fdm_pick(0.42, 0.55)), M), k=0.1)  # pommel cap
    f.add(Cone(pc + eb * 0.3, pc + eb * 0.85 + ax * 0.25, rf(0.3), rf(0.2)), k=0.08)  # beak toward the edge
    f.add(Sphere(pc - ax * 0.4 + eb * 0.05, rf(0.22)), k=0.04)  # peened tang
    return O


# ------------------------------------------------------------------ build
def wrap_spiral(f, a, b, turns, w, seed, tail=None):
    """Cloth strip wound in a spiral round a limb from a to b (rays from the axis), with an optional loose
    tail hanging from the top end toward `tail`."""
    ax = _n(b - a)
    u, v, _w = frame(ax)
    n = int(turns * 12) + 1
    rays = []
    for i, t in enumerate(np.linspace(0, 1, n)):
        ph = 2 * math.pi * turns * t
        rays.append((lerp(a, b, t), math.cos(ph) * u + math.sin(ph) * v + ax * 0.15))
    pts = []
    for p, nn in rays_points(f, rays, t_max=1.0):  # keep hits on this limb only
        q = p - a
        if np.linalg.norm(q - ax * (q @ ax)) < 1.0:
            pts.append((p, nn))
    run = []
    for pn in pts + [None]:  # strap each unbroken run (a ray that slipped past the limb breaks it)
        if pn is not None and (not run or np.linalg.norm(pn[0] - run[-1][0]) < 0.9):
            run.append(pn)
            continue
        if len(run) > 1:
            strap(f, run, w, 0.2, k=0.06)
        run = [pn] if pn is not None else []
    if tail is not None and pts:
        p, nn = pts[-1]
        q = p + nn * 0.1 + np.asarray(tail, float)
        f.add(Box(lerp(p, q, 0.5), (w / 2, config.fdm_pick(0.3, 0.5), float(np.linalg.norm(q - p)) / 2), 0.1,
                  _basis(q - p, nn)), k=0.08)


def build(seed=51):
    global HEAD_TOP, HEAD_C, SWORD_C
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.07, 0.078))
    Z = lambda z: H + z
    g = H + 0.05
    pelvis = np.array([0.1, 0.9, Z(7.5)])
    lean = rot_matrix(28, 0, -10)  # hunched: pitched well forward, turned a little toward the shield side
    L = Local(pelvis, lean)
    Rl = lean
    ops, shells = torso_ops(L)
    sh = {sx: L.p((sx * 2.2, 0.2, 4.1)) for sx in (-1, 1)}
    for sx in (-1, 1):
        ops.append(("add", Sphere(sh[sx], 0.55), 0.3))
    # ---- neck and head: thrust forward, chin up to look at the foe
    neck0 = L.p((0, 0.25, 4.4))
    head_c = L.p((0, -1.0, 7.6))
    head_R = rot_matrix(-8, 3, 2)
    P = lambda q: head_c + head_R @ np.asarray(q, float)
    ops.append(("add", Cone(neck0, P((0, 0.35, -1.0)), 0.8, 0.62), 0.45))  # stringy neck
    for sx in (-1, 1):
        ops.append(("add", Cone(P((sx * 1.05, 0.55, -1.05)), L.p((sx * 0.28, -1.05, 4.5)), config.fdm_pick(0.33, 0.5), config.fdm_pick(0.3, 0.5)), 0.25))  # sternocleidomastoids
    ops += nape_ops(L, P)
    hb, hd, ears = head_ops(head_c, head_R)
    ops += hb
    det = list(hd)
    # ---- crouched legs: weight on the forward left foot, right foot back on the ball with the heel up
    hips = {sx: L.p((sx * 1.15, 0.2, -0.35)) for sx in (-1, 1)}
    ankles = {1: np.array([2.55, -2.3, Z(1.05)]), -1: np.array([-2.5, 3.0, Z(1.55)])}
    poles = {1: (0.25, -1.0, 0.1), -1: (-0.15, -1.0, -0.2)}
    legs, feet = {}, []
    for sx in (-1, 1):
        K, A = two_bone(hips[sx], ankles[sx], 4.1, 3.95, poles[sx])
        legs[sx] = [hips[sx], K, A]
        lo_, _sf = leg_ops(hips[sx], K, A, sx)
        ops += lo_
        fo, fd = foot_ops(A, (0.3 * sx, -1.0, 0) if sx > 0 else (-0.2, -1.0, 0), g, sx, heel_lift=0.0 if sx > 0 else 0.55, shin=K - A)
        ops += fo
        feet += fd
    # ---- arms: scimitar cocked back over the right shoulder, shield pushed forward on the left
    r_hand = np.array([-4.3, 0.2, Z(14.0)])
    s_axis = _n((-0.25, 0.55, 0.8))
    r_out = _perp((-1.0, 0.15, 0.1), s_axis)
    rh = config.r_haft(0.42)
    r_el, _ = two_bone(sh[-1], r_hand + r_out * (rh + 0.7) - s_axis * 0.2, 2.9, 2.6, (-0.6, 0.5, -0.8))
    arms = {-1: [sh[-1], r_el, r_hand + r_out * (rh + 0.55) - s_axis * 0.15]}
    l_wr = np.array([2.35, -3.7, Z(10.0)])
    l_el, _ = two_bone(sh[1], l_wr, 2.9, 2.75, (0.8, 0.3, -0.6))
    arms[1] = [sh[1], l_el, l_wr]
    for sx, J in arms.items():
        ops += arm_ops(*J)
    # ---- field
    los, his = zip(*[p.bbox() for op, p, _k in ops + ears if op == "add"])
    lo, hi = np.min(los, 0) - 1.5, np.max(his, 0) + 1.5
    lo[:2] = np.minimum(lo[:2], -R_top)
    hi[:2] = np.maximum(hi[:2], R_top)
    hi[2] = max(hi[2], Z(25.0))
    f = Field(lo, hi, h)
    f.apply_ops(ops)
    f.apply_ops(det)
    skin_pass(f, seed)
    head_wrinkles(f, head_c, head_R, seed)  # before the ears, so no wart or crease lands on an ear
    f.apply_ops(ears)
    f.apply_ops(feet)
    rf = config.r_feature
    # ---- ribs under taut skin, costal arch, sternal furrow, clavicles, vertebra knobs, navel
    rc = L.p((0, -0.05, 2.95))
    for j, z in enumerate((3.75, 3.3, 2.85, 2.42, 2.02)):
        for sx in (-1, 1):
            a_end = 28 + 7 * j
            rays = [(rc + Rl @ np.array([0, 0, z - 2.95 - 0.55 * (1 - az / 130.0)]), Rl @ np.array([sx * math.sin(math.radians(az)), -math.cos(math.radians(az)), 0.0]))
                    for az in np.linspace(a_end, 130, 7)]
            pts = [p - nn * 0.07 for p, nn in rays_points(f, rays, t_max=4.0)]
            if len(pts) > 2:
                tube(f, pts, [0.1] + [0.13] * (len(pts) - 2) + [0.1], k=0.14)  # soft rib lines
    if not config.FDM:
        for sx in (-1, 1):  # costal arch: lower border of the ribs rising to the sternum
            rays = [(rc, Rl @ _n((sx * x, -1.0, zz))) for x, zz in ((0.05, -0.35), (0.3, -0.55), (0.6, -0.72), (0.95, -0.8))]
            tube(f, [p + nn * 0.02 for p, nn in rays_points(f, rays, t_max=4.0)], 0.07, k=0.06, op="sub")
        rays = [(rc, Rl @ _n((0, -1.0, zz))) for zz in (-0.3, 0.05, 0.4, 0.75)]
        tube(f, [p + nn * 0.03 for p, nn in rays_points(f, rays, t_max=4.0)], 0.1, k=0.08, op="sub")  # sternal furrow
        p = f.surface_point(L.p((0, -0.3, 1.25)), Rl @ np.array([0, -1.0, -0.1]), t_max=4.0)
        if p is not None:
            f.sub(Sphere(p, 0.15), k=0.06)  # navel
    for sx in (-1, 1):  # clavicles, with the hollow above them
        rays = [(L.p((sx * x, -0.2, 4.15)), Rl @ _n((sx * 0.1, -1.0, 0.75))) for x in np.linspace(0.3, 1.95, 6)]
        pts = [p - nn * 0.05 for p, nn in rays_points(f, rays, t_max=3.0)]
        if len(pts) > 2:
            tube(f, pts, [0.17, 0.15, 0.14, 0.14, 0.15, 0.17][:len(pts)], k=0.08)
        if not config.FDM:
            q = f.surface_point(L.p((sx * 0.95, 0.1, 4.45)), Rl @ _n((0, -0.6, 1.0)), t_max=3.0)
            if q is not None:
                f.sub(Sphere(q, 0.2), k=0.12)
    for z in np.linspace(1.3, 4.6, 8):  # vertebra knobs along the hunched back
        q = f.surface_point(L.p((0, 0.4, z)), Rl @ np.array([0, 1.0, 0.15]), t_max=3.0)
        if q is not None:
            f.add(Sphere(q - Rl @ np.array([0, 0.12, 0]), 0.2), k=0.08)
    # ---- forearm tendons and veins
    for sx, (S, E_, W) in arms.items():
        fa = W - E_
        u, v, _w = frame(fa)
        for k_, ang in enumerate((20, 75, 200, 250)):
            a_ = math.radians(ang)
            d = math.cos(a_) * u + math.sin(a_) * v
            rays = [(lerp(E_, W, t), d) for t in (0.4, 0.6, 0.8, 0.97)]
            pts = [p - nn * 0.05 for p, nn in rays_points(f, rays, t_max=2.0)]
            if len(pts) > 2:
                tube(f, pts, [0.08, 0.1, 0.1, 0.09][:len(pts)], k=0.06)
    # ---- hide half-vest over the left shoulder and chest, a ragged hem of uneven tongues
    gr = config.fdm_pick(0.36, 0.45)
    sops = [("add", Ellipsoid(c_, np.array(r_) + gr, R_), k) for c_, r_, R_, k in shells[1:]]
    sops.append(("add", Sphere(sh[1], 0.55 + gr + 0.1), 0.5))
    for sx in (-1, 1):  # the pectorals and obliques under the hide as well, so none pokes through
        sops.append(("add", L.ell((sx * 0.82, -1.08, 3.72), (0.88 + gr, 0.36 + gr, 0.58 + gr)), 0.35))
        sops.append(("add", L.ell((sx * 1.55, -0.25, 1.4), (0.45 + gr, 0.9 + gr, 0.85 + gr)), 0.5))
    sops.append(("add", L.cone((0.3, 0.5, 4.7), (2.0, 0.3, 4.35), 0.55 + gr, 0.36 + gr), 0.45))

    def vest_cut(X, Y, Zg, d):
        dx, dy, dz = X - pelvis[0], Y - pelvis[1], Zg - pelvis[2]
        lx = Rl[0, 0] * dx + Rl[1, 0] * dy + Rl[2, 0] * dz
        ly = Rl[0, 1] * dx + Rl[1, 1] * dy + Rl[2, 1] * dz
        lz = Rl[0, 2] * dx + Rl[1, 2] * dy + Rl[2, 2] * dz
        # diagonal edge from the right side of the neck down to the left hip (in front) and to the right
        # shoulder blade (behind): keep the left / upper side
        wf = np.clip((0.9 - ly) / 1.2, 0.0, 1.0)  # 1 in front, 0 behind, blended over the flank
        s_ = wf * ((lx - 0.15) * 0.72 + (lz - 4.5) * 0.69) + (1 - wf) * ((lx + 0.9) * 0.6 + (lz - 4.6) * 0.8)
        rag = 0.15 * np.sin(lz * 4.0 + lx * 2.0) + 0.06 * np.sin(lz * 9.0 + 1.0)
        e = np.minimum(np.minimum(s_ + 0.2 + rag, 4.95 - lz),
                       lz - 1.65 - 0.25 * np.sin(np.arctan2(lx, -ly) * 4.0) - 0.08 * np.sin(lx * 5.0))  # ragged hem
        # inside the edges (e > 0); the hide thins toward its cut edges, so no free-standing lip is left
        return np.maximum(d, -e) + gr * 0.65 * np.clip(1.0 - e / 0.5, 0.0, 1.0)
    dv = layer(f, sops, vest_cut)
    in_v = member(f, dv)
    texture(f, in_v, 0.03, 0.55, seed + 3, stretch=(1.0, 1.0, 1.4), band=0.2)
    if not config.FDM:  # stitched seam down the vest and a stitched patch
        rays = [(L.p((1.25, -0.2, z)), Rl @ _n((0.35, -1.0, 0.0))) for z in np.linspace(1.9, 4.2, 9)]
        seam = rays_points(f, rays, t_max=4.0)
        tube(f, [p + nn * 0.03 for p, nn in seam], 0.05, k=0.02, op="sub")
        for (p, nn), (q, _m) in zip(seam[:-1], seam[1:]):
            m = (p + q) / 2 + nn * 0.05
            x = _n(np.cross(nn, q - p)) * 0.2
            f.sub(Cone(m - x, m + x, 0.045), k=0.015)
        pp = f.surface_point(L.p((1.2, 0.2, 2.6)), Rl @ _n((0.9, 0.4, 0.1)), t_max=4.0)
        if pp is not None:
            nn = grad(f, pp)
            u_ = _n(np.cross(nn, Rl @ np.array([0, 0, 1.0])))
            v_ = np.cross(nn, u_)
            f.add(Box(pp - nn * 0.1, (0.6, 0.5, 0.2), 0.08, np.stack([u_, v_, nn], 1)), k=0.05)
            for a in np.radians(np.arange(0, 360, 30)):
                q = pp + u_ * 0.52 * math.cos(a) + v_ * 0.43 * math.sin(a) + nn * 0.1
                f.sub(Sphere(q, 0.06), k=0.015)
    # ---- iron pauldron on the left shoulder over the hide
    out = _n(sh[1] - L.p((0, 0.1, 3.6)) + np.array([0, 0, 0.9]))
    pauldron(f, sh[1] + out * 0.02, out, r=1.3, lames=1)
    # ---- hide breech-wrap round the hips with a ragged hem over the tops of the thighs
    bops = [("add", Ellipsoid(shells[0][0], shells[0][1] + gr, shells[0][2]), 0.0),
            ("add", Ellipsoid(shells[1][0], shells[1][1] + gr, shells[1][2]), 0.6)]

    def breech_cut(X, Y, Zg, d):
        dx, dy, dz = X - pelvis[0], Y - pelvis[1], Zg - pelvis[2]
        lx = Rl[0, 0] * dx + Rl[1, 0] * dy + Rl[2, 0] * dz
        ly = Rl[0, 1] * dx + Rl[1, 1] * dy + Rl[2, 1] * dz
        lz = Rl[0, 2] * dx + Rl[1, 2] * dy + Rl[2, 2] * dz
        ang = np.arctan2(lx, -ly)
        hem = -0.8 + 0.2 * np.sin(ang * 5.0 + 0.5) + 0.08 * np.sin(ang * 9.0)
        e = np.minimum(1.05 - lz, lz - hem)
        return np.maximum(d, -e) + gr * 0.65 * np.clip(1.0 - e / 0.5, 0.0, 1.0)
    db = layer(f, bops, breech_cut)
    texture(f, member(f, db), 0.03, 0.55, seed + 5, stretch=(1.0, 1.0, 1.4), band=0.2)
    # ---- belt with a buckle, a flapped pouch and a tied sack; a hide flap hanging behind
    belt = rays_points(f, [(L.p((0, 0.1, 0.95)), Rl @ np.array([math.cos(a), math.sin(a), 0.0])) for a in np.radians(np.arange(0, 360, 12))], t_max=5.0)
    strap(f, belt, 0.65, 0.28, closed=True)
    th = config.fdm_pick(0.85, 1.1)
    pb = L.p((0, 1.6, 0.75))
    f.add(Flap(pb[0] + 0.4, 0.75, 0.95, pb[1] + 0.15, pb[1] + 0.95, pb[2] + 0.1, pb[2] - 3.0, th, seed + 41, lam=1.2, fold=0.32, phase=1.7), k=0.1)
    bk = f.surface_point(L.p((0, 0.1, 0.95)), Rl @ np.array([0, -1.0, 0]), t_max=5.0)
    if bk is not None:
        nb = Rl @ np.array([0, -1.0, 0])
        bM = _basis(nb, Rl @ np.array([0, 0, 1.0]))
        f.add(Box(bk + nb * 0.05, (0.45, 0.42, 0.3), 0.1, bM), k=0.04)  # buckle frame
        f.sub(Box(bk + nb * 0.48, (0.24, 0.22, 0.15), 0.05, bM), k=0.02)
        f.add(Cone(bk + nb * 0.25 + Rl @ np.array([0.0, 0, 0.3]), bk + nb * 0.25 - Rl @ np.array([0.0, 0, 0.3]), rf(0.09)), k=0.03)  # tongue
    for a, kind in ((-140, "pouch"), (35, "sack")):
        dirv = Rl @ np.array([math.cos(math.radians(a)), math.sin(math.radians(a)), 0.0])
        p = f.surface_point(L.p((0, 0.1, 0.95)), dirv, t_max=5.0)
        if p is None:
            continue
        dn = np.array([0, 0, -1.0])
        Mp = _basis(dirv, dn)  # columns: across, down, out
        if kind == "pouch":
            c0 = p + dirv * 0.22 + dn * 0.5
            f.add(Box(c0, (0.55, 0.6, 0.38), 0.25, Mp), k=0.15)  # pouch body
            f.add(Box(p + dirv * 0.15 + dn * 0.05, (0.3, 0.35, 0.3), 0.1, Mp), k=0.1)  # belt loop
            f.add(Box(c0 - dn * 0.28 + dirv * 0.2, (0.58, 0.36, config.fdm_pick(0.24, 0.3)), 0.12, Mp), k=0.1)  # flap
            f.add(Sphere(c0 + dirv * 0.46 - dn * 0.05, rf(0.13)), k=0.03)  # toggle
            if not config.FDM:
                for x in np.linspace(-0.45, 0.45, 6):
                    f.sub(Sphere(c0 + Mp[:, 0] * x + Mp[:, 1] * 0.45 + dirv * 0.36, 0.05), k=0.01)  # stitching
        else:
            c0 = p + dirv * 0.3 + dn * 0.85
            f.add(Ellipsoid(c0, (0.42, 0.5, 0.32), Mp), k=0.1)  # sack, hanging flat against the hip
            f.add(Cone(c0 - dn * 0.45, p + dirv * 0.25, 0.22, 0.2), k=0.08)  # gathered neck
            f.add(Sphere(c0 - dn * 0.5, rf(0.24)), k=0.04)  # tie
    # ---- cloth wraps: spiralling round the ankles and lower shins, and round the sword forearm
    for sx in (-1, 1):
        _Hp, K, A = legs[sx]
        wrap_spiral(f, lerp(A, K, -0.02), lerp(A, K, 0.42), 2.6, 0.42, seed + sx, tail=(sx * 0.2, -0.25, -0.4) if sx > 0 else None)
    S, E_, W = arms[-1]
    wrap_spiral(f, lerp(E_, W, 0.45), lerp(E_, W, 0.92), 2.2, 0.4, seed + 7)
    # ---- scimitar in the right hand
    for op, p, k in grip_hand_ops(r_hand, s_axis, r_out, rh, thumb_end=1):
        f.apply(p, op, k)
    edge = _perp((0.1, -0.8, 0.6), s_axis)
    SWORD_C = scimitar(f, r_hand, s_axis, edge, seed + 50)
    # ---- shield on the left forearm, the fist on its grip
    el, wr = arms[1][1], arms[1][2]
    fa = _n(wr - el)
    fb, fd = fist_ops(wr + fa * 0.42, (0, 0, 1.0), (1.0, 0.0, 0.0), s=0.72, rh=0.35)
    f.apply_ops(fb + fd)
    nrm = _n(np.array([0.3, -0.95, 0.1]))
    sc = lerp(el, wr, 0.55) + nrm * 1.05
    for t_ in (0.3, 0.8):  # arm straps to the shield
        a = lerp(el, wr, t_)
        f.add(Cone(a, a + nrm * 0.75, 0.4), k=0.1)
    battered_shield(f, sc, nrm, (0.1, 0, 1.0), seed + 9, t=config.fdm_pick(0.95, 1.1), chips=False)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    HEAD_C = head_c
    HEAD_TOP = head_top(head_c, head_R) - H
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + m_body


def measure_height(m):
    """Crown of the head (ears excluded) above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/goblin_scimitar.py",
#  "items": [
#   {"id": "detail:goblin_scimitar", "name": "Goblin (scimitar)", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 19.0, "preview": "dnd-minis/previews/detail/goblin_scimitar.jpg", "hp": 7, "armor_class": 15, "challenge": 0.25, "stat_block": "Goblin (SRD 5.1)", "engraved": "HP 7 (Goblin)",
#    "tags": {
#     "armor": ["hide"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["arctic", "caves", "desert", "feywild", "forest", "grassland", "hills", "jungle", "mountain", "ruins", "sewer", "swamp", "underdark", "urban"],
#     "features": ["fangs", "hunched", "pointed ears", "warts"],
#     "gear": ["belt", "pauldron", "pouch", "round shield", "sack"],
#     "origin": ["britannic", "irish", "scottish"],
#     "pose": ["crouching"],
#     "race": ["goblin"],
#     "role": ["warrior"],
#     "weapons": ["scimitar"]}}
#  ]}
# ///
