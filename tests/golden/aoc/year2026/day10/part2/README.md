# Broadcast robot navigation

Each connected maze in the supplied input contains one robot and one shelter.
For this case, the solver builds a four-direction transition table for each
robot. Walls cause a self-transition; shelters remain ordinary traversable
tiles, so a robot may leave its shelter after reaching it.

Reverse BFS computes exact simultaneous shelter distances for every triple of
robots. Stationary dummy robots let the same code handle groups of one or two.
For up to three real robots, a single table gives the exact answer directly.
Larger groups use iterative-deepening A*: the maximum triple distance is a lower
bound, since every complete solution must solve every triple. Increasing the
instruction limit from that bound guarantees the first solution is shortest.
Each iteration records the shallowest visit to a joint state and skips moves
that leave every robot stationary. Opposite directions are not skipped: walls
make them potentially useful rather than necessarily canceling each other.

Maze and pattern objects use native arrays during search, avoiding value copies
of their large distance tables on indexed field access. The largest real table
contains 127³ states. The regional minima are 30, 24, 32, 67, and 470.

The independent-maze optimization is used only after checking that each robot's
component has exactly one robot and one shelter. Other layouts use an exact BFS
over sorted joint positions. Each broadcast moves robots front-to-back, so a
blocked front robot blocks followers, while an advancing chain moves together.
This fallback supports shared corridors and extra shelters, with exponential
state-space cost in the general case.
