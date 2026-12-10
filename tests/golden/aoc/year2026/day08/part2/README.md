# Word Pass, Part 2

After step `N`, the string length is `seed length + N(N+1)/2`. For each requested
zero-based position, binary search finds the first step whose resulting length
exceeds that position. If the position is `j` letters into that step's appended
block, its source position is `2N - 2 - j` because the block was reversed.
Repeating this mapping eventually reaches a letter in the seed.

Each mapping reduces a large position to roughly its square root, so no extended
prefix needs to be stored. Integer comparisons avoid floating-point rounding
at step boundaries. The bounded reference test compares every letter of three
directly generated prefixes, covering all append boundaries in those prefixes.
