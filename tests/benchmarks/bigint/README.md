# BigInt operation measurements

`operations.ska` is the permanent batched native workload for
`scripts/measure_bigint.py`. It takes an operation, iteration count, and a file
containing two positive decimal integers. Both inputs are parsed before the
selected batch. The output checksum includes both input bit lengths, each
result's bit length (or formatted text length), and iteration indices. The
collector checks it against Python calculations on every run.

The collector runs the same operation with zero iterations as a matched setup
baseline. Copy uses an owning argument and result, and negation uses a borrowed
operand; neither traverses all limbs to obtain its checksum. Arithmetic and
conversion kernels are invoked on every iteration in the inspected native
output. No timing threshold is part of a golden test.

Run `make bigint-benchmark` or see the
[measurement protocol and retained results](../../../docs/development/BIGINT_MEASUREMENTS.md).
