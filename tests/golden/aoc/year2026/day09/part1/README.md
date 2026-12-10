# Trace repair

Each tile stores a bitset of possible shapes. A neighboring tile permits a
connection if any of its remaining shapes has that connection, and requires
one if every remaining shape has it. Shapes incompatible with either condition
are removed. A queue revisits neighbors whenever a tile's possibilities change,
including partial deductions that do not yet identify a single shape.

An obstruction border represents the board edges. Propagation stops when the
queue is exhausted; only singleton trace domains contribute to the print time.
The position factor uses the original zero-based row and column: `1 + y + 1000x`.
