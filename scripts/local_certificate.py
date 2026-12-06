"""Local analysis of Gibbs' path among two-segment paths S -> C -> E.

A kink value is the minimum of the scale over a window of rotations around a tight rotation of
Gibbs' path: the path escapes at every rotation of the window iff its kink value is >= 1.

Checks, in floating point:
1. closed forms of the 9 kink values: the side length at the 3 base positions,
   side * cos(70 deg - corner angle) / cos(10 deg) at the 6 leg positions;
2. first-order multipliers: grad(length) = sum_i y_i grad(kink_i), either with y = 1 on the two
   base positions of the path sides, or with y = 2/3, 2/3, 1/3, 1/3 on four leg positions only, or
   on the three positions where the chord ES lies along an edge of the forest (20, 120, 220 deg);
3. sharpness: every first-order move keeping the 6 leg kink values >= 1 lengthens the path, and so
   does every move keeping the 3 chord kink values >= 1.

Needs numpy. Usage: python3 scripts/local_certificate.py
"""
import itertools
import math

import numpy as np

APEX_HALF_ANGLE = math.radians(10)
BASE_ANGLE = math.radians(80)
FOREST_HEIGHT = 0.5 / math.tan(APEX_HALF_ANGLE)
FOREST_SIDE = 0.5 / math.sin(APEX_HALF_ANGLE)
EDGE_NORMALS = np.array(
    [[0.0, -1.0], [FOREST_HEIGHT / FOREST_SIDE, 0.5 / FOREST_SIDE], [-FOREST_HEIGHT / FOREST_SIDE, 0.5 / FOREST_SIDE]]
)
EDGE_LENGTHS = np.array([1.0, FOREST_SIDE, FOREST_SIDE])
TWICE_FOREST_AREA = FOREST_HEIGHT
VERTEX_NAMES = "SCE"
GIBBS_PATH = np.array([[0.0, 0.0], [1.0, 0.0], [0.5, math.sqrt(3) / 2]])
KINK_SIDE_AND_CORNER = {
    0: ("SC", None),
    20: ("SC", "S"),
    100: ("ES", "S"),
    120: ("ES", None),
    140: ("ES", "E"),
    220: ("CE", "E"),
    240: ("CE", None),
    260: ("CE", "C"),
    340: ("SC", "C"),
}
BASE_MULTIPLIERS = {0: 1.0, 240: 1.0}
LEG_MULTIPLIERS = {20: 2 / 3, 220: 2 / 3, 260: 1 / 3, 340: 1 / 3}
CHORD_LEG_WEIGHT = math.sqrt(3) / (math.sqrt(3) + math.tan(APEX_HALF_ANGLE))
CHORD_MULTIPLIERS = {20: CHORD_LEG_WEIGHT, 120: 2 - 2 * CHORD_LEG_WEIGHT, 220: CHORD_LEG_WEIGHT}
WINDOW_DEGREES = 9.0
SEARCH_ROUNDS = 90
DIFFERENCE_STEP = 1e-6
SAMPLE_COUNT = 200
SAMPLE_RADIUS = 0.02
RANDOM_SEED = 7
EXPECTED_GROWTH = 0.25


def scale(points, degrees):
    cosine, sine = math.cos(math.radians(degrees)), math.sin(math.radians(degrees))
    turned = points @ np.array([[cosine, sine], [-sine, cosine]])
    return float(EDGE_LENGTHS @ (turned @ EDGE_NORMALS.T).max(axis=0)) / TWICE_FOREST_AREA


def kink_value(points, tight):
    low, high = tight - WINDOW_DEGREES, tight + WINDOW_DEGREES
    for round_index in range(SEARCH_ROUNDS):
        first, second = low + (high - low) / 3, high - (high - low) / 3
        if scale(points, first) < scale(points, second):
            high = second
        else:
            low = first
    return scale(points, (low + high) / 2)


def closed_form(points, side, corner):
    vertex = dict(zip(VERTEX_NAMES, points))
    side_length = float(np.linalg.norm(vertex[side[0]] - vertex[side[1]]))
    if corner is None:
        return side_length
    first, second = (vertex[name] - vertex[corner] for name in VERTEX_NAMES if name != corner)
    corner_angle = math.acos(float(first @ second) / float(np.linalg.norm(first) * np.linalg.norm(second)))
    return side_length * math.cos(BASE_ANGLE - APEX_HALF_ANGLE - corner_angle) / math.cos(APEX_HALF_ANGLE)


def path_length(points):
    return float(np.linalg.norm(points[1] - points[0]) + np.linalg.norm(points[2] - points[1]))


def gradient(function):
    flat = GIBBS_PATH.flatten()
    partials = np.zeros(flat.size)
    for coordinate in range(flat.size):
        shift = np.zeros(flat.size)
        shift[coordinate] = DIFFERENCE_STEP
        forward = function((flat + shift).reshape(GIBBS_PATH.shape))
        backward = function((flat - shift).reshape(GIBBS_PATH.shape))
        partials[coordinate] = (forward - backward) / (2 * DIFFERENCE_STEP)
    return partials


def shape_basis():
    turn = [component for across, along in GIBBS_PATH for component in (-along, across)]
    rigid_motions = np.array([[1, 0, 1, 0, 1, 0], [0, 1, 0, 1, 0, 1], turn], dtype=float)
    return np.linalg.svd(rigid_motions)[2][len(rigid_motions):].T


def slowest_growth(constraints, length_gradient):
    growths = []
    for first, second in itertools.combinations(range(len(constraints)), 2):
        direction = np.cross(constraints[first], constraints[second])
        if np.linalg.norm(direction) < 1e-12:
            continue
        for ray in (direction, -direction):
            if (constraints @ ray > -1e-9).all():
                growths.append(float(length_gradient @ ray) / float(np.linalg.norm(ray)))
    return min(growths)


def main():
    generator = np.random.default_rng(RANDOM_SEED)
    worst_gap = 0.0
    for sample in range(SAMPLE_COUNT):
        points = GIBBS_PATH + generator.uniform(-SAMPLE_RADIUS, SAMPLE_RADIUS, size=GIBBS_PATH.shape)
        for tight, (side, corner) in KINK_SIDE_AND_CORNER.items():
            worst_gap = max(worst_gap, abs(kink_value(points, tight) - closed_form(points, side, corner)))
    assert worst_gap < 1e-12, worst_gap

    basis = shape_basis()
    tights = list(KINK_SIDE_AND_CORNER)
    jacobian = np.array([gradient(lambda points, tight=tight: kink_value(points, tight)) for tight in tights]) @ basis
    length_gradient = gradient(path_length) @ basis
    for multipliers in (BASE_MULTIPLIERS, LEG_MULTIPLIERS, CHORD_MULTIPLIERS):
        weights = np.array([multipliers.get(tight, 0.0) for tight in tights])
        assert np.linalg.norm(jacobian.T @ weights - length_gradient) < 1e-6, multipliers

    leg_rows = [row for row, tight in enumerate(tights) if KINK_SIDE_AND_CORNER[tight][1] is not None]
    growth = slowest_growth(jacobian[leg_rows], length_gradient)
    assert growth > EXPECTED_GROWTH, growth
    chord_rows = [row for row, tight in enumerate(tights) if tight in CHORD_MULTIPLIERS]
    chord_growth = slowest_growth(jacobian[chord_rows], length_gradient)
    assert chord_growth > EXPECTED_GROWTH, chord_growth

    print(f"closed forms: largest gap {worst_gap:.1e} over {SAMPLE_COUNT} triangles")
    print(f"multipliers on base positions {BASE_MULTIPLIERS} and on leg positions {LEG_MULTIPLIERS}: checked")
    chord_weights = {tight: round(weight, 4) for tight, weight in CHORD_MULTIPLIERS.items()}
    print(f"multipliers on chord positions {chord_weights}: checked")
    print(f"sharpness with the 6 leg positions only: length grows by at least {growth:.4f} per unit move")
    print(f"sharpness with the 3 chord positions only: length grows by at least {chord_growth:.4f} per unit move")


if __name__ == "__main__":
    main()
