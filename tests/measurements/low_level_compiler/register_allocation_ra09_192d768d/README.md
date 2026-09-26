# RA09 representative register-allocation checkpoint

This bundle retains two reversed-order qualifying captures for the private
checked register allocator at the RA08 committed boundary
'192d768dc3ad0b9ff4ba754e1df5c83e565be41d' plus the exact candidate patch in
this directory. The user-managed commit follows the task; the base revision,
patch digest, binaries, manifest, source, toolchain, host policy, and raw
samples provide the immutable implementation identity.

The manifest keeps the AM07 u64 guard and scalar/calls allocation witness and
adds a no-stdlib representative pilot. Its coverage map names maintained
focused tests for forced physical spills and transfer cycles, which source
lowering does not naturally create before scalar-storage promotion.

Both captures use CPU 14, five measured compiles after one warmup, nine native
runs after one warmup, identical runtime/tool inputs, and opposite starting
orders. Within each role, assembly, executable, phase observations, allocation
accounting, and native semantics repeat exactly.

The pilot is viable and the decision is **proceed to RA10**. On scalar/calls,
allocation reduces instructions from 9,925 to 4,883, moves from 7,397 to 2,563,
direct frame accesses from 6,304 to 1,207, maximum frame size from 3,752 to 648
bytes, text from 55,448 to 22,216 bytes, and native time to about 0.32 times the
current baseline. It therefore clears the design's half-gap floor and also
beats the preserved pre-migration static baselines. The u64 witness likewise
improves without regression.

'thresholds.json' freezes stronger RA11 ceilings at the preserved legacy static
values for both mandatory witnesses, plus explicit operational and
representative-pilot ceilings. These thresholds are immutable for RA11. No
allocator-specific tuning is justified before coverage work; named residuals
are recorded in 'checkpoint.json'.

Replay the retained evidence with:

    python3 scripts/verify_register_allocation_pilot.py       tests/measurements/low_level_compiler/register_allocation_ra09_192d768d
