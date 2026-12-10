# Single-circuit trace repair

Local propagation removes shapes whose connections disagree with neighboring
tiles. Forced connections form paths or cycles; union-find tracks their
components. A candidate is rejected if its new edges would close a cycle before
that cycle includes every trace. This also covers a previously isolated tile
joining the two ends of the same smaller path. An already completed smaller
cycle is a contradiction.

These deductions fully resolve both supplied examples and the real input,
without guessing. If choices remain, search branches on a tile with the fewest
remaining shapes, copying its domains and applying the same deductions. This
fallback is exponential; completed boards are accepted only when all traces
form one circuit.

The circuit test exercises an unclued board requiring search and independently
walks the resulting loop to check reciprocal connections and coverage of every
trace. It also checks rejection of disconnected closed circuits. Both optimized
and unoptimized MIR execute these cases.
