# Lava Flows, Part 2

Each instruction contributes a linear equation. Absolute positions set one
variable, offsets relate two variables, and midpoints give `2Z - X - Y = 0`.
Several instructions may describe the same location, so every equation is kept.

The solver builds an echelon basis with integer row operations, reducing rows
by their greatest common divisor after elimination. Both coordinate right-hand
sides share the same operations. A final equation `X - answer = 0` is reduced
against the basis, keeping its answer coefficient through all scaling. This
resolves `X` even when other locations remain undetermined, and avoids rounding
fractional intermediate positions.

Part 2 supplies no separate worked example. `test1_input.txt` extends Part 1's
example with `X is +0,-0 from SHOVEL`, retaining its known coordinates.
