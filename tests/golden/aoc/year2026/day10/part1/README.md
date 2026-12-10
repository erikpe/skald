# Robot shelter assignment

BFS finds the shortest distance from each robot to every reachable shelter.
A rectangular Hungarian assignment minimizes their total distance while giving
each robot a distinct shelter. Unreachable pairs have infinite cost, and extra
shelters can remain unused. This handles shared corridors as well as the
separate mazes in the supplied input.

Robots are interchangeable, so the distance assignment is sufficient even with
collision restrictions. Its paths describe an integral movement flow. Opposing
moves and cycles can be canceled; an acyclic flow can be executed one move at a
time by moving into empty tiles. This achieves the assignment cost without two
robots occupying the same tile.

For R robots, S shelters, and V grid tiles, BFS takes O(RV) time and matching
takes O(R²S) time. The regional costs are multiplied using 64-bit integers.
