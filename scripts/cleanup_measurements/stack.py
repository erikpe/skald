"""Bounded stack-depth extraction for the current explicit x86 helper recipes."""

import re


def explicit_stack_peak(body: str) -> tuple[int | None, str | None]:
    labels, instructions = {}, []
    for line in body.splitlines():
        line = line.strip()
        if line.endswith(":"):
            labels[line[:-1]] = len(instructions)
        elif line and not line.startswith("."):
            instructions.append(line)
    if not instructions:
        return None, "empty function body"
    effects: list[int | str] = []
    for line in instructions:
        if line == "push rbp":
            effects.append(8)
        elif line == "mov rbp, rsp":
            effects.append(0)
        elif line == "mov rsp, rbp":
            effects.append("restore-frame")
        elif line == "pop rbp":
            effects.append(-8)
        elif reserve := re.fullmatch(r"(sub|add) rsp, (\d+)", line):
            effects.append(int(reserve[2]) * (1 if reserve[1] == "sub" else -1))
        elif re.match(r"(?:push\w*|pop\w*|enter|iret\w*)\b", line):
            return None, "unrecognized stack/save instruction"
        elif re.match(r"\w+ (?:rsp|rbp|esp|ebp|sp|bp)(?:,|$)", line) and not line.startswith(("cmp ", "test ")):
            return None, "unrecognized stack/base write"
        elif re.match(r"(?:xchg|xadd) .*, (?:rsp|rbp|esp|ebp|sp|bp)$", line):
            # Both operands are written; the ordinary destination check above
            # covers only the first operand in Intel syntax.
            return None, "unrecognized stack/base write"
        elif re.match(r"loop\w*\b", line):
            return None, "unrecognized control-flow instruction"
        elif line.startswith("ret "):
            return None, "unrecognized return stack adjustment"
        else:
            effects.append(0)
    depths, pending, peak = {}, [(0, 0)], 0
    while pending:
        position, depth = pending.pop()
        if position >= len(instructions):
            return None, "control flow falls outside function"
        # A shared hard-trap sink can be reached before or after a nonreturning
        # reporter's alignment reservation. There is no continuation to merge.
        if instructions[position] == "ud2":
            peak = max(peak, depth)
            continue
        if position in depths:
            if depths[position] != depth:
                return None, "inconsistent stack depth at join/loop"
            continue
        depths[position] = depth
        line = instructions[position]
        effect = effects[position]
        if effect == "restore-frame":
            if depth < 8:
                return None, "frame restore exceeds reservation"
            depth = 8
        else:
            depth = 0 if line == "leave" else depth + effect
        if depth < 0:
            return None, "stack release exceeds reservation"
        peak = max(peak, depth)
        if line == "ret":
            if depth:
                return None, "return with outstanding stack reservation"
            continue
        if jump := re.fullmatch(r"j\w+ (\S+)", line):
            if jump[1] not in labels:
                return None, "unrecognized jump target"
            pending.append((labels[jump[1]], depth))
            if line.startswith("jmp "):
                continue
        pending.append((position + 1, depth))
    return peak, None
