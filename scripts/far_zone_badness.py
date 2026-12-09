"""Far zone, step 3: look for a path with no good chord at all.

badness(path) = smallest partial-sum bound M* (far_zone_free_weights.best_weights) over the chords of the path,
the choices of their six contacts and the orders of contacts sharing a vertex. A path has a good chord iff
badness <= 1, and then every escaping copy of it has length >= 2 / badness >= 2. This script maximises badness,
by random sampling then a plateau-walking descent, and reports the worst paths found.

From the repository root:
  python3 scripts/far_zone_badness.py
  python3 scripts/far_zone_badness.py --samples 200000 --descents 400 --workers 40
"""
import argparse
import functools
import itertools
import json
import math
import multiprocessing

import numpy as np

import far_zone_free_weights as free
import far_zone_search as search

SAMPLE_CHUNK = 500
DESCENT_ROUNDS = 4000
FIRST_STEP = 0.05
STEP_DECAY = 0.999
SMALLEST_STEP = 1e-4
WORST_KEPT = 5
GOOD_NORM = free.GOOD_NORM


@functools.cache
def order_bounds():
    return {order: free.best_weights(order)[0] for order in itertools.permutations(free.LABELS)}


def badness(points, tolerance=search.STRICT_TOLERANCE):
    bounds = order_bounds()
    smallest = math.inf
    for axis in search.hull_chord_axes(points):
        on_chord = search.supporting(points, axis, tolerance)
        candidates = [
            on_chord,
            on_chord,
            search.supporting(points, axis + search.BASE_CORNER_TURN, tolerance),
            search.supporting(points, axis + search.APEX_TURN, tolerance),
            search.supporting(points, axis - search.APEX_TURN, tolerance),
            search.supporting(points, axis - search.BASE_CORNER_TURN, tolerance),
        ]
        for assignment in itertools.product(*candidates):
            for order in free.vertex_orders(assignment):
                smallest = min(smallest, bounds[order])
                if smallest <= GOOD_NORM:
                    return smallest
    return smallest


def sample_chunk(task):
    chunk_index, vertex_range = task
    generator = np.random.default_rng([search.RANDOM_SEED, 31, chunk_index])
    worst = []
    for sample in range(SAMPLE_CHUNK):
        family = list(search.STARTS)[sample % len(search.STARTS)]
        points = search.STARTS[family](int(generator.integers(*vertex_range)), generator)
        worst.append((badness(points), family, points.tolist()))
    worst.sort(key=lambda entry: -entry[0])
    return worst[:WORST_KEPT]


def climb(task):
    seed, vertex_count = task
    generator = np.random.default_rng([search.RANDOM_SEED, 37, seed, vertex_count])
    family = list(search.STARTS)[seed % len(search.STARTS)]
    points = search.STARTS[family](vertex_count, generator)
    value, step = badness(points), FIRST_STEP
    for round_index in range(DESCENT_ROUNDS):
        candidate = points + step * search.random_move(generator, points.shape)
        candidate_value = badness(candidate)
        if candidate_value >= value:
            points, value = candidate, candidate_value
        else:
            step = max(step * STEP_DECAY, SMALLEST_STEP)
    return value, family, points.tolist()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--samples", type=int, default=20000)
    parser.add_argument("--descents", type=int, default=16)
    parser.add_argument("--vertices", type=int, nargs=2, default=(3, 25))
    parser.add_argument("--workers", type=int, default=1)
    parser.add_argument("--output")
    arguments = parser.parse_args()
    order_bounds()
    with multiprocessing.Pool(arguments.workers) as pool:
        chunks = [(index, tuple(arguments.vertices)) for index in range(arguments.samples // SAMPLE_CHUNK)]
        sampled = sorted((entry for worst in pool.imap_unordered(sample_chunk, chunks) for entry in worst), key=lambda entry: -entry[0])
        counts = search.VERTEX_COUNTS
        climbs = [(seed, counts[seed % len(counts)]) for seed in range(arguments.descents)]
        climbed = sorted(pool.imap_unordered(climb, climbs), key=lambda entry: -entry[0])
    print(f"random sampling, {len(chunks) * SAMPLE_CHUNK} paths: largest badness {sampled[0][0]:.6f} ({sampled[0][1]})")
    print(f"climbs, {len(climbs)} x {DESCENT_ROUNDS} rounds: largest badness {climbed[0][0]:.6f} ({climbed[0][1]}),"
          f" {sum(entry[0] > GOOD_NORM for entry in climbed)} above 1")
    for value, family, points in (sampled[:2] + climbed[:3]):
        if value > GOOD_NORM:
            print(f"  NO GOOD CHORD, badness {value:.6f}, ratio {search.reference.ratio_over_all_rotations(np.array(points)):.6f}: "
                  + json.dumps([[round(coordinate, 6) for coordinate in point] for point in points]))
    if arguments.output:
        with open(arguments.output, "w") as target:
            for value, family, points in sampled + climbed:
                target.write(json.dumps({"badness": value, "family": family, "points": points}) + "\n")


if __name__ == "__main__":
    main()
