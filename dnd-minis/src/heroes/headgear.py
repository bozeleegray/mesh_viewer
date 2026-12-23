"""Headgear fitted to any race's cranium: the kit's helms, hoods and hats were sized on the human head;
`fitted` rescales and recentres the head frame to the race's skull (RaceKit.skull)."""
import numpy as np

HUMAN_SKULL_C = np.array([0.0, 0.3, 0.2])
HUMAN_SKULL_R = np.array([1.82, 2.2, 2.15])


def fitted(hero, grow=1.0):
    """(J copy, P) whose head frame matches the race's cranium, for headgear built on the human head."""
    c, r = hero.race.skull(hero)
    k = float(np.mean(np.asarray(r, float) / HUMAN_SKULL_R)) * grow
    J2 = dict(hero.J)
    J2["hs"] = hero.hs * k
    J2["head"] = hero.Ph(np.asarray(c, float) - HUMAN_SKULL_C * k)
    J2["crown"] = J2["head"] + hero.Rh @ (np.array([0, 0.2, 2.35]) * J2["hs"])
    P2 = lambda q: J2["head"] + hero.Rh @ (np.asarray(q, float) * J2["hs"])
    return J2, P2
