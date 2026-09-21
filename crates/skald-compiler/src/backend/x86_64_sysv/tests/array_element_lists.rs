use super::*;

#[test]
fn primitive_element_lists_execute_for_every_scalar_and_outer_ownership() {
    for (ty, first, second) in [
        ("i64", "-7", "42"),
        ("u64", "1u", "9u"),
        ("u8", "2u8", "8u8"),
        ("f64", "1.25", "2.5"),
        ("bool", "false", "true"),
    ] {
        let source = format!(
            concat!(
                "fn main() -> i64 {{\n",
                "  var inline: {ty}[] = {ty}[]{{{first}, {second}}};\n",
                "  var shared: shared {ty}[] = new {ty}[]{{{first}, {second}}};\n",
                "  if (inline[0] != {first}) {{ return 1; }}\n",
                "  if (inline[1] != {second}) {{ return 2; }}\n",
                "  if (shared->[0] != {first}) {{ return 3; }}\n",
                "  if (shared->[1] != {second}) {{ return 4; }}\n",
                "  return 42;\n",
                "}}\n",
            ),
            ty = ty,
            first = first,
            second = second,
        );
        let mut output = assembly(&source);
        assert!(output.contains("call ska_rt_abi_v9"));
        assert!(!output.contains("ska_rt_array_element_list"));
        output.push_str(native_allocator());
        assert_eq!(
            run_native_assembly(&output).code(),
            Some(42),
            "{ty} element lists failed\n{output}"
        );
    }
}

#[test]
fn primitive_element_lists_execute_in_nested_expression_contexts() {
    let source = concat!(
        "class Holder {\n",
        "  values: i64[];\n",
        "  init(values: i64[]) { self.values = values; }\n",
        "  mut fn replace() -> unit { self.values = i64[]{30, 12}; }\n",
        "  fn first() -> i64 { return self.values[0]; }\n",
        "}\n",
        "fn returned() -> i64[] { return i64[]{40, 2}; }\n",
        "fn first(values: i64[]) -> i64 { return values[0]; }\n",
        "fn main() -> i64 {\n",
        "  var empty: i64[] = i64[]{};\n",
        "  if (empty.len() != 0u) { return 1; }\n",
        "  if (first(i64[]{42}) != 42) { return 2; }\n",
        "  if (i64[]{42}[0] != 42) { return 3; }\n",
        "  if (returned()[0] != 40) { return 4; }\n",
        "  var holder: Holder = Holder(i64[]{10, 20});\n",
        "  holder.replace();\n",
        "  if (holder.first() != 30) { return 5; }\n",
        "  return 42;\n",
        "}\n",
    );
    let mut output = assembly(source);
    output.push_str(native_allocator());
    assert_eq!(run_native_assembly(&output).code(), Some(42), "{output}");
}

#[test]
fn primitive_element_lists_preserve_control_effects_between_positions() {
    let source = concat!(
        "class Trace { static count: i64; init() {} }\n",
        "fn mark(value: bool) -> bool { Trace.count = Trace.count + 1; return value; }\n",
        "fn main() -> i64 {\n",
        "  var values: bool[] = bool[]{false && mark(true), true || mark(false), mark(true) && mark(true)};\n",
        "  if (values[0] || !values[1] || !values[2]) { return 1; }\n",
        "  if (Trace.count != 2) { return 2; }\n",
        "  return 42;\n",
        "}\n",
    );
    let mut output = assembly(source);
    output.push_str(native_allocator());
    assert_eq!(run_native_assembly(&output).code(), Some(42), "{output}");
}

#[test]
fn primitive_element_list_expressions_run_once_in_left_to_right_order() {
    let source = concat!(
        "class Trace { static order: i64; init() {} }\n",
        "fn record(value: i64) -> i64 { Trace.order = Trace.order * 10 + value; return value; }\n",
        "fn main() -> i64 {\n",
        "  var values: i64[] = i64[]{record(1), record(2), record(3)};\n",
        "  if (values[0] != 1 || values[1] != 2 || values[2] != 3) { return 1; }\n",
        "  if (Trace.order != 123) { return 2; }\n",
        "  return 42;\n",
        "}\n",
    );
    let mut output = assembly(source);
    output.push_str(native_allocator());
    assert_eq!(run_native_assembly(&output).code(), Some(42), "{output}");
}

#[test]
fn exact_class_element_lists_execute_all_source_shapes_and_outer_ownership() {
    let source = concat!(
        "class Item {\n",
        "  tag: u8; value: i64; enabled: bool;\n",
        "  init(value: i64) { self.tag = 7u8; self.value = value; self.enabled = true; }\n",
        "  copy(ref other: Item) { self.tag = other.tag; self.value = other.value + 10; self.enabled = other.enabled; }\n",
        "}\n",
        "class Holder {\n",
        "  values: Item[];\n",
        "  init(values: Item[]) { self.values = values; }\n",
        "  mut fn replace() -> unit { self.values = Item[]{Item(8)}; }\n",
        "  fn first() -> i64 { return self.values[0].value; }\n",
        "}\n",
        "fn make(value: i64) -> Item { return Item(value); }\n",
        "fn first(values: Item[]) -> i64 { return values[0].value; }\n",
        "fn returned() -> Item[] { return Item[]{make(6)}; }\n",
        "fn main() -> i64 {\n",
        "  var source: Item = Item(3);\n",
        "  var inline: Item[] = Item[]{Item(1), make(2), source, (Item(4))};\n",
        "  var shared: shared Item[] = new Item[]{Item(1), make(2), source, (Item(4))};\n",
        "  var empty: Item[] = Item[]{};\n",
        "  var shared_empty: shared Item[] = new Item[]{};\n",
        "  if (inline[0].value != 1 || inline[1].value != 2 || inline[2].value != 13 || inline[3].value != 14) { return 1; }\n",
        "  if (!inline[0].enabled || inline[0].tag != 7u8) { return 2; }\n",
        "  if (shared->[0].value != 1 || shared->[1].value != 2 || shared->[2].value != 13 || shared->[3].value != 14) { return 3; }\n",
        "  if (empty.len() != 0u || shared_empty->len() != 0u) { return 8; }\n",
        "  if (first(Item[]{Item(5)}) != 5) { return 4; }\n",
        "  if (returned()[0].value != 6) { return 5; }\n",
        "  var holder: Holder = Holder(Item[]{Item(7)});\n",
        "  if (holder.first() != 17) { return 6; }\n",
        "  holder.replace();\n",
        "  if (holder.first() != 8) { return 7; }\n",
        "  return 42;\n",
        "}\n",
    );
    assert_checked_native_code(source, &[native_allocator()], 42);
    let mut output = assembly(source);
    assert!(output.contains("call .Lska.class.main.Item.c0.init.i0"));
    assert!(output.contains("call .Lska.class.main.Item.c0.copy.k0"));
    assert!(!output.contains("memcpy"));
    output.push_str(native_allocator());

    assert_eq!(run_native_assembly(&output).code(), Some(42), "{output}");
}

#[test]
fn exact_class_element_lists_preserve_lifecycle_order_and_reverse_destruction() {
    let source = concat!(
        "extern fn observe(value: i64) -> unit;\n",
        "extern fn validate() -> i64;\n",
        "class Trace {\n",
        "  marker: i64;\n",
        "  init(marker: i64) { self.marker = marker; }\n",
        "  copy(ref other: Trace) { self.marker = other.marker + 10; }\n",
        "  destroy { observe(self.marker + 100); }\n",
        "}\n",
        "fn mark(marker: i64) -> i64 { observe(marker); return marker; }\n",
        "fn make(marker: i64) -> Trace { return Trace(mark(marker)); }\n",
        "fn build() -> unit {\n",
        "  var source: Trace = Trace(mark(3));\n",
        "  var values: Trace[] = Trace[]{Trace(mark(1)), make(2), source, (Trace(mark(4)))};\n",
        "  return;\n",
        "}\n",
        "fn main() -> i64 { build(); return validate(); }\n",
    );
    let mut output = assembly(source);
    output.push_str(native_allocator());
    output.push_str(class_element_lifecycle_probe());

    assert_eq!(run_native_assembly(&output).code(), Some(0), "{output}");
}

#[test]
fn exact_class_element_lists_copy_ancestor_slices_and_checked_sources() {
    let source = concat!(
        "class Base {\n",
        "  value: i64;\n",
        "  init(value: i64) { self.value = value; }\n",
        "  copy(ref other: Base) { self.value = other.value + 10; }\n",
        "}\n",
        "class Leaf extends Base {\n",
        "  extra: i64;\n",
        "  init(value: i64, extra: i64) { super(value); self.extra = extra; }\n",
        "}\n",
        "fn ancestor(ref source: Leaf) -> i64 {\n",
        "  var values: Base[] = Base[]{source};\n",
        "  return values[0].value;\n",
        "}\n",
        "fn checked(ref source: Base) -> i64 {\n",
        "  var values: Leaf[] = Leaf[]{(Leaf) source};\n",
        "  return values[0].value + values[0].extra;\n",
        "}\n",
        "fn main() -> i64 {\n",
        "  var leaf: Leaf = Leaf(2, 30);\n",
        "  return ancestor(leaf) + checked(leaf);\n",
        "}\n",
    );

    let mut output = assembly(source);
    output.push_str(native_allocator());
    assert_eq!(run_native_assembly(&output).code(), Some(54));
}

#[test]
fn inline_optional_element_lists_execute_absent_and_present_values() {
    let source = concat!(
        "fn main() -> i64 {\n",
        "  var signed: i64?[] = i64?[]{none, -7, 42};\n",
        "  var unsigned: shared u64?[] = new u64?[]{1u, none, 9u};\n",
        "  var bytes: u8?[] = u8?[]{2u8, none, 8u8};\n",
        "  var floating: f64?[] = f64?[]{none, 1.25, 2.5};\n",
        "  var booleans: shared bool?[] = new bool?[]{false, none, true};\n",
        "  if (signed[0] is some || signed[1]! != -7 || signed[2]! != 42) { return 1; }\n",
        "  if (unsigned->[0]! != 1u || unsigned->[1] is some || unsigned->[2]! != 9u) { return 2; }\n",
        "  if (bytes[0]! != 2u8 || bytes[1] is some || bytes[2]! != 8u8) { return 3; }\n",
        "  if (floating[0] is some || floating[1]! != 1.25 || floating[2]! != 2.5) { return 4; }\n",
        "  if (booleans->[0]! || booleans->[1] is some || !booleans->[2]!) { return 5; }\n",
        "  return 42;\n",
        "}\n",
    );
    let mut output = assembly(source);
    output.push_str(native_allocator());
    assert_eq!(run_native_assembly(&output).code(), Some(42), "{output}");
}

#[test]
fn class_optional_element_lists_preserve_copy_and_conditional_cleanup() {
    let source = concat!(
        "extern fn observe(value: i64) -> unit;\n",
        "extern fn validate() -> i64;\n",
        "class Item {\n",
        "  value: i64;\n",
        "  init(value: i64) { self.value = value; }\n",
        "  copy(ref other: Item) { self.value = other.value + 10; }\n",
        "  destroy { observe(self.value + 100); }\n",
        "}\n",
        "fn make(value: i64) -> Item { return Item(value); }\n",
        "fn maybe(value: i64) -> Item? { return Item(value); }\n",
        "fn build() -> unit {\n",
        "  var source: Item = Item(3);\n",
        "  var optional: Item? = Item(5);\n",
        "  var inline: Item?[] = Item?[]{none, Item(1), make(2), source, (Item(4)), optional, maybe(6)};\n",
        "  var shared: shared Item?[] = new Item?[]{none, Item(1), make(2), source, (Item(4)), optional, maybe(6)};\n",
        "  if (inline[0] is some || inline[1] is none || inline[6] is none) { return; }\n",
        "  if (shared->[0] is some || shared->[1] is none || shared->[6] is none) { return; }\n",
        "  return;\n",
        "}\n",
        "fn main() -> i64 { build(); return validate(); }\n",
    );
    assert_checked_native_code(
        source,
        &[native_allocator(), optional_class_element_lifecycle_probe()],
        0,
    );
    let mut output = assembly(source);
    assert!(output.contains("call .Lska.class.main.Item.c0.copy.k0"));
    output.push_str(native_allocator());
    output.push_str(optional_class_element_lifecycle_probe());
    assert_eq!(run_native_assembly(&output).code(), Some(0), "{output}");
}

#[test]
fn nested_array_element_lists_deep_copy_named_rows_and_adopt_produced_rows() {
    let source = concat!(
        "extern fn validate_counts() -> i64;\n",
        "fn make(value: i64) -> i64[] { return i64[]{value}; }\n",
        "fn exercise() -> unit {\n",
        "  var named: i64[] = i64[]{10, 20};\n",
        "  var inline: i64[][] = i64[][]{named, i64[]{30}, make(40), i64[]{}};\n",
        "  var shared: shared i64[][] = new i64[][]{named, i64[]{50, 60}};\n",
        "  named[0] = 99;\n",
        "  inline[0][1] = 21;\n",
        "  shared->[1][0] = 51;\n",
        "  if (inline.len() != 4u || inline[3].len() != 0u) { return; }\n",
        "  if (inline[0][0] != 10 || inline[0][1] != 21 || named[1] != 20) { return; }\n",
        "  if (inline[1][0] != 30 || inline[2][0] != 40) { return; }\n",
        "  if (shared->len() != 2u || shared->[0][0] != 10 || shared->[1][0] != 51 || shared->[1][1] != 60) { return; }\n",
        "  return;\n",
        "}\n",
        "fn main() -> i64 { exercise(); return validate_counts(); }\n",
    );
    assert_checked_native_code(source, &[nested_array_allocation_probe()], 42);
    let mut output = assembly(source);
    assert!(output.contains("call .Lska_array_0_clone"));
    output.push_str(nested_array_allocation_probe());
    assert_eq!(run_native_assembly(&output).code(), Some(42), "{output}");
}

#[test]
fn nested_array_element_lists_destroy_inner_values_in_recursive_reverse_order() {
    let source = concat!(
        "extern fn observe(value: i64) -> unit;\n",
        "extern fn validate() -> i64;\n",
        "class Trace {\n",
        "  value: i64;\n",
        "  init(value: i64) { self.value = value; }\n",
        "  destroy { observe(self.value); }\n",
        "}\n",
        "fn exercise() -> unit {\n",
        "  var inline: Trace[][] = Trace[][]{Trace[]{Trace(1), Trace(2)}, Trace[]{Trace(3)}};\n",
        "  var shared: shared Trace[][] = new Trace[][]{Trace[]{Trace(4), Trace(5)}, Trace[]{Trace(6)}};\n",
        "  return;\n",
        "}\n",
        "fn main() -> i64 { exercise(); return validate(); }\n",
    );
    let mut output = assembly(source);
    output.push_str(native_allocator());
    output.push_str(nested_array_lifecycle_probe());
    assert_eq!(run_native_assembly(&output).code(), Some(0), "{output}");
}

#[test]
fn nested_array_element_lists_compose_with_recursive_class_array_graphs() {
    let source = concat!(
        "class Node {\n",
        "  value: i64; children: Node[];\n",
        "  init(children: Node[], value: i64) { self.children = children; self.value = value; }\n",
        "}\n",
        "fn main() -> i64 {\n",
        "  var forest: Node[][] = Node[][]{\n",
        "    Node[]{Node(Node[]{}, 1), Node(Node[]{Node(Node[]{}, 3)}, 2)},\n",
        "    Node[]{}\n",
        "  };\n",
        "  if (forest.len() != 2u || forest[0].len() != 2u || forest[1].len() != 0u) { return 1; }\n",
        "  return forest[0][1].children[0].value + 39;\n",
        "}\n",
    );
    let mut output = assembly(source);
    output.push_str(native_allocator());
    assert_eq!(run_native_assembly(&output).code(), Some(42), "{output}");
}

#[test]
fn shared_owner_element_lists_execute_all_transfers_and_outer_ownership_modes() {
    let source = concat!(
        "interface Value { fn read() -> i64; }\n",
        "class Item implements Value {\n",
        "  value: i64;\n",
        "  init(value: i64) { self.value = value; }\n",
        "  fn read() -> i64 { return self.value; }\n",
        "}\n",
        "fn make(value: i64) -> shared Item { return new Item(value); }\n",
        "fn main() -> i64 {\n",
        "  var named: shared Item = new Item(1);\n",
        "  var erased: shared Obj = named;\n",
        "  var inline: (shared Item)[] = (shared Item)[]{named, named, new Item(2), make(3), (shared Item) erased};\n",
        "  var outer: shared (shared Item)[] = new (shared Item)[]{named, new Item(4)};\n",
        "  var views: (shared Value)[] = (shared Value)[]{named, new Item(5)};\n",
        "  var objects: (shared Obj)[] = (shared Obj)[]{named, (shared Obj) new Item(7)};\n",
        "  var optional: (shared? Item)[] = (shared? Item)[]{none, named, make(6)};\n",
        "  var shared_optional: shared (shared? Item)[] = new (shared? Item)[]{none, named};\n",
        "  var first: shared Item = inline[0];\n",
        "  first->value = 20;\n",
        "  var repeated: shared Item = inline[1];\n",
        "  var distinct: shared Item = inline[2];\n",
        "  var casted: shared Item = inline[4];\n",
        "  var outer_named: shared Item = outer->[0];\n",
        "  var view: shared Value = views[0];\n",
        "  if (repeated->value != 20 || casted->value != 20 || outer_named->value != 20) { return 1; }\n",
        "  if (view->read() != 20 || optional[0] is some || !(optional[1] is some)) { return 2; }\n",
        "  if (shared_optional->[0] is some || !(shared_optional->[1] is some)) { return 5; }\n",
        "  if (distinct->value != 2 || inline.len() != 5u || outer->len() != 2u || objects.len() != 2u) { return 3; }\n",
        "  var rows: (shared i64[])[] = (shared i64[])[]{new i64[]{7}, new i64[]{8, 9}};\n",
        "  var shared_rows: shared (shared i64[])[] = new (shared i64[])[]{new i64[]{10}};\n",
        "  var row: shared i64[] = rows[1];\n",
        "  var shared_row: shared i64[] = shared_rows->[0];\n",
        "  if (row->[1] != 9 || shared_row->[0] != 10) { return 4; }\n",
        "  return 42;\n",
        "}\n",
    );
    assert_checked_native_code(source, &[native_allocator()], 42);
    let mut output = assembly(source);
    assert!(output.contains("ownership_retain_overflow"));
    assert!(output.contains("call .Lska_array_"));
    output.push_str(native_allocator());

    assert_eq!(run_native_assembly(&output).code(), Some(42), "{output}");
}

#[test]
fn shared_owner_element_lists_balance_counts_and_finalize_last_owners_in_order() {
    let source = concat!(
        "extern fn observe(value: i64) -> unit;\n",
        "extern fn validate() -> i64;\n",
        "class Item {\n",
        "  marker: i64;\n",
        "  init(marker: i64) { self.marker = marker; }\n",
        "  destroy { observe(self.marker); }\n",
        "}\n",
        "fn make(marker: i64) -> shared Item { return new Item(marker); }\n",
        "fn build() -> unit {\n",
        "  var named: shared Item = new Item(1);\n",
        "  var inline: (shared Item)[] = (shared Item)[]{named, named, new Item(2)};\n",
        "  var outer: shared (shared Item)[] = new (shared Item)[]{named, make(3)};\n",
        "  var optional: (shared? Item)[] = (shared? Item)[]{none, named, make(4)};\n",
        "  return;\n",
        "}\n",
        "fn main() -> i64 { build(); return validate(); }\n",
    );
    let mut output = assembly(source);
    output.push_str(owner_element_list_lifecycle_probe());

    assert_eq!(run_native_assembly(&output).code(), Some(0), "{output}");
}

#[test]
fn owner_element_list_edges_preserve_the_specified_strong_cycle_leak() {
    let source = concat!(
        "extern fn observe(value: i64) -> unit;\n",
        "extern fn report() -> i64;\n",
        "class Seed { init() {} destroy { observe(10); } }\n",
        "class Node {\n",
        "  edge: shared Obj;\n",
        "  init(edge: shared Obj) { self.edge = edge; }\n",
        "  destroy { observe(1); }\n",
        "}\n",
        "fn main() -> i64 {\n",
        "  {\n",
        "    var seed: shared Obj = new Seed();\n",
        "    var node: shared Node = new Node(seed);\n",
        "    var values: (shared Node)[] = (shared Node)[]{node};\n",
        "    node->edge = values[0];\n",
        "    var control: shared Seed = new Seed();\n",
        "  }\n",
        "  return report();\n",
        "}\n",
    );
    let mut output = assembly(source);
    output.push_str(owner_element_list_cycle_probe());

    assert_eq!(run_native_assembly(&output).code(), Some(0), "{output}");
}

fn nested_array_allocation_probe() -> &'static str {
    concat!(
        "\n.bss\n",
        ".p2align 3\n",
        ".Lnested_array_allocations: .quad 0\n",
        ".Lnested_array_frees: .quad 0\n",
        "\n.text\n",
        ".globl ska_rt_alloc\n",
        ".type ska_rt_alloc, @function\n",
        "ska_rt_alloc:\n",
        "    push rbp\n",
        "    mov rbp, rsp\n",
        "    add qword ptr [rip + .Lnested_array_allocations], 1\n",
        "    call malloc@PLT\n",
        "    leave\n",
        "    ret\n",
        ".size ska_rt_alloc, .-ska_rt_alloc\n",
        ".globl ska_rt_free\n",
        ".type ska_rt_free, @function\n",
        "ska_rt_free:\n",
        "    add qword ptr [rip + .Lnested_array_frees], 1\n",
        "    jmp free@PLT\n",
        ".size ska_rt_free, .-ska_rt_free\n",
        ".globl validate_counts\n",
        ".type validate_counts, @function\n",
        "validate_counts:\n",
        "    cmp qword ptr [rip + .Lnested_array_allocations], 8\n",
        "    jne .Lnested_array_count_failure\n",
        "    cmp qword ptr [rip + .Lnested_array_frees], 8\n",
        "    jne .Lnested_array_count_failure\n",
        "    mov rax, 42\n",
        "    ret\n",
        ".Lnested_array_count_failure:\n",
        "    mov rax, 1\n",
        "    ret\n",
        ".size validate_counts, .-validate_counts\n",
    )
}

fn nested_array_lifecycle_probe() -> &'static str {
    concat!(
        "\n.section .rodata\n",
        ".align 8\n",
        ".Lnested_array_expected:\n",
        "    .quad 6, 5, 4, 3, 2, 1\n",
        ".bss\n",
        ".align 8\n",
        ".Lnested_array_index:\n",
        "    .zero 8\n",
        ".text\n",
        ".globl observe\n",
        ".type observe, @function\n",
        "observe:\n",
        "    mov rax, qword ptr [rip + .Lnested_array_index]\n",
        "    cmp rax, 6\n",
        "    jae .Lnested_array_bad\n",
        "    lea rcx, [rip + .Lnested_array_expected]\n",
        "    cmp rdi, qword ptr [rcx + rax * 8]\n",
        "    jne .Lnested_array_bad\n",
        "    inc rax\n",
        "    mov qword ptr [rip + .Lnested_array_index], rax\n",
        "    ret\n",
        ".globl validate\n",
        ".type validate, @function\n",
        "validate:\n",
        "    xor eax, eax\n",
        "    cmp qword ptr [rip + .Lnested_array_index], 6\n",
        "    je .Lnested_array_done\n",
        "    mov eax, 98\n",
        ".Lnested_array_done:\n",
        "    ret\n",
        ".Lnested_array_bad:\n",
        "    mov rax, 60\n",
        "    mov rdi, 99\n",
        "    syscall\n",
        ".size observe, .-observe\n",
        ".size validate, .-validate\n",
    )
}

fn optional_class_element_lifecycle_probe() -> &'static str {
    concat!(
        "\n.section .rodata\n",
        ".align 8\n",
        ".Loptional_element_expected:\n",
        "    .quad 106, 104, 106, 104, 116, 115, 114, 113, 102, 101, 116, 115, 114, 113, 102, 101, 105, 103\n",
        ".bss\n",
        ".align 8\n",
        ".Loptional_element_index:\n",
        "    .zero 8\n",
        ".text\n",
        ".globl observe\n",
        ".type observe, @function\n",
        "observe:\n",
        "    mov rax, qword ptr [rip + .Loptional_element_index]\n",
        "    cmp rax, 18\n",
        "    jae .Loptional_element_bad\n",
        "    lea rcx, [rip + .Loptional_element_expected]\n",
        "    cmp rdi, qword ptr [rcx + rax * 8]\n",
        "    jne .Loptional_element_bad\n",
        "    inc rax\n",
        "    mov qword ptr [rip + .Loptional_element_index], rax\n",
        "    ret\n",
        ".globl validate\n",
        ".type validate, @function\n",
        "validate:\n",
        "    xor eax, eax\n",
        "    cmp qword ptr [rip + .Loptional_element_index], 18\n",
        "    je .Loptional_element_done\n",
        "    mov eax, 98\n",
        ".Loptional_element_done:\n",
        "    ret\n",
        ".Loptional_element_bad:\n",
        "    mov rax, 60\n",
        "    syscall\n",
        ".size observe, .-observe\n",
        ".size validate, .-validate\n",
    )
}

fn class_element_lifecycle_probe() -> &'static str {
    concat!(
        "\n.section .rodata\n",
        ".align 8\n",
        ".Lclass_element_expected:\n",
        "    .quad 3, 1, 2, 4, 104, 114, 113, 102, 101, 103\n",
        ".bss\n",
        ".align 8\n",
        ".Lclass_element_index:\n",
        "    .zero 8\n",
        ".text\n",
        ".globl observe\n",
        ".type observe, @function\n",
        "observe:\n",
        "    mov rax, qword ptr [rip + .Lclass_element_index]\n",
        "    cmp rax, 10\n",
        "    jae .Lclass_element_bad\n",
        "    lea rcx, [rip + .Lclass_element_expected]\n",
        "    cmp rdi, qword ptr [rcx + rax * 8]\n",
        "    jne .Lclass_element_bad\n",
        "    inc rax\n",
        "    mov qword ptr [rip + .Lclass_element_index], rax\n",
        "    ret\n",
        ".globl validate\n",
        ".type validate, @function\n",
        "validate:\n",
        "    xor eax, eax\n",
        "    cmp qword ptr [rip + .Lclass_element_index], 10\n",
        "    je .Lclass_element_done\n",
        "    mov eax, 98\n",
        ".Lclass_element_done:\n",
        "    ret\n",
        ".Lclass_element_bad:\n",
        "    mov rax, 60\n",
        "    mov rdi, 99\n",
        "    syscall\n",
        ".size observe, .-observe\n",
        ".size validate, .-validate\n",
    )
}

fn owner_element_list_lifecycle_probe() -> &'static str {
    concat!(
        "\n.bss\n",
        ".p2align 3\n",
        ".Lowner_list_trace: .quad 0\n",
        ".Lowner_list_allocations: .quad 0\n",
        ".Lowner_list_frees: .quad 0\n",
        "\n.text\n",
        ".globl observe\n",
        ".type observe, @function\n",
        "observe:\n",
        "    imul rax, qword ptr [rip + .Lowner_list_trace], 10\n",
        "    add rax, rdi\n",
        "    mov qword ptr [rip + .Lowner_list_trace], rax\n",
        "    ret\n",
        ".size observe, .-observe\n",
        ".globl ska_rt_alloc\n",
        ".type ska_rt_alloc, @function\n",
        "ska_rt_alloc:\n",
        "    push rbp\n",
        "    mov rbp, rsp\n",
        "    add qword ptr [rip + .Lowner_list_allocations], 1\n",
        "    call malloc@PLT\n",
        "    leave\n",
        "    ret\n",
        ".size ska_rt_alloc, .-ska_rt_alloc\n",
        ".globl ska_rt_free\n",
        ".type ska_rt_free, @function\n",
        "ska_rt_free:\n",
        "    add qword ptr [rip + .Lowner_list_frees], 1\n",
        "    jmp free@PLT\n",
        ".size ska_rt_free, .-ska_rt_free\n",
        ".globl validate\n",
        ".type validate, @function\n",
        "validate:\n",
        "    cmp qword ptr [rip + .Lowner_list_trace], 4321\n",
        "    jne .Lowner_list_failure\n",
        "    cmp qword ptr [rip + .Lowner_list_allocations], 7\n",
        "    jne .Lowner_list_failure\n",
        "    cmp qword ptr [rip + .Lowner_list_frees], 7\n",
        "    jne .Lowner_list_failure\n",
        "    xor rax, rax\n",
        "    ret\n",
        ".Lowner_list_failure:\n",
        "    mov rax, 1\n",
        "    ret\n",
        ".size validate, .-validate\n",
    )
}

fn owner_element_list_cycle_probe() -> &'static str {
    concat!(
        "\n.bss\n",
        ".p2align 3\n",
        ".Lowner_cycle_count: .quad 0\n",
        ".Lowner_cycle_sum: .quad 0\n",
        ".Lowner_cycle_frees: .quad 0\n",
        "\n.text\n",
        ".globl observe\n",
        ".type observe, @function\n",
        "observe:\n",
        "    add qword ptr [rip + .Lowner_cycle_count], 1\n",
        "    add qword ptr [rip + .Lowner_cycle_sum], rdi\n",
        "    ret\n",
        ".size observe, .-observe\n",
        ".globl ska_rt_alloc\n",
        ".type ska_rt_alloc, @function\n",
        "ska_rt_alloc:\n",
        "    jmp malloc@PLT\n",
        ".size ska_rt_alloc, .-ska_rt_alloc\n",
        ".globl ska_rt_free\n",
        ".type ska_rt_free, @function\n",
        "ska_rt_free:\n",
        "    add qword ptr [rip + .Lowner_cycle_frees], 1\n",
        "    jmp free@PLT\n",
        ".size ska_rt_free, .-ska_rt_free\n",
        ".globl report\n",
        ".type report, @function\n",
        "report:\n",
        "    mov rax, 1\n",
        "    cmp qword ptr [rip + .Lowner_cycle_count], 2\n",
        "    jne .Lowner_cycle_done\n",
        "    cmp qword ptr [rip + .Lowner_cycle_sum], 20\n",
        "    jne .Lowner_cycle_done\n",
        "    cmp qword ptr [rip + .Lowner_cycle_frees], 3\n",
        "    jne .Lowner_cycle_done\n",
        "    xor rax, rax\n",
        ".Lowner_cycle_done:\n",
        "    ret\n",
        ".size report, .-report\n",
    )
}
