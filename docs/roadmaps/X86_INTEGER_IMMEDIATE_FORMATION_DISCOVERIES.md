# x86 Integer-Immediate Formation Discoveries

Status: one deferred design candidate after the measured all-site no-go.
Evidence: [paired adoption capture](../../tests/measurements/low_level_compiler/integer_immediate_xi06_49738332/README.md).

## D01 — Pressure-aware formation needs a new boundary

**Problem and evidence.** The frozen all-site policy formed every eligible
constant and reduced physical instructions and `.text` in all eight maintained
cases. It also increased allocator moves, spills, preservation transfers, and
frame bytes in shared standard-library callables. For the VM case the deltas
were +17 moves, +3 spills, +15 preservation transfers, and +96 total frame
bytes. Vector growth added two preservation transfers and 16 frame bytes.
The experiment was restored to the reporting-only baseline; changing the
acceptance rule within the same rollout would hide this cost.

**Likely owner and priority.** Target-local x86 selection and allocation
measurement, after an independent small backend improvement such as branch
fallthrough. Medium priority: static size gains are substantial, but no consistent
runtime win across the corpus was established and the existing no-compensation
gate failed.

**Useful implementation boundary.** First attribute which formed sites change
allocator intervals, fixed-resource pressure, spills, and frame planning in
the affected callables. Then propose a bounded eligibility rule whose costs
can be predicted before omission, or a separately designed allocation-aware
formation phase. Keep the ordinary selected path, independent derivation and
physical checks, and a fresh acceptance rule. Do not add a hidden per-callable
fallback flag or text peephole to the rejected experiment.
