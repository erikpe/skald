"""Target-specific static metrics, independent of semantic artifact retention."""

import re
from collections import Counter
from pathlib import Path

from measurement_support import MeasurementFailure, run_checked
from .stack import explicit_stack_peak


def unsupported(reason: str) -> dict[str, object]:
    return {"status": "unsupported", "reason": reason}


def assembly_metrics(assembly: str) -> dict[str, object]:
    """Recognize the current x86 frame recipe; never infer an unknown frame as zero."""
    functions = {}
    pattern = r"^\.type ([^,\s]+),\s*@function\n(.*?)^\.size \1,[^\n]*$"
    for match in re.finditer(pattern, assembly, re.MULTILINE | re.DOTALL):
        name, body = match.groups()
        instructions = [line.strip() for line in body.splitlines()
                        if line.strip() and not line.strip().startswith(".")
                        and not line.strip().endswith(":")]
        peak, reason = explicit_stack_peak(body)
        if reason:
            functions[name] = unsupported(reason)
            continue
        if "push rbp" not in instructions:
            # Optional copy helpers use balanced nested rsp scratch areas;
            # retain helpers have a zero fixed frame, including failure calls.
            if any(re.search(r"\b(?:rbp|ebp|bp)\b", line) or line == "leave" for line in instructions):
                functions[name] = unsupported("unrecognized frame prologue")
                continue
            start = None
            body_instructions = instructions
        else:
            start = instructions.index("push rbp")
            if (instructions.count("push rbp") != 1
                    or instructions[start:start + 2] != ["push rbp", "mov rbp, rsp"]):
                functions[name] = unsupported("unrecognized frame prologue")
                continue
            body_instructions = instructions[:start] + instructions[start + 2:]
        # Array lifecycle helpers may compute addresses before setting up their
        # one fixed frame, including conditional paths that skip it entirely.
        local_bytes = 0
        if start is not None and len(instructions) > start + 2 and instructions[start + 2].startswith("sub rsp,"):
            reserve = re.fullmatch(r"sub rsp, (\d+)", instructions[start + 2])
            if reserve is None:
                functions[name] = unsupported("nonconstant frame reservation")
                continue
            local_bytes = int(reserve[1])
        # Other save/alignment/frame-base recipes need their own extraction tests.
        if any(re.match(r"(?:push\w*|pop\w*|enter)\b", line) and line != "pop rbp"
               for line in body_instructions) or any(
            re.match(r"(?:mov|lea|and|add) (?:rbp|rsp),", line)
            for line in body_instructions
            if not re.fullmatch(r"(?:add rsp, \d+|mov rsp, rbp)", line)
        ):
            functions[name] = unsupported("unrecognized frame/save recipe")
            continue
        if any(line.startswith(("sub rsp,", "add rsp,")) and not
               re.fullmatch(r"(?:sub|add) rsp, \d+", line) for line in instructions):
            functions[name] = unsupported("nonconstant stack adjustment")
            continue
        accesses = 0
        bad = False
        for instruction in instructions:
            for operand in re.findall(r"\[([^\]]+)\]", instruction):
                if not re.search(r"\b(?:rbp|rsp)\b", operand):
                    continue
                if not re.fullmatch(r"(?:rbp|rsp)(?:\s*[+-]\s*\d+)?", operand):
                    bad = True
                elif not instruction.startswith("lea "):
                    accesses += 1
        functions[name] = (unsupported("nonconstant frame operand") if bad else {
            "status": "supported", "frame_bytes": 8 + local_bytes if start is not None else 0,
            "max_stack_bytes": peak,
            "static_frame_accesses": accesses,
        })
    declared = re.findall(r"^\.type ([^,\s]+),\s*@function$", assembly, re.MULTILINE)
    for name in declared:
        functions.setdefault(name, unsupported("missing function end marker"))
    if not functions:
        return unsupported("no recognized function declarations")
    return {"status": "supported" if all(f["status"] == "supported"
            for f in functions.values()) else "unsupported", "functions": functions}


def emission_metrics(assembly: str) -> dict[str, object]:
    """Count explicit x86 emission shapes used by native-recovery checkpoints."""
    lines = [line.strip() for line in assembly.splitlines()]
    instructions = [line for line in lines
                    if line and not line.startswith(".") and not line.endswith(":")]
    functions = re.findall(
        r"^\.type ([^,\s]+),\s*@function\n(.*?)^\.size \1,[^\n]*$",
        assembly,
        re.MULTILINE | re.DOTALL,
    )
    if not functions:
        return unsupported("no recognized function declarations")

    preserved = r"(?:rbx|ebx|bx|bl|bh|r1[2-5](?:d|w|b)?)"
    preserved_full = r"(?:rbx|r12|r13|r14|r15)"
    preserved_references = [line for line in instructions
                            if re.search(rf"\b{preserved}\b", line, re.IGNORECASE)]
    saves = [line for line in preserved_references if re.fullmatch(
        rf"mov\s+(?:\w+\s+ptr\s+)?\[rbp\s*[-+]\s*\d+\],\s*{preserved_full}",
        line,
        re.IGNORECASE,
    )]
    restores = [line for line in preserved_references if re.fullmatch(
        rf"mov\s+{preserved_full},\s*(?:\w+\s+ptr\s+)?\[rbp\s*[-+]\s*\d+\]",
        line,
        re.IGNORECASE,
    )]
    preservation_slots = set()
    for line in [*saves, *restores]:
        match = re.search(r"\[rbp\s*([-+]\s*\d+)\]", line, re.IGNORECASE)
        if match:
            preservation_slots.add(re.sub(r"\s+", "", match[1]))

    symbol_entry_jumps = 0
    entry_block_exit_jumps = 0
    for name, body in functions:
        body_lines = [line.strip() for line in body.splitlines()]
        try:
            symbol = body_lines.index(f"{name}:")
        except ValueError:
            continue
        leading = []
        for line in body_lines[symbol + 1:]:
            if line.endswith(":"):
                break
            if line and not line.startswith("."):
                leading.append(line)
        symbol_entry_jumps += int(bool(leading) and leading[0].startswith("jmp "))

        for index, line in enumerate(body_lines):
            if not re.fullmatch(r"\.Lnative_[^:]+_0:", line):
                continue
            block = []
            for candidate in body_lines[index + 1:]:
                if candidate.endswith(":"):
                    break
                if candidate and not candidate.startswith("."):
                    block.append(candidate)
            if ("push rbp" in block and block and block[-1].startswith("jmp ")):
                entry_block_exit_jumps += 1

    private_symbol_pattern = r"\.Lska_native_data_[A-Za-z0-9_.$]+"
    private_symbols = re.findall(rf"^({private_symbol_pattern}):$", assembly, re.MULTILINE)
    private_references = Counter(re.findall(
        rf"(?<![\w.])({private_symbol_pattern})(?![\w.])",
        assembly,
    ))
    unreferenced = [
        symbol for symbol in private_symbols if private_references[symbol] == 1
    ]
    return {
        "status": "supported",
        "instructions": len(instructions),
        "moves": sum(line.lower().startswith("mov") for line in instructions),
        "frame_address_lea": sum(
            bool(re.match(r"lea\b", line, re.IGNORECASE)
                 and re.search(r"\[rbp\b", line, re.IGNORECASE))
            for line in instructions
        ),
        "preserved_gpr_references": len(preserved_references),
        "callee_saves": len(saves),
        "callee_restores": len(restores),
        "preservation_slots": len(preservation_slots),
        "callable_entry_jumps": symbol_entry_jumps,
        "prologue_exit_jumps": entry_block_exit_jumps,
        "private_data_definitions": len(private_symbols),
        "unreferenced_private_data_definitions": len(unreferenced),
    }


def parse_text_size(output: str) -> dict[str, object]:
    sizes = []
    for line in output.splitlines():
        fields = line.split()
        if fields and (fields[0] == ".text" or fields[0].startswith(".text.")):
            if len(fields) != 3 or not fields[1].isdigit():
                return unsupported("unrecognized ELF text-section size")
            sizes.append(int(fields[1]))
    return ({"status": "supported", "bytes": sum(sizes)} if sizes
            else unsupported("ELF text sections absent"))


def native_text_size(executable: Path, timeout: float) -> dict[str, object]:
    try:
        output = run_checked(["size", "-A", executable], timeout_seconds=timeout,
                             operation="native text-section inspection")
    except (OSError, MeasurementFailure) as error:
        return unsupported(str(error))
    return parse_text_size(output.stdout.decode("utf-8", errors="replace"))
