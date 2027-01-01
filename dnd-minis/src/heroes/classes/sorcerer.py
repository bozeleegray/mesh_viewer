"""Sorcerer: innate caster in a casting stance, a jagged lightning bolt striking the floor from the thrown-out
right palm, a short carved wand in the left hand (port of the Half-Elf Sorcerer detail pass onto any race;
the race supplies the head and hair).

Left foot forward and turned out, right foot back, weight forward, chest and head turned toward the casting
side. The right arm is thrown out forward with an open, spread hand; from its palm a zig-zag lightning bolt
strikes the floor (three forks, crackle sparks at the palm, a scorch burst at the strike point); the left
hand holds a wand pointing forward-down (ringed handle, spiral groove, pommel, rounded tip). A folded
under-robe and an open outer coat with rolled front edges whose hem is swept back and sideways by the magic
(flattened folds, billowing lobes, tubular fold ridges), a stiff standing collar open in front with rolled
edges, billowing sleeves with hollow turned cuffs and long wind-pushed drapes, a sash with a knot and two
wind-blown, fringed tails. An arcane ring with twelve raised runes is fused to the hem and held on the floor
by three flame-like wisps. Soft shoes. Bare head. Flagstone base.
"""
from heroes.core import ClassKit


class Sorcerer(ClassKit):
    KEY = "sorcerer"
    NAME = "Sorcerer"
    RUST = True  # dnd-models/src/heroes/classes/sorcerer.rs
    TAGS = {"role": "sorcerer", "weapons": ["wand"], "gear": ["sash", "arcane ring"], "armor": "none",
            "features": ["robe", "coat", "standing collar", "magic effect", "lightning"], "pose": "casting"}


KIT = Sorcerer()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/classes/sorcerer.py", "class": {"key": "sorcerer", "name": "Sorcerer"}}
# ///
