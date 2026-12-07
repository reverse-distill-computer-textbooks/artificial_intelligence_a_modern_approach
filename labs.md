# Lab: A* on a museum floor

A volunteer wants to walk from one corner of a tiny fictional museum to the opposite corner. Every open room costs at least one unit to enter; exhibits sometimes close. A path with fewer steps can still cost more if it goes through crowded exhibits.

- **Why use A*?** The heap prioritizes the sum of distance already paid and a lower bound on cost still owed. Manhattan distance is a lower bound here because each permitted move changes it by at most one and costs at least one.
- **When is that heuristic wrong?** A free move or a teleport can cross a unit of Manhattan distance for less than one. Blank out the heuristic (Dijkstra's algorithm for nonnegative edge costs) or derive a bound from the new move rules.
- **What gets verified?** All 19,683 boards with nine independently closed, ordinary or crowded rooms. A separate Bellman–Ford implementation compares final cost and unreachable cases. The tests also check the route itself.
- **Try it on paper:** With all nine entry costs equal to one, predict the solved cost before opening the code. Then close both rooms next to the start. Which value changes and why?

[Python source](examples/astar.py) · [Rust source](examples/astar.rs) · [Return to Chapter 3](chapters/03.md)

```sh
python3 examples/astar.py
rustc --edition=2021 -D warnings examples/astar.rs -o /tmp/aima-astar
/tmp/aima-astar
```
