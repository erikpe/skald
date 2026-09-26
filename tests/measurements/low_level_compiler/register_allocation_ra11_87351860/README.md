# RA11 complete register-allocation adoption evidence

This bundle records the RA11 **go** decision at committed compiler endpoint
`87351860972fa6ddb9366843231c7cb1c36601e5`. Baseline and the private checked
allocator was built from the same source in separate target directories; only
the candidate enabled
`skald-compiler/register-allocation-pilot`.

The two full captures, `pair-psep380o` and `pair-fpbykcrq`,
use opposite starting orders on CPU 14. Each covers the complete 21-configuration
adoption corpus plus the representative allocator pilot with one warmup, five
compile samples and nine native samples per role. Native semantics, runtime-trace
policy, schedules, frontend/selection observations, assembly, executable hashes,
allocation observations and frame/emission metrics are deterministic within each
role. The replayed comparator has no compatibility or validity issues.

Every immutable RA09 gate passes in both captures:

- u64/while emits 49 instructions, 25 moves, 13 direct frame accesses, a
  40-byte maximum frame and 1,191 text bytes; native time is 0.292–0.294x
  baseline;
- scalar/calls emits 4,850 instructions, 2,541 moves, 1,208 direct frame
  accesses, a 648-byte maximum frame and 22,072 text bytes; native time is
  0.322–0.325x baseline;
- the representative pilot emits 1,318 instructions, 618 moves, 208 direct
  frame accesses, a 264-byte maximum frame and 6,807 text bytes; native time is
  1.004–1.010x baseline and compile time is 1.058–1.059x baseline.

Across all 22 configurations, checked allocation improves instructions, moves,
direct frame traffic and maximum frame size; every native workload also has
smaller text. The maximum compile-time ratio is 1.108, peak RSS ratio is
1.042, and native-time ratio is 1.010. Six short compile comparisons cross the generic
noise classifier in only one capture, so `comparison.json` remains
`inconclusive`; both captures independently remain inside the immutable
RA09 ceilings. This is not an unresolved acceptance result.

All selected values have register residency and general every-value homes are
zero. The retained stack inventory consists of typed physical spill slots and
separately named callee-save/fixed-copy preservation storage. No unclassified
placement storage or fallback path appears.

The collector's original private-symbol accounting rescanned a 12.8 MB assembly
once per symbol. `measurement-harness.patch` retains the exact linear,
prefix-safe counting correction used by both captures and its focused regression.
This changes measurement cost only; both measured compilers retain their clean
committed hashes.

Replay the complete decision without timed work:

```text
python3 scripts/verify_register_allocation_adoption.py \
  tests/measurements/low_level_compiler/register_allocation_ra11_87351860
```
