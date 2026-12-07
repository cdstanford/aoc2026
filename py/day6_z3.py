"""
Attempt at solution to Day 6 using Z3.

(Not successful so far)

Constraint building takes ~5 minutes, solution is not found overnight.

Thanks to Edward Stanford @EdwardStanford7
for working together on the first cut at solution and for the parsing code.
"""

import z3

# Grid side length
# Toy input
# L = 3
# Full input
L = 41

# Boolean encoding
# 3-D light grid
class LightDict(dict):
    def __missing__(self, key):
        value = [
            [
                z3.Bool(f"light_{key}_{i}_{j}")
                for j in range(L)
            ]
            for i in range(L)
        ]
        self[key] = value
        return value

# Helpers

def bool_to_int(b):
    return z3.If(b, 1, 0)

EDGES = [
    ((i, j), (i + 1, j)) for i in range(L - 1) for j in range(L)
] + [
    ((i + 1, j), (i, j)) for i in range(L - 1) for j in range(L)
] + [
    ((i, j), (i, j + 1)) for i in range(L) for j in range(L - 1)
] + [
    ((i, j + 1), (i, j)) for i in range(L) for j in range(L - 1)
]

def is_edge(grid1, grid2):
    return z3.Or([
        z3.And(grid1[i1][j1], grid2[i2][j2])
        for ((i1, j1), (i2, j2)) in EDGES
    ])

# Main solver code

s = z3.Solver()
lights = LightDict()

# Input constraints
print("Adding input constraints...")
with open("input/day6.txt", "r", encoding="utf-8") as file:
    for (lineno, line) in enumerate(file):
        if lineno % 100 == 0:
            print(f"(progress: read {lineno} lines)")

        [src, dests] = line.strip().split("-")
        src = int(src)

        dests = dests.split(",")

        for dest in dests:
            dest = int(dest)

            s.add(is_edge(lights[src], lights[dest]))

            # print("ADDING: ", is_edge(lights[src], lights[dest]))

# At most one location per light
print("Adding grid constraints (1 of 2)...")
for grid in lights.values():
    sum = z3.Sum([bool_to_int(grid[i][j]) for i in range(L) for j in range(L)])
    s.add(sum == 1)

# At most one light per location
print("Adding grid constraints (2 of 2)...")
for i in range(L):
    for j in range(L):
        sum = z3.Sum([bool_to_int(grid[i][j]) for grid in lights.values()])
        s.add(sum == 1)

print("Solving...")

assert s.check() == z3.sat
model = s.model()

# Pretty print grid
grid_str = [["" for _ in range(L)] for _ in range(L)]
for l, grid in lights.items():
    for i in range(L):
        for j in range(L):
            if model[grid[i][j]]:
                # assert grid_str[i][j] == ""
                grid_str[i][j] += "" + str(l)

for i in range(L):
    print(" ".join(grid_str[i]))
