# Standard math efficiency evidence

[Scalar math acceptance at `8401f7c9`](efficiency_8401f7c9/README.md) retains two
complete captures on the same host and input set, including strict C comparison,
both MIR profiles, allocation counter controls, consumed checksums, code-size and
call-site evidence, trace-enabled/omitted structural probes and raw timings.

The [benchmark procedure](../../benchmarks/standard_math/README.md) owns source
inputs, reproduction and limitations. `make math-benchmark-check` replays record
integrity and structural acceptance without building or executing benchmarks;
it is included in `make check`. Timing capture remains opt-in.
