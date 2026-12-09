"""Far zone, step 1: the shortest path that escapes every rotation without an admissible chord.

ratio(path) = length / smallest scale over all rotations (ratio_over_all_rotations in
multi_vertex_test.py): the length of the copy of the path rescaled to just escape every rotation.
The chord theorem of docs/theoreme-local.md gives ratio >= 2 to every path with an admissible chord,
so a proof of gibbs_conjecture only lacks the paths without one. This script minimises the ratio
over those paths, from varied starts, by random descents then a Nelder-Mead polish.

Admissibility is tested conservatively: supports and chord contacts are taken within a tolerance,
which only enlarges the contact sets, hence the admissible orders. A path kept as having no
admissible chord keeps none under any tie-breaking within that tolerance.

Each champion is checked independently: scale recomputed on a fine grid of rotations from the
triangle's own vertices, chords found by brute force over pairs of vertices, and the distance to
admissibility measured as the smallest tolerance at which some chord becomes admissible.

Needs numpy. Usage, from the repository root:
  python3 scripts/far_zone_search.py                  short self-checking run
  python3 scripts/far_zone_search.py --full --workers 24 --output far_zone.jsonl
  python3 scripts/far_zone_search.py --full --rotation-step 10 --output far_zone_grid10.jsonl
  python3 scripts/far_zone_search.py --full --tolerance 0.01 --output far_zone_robust.jsonl
  python3 scripts/far_zone_search.py --report far_zone.jsonl
"""
import argparse
import collections
import functools
import itertools
import json
import math
import multiprocessing

import numpy as np

import multi_vertex_test as reference
from local_certificate import APEX_HALF_ANGLE, EDGE_LENGTHS, EDGE_NORMALS, GIBBS_PATH, TWICE_FOREST_AREA

GIBBS_LENGTH = 2.0
BASE_CORNER_TURN = reference.BASE_CORNER_TURN
APEX_TURN = reference.APEX_TURN
SEARCH_TOLERANCE = 1e-6
STRICT_TOLERANCE = 1e-9
TOLERANCE_LADDER = [10.0**exponent for exponent in range(-9, 0)]
SHORTEST_PATH = 1e-6
RANDOM_SEED = 2026
FIRST_STEP = 0.02
STEP_GROWTH = 1.3
STEP_DECAY = 0.985
SMALLEST_STEP = 1e-8
SINGLE_VERTEX_MOVES = 0.5
POLISH_STEP = 0.01
KICK_SIZE = 0.05
ESCAPE_ATTEMPTS = 300
ESCAPE_GROWTH = 0.003
GRID_STEP_DEGREES = 0.01
GRID_SLACK = 1e-3
VERTEX_COUNTS = (3, 4, 5, 6, 8, 10, 12, 15, 20)
SHORT_VERTEX_COUNTS = (4, 8)
THREE_VERTEX_SAMPLES = 300
AGREEMENT_SAMPLES = 300
TOP_CHAMPIONS = 5
ROBUST_DISTANCE = 1e-2
Budget = collections.namedtuple("Budget", "descent_rounds polish_evaluations hops")
SHORT_BUDGET = Budget(400, 400, 1)
FULL_BUDGET = Budget(3000, 3000, 3)
SHORT_SEEDS = 1
FULL_SEEDS = 60


def normalized(points):
    return (points - points[0]) / reference.path_length(points)


def supporting(points, heading, tolerance):
    heights = points @ reference.unit(heading)
    return np.flatnonzero(heights >= heights.max() - tolerance)


def contact_sets(points, axis, tolerance):
    # Any two points of the path on the chord line may serve as its two contacts, so both chord
    # contacts range over the whole line.
    on_chord = supporting(points, axis, tolerance)
    return [
        (on_chord, supporting(points, axis + BASE_CORNER_TURN, tolerance)),
        (supporting(points, axis + APEX_TURN, tolerance), supporting(points, axis - APEX_TURN, tolerance)),
        (on_chord, supporting(points, axis - BASE_CORNER_TURN, tolerance)),
    ]


def hull_chord_axes(points):
    axes = []
    for start, end in reference.clockwise_hull_edges(points):
        chord = points[end] - points[start]
        axes.append(math.degrees(math.atan2(chord[1], chord[0])) + 90.0)
    return axes


def has_admissible_chord(points, tolerance=SEARCH_TOLERANCE):
    for axis in hull_chord_axes(points):
        groups = contact_sets(points, axis, tolerance)
        if reference.in_path_order(groups) or reference.in_path_order(groups[::-1]):
            return True
    return False


def grid_rotations(rotation_step):
    return np.arange(0.0, 360.0, rotation_step)


def penalized_ratio(points, rotation_step=None, tolerance=SEARCH_TOLERANCE):
    # The ratio does not depend on the size of the path, but the tolerance does: test the
    # normalized path, which is the one kept.
    if reference.path_length(points) < SHORTEST_PATH:
        return math.inf
    points = normalized(points)
    length = reference.path_length(points)
    if has_admissible_chord(points, tolerance):
        return math.inf
    if rotation_step is None:
        return reference.ratio_over_all_rotations(points)
    return length / float(reference.scales(points, grid_rotations(rotation_step)).min())


def random_move(generator, shape):
    if generator.random() < SINGLE_VERTEX_MOVES:
        move = np.zeros(shape)
        move[generator.integers(shape[0])] = generator.normal(size=shape[1])
        return move
    return generator.normal(size=shape)


def descend(points, generator, rounds, objective):
    best_points, best_ratio, step = normalized(points), objective(points), FIRST_STEP
    for round_index in range(rounds):
        candidate = best_points + step * random_move(generator, best_points.shape)
        candidate_ratio = objective(candidate)
        if candidate_ratio < best_ratio:
            best_points, best_ratio, step = normalized(candidate), candidate_ratio, step * STEP_GROWTH
        else:
            step = max(step * STEP_DECAY, SMALLEST_STEP)
    return best_points, best_ratio


def nelder_mead(objective, start, evaluations):
    # Adaptive coefficients of Gao and Han, suited to dozens of coordinates.
    dimension = start.size
    expansion, contraction, shrink = 1 + 2 / dimension, 0.75 - 1 / (2 * dimension), 1 - 1 / dimension
    simplex = np.array([start] + [start + POLISH_STEP * basis for basis in np.eye(dimension)])
    values = np.array([objective(vertex) for vertex in simplex])
    used = len(values)
    while used < evaluations:
        order = np.argsort(values)
        simplex, values = simplex[order], values[order]
        centroid = simplex[:-1].mean(axis=0)
        reflected = 2 * centroid - simplex[-1]
        reflected_value = objective(reflected)
        used += 1
        if reflected_value < values[0]:
            expanded = centroid + expansion * (reflected - centroid)
            expanded_value = objective(expanded)
            used += 1
            better = expanded_value < reflected_value
            simplex[-1], values[-1] = (expanded, expanded_value) if better else (reflected, reflected_value)
            continue
        if reflected_value < values[-2]:
            simplex[-1], values[-1] = reflected, reflected_value
            continue
        outside = reflected_value < values[-1]
        target = reflected if outside else simplex[-1]
        contracted = centroid + contraction * (target - centroid)
        contracted_value = objective(contracted)
        used += 1
        if contracted_value < (reflected_value if outside else values[-1]):
            simplex[-1], values[-1] = contracted, contracted_value
            continue
        simplex[1:] = simplex[0] + shrink * (simplex[1:] - simplex[0])
        values[1:] = [objective(vertex) for vertex in simplex[1:]]
        used += dimension
    best = int(np.argmin(values))
    return simplex[best], float(values[best])


def polish(points, evaluations, objective):
    shape = points.shape
    flat, value = nelder_mead(lambda flat: objective(flat.reshape(shape)), points.ravel(), evaluations)
    return normalized(flat.reshape(shape)), value


def escape(points, generator, objective):
    for attempt in range(ESCAPE_ATTEMPTS):
        candidate = points + ESCAPE_GROWTH * attempt * generator.normal(size=points.shape)
        if math.isfinite(objective(candidate)):
            return normalized(candidate), attempt
    return None, ESCAPE_ATTEMPTS


def through_corners(corners, vertex_count, generator):
    corners = np.asarray(corners, dtype=float)
    cumulative = np.concatenate([[0.0], np.cumsum(np.linalg.norm(np.diff(corners, axis=0), axis=1))])
    extra = generator.uniform(0.0, cumulative[-1], size=max(vertex_count - len(corners), 0))
    positions = np.sort(np.concatenate([cumulative, extra]))
    return np.column_stack([np.interp(positions, cumulative, corners[:, axis]) for axis in range(2)])


def v_corners(apex, first_leg, second_leg, heading):
    toward_first, toward_second = heading + apex / 2, heading - apex / 2
    return [first_leg * reference.unit(toward_first), np.zeros(2), second_leg * reference.unit(toward_second)]


def noisy(points, generator, spread):
    return points + spread * generator.normal(size=points.shape)


def twisted_v(vertex_count, generator):
    corners = v_corners(generator.uniform(20, 160), 1.0, generator.uniform(0.3, 1.0), generator.uniform(0, 360))
    return noisy(through_corners(corners, vertex_count, generator), generator, generator.uniform(0.02, 0.15))


def extreme_v(vertex_count, generator):
    apex = generator.uniform(1, 25) if generator.random() < 0.5 else generator.uniform(150, 179)
    corners = v_corners(apex, generator.uniform(0.3, 1.0), generator.uniform(0.3, 1.0), generator.uniform(0, 360))
    return noisy(through_corners(corners, vertex_count, generator), generator, generator.uniform(0.0, 0.05))


def perturbed_gibbs(vertex_count, generator):
    return noisy(through_corners(GIBBS_PATH, vertex_count, generator), generator, generator.uniform(0.1, 0.3))


def end_hooks(vertex_count, generator):
    corners = v_corners(generator.uniform(40, 100), 1.0, generator.uniform(0.7, 1.0), generator.uniform(0, 360))
    hook_at_start = corners[0] + generator.uniform(0.1, 0.5) * reference.unit(generator.uniform(0, 360))
    hooked = [hook_at_start, *corners]
    if generator.random() < 0.5:
        hooked.append(corners[-1] + generator.uniform(0.1, 0.5) * reference.unit(generator.uniform(0, 360)))
    return noisy(through_corners(hooked, vertex_count, generator), generator, 0.01)


def zigzag(vertex_count, generator):
    corner_count = int(generator.integers(3, max(vertex_count, 3) + 1))
    heading, position, corners = generator.uniform(0, 360), np.zeros(2), [np.zeros(2)]
    for segment in range(corner_count - 1):
        position = position + generator.uniform(0.3, 1.0) * reference.unit(heading)
        corners.append(position)
        heading += (-1) ** segment * generator.uniform(30, 170)
    return noisy(through_corners(corners, vertex_count, generator), generator, 0.01)


def arc(vertex_count, generator):
    headings = np.linspace(0.0, generator.uniform(60, 330), vertex_count)
    return noisy(np.array([reference.unit(heading) for heading in headings]), generator, 0.01)


def spiral(vertex_count, generator):
    turns = np.linspace(0.0, generator.uniform(1.5, 6.0) * math.pi, vertex_count)
    radii = generator.uniform(0.05, 0.5) + generator.uniform(0.05, 0.3) * turns
    return np.column_stack([radii * np.cos(turns), radii * np.sin(turns)])


def random_path(vertex_count, generator):
    if generator.random() < 0.5:
        return generator.uniform(-1.0, 1.0, size=(vertex_count, 2))
    headings = generator.uniform(0, 360, size=vertex_count - 1)
    steps = generator.uniform(0.1, 1.0, size=(vertex_count - 1, 1)) * np.array([reference.unit(heading) for heading in headings])
    return np.cumsum(np.vstack([np.zeros(2), steps]), axis=0)


STARTS = {
    "twisted V": twisted_v,
    "extreme V": extreme_v,
    "perturbed Gibbs": perturbed_gibbs,
    "end hooks": end_hooks,
    "zigzag": zigzag,
    "arc": arc,
    "spiral": spiral,
    "random": random_path,
}


def run_start(task):
    family, vertex_count, seed, budget, rotation_step, tolerance = task
    objective = functools.partial(penalized_ratio, rotation_step=rotation_step, tolerance=tolerance)
    generator = np.random.default_rng([RANDOM_SEED, list(STARTS).index(family), vertex_count, seed])
    start, escape_attempts = escape(STARTS[family](vertex_count, generator), generator, objective)
    record = {
        "family": family,
        "vertex_count": vertex_count,
        "seed": seed,
        "rotation_step": rotation_step,
        "tolerance": tolerance,
        "escape_attempts": escape_attempts,
    }
    if start is None:
        return {**record, "ratio": None, "points": None}
    best_points, best_ratio = start, objective(start)
    record["start_ratio"] = best_ratio
    for hop in range(budget.hops):
        kicked = best_points if hop == 0 else best_points + KICK_SIZE * generator.normal(size=best_points.shape)
        descended, descended_ratio = descend(kicked, generator, budget.descent_rounds, objective)
        points, ratio = polish(descended, budget.polish_evaluations, objective)
        if ratio < best_ratio:
            best_points, best_ratio = points, ratio
    return {**record, "ratio": best_ratio, "points": best_points.tolist()}


def independent_scales(points, rotations):
    height = 0.5 / math.tan(APEX_HALF_ANGLE)
    triangle = np.array([[0.0, 0.0], [1.0, 0.0], [0.5, height]])
    sides = np.roll(triangle, -1, axis=0) - triangle
    side_lengths = np.linalg.norm(sides, axis=1)
    outward_normals = np.column_stack([sides[:, 1], -sides[:, 0]]) / side_lengths[:, None]
    radians = np.radians(rotations)[:, None]
    turned_x = np.cos(radians) * points[:, 0] - np.sin(radians) * points[:, 1]
    turned_y = np.sin(radians) * points[:, 0] + np.cos(radians) * points[:, 1]
    supports = np.stack([turned_x * normal[0] + turned_y * normal[1] for normal in outward_normals], axis=1).max(axis=2)
    return supports @ side_lengths / height


def grid_ratio(points, rotation_step=GRID_STEP_DEGREES):
    return reference.path_length(points) / float(independent_scales(points, grid_rotations(rotation_step)).min())


def brute_force_chord_contacts(points, tolerance):
    for first, second in itertools.combinations(range(len(points)), 2):
        direction = points[second] - points[first]
        if np.linalg.norm(direction) <= tolerance:
            continue
        normal = np.array([direction[1], -direction[0]]) / np.linalg.norm(direction)
        for outward in (normal, -normal):
            offsets = (points - points[first]) @ outward
            if offsets.max() > tolerance:
                continue
            axis = math.degrees(math.atan2(outward[1], outward[0]))
            on_chord = np.flatnonzero(offsets >= -tolerance)
            yield axis, {
                "chord": on_chord,
                "+100": supporting(points, axis + BASE_CORNER_TURN, tolerance),
                "+160": supporting(points, axis + APEX_TURN, tolerance),
                "-160": supporting(points, axis - APEX_TURN, tolerance),
                "-100": supporting(points, axis - BASE_CORNER_TURN, tolerance),
            }


def order_admits(contacts, near_first, near_last):
    # A choice of one vertex per contact meets the first pair, then the middle pair, then the last.
    earliest = max(contacts["chord"].min(), contacts[near_first].min())
    latest = min(contacts["chord"].max(), contacts[near_last].max())
    return all(((contacts[label] >= earliest) & (contacts[label] <= latest)).any() for label in ("+160", "-160"))


def brute_force_admissible(points, tolerance):
    return any(
        order_admits(contacts, "+100", "-100") or order_admits(contacts, "-100", "+100")
        for axis, contacts in brute_force_chord_contacts(points, tolerance)
    )


def distance_to_admissibility(points):
    return next((tolerance for tolerance in TOLERANCE_LADDER if brute_force_admissible(points, tolerance)), math.inf)


def contact_orders(points):
    orders = []
    for axis, contacts in brute_force_chord_contacts(points, STRICT_TOLERANCE):
        labelled = sorted((int(vertex), label) for label, vertices in contacts.items() for vertex in vertices)
        orders.append(f"{axis % 360:.1f}: " + " ".join(f"{label}@{vertex}" for vertex, label in labelled))
    return orders


def verify_champion(record):
    points = np.array(record["points"])
    tolerance = record.get("tolerance", SEARCH_TOLERANCE)
    assert not has_admissible_chord(points, STRICT_TOLERANCE), record
    assert not brute_force_admissible(points, STRICT_TOLERANCE), record
    robust_under_brute_force = not has_admissible_chord(points, tolerance) and not brute_force_admissible(points, tolerance / 2)
    exact_ratio = reference.ratio_over_all_rotations(points)
    on_grid = grid_ratio(points)
    assert exact_ratio - GRID_SLACK < on_grid < exact_ratio + 1e-12, (on_grid, exact_ratio)
    rotation_step = record.get("rotation_step")
    searched_ratio = exact_ratio if rotation_step is None else grid_ratio(points, rotation_step)
    assert abs(searched_ratio - record["ratio"]) < 1e-9, (searched_ratio, record["ratio"])
    return exact_ratio, on_grid, distance_to_admissibility(points), robust_under_brute_force


def check_gibbs_and_two_segments(generator):
    assert abs(reference.ratio_over_all_rotations(GIBBS_PATH) - GIBBS_LENGTH) < 1e-12
    assert has_admissible_chord(GIBBS_PATH) and brute_force_admissible(GIBBS_PATH, STRICT_TOLERANCE)
    assert np.allclose(independent_scales(GIBBS_PATH, np.array([0.0])), reference.scales(GIBBS_PATH, np.array([0.0])))
    for sample in range(THREE_VERTEX_SAMPLES):
        points = generator.uniform(-1.0, 1.0, size=(3, 2))
        assert has_admissible_chord(points, STRICT_TOLERANCE) and brute_force_admissible(points, STRICT_TOLERANCE), points
    print(f"Gibbs: ratio 2, admissible chord; {THREE_VERTEX_SAMPLES} random two-segment paths: all admissible")


def check_conservative_test(generator):
    without_chord = 0
    for sample in range(AGREEMENT_SAMPLES):
        family = list(STARTS)[sample % len(STARTS)]
        points = STARTS[family](int(generator.integers(4, 21)), generator)
        robustly_without = not has_admissible_chord(points)
        if robustly_without:
            assert not brute_force_admissible(points, STRICT_TOLERANCE), points
        assert has_admissible_chord(points, STRICT_TOLERANCE) == brute_force_admissible(points, STRICT_TOLERANCE), points
        without_chord += robustly_without
    print(f"hull test agrees with brute force on {AGREEMENT_SAMPLES} start paths, {without_chord} without admissible chord")


def summarize(records):
    by_family = collections.defaultdict(list)
    for record in records:
        by_family[record["family"]].append(record)
    for family, family_records in by_family.items():
        ratios = np.array([record["ratio"] for record in family_records if record["ratio"] is not None])
        stuck = len(family_records) - len(ratios)
        quantiles = np.quantile(ratios, [0.0, 0.1, 0.5]) if len(ratios) else [math.nan] * 3
        finished = sorted((record for record in family_records if record["ratio"] is not None), key=lambda record: record["ratio"])
        best_count = finished[0]["vertex_count"] if finished else None
        robust = next((record for record in finished if distance_to_admissibility(np.array(record["points"])) >= ROBUST_DISTANCE), None)
        robust_text = f"{robust['ratio']:.6f} ({robust['vertex_count']} vertices)" if robust else "none"
        print(
            f"{family}: {len(ratios)} runs, {stuck} starts never left the admissible paths;"
            f" best {quantiles[0]:.6f} ({best_count} vertices), 10% {quantiles[1]:.6f}, median {quantiles[2]:.6f};"
            f" best still without admissible chord at tolerance {ROBUST_DISTANCE:.0e}: {robust_text}"
        )


def report_champions(records):
    finished = sorted((record for record in records if record["ratio"] is not None), key=lambda record: record["ratio"])
    for record in finished[:TOP_CHAMPIONS]:
        exact_ratio, on_grid, distance, robust_under_brute_force = verify_champion(record)
        print(
            f"champion {record['family']}, {record['vertex_count']} vertices, seed {record['seed']}:"
            f" searched ratio {record['ratio']:.6f}, over all rotations {exact_ratio:.6f},"
            f" on a {GRID_STEP_DEGREES} deg grid {on_grid:.6f},"
            f" admissible from tolerance {distance:.0e}"
            + ("" if robust_under_brute_force else ", NOT robust: admissible chord within the search tolerance")
        )
        print("  vertices " + json.dumps([[round(coordinate, 6) for coordinate in point] for point in record["points"]]))
        for order in contact_orders(np.array(record["points"])):
            print("  chord " + order)
    if finished and finished[0]["ratio"] < GIBBS_LENGTH:
        print("BELOW 2: candidate counterexample to gibbs_conjecture, check it by hand")


def tasks(vertex_counts, seeds, budget, search):
    return [(family, count, seed, budget, *search) for family in STARTS for count in vertex_counts for seed in range(seeds)]


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--full", action="store_true")
    parser.add_argument("--workers", type=int, default=1)
    parser.add_argument("--seeds", type=int, default=FULL_SEEDS)
    parser.add_argument("--rotation-step", type=float, help="search over a fixed grid of rotations instead of all")
    parser.add_argument("--tolerance", type=float, default=SEARCH_TOLERANCE, help="keep paths without admissible chord at this tolerance")
    parser.add_argument("--output")
    parser.add_argument("--report")
    arguments = parser.parse_args()
    if arguments.report:
        with open(arguments.report) as source:
            records = [json.loads(line) for line in source]
        summarize(records)
        report_champions(records)
        return
    generator = np.random.default_rng(RANDOM_SEED)
    check_gibbs_and_two_segments(generator)
    check_conservative_test(generator)
    if arguments.full:
        work = tasks(VERTEX_COUNTS, arguments.seeds, FULL_BUDGET, (arguments.rotation_step, arguments.tolerance))
    else:
        work = tasks(SHORT_VERTEX_COUNTS, SHORT_SEEDS, SHORT_BUDGET, (arguments.rotation_step, arguments.tolerance))
    with multiprocessing.Pool(arguments.workers) as pool:
        records = []
        output = open(arguments.output, "w") if arguments.output else None
        for record in pool.imap_unordered(run_start, work):
            records.append(record)
            if output:
                output.write(json.dumps(record) + "\n")
                output.flush()
        if output:
            output.close()
    summarize(records)
    report_champions(records)


if __name__ == "__main__":
    main()
