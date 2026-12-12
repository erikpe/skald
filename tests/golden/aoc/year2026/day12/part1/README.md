# Day 12: recursive room routing

The solver records shortest distances between useful boundary doorways for each
room type, starting with its mundane map. It composes these summaries nine times:
once for the initial recursive deployment, then eight additional expansions.
Joining adjacent rooms costs one step and requires matching doorway offsets.
Dijkstra computes distances in each composed weighted graph.

A component with only one boundary doorway cannot contribute to a shortest
through-route, so its doorway is discarded. All other doorways are retained,
including multiple connected doorways on the same side. The implementation does
not assume that an expanded room has only four doorways. Storage and runtime
depend on the surviving doorway count; this input retains at most four per room.

The tests include the published example, a straight fractal cross, and the real
input. A separate reference program explicitly expands small maps and uses
ordinary cell-by-cell BFS to check two expansion depths, including a room with
multiple connected doorways per side and rooms with disconnected dead ends.
