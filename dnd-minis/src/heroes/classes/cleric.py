"""Cleric: armoured battle-priest with a flanged mace raised beside the right shoulder and a heater shield
bearing a sun on the left forearm (port of the Dwarf Cleric detail pass, #22, onto any race).

A broad stance. A mail hauberk to the knee (ring relief on the skirt, the sleeves and over the shoulders)
under a barrel-chested cuirass (front and back plates, a plackart over the belly, a rolled neck edge); a
cleric's tabard hangs over it front and back from the neck to below the belt (stiff edges widening to the
hem, a hem bead, slanting drape folds, a sun embroidered on the front skirt); a wide belt with a large
buckle; plate pauldrons (a dome with a rolled edge and three half lames); gauntlets with flared cuffs and
lames over the backs of the hands; plate greaves and fan-winged poleyns over heavy boots. The holy symbol is
a domed medallion (rolled rim, a rayed sun in relief, a bail) on a chain of alternating links round the
neck. Mace: a wrapped haft, a collared pommel, six bevelled flanges on a collared core and a top spike.
Shield: a bowed heater shield with a rolled rim and a raised sun. Headgear: a riveted spangenhelm skull cap
(four riveted ridges, a finial boss, a nasal bar unless the race has a muzzle) with hinged cheek guards;
the face stays open. Base: a closed prayer book behind the right heel.
"""
from heroes.core import ClassKit


class Cleric(ClassKit):
    KEY = "cleric"
    NAME = "Cleric"
    RUST = True  # dnd-models/src/heroes/classes/cleric.rs
    TAGS = {"role": "cleric", "weapons": ["flanged mace"], "gear": ["heater shield", "holy symbol", "chain", "belt",
                                                                    "tabard", "prayer book"],
            "armor": "mixed", "features": ["helm", "cheek guards", "cuirass", "mail hauberk", "greaves", "boots"],
            "pose": "broad stance"}


KIT = Cleric()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/classes/cleric.py", "class": {"key": "cleric", "name": "Cleric"}}
# ///
