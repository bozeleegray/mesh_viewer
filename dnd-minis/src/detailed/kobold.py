"""Shared kobold kit for the Kobold (spear) (#54) and Kobold (dagger) (#55), Small, 25 mm base.

A small, wiry, dragon-descended reptile leaning well forward over bent digitigrade legs with the tail
as counterbalance. Trunk: a pinched waist under a narrow, deep ribcage with a keeled sternum, ribs
showing on the flanks and a hunched upper back; a short, muscular neck rises from the shoulders and
bends forward into the head in an S. Limbs are swept elliptical sections with muscle profiles rather
than tubes: a deltoid cap, biceps and triceps, a point of elbow and a forearm thick with flexors
tapering to a slim wrist; a heavy thigh (quadriceps, a lateral vastus bulge, hamstrings) to a forward
knee with a kneecap, a calf belly high behind the shin thinning to a heel tendon at the hock, a slim
metatarsus and three knuckled, padded, clawed toes with a dewclaw. The tail is thick at the root and
tapers steadily to a point along the base. Head: a dragon-like skull with a domed braincase, a long
snout to a blunt rostrum with nostrils on raised bosses, an overhanging upper jaw along a lip line
that curls up at the hinge, small irregular teeth with gaps, heavy brow ridges over lidded
slit-pupilled eyes, a rimmed eardrum, cheek spines and jaw-frill spurs, a dewlap, and two horns that
sweep back, curve down and taper to a point, ridged with tilted growth rings crowded at the root and a
keel along the outer curve. Hands: three knuckled fingers and an opposed thumb with hooked claws,
either splayed or closed right round a haft (`wrap_grip`). Skin, graded by region: transverse belly
scutes in rows that follow the trunk and neck (BodyLine coordinates), shrinking up the throat into
granules under the jaw; keeled dorsal scales in staggered rows down the back and over the tail; flat
polygonal plates on the snout and brow; small imbricate scales on the limbs, fine granules on the
head, hands, feet and tail tip, medium imbricate scales on the flanks; and a row of small recurved
spines from the nape down the spine and most of the tail, shrinking aft. The finished figure is scaled
by pose["scale"] about the base centre.

Gear helpers: rope belt and a ragged loincloth flap, a bone necklace, a fang necklace, a forged spear
(leaf blade with a midrib, socket, rawhide lashing, a crooked hafted shaft with grain and knots, a
bone fetish), crude notched daggers.

`catmull`, `capsule_w`, `scale_pass` and `forged_spear` are used by other creatures; keep them as
they are.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""

import numpy as np


def catmull(pts, n_per=6):
    P = np.asarray(pts, float)
    P = np.vstack([2 * P[0] - P[1], P, 2 * P[-1] - P[-2]])
    out = []
    for i in range(1, len(P) - 2):
        p0, p1, p2, p3 = P[i - 1], P[i], P[i + 1], P[i + 2]
        for t in np.linspace(0, 1, n_per, endpoint=False):
            out.append(0.5 * ((2 * p1) + (-p0 + p2) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t * t + (-p0 + 3 * p1 - 3 * p2 + p3) * t ** 3))
    out.append(P[-2])
    return np.array(out)
