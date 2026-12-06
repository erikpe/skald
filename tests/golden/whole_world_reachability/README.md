# Whole-World Reachability Golden Coverage

These tests compile the same closed program with the supported default MIR
pipeline, the empty `none` profile, and the default profile with semantic
reachability pruning disabled. They keep observable startup, entry, reverse
shutdown, ownership, destruction, panic, and runtime-trace behavior identical
while exercising direct, recursive, virtual, interface, and function-value
calls plus optional, shared, array, literal, and unreachable definitions.

`array_lifecycle_resources.ska` covers explicit and indexed class arrays,
shared-class elements, copies and cleanup alongside live default-filled arrays.
Unused default constructors must stay dormant while required defaults still
run. Its bigint parser loop also checks retained lifecycle helpers with default,
unoptimized, and reachability-disabled MIR.
