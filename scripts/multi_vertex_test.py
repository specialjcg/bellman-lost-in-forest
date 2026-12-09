"""Numerical test of the local conjecture on paths with several vertices near Gibbs' path.

A kink value is the minimum of the scale over a window of rotations around a tight rotation of
Gibbs' path. ratio(path, rotations) = length / smallest kink value over these rotations: the length
of the copy of the path rescaled to just escape around them. A set of tight rotations can certify
the local conjecture only if no nearby path has a ratio below 2.

At each tight rotation one side of the triangle S, C, E lies along an edge of the forest: SC at 0,
100 and 260 deg, CE at 140, 240 and 340 deg, and the chord ES, which is not part of the path, at
20, 120 and 220 deg.

Checks, in floating point:
1. an outward bump on a side of the path relaxes exactly the three rotations of that side, so the
   chord rotations are the only ones no bump relaxes;
2. hence the four leg rotations that certify two-segment paths (20, 220, 260, 340) fail, and so do
   the six leg rotations: V-shaped paths with a bump on each side have a ratio below 2;
3. hooks at the ends never shorten the path;
4. descents on 10-vertex paths find again a ratio below 2 for these two sets, and none with the
   three chord rotations alone or with all rotations;
5. chord certificate. A chord of a path is a line that supports it and touches it at two vertices.
   Laid along each edge of the forest it gives three scales; weighted by the chord multipliers,
   their sum only involves five support values: along the outward normal of the chord, and 100 and
   160 deg on either side of it. Summation by parts bounds this sum by the length when the path
   meets (chord start, support at +100), then (supports at +160 and -160), then (chord end, support
   at -100): every partial sum of the contact vectors then has norm at most 1. Checked: the
   five-support formula, the partial sums, and length >= weighted chord scales on the bumped V
   paths, the hooks and the descents, where every path visited has such a chord;
6. forced order near Gibbs' path. Sampled paths at Frechet distance at most 0.05 from Gibbs' path,
   each vertex matched to a known Gibbs parameter b in [0, 2]: a support in a direction psi is
   matched to a parameter where Gibbs' path reaches its maximum minus 2 * 0.05; the path has a chord
   tilted by at most arcsin(2 * 0.05) from Gibbs' chord; its six contacts have parameters in the
   three zones of the hand proof, so they come in the admissible order.

Needs numpy. Usage: python3 scripts/multi_vertex_test.py
"""
import functools
import itertools
import math
import operator

import numpy as np

from local_certificate import (
    APEX_DEGREES,
    APEX_HALF_ANGLE,
    BASE_DEGREES,
    CHORD_MULTIPLIERS,
    EDGE_LENGTHS,
    EDGE_NORMALS,
    EXACT_TOLERANCE,
    GIBBS_PATH,
    HALF_TURN_DEGREES,
    KINK_SIDE_AND_CORNER,
    LEG_MULTIPLIERS,
    TWICE_FOREST_AREA,
    WINDOW_DEGREES,
)

START, CORNER, END = GIBBS_PATH
GIBBS_LENGTH = 2.0
GIBBS_APEX = 60.0
AXIS_HEADING = 150.0
EDGE_NORMAL_HEADINGS = np.degrees(np.arctan2(EDGE_NORMALS[:, 1], EDGE_NORMALS[:, 0]))
QUARTER_TURNS = np.array([90.0, -90.0])
TIGHT_ROTATIONS = sorted(KINK_SIDE_AND_CORNER)
ROTATIONS_RELAXED_BY_A_BUMP_ON = {"SC": [0, 100, 260], "CE": [140, 240, 340]}
ROTATION_SETS = {
    "3 chord rotations": sorted(CHORD_MULTIPLIERS),
    "4 leg rotations": sorted(LEG_MULTIPLIERS),
    "6 leg rotations": sorted(tight for tight, (side, corner) in KINK_SIDE_AND_CORNER.items() if corner),
}
ALL_ROTATIONS = "all rotations"
CHORD_CERTIFICATE = "weighted chord scales"
CHORD_TIGHTS = np.array(sorted(CHORD_MULTIPLIERS), dtype=float)
CHORD_WEIGHTS = np.array([CHORD_MULTIPLIERS[tight] for tight in sorted(CHORD_MULTIPLIERS)])
BASE_CORNER_TURN = float(HALF_TURN_DEGREES - BASE_DEGREES)
APEX_TURN = float(HALF_TURN_DEGREES - APEX_DEGREES)
CHORD_NORMAL_WEIGHT = math.sqrt(3) + math.tan(APEX_HALF_ANGLE)
BASE_CORNER_WEIGHT = 1 / (2 * math.cos(APEX_HALF_ANGLE))
APEX_WEIGHT = math.sqrt(3) / (2 * math.cos(2 * APEX_HALF_ANGLE))
SUPPORT_WEIGHT_BY_TURN = {
    0.0: CHORD_NORMAL_WEIGHT,
    BASE_CORNER_TURN: BASE_CORNER_WEIGHT,
    -BASE_CORNER_TURN: BASE_CORNER_WEIGHT,
    APEX_TURN: APEX_WEIGHT,
    -APEX_TURN: APEX_WEIGHT,
}
SUPPORT_FORMULA_TRIALS = 2000
LARGEST_POINT_SET = 12
NORM_DECIMALS = 4
FRECHET_RADIUS = 0.05
CHORD_TILT_WINDOW = 6.0
FORCED_ORDER_PATHS = 3000
FORCED_ORDER_VERTICES = (3, 40)
LEMMA_DIRECTIONS = np.arange(0.0, 360.0, 5.0)
CORNER_PARAMETER = 1.0
END_PARAMETER = 2.0
CROWD_SPREAD = 0.4
APEX_AND_BUMP_BEATING = {"4 leg rotations": (58.0, 0.025), "6 leg rotations": (59.8, 0.01)}
TOLERANCE = 1e-9
BUMP_DEPTHS = (0.01, 0.05)
HOOK_REACHES = (0.01, 0.03)
HOOK_HEADINGS = range(0, 360, 5)
GRID_STEP = 0.002
GRID_SLACK = 1e-4
SEARCH_RADIUS = 0.05
DESCENT_COUNT = 12
DESCENT_ROUNDS = 3000
START_JITTER = 1e-3
FIRST_STEP = 2e-3
STEP_GROWTH = 1.3
STEP_DECAY = 0.98
SMALLEST_STEP = 1e-7
RANDOM_SEED = 11


def scales(points, rotations):
    radians = np.radians(rotations)
    cosine, sine = np.cos(radians)[:, None], np.sin(radians)[:, None]
    across = cosine * EDGE_NORMALS[:, 0] + sine * EDGE_NORMALS[:, 1]
    along = -sine * EDGE_NORMALS[:, 0] + cosine * EDGE_NORMALS[:, 1]
    supports = (across[:, :, None] * points[:, 0] + along[:, :, None] * points[:, 1]).max(axis=2)
    return supports @ EDGE_LENGTHS / TWICE_FOREST_AREA


def support_change_rotations(points):
    # Between two rotations where a support changes vertex, the scale is a positive sinusoid, hence
    # concave: its minimum over an interval is reached at such a rotation or at an end of the interval.
    first, second = np.triu_indices(len(points), k=1)
    gaps = points[first] - points[second]
    gap_headings = np.degrees(np.arctan2(gaps[:, 1], gaps[:, 0]))
    return (EDGE_NORMAL_HEADINGS[None, :, None] - gap_headings[:, None, None] + QUARTER_TURNS).ravel()


def kink_value(points, tight):
    offsets = (support_change_rotations(points) - tight + 180.0) % 360.0 - 180.0
    inside = offsets[np.abs(offsets) <= WINDOW_DEGREES]
    candidates = tight + np.concatenate([inside, [-WINDOW_DEGREES, WINDOW_DEGREES]])
    return float(scales(points, candidates).min())


def path_length(points):
    return float(np.linalg.norm(np.diff(points, axis=0), axis=1).sum())


def ratio(points, tights):
    return path_length(points) / min(kink_value(points, tight) for tight in tights)


def ratio_over_all_rotations(points):
    return path_length(points) / float(scales(points, support_change_rotations(points)).min())


def unit(heading):
    return np.array([math.cos(math.radians(heading)), math.sin(math.radians(heading))])


def clockwise_hull_edges(points):
    by_position = sorted(range(len(points)), key=lambda index: tuple(points[index]))

    def turns_left(before, middle, after):
        first, second = points[middle] - points[before], points[after] - points[middle]
        return first[0] * second[1] - first[1] * second[0] > 0

    def chain(indices):
        kept = []
        for index in indices:
            while len(kept) >= 2 and not turns_left(kept[-2], kept[-1], index):
                kept.pop()
            kept.append(index)
        return kept[:-1]

    corners = chain(by_position) + chain(by_position[::-1])
    return list(zip(corners[1:] + corners[:1], corners))


def support_vertices(points, heading):
    heights = points @ unit(heading)
    return np.flatnonzero(heights >= heights.max() - EXACT_TOLERANCE)


def vertices_at(points, vertex):
    return np.flatnonzero(np.linalg.norm(points - points[vertex], axis=1) <= EXACT_TOLERANCE)


def contact_groups(points, chord_ends, axis):
    start, end = chord_ends
    return [
        (vertices_at(points, start), support_vertices(points, axis + BASE_CORNER_TURN)),
        (support_vertices(points, axis + APEX_TURN), support_vertices(points, axis - APEX_TURN)),
        (vertices_at(points, end), support_vertices(points, axis - BASE_CORNER_TURN)),
    ]


def in_path_order(groups):
    first, middle, last = groups
    earliest = max(candidates.min() for candidates in first)
    latest = min(candidates.max() for candidates in last)
    return all(((candidates >= earliest) & (candidates <= latest)).any() for candidates in middle)


def admissible_chord_axes(points):
    axes = []
    for start, end in clockwise_hull_edges(points):
        chord = points[end] - points[start]
        # The path lies on the right of a clockwise hull edge: the outward normal is a quarter turn to its left.
        axis = math.degrees(math.atan2(chord[1], chord[0])) + 90.0
        groups = contact_groups(points, (start, end), axis)
        if in_path_order(groups) or in_path_order(groups[::-1]):
            axes.append(axis)
    return axes


def weighted_chord_scales(points, axis):
    return float(CHORD_WEIGHTS @ scales(points, CHORD_TIGHTS + AXIS_HEADING - axis))


def chord_certificate_ratio(points):
    certified_lengths = [weighted_chord_scales(points, axis) for axis in admissible_chord_axes(points)]
    assert certified_lengths, "no chord whose contacts are met in the admissible order"
    return GIBBS_LENGTH * path_length(points) / max(certified_lengths)


OBJECTIVES = {
    **{name: functools.partial(ratio, tights=tights) for name, tights in ROTATION_SETS.items()},
    ALL_ROTATIONS: ratio_over_all_rotations,
    CHORD_CERTIFICATE: chord_certificate_ratio,
}


def bumped_v(apex, depth_on_sc, depth_on_ce):
    toward_start, toward_end = AXIS_HEADING + apex / 2, AXIS_HEADING - apex / 2
    start, end = CORNER + unit(toward_start), CORNER + unit(toward_end)
    bump_on_sc = (start + CORNER) / 2 + depth_on_sc * unit(toward_start + 90)
    bump_on_ce = (CORNER + end) / 2 + depth_on_ce * unit(toward_end - 90)
    return np.array([start, bump_on_sc, CORNER, bump_on_ce, end])


def with_one_hook(reach, heading):
    return np.array([START + reach * unit(heading), *GIBBS_PATH])


def with_two_hooks(reach, heading):
    return np.array([*with_one_hook(reach, heading), END + reach * unit(2 * AXIS_HEADING - heading)])


def gibbs_template():
    def thirds(first, second):
        return [first + (second - first) * fraction for fraction in (1 / 3, 2 / 3)]

    return np.array([START, START, *thirds(START, CORNER), CORNER, CORNER, *thirds(CORNER, END), END, END])


def kink_excesses(points):
    return {tight: kink_value(points, tight) - 1 for tight in TIGHT_ROTATIONS}


def check_bumps():
    assert max(abs(excess) for excess in kink_excesses(GIBBS_PATH).values()) < TOLERANCE
    never_relaxed = set(TIGHT_ROTATIONS)
    for depth in BUMP_DEPTHS:
        for side, bumped in (("SC", bumped_v(GIBBS_APEX, depth, 0.0)), ("CE", bumped_v(GIBBS_APEX, 0.0, depth))):
            excesses = kink_excesses(bumped)
            relaxed = [tight for tight, excess in excesses.items() if excess > TOLERANCE]
            assert relaxed == ROTATIONS_RELAXED_BY_A_BUMP_ON[side], (side, excesses)
            assert all(abs(excess) < TOLERANCE for tight, excess in excesses.items() if tight not in relaxed), excesses
            never_relaxed -= set(relaxed)
            smallest_relief = min(excesses[tight] for tight in relaxed)
            print(
                f"bump of {depth} on {side}: length {path_length(bumped) - GIBBS_LENGTH:+.5f},"
                f" kink values {smallest_relief:+.6f} at {relaxed}, unchanged elsewhere"
            )
    assert sorted(never_relaxed) == ROTATION_SETS["3 chord rotations"], never_relaxed


def check_exact_minima(points):
    window = np.arange(-WINDOW_DEGREES, WINDOW_DEGREES + GRID_STEP / 2, GRID_STEP)
    for tight in TIGHT_ROTATIONS:
        on_grid = float(scales(points, tight + window).min())
        assert -TOLERANCE < on_grid - kink_value(points, tight) < GRID_SLACK, tight


def check_bumped_v_paths():
    for name, (apex, depth) in APEX_AND_BUMP_BEATING.items():
        points = bumped_v(apex, depth, depth)
        check_exact_minima(points)
        ratios = {other: objective(points) for other, objective in OBJECTIVES.items()}
        assert ratios[name] < GIBBS_LENGTH - TOLERANCE, ratios
        never_beaten = ("3 chord rotations", ALL_ROTATIONS, CHORD_CERTIFICATE)
        assert min(ratios[other] for other in never_beaten) > GIBBS_LENGTH, ratios
        print(
            f"V of {apex} deg with a bump of {depth} on each side: ratio {ratios[name]:.6f} with the {name},"
            f" {ratios[ALL_ROTATIONS]:.6f} with all rotations,"
            f" {ratios[CHORD_CERTIFICATE]:.6f} with the {CHORD_CERTIFICATE}"
        )


def smallest_excess(objective, hooked, reach):
    return min(objective(hooked(reach, heading)) for heading in HOOK_HEADINGS) - GIBBS_LENGTH


def check_hooks():
    for reach in HOOK_REACHES:
        for name, objective in OBJECTIVES.items():
            one_hook = smallest_excess(objective, with_one_hook, reach)
            two_hooks = smallest_excess(objective, with_two_hooks, reach)
            assert one_hook > TOLERANCE and two_hooks > -TOLERANCE, (reach, name, one_hook, two_hooks)
            print(f"hooks of {reach}, {name}: ratio - 2 at least {one_hook:+.5f} with one, {two_hooks:+.5f} with two")


def within_radius(base, points):
    offsets = points - base
    norms = np.linalg.norm(offsets, axis=1, keepdims=True)
    return base + offsets * np.minimum(1.0, SEARCH_RADIUS / np.maximum(norms, SMALLEST_STEP))


def descend(objective, base, generator):
    best_points = base + START_JITTER * generator.normal(size=base.shape)
    best_ratio, step = objective(best_points), FIRST_STEP
    for round_index in range(DESCENT_ROUNDS):
        candidate = within_radius(base, best_points + step * generator.normal(size=base.shape))
        candidate_ratio = objective(candidate)
        if candidate_ratio < best_ratio:
            best_points, best_ratio, step = candidate, candidate_ratio, step * STEP_GROWTH
        else:
            step = max(step * STEP_DECAY, SMALLEST_STEP)
    return best_ratio


def check_descents():
    base = gibbs_template()
    for name, objective in OBJECTIVES.items():
        generator = np.random.default_rng(RANDOM_SEED)
        best_ratio = min(descend(objective, base, generator) for descent in range(DESCENT_COUNT))
        assert (best_ratio < GIBBS_LENGTH - TOLERANCE) == (name in APEX_AND_BUMP_BEATING), (name, best_ratio)
        print(f"{DESCENT_COUNT} descents on {len(base)}-vertex paths, {name}: best ratio {best_ratio:.6f}")


def worst_support_formula_gap(generator):
    worst_gap = 0.0
    for trial in range(SUPPORT_FORMULA_TRIALS):
        points = generator.uniform(-1.0, 1.0, size=(generator.integers(2, LARGEST_POINT_SET + 1), 2))
        axis = generator.uniform(0.0, 360.0)
        weighted_supports = sum(
            weight * (points @ unit(axis + turn)).max() for turn, weight in SUPPORT_WEIGHT_BY_TURN.items()
        )
        worst_gap = max(worst_gap, abs(weighted_supports - weighted_chord_scales(points, axis)))
    return worst_gap


def admissible_partial_sum_norms():
    half_chord = CHORD_NORMAL_WEIGHT / 2 * unit(0.0)
    groups = [
        [half_chord, BASE_CORNER_WEIGHT * unit(BASE_CORNER_TURN)],
        [APEX_WEIGHT * unit(APEX_TURN), APEX_WEIGHT * unit(-APEX_TURN)],
        [half_chord, BASE_CORNER_WEIGHT * unit(-BASE_CORNER_TURN)],
    ]
    norms = []
    for arrangement in itertools.product(*(itertools.permutations(group) for group in groups)):
        partial_sums = np.cumsum([vector for group in arrangement for vector in group], axis=0)
        assert np.linalg.norm(partial_sums[-1]) < TOLERANCE, partial_sums[-1]
        norms.extend(np.linalg.norm(partial_sums[:-1], axis=1))
    return norms


def check_chord_certificate():
    worst_gap = worst_support_formula_gap(np.random.default_rng(RANDOM_SEED))
    assert worst_gap < TOLERANCE, worst_gap
    norms = admissible_partial_sum_norms()
    assert max(norms) < 1 + TOLERANCE, max(norms)
    assert len(admissible_chord_axes(GIBBS_PATH)) == 1
    assert abs(chord_certificate_ratio(GIBBS_PATH) - GIBBS_LENGTH) < TOLERANCE
    # Two vertices tie for the supports under the chord: only the second one comes in the admissible order.
    corner_met_twice = np.array([CORNER, START, CORNER, END])
    assert abs(chord_certificate_ratio(corner_met_twice) - path_length(corner_met_twice)) < TOLERANCE
    distinct_norms = sorted({round(float(norm), NORM_DECIMALS) for norm in norms})
    print(f"five supports: weighted chord scales on {SUPPORT_FORMULA_TRIALS} point sets within {worst_gap:.1e}")
    print(f"partial sums of the contact vectors in the admissible orders: norms {distinct_norms}")


def gibbs_point(parameter):
    if parameter <= CORNER_PARAMETER:
        return START + parameter * (CORNER - START)
    return CORNER + (parameter - CORNER_PARAMETER) * (END - CORNER)


def proof_zones():
    reach = 2 * FRECHET_RADIUS
    chord_end = reach / math.cos(math.radians(30 + CHORD_TILT_WINDOW))
    base_corner = reach / math.sin(math.radians(20 - CHORD_TILT_WINDOW))
    apex = reach / math.cos(math.radians(50 + CHORD_TILT_WINDOW))
    contact_zones = (
        (0.0, base_corner),
        (CORNER_PARAMETER - apex, CORNER_PARAMETER + apex),
        (END_PARAMETER - base_corner, END_PARAMETER),
    )
    return chord_end, contact_zones


def path_in_frechet_ball(generator):
    count = generator.integers(*FORCED_ORDER_VERTICES) - 3
    # Half of the paths crowd their vertices around one Gibbs vertex, where the contacts stray furthest.
    if generator.random() < 0.5:
        inner = generator.uniform(0.0, END_PARAMETER, size=count)
    else:
        crowd = generator.choice([0.0, CORNER_PARAMETER, END_PARAMETER])
        inner = np.clip(crowd + generator.uniform(-CROWD_SPREAD, CROWD_SPREAD, size=count), 0.0, END_PARAMETER)
    # A vertex at the corner keeps each edge of the path matched to a straight piece of Gibbs' path,
    # so the linear matching stays within the radius.
    parameters = np.sort(np.concatenate([[0.0, CORNER_PARAMETER, END_PARAMETER], inner]))
    headings = generator.uniform(0.0, 360.0, size=len(parameters))
    radii = FRECHET_RADIUS * np.where(generator.random(len(parameters)) < 0.5, 1.0, generator.random(len(parameters)))
    offsets = radii[:, None] * np.column_stack([np.cos(np.radians(headings)), np.sin(np.radians(headings))])
    return np.array([gibbs_point(parameter) for parameter in parameters]) + offsets, parameters


def lemma_holds(points, parameters):
    gibbs_vertices = np.array([START, CORNER, END])
    for heading in LEMMA_DIRECTIONS:
        direction = unit(heading)
        highest = float((gibbs_vertices @ direction).max())
        for vertex in support_vertices(points, heading):
            if gibbs_point(parameters[vertex]) @ direction < highest - 2 * FRECHET_RADIUS - TOLERANCE:
                return False
    return True


def tilt_from_gibbs(axis):
    return (axis - AXIS_HEADING + HALF_TURN_DEGREES) % 360.0 - HALF_TURN_DEGREES


def in_zone(parameters, zone):
    low, high = zone
    return bool(((parameters >= low) & (parameters <= high)).all())


def spanning_chord_tilts(points, parameters, chord_end, contact_zones):
    tilts = []
    for start, end in clockwise_hull_edges(points):
        chord = points[end] - points[start]
        tilt = tilt_from_gibbs(math.degrees(math.atan2(chord[1], chord[0])) + 90.0)
        if abs(tilt) > CHORD_TILT_WINDOW:
            continue
        near_start = [parameters[vertex] <= chord_end for vertex in (start, end)]
        near_end = [parameters[vertex] >= END_PARAMETER - chord_end for vertex in (start, end)]
        assert all(map(operator.or_, near_start, near_end)), (tilt, parameters[[start, end]])
        if not (near_start[0] and near_end[1]):
            continue
        groups = contact_groups(points, (start, end), AXIS_HEADING + tilt)
        for group, zone in zip(groups, contact_zones):
            assert all(in_zone(parameters[candidates], zone) for candidates in group), (tilt, group)
        assert in_path_order(groups), tilt
        first_group, middle_group, last_group = (np.concatenate(group) for group in groups)
        end_reach = max(parameters[first_group].max(), END_PARAMETER - parameters[last_group].min())
        corner_reach = np.abs(parameters[middle_group] - CORNER_PARAMETER).max()
        tilts.append((tilt, end_reach, corner_reach))
    return tilts


def check_forced_order():
    chord_end, contact_zones = proof_zones()
    assert all(earlier[1] < later[0] for earlier, later in zip(contact_zones, contact_zones[1:])), contact_zones
    assert math.sin(math.radians(CHORD_TILT_WINDOW)) > 2 * FRECHET_RADIUS
    tilt_bound = math.degrees(math.asin(2 * FRECHET_RADIUS))
    generator = np.random.default_rng(RANDOM_SEED)
    largest = np.zeros(3)
    for trial in range(FORCED_ORDER_PATHS):
        points, parameters = path_in_frechet_ball(generator)
        assert lemma_holds(points, parameters)
        chords = spanning_chord_tilts(points, parameters, chord_end, contact_zones)
        assert chords, "no chord from near S to near E"
        assert min(abs(tilt) for tilt, end_reach, corner_reach in chords) <= tilt_bound + TOLERANCE, chords
        largest = np.maximum(largest, np.abs(np.array(chords)).max(axis=0))
    rounded = [tuple(round(bound, 4) for bound in zone) for zone in contact_zones]
    print(
        f"forced order on {FORCED_ORDER_PATHS} paths at Frechet distance {FRECHET_RADIUS}: support lemma holds;"
        f" chord tilted by at most {largest[0]:.3f} deg (bound {tilt_bound:.3f}); contacts in the zones {rounded},"
        f" hence in the admissible order; seen at most {largest[1]:.4f} from an end, {largest[2]:.4f} from the corner"
    )


def main():
    check_chord_certificate()
    check_forced_order()
    check_bumps()
    check_bumped_v_paths()
    check_hooks()
    check_descents()


if __name__ == "__main__":
    main()
