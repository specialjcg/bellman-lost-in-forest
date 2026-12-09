"""Ceiling of a finite rotation grid, witnessed by a shrunk and turned copy of Gibbs' path.

scale(path, theta) is the size of the smallest forest-shaped triangle holding the path turned by
theta: the path escapes every translation at that rotation iff scale >= 1. Gibbs' path has scale 1
at 9 tight rotations and cos(theta - 10 deg) / cos(10 deg) between the tight rotations 0 and 20.
Shrunk by s and turned by phi, it still escapes every rotation of a grid iff
s * scale(atom - phi) >= 1 for all atoms, so the grid cannot prove more than
2 / max_phi min_atoms scale(atom - phi).

Usage: python3 scripts/grid_ceiling.py
"""
import math

APEX_HALF_ANGLE = math.radians(10)
FOREST_HEIGHT = 0.5 / math.tan(APEX_HALF_ANGLE)
FOREST_SIDE = 0.5 / math.sin(APEX_HALF_ANGLE)
EDGE_NORMALS = [
    (0.0, -1.0),
    (FOREST_HEIGHT / FOREST_SIDE, 0.5 / FOREST_SIDE),
    (-FOREST_HEIGHT / FOREST_SIDE, 0.5 / FOREST_SIDE),
]
EDGE_LENGTHS = [1.0, FOREST_SIDE, FOREST_SIDE]
TWICE_FOREST_AREA = FOREST_HEIGHT
GIBBS_PATH = [(0.0, 0.0), (1.0, 0.0), (0.5, math.sqrt(3) / 2)]
GIBBS_LENGTH = 2.0
TIGHT_ROTATIONS = [0, 20, 100, 120, 140, 220, 240, 260, 340]
GRID_STEPS = [20, 10, 5, 2, 1]
SHIFT_SAMPLES = 2000


def scale(path, degrees):
    cosine, sine = math.cos(math.radians(degrees)), math.sin(math.radians(degrees))
    turned = [(cosine * across - sine * along, sine * across + cosine * along) for across, along in path]
    supports = [
        max(normal_across * across + normal_along * along for across, along in turned)
        for normal_across, normal_along in EDGE_NORMALS
    ]
    return sum(length * support for length, support in zip(EDGE_LENGTHS, supports)) / TWICE_FOREST_AREA


def grid_ceiling(step):
    atoms = [step * index for index in range(round(360 / step))]
    shifts = [step * index / SHIFT_SAMPLES for index in range(SHIFT_SAMPLES)]
    return GIBBS_LENGTH / max(min(scale(GIBBS_PATH, atom - shift) for atom in atoms) for shift in shifts)


def closed_form(step):
    return GIBBS_LENGTH * math.cos(APEX_HALF_ANGLE) / math.cos(APEX_HALF_ANGLE - math.radians(step) / 2)


def main():
    measured_tight = [degrees for degrees in range(360) if abs(scale(GIBBS_PATH, degrees) - 1) < 1e-9]
    assert measured_tight == TIGHT_ROTATIONS, measured_tight
    for degrees in range(21):
        arch = math.cos(math.radians(degrees) - APEX_HALF_ANGLE) / math.cos(APEX_HALF_ANGLE)
        assert abs(scale(GIBBS_PATH, degrees) - arch) < 1e-12, degrees

    print("step  rotations  ceiling  closed form")
    for step in GRID_STEPS:
        ceiling = grid_ceiling(step)
        assert abs(ceiling - closed_form(step)) < 1e-9, step
        print(f"{step:>4}  {round(360 / step):>9}  {ceiling:.5f}  {closed_form(step):.5f}")


if __name__ == "__main__":
    main()
