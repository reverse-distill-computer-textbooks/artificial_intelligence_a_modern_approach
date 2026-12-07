"""Exact two-state filtering with integer weights, not rounded probabilities."""
from itertools import product

PRIOR = (3, 1)
MOVE = ((3, 1), (2, 2))
OBSERVE = ((3, 1), (1, 3))  # state rows; columns: dry/wet reading


def forward(readings):
    weights = PRIOR
    for reading in readings:
        weights = tuple(OBSERVE[j][reading] * sum(
            weights[i] * MOVE[i][j] for i in range(2)) for j in range(2))
    return weights


def enumerate_paths(readings):
    result = [0, 0]
    for path in product(range(2), repeat=len(readings) + 1):
        weight = PRIOR[path[0]]
        for i, obs in enumerate(readings):
            previous, current = path[i:i+2]
            weight *= MOVE[previous][current] * OBSERVE[current][obs]
        result[path[-1]] += weight
    return tuple(result)


if __name__ == "__main__":
    count = 0
    for n in range(9):
        for readings in product(range(2), repeat=n):
            assert forward(readings) == enumerate_paths(readings)
            count += 1
    assert count == 511 and forward([1]) == (11, 15)
    dry, wet = forward([1, 0, 1])
    print(f"Checked {count} histories. Latest damp-state posterior: {wet}/{dry+wet}.")
