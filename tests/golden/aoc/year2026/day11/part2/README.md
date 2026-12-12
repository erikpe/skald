# Reverse logistics execution

Start with the singleton set `{2026}` and process instructions in reverse.
For each output interval `[low, high]`, addition by X has preimage
`[low-X, high-X]`; reflection about X has preimage `[X-high, X-low]`.
The executed branch is intersected with its original strict condition. A
conditional instruction also contributes the unchanged output values that
satisfy the complementary condition. This covers negative locations without
choosing a search window.

Sets are represented by sorted, disjoint inclusive integer intervals. Addition
preserves their order and reflection reverses it, so each inverse branch is
already sorted. A linear merge coalesces overlapping or adjacent ranges after
each instruction. The answer is the sum of their inclusive lengths. The real
input ends with 126,788 intervals representing 235,077,761,236,140 locations;
all endpoints and counts fit in signed 64-bit integers.

The reference test compares against forward execution of 64 generated programs.
For each program it enumerates every possible preimage: a bound of
`2026 + sum(abs(X))` follows because each operation changes absolute magnitude
by at most `abs(X)`. Thus the test's finite search bounds do not omit negative
or distant solutions.
