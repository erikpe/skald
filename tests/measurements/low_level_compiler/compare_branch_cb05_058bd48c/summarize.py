"""Rebuild paired integer compare-branch metrics from typed callable reports."""

import argparse
import csv
import hashlib
import gzip
import io
import re
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).parent
CASES = {
    "u64_while": "u64_while::",
    "u8_range": "u8_range::",
    "scalar_omitted": "scalar_calls::",
    "scalar_enabled": "scalar_calls::",
    "allocation_pilot": "representative_pilot::",
    "vec_growth": "growth::",
    "primitive_profile": "primitive_operator_profile::",
    "vm_modules": "vm_benchmark::",
}
METRICS = {
    "eligible": ("InstructionSelection", "eligible compare-branches"),
    "retained_other_type": ("InstructionSelection", "retained compare-branch other types"),
    "retained_nonterminal": ("InstructionSelection", "retained compare-branch nonterminal"),
    "retained_cross_block": ("InstructionSelection", "retained compare-branch cross-block"),
    "retained_extra_use": ("InstructionSelection", "retained compare-branch extra-use"),
    "retained_branch_kind": ("InstructionSelection", "retained compare-branch branch-kind"),
    "retained_formation_conflict": ("InstructionSelection", "retained compare-branch formation-conflict"),
    "selected": ("InstructionSelection", "instructions"),
    "physical": ("PhysicalRealization", "instructions"),
    "moves": ("RegisterAllocation", "allocator moves"),
    "spills": ("RegisterAllocation", "spills"),
    "reloads": ("RegisterAllocation", "reloads"),
    "preservation": ("RegisterAllocation", "preservation transfers"),
    "transfers": ("PlacementChecking", "transfers"),
    "spill_bytes": ("RegisterAllocation", "spill bytes"),
    "frame_bytes": ("FramePlanning", "frame size"),
}


def read(side, run):
    result = defaultdict(dict)
    with gzip.open(ROOT / f"{side}-{run}-metrics.tsv.gz", "rt", newline="") as source:
        for row in csv.DictReader(source, delimiter="\t"):
            key = (row["phase"], row["metric"])
            if key in METRICS.values():
                result[row["case"], row["callable"]][key] = int(row["value"])
    return dict(result)


def totals(facts, case, prefix):
    entries = [item for (name, callable_name), item in facts.items()
               if name == case and (prefix is None or callable_name.startswith(prefix))]
    if not entries:
        raise ValueError(f"missing source family: {case} {prefix}")
    values = {name: sum(item.get(key, 0) for item in entries) for name, key in METRICS.items()}
    return {"callables": len(entries), **values,
            "frame_max": max(item.get(METRICS["frame_bytes"], 0) for item in entries)}


def main():
    pairs = {side: [read(side, run) for run in (1, 2)] for side in ("baseline", "candidate")}
    for side, runs in pairs.items():
        if runs[0] != runs[1]:
            raise ValueError(f"{side} typed metrics differ between captures")
    before, after = (pairs[side][0] for side in ("baseline", "candidate"))
    if before.keys() != after.keys():
        raise ValueError("callable inventory differs")
    retained = [name for name in METRICS if name.startswith("retained_")]
    for site in before:
        baseline, candidate = before[site], after[site]
        if any(baseline.get(METRICS[name], 0) != candidate.get(METRICS[name], 0)
               for name in ("eligible", *retained)):
            raise ValueError(f"eligibility changed: {site}")
        if (candidate.get(METRICS["selected"], 0) - baseline.get(METRICS["selected"], 0)
                != -candidate.get(METRICS["eligible"], 0)):
            raise ValueError(f"formed count does not match selected reduction: {site}")
    fields = ["scope", "case", "side", "callables", *METRICS, "frame_max"]
    with (ROOT / "metrics.tsv").open("w", newline="") as output:
        writer = csv.DictWriter(output, fields, delimiter="\t", lineterminator="\n")
        writer.writeheader()
        for scope, prefixes in (("all", dict.fromkeys(CASES)), ("source", CASES)):
            for case, prefix in prefixes.items():
                for side, facts in (("baseline", before), ("candidate", after)):
                    writer.writerow({"scope": scope, "case": case, "side": side,
                                     **totals(facts, case, prefix)})
    with gzip.GzipFile(ROOT / "callable-deltas.tsv.gz", "wb", mtime=0) as compressed, io.TextIOWrapper(compressed, newline="") as output:
        writer = csv.writer(output, delimiter="\t", lineterminator="\n")
        writer.writerow(("case", "callable", "eligible", *[f"delta_{name}" for name in METRICS
                                                          if name not in ("eligible", *retained)]))
        for (case, callable_name), baseline in sorted(before.items()):
            candidate = after[case, callable_name]
            writer.writerow((case, callable_name, candidate.get(METRICS["eligible"], 0),
                             *[candidate.get(key, 0) - baseline.get(key, 0)
                               for name, key in METRICS.items() if name not in ("eligible", *retained)]))


def summarize_assembly(root):
    with (ROOT / "assembly-summary.tsv").open("w", newline="") as output:
        writer = csv.writer(output, delimiter="\t", lineterminator="\n")
        writer.writerow(("case", "side", "sha256", "bytes", "setcc_lines", "cmp_zero_lines"))
        for case in CASES:
            for side in ("baseline", "candidate"):
                captures = [(root / side / f"assembly-{run}" / f"{case}.s").read_bytes()
                            for run in (1, 2)]
                if captures[0] != captures[1]:
                    raise ValueError(f"assembly changed between captures: {side} {case}")
                text = captures[0].decode()
                writer.writerow((case, side, hashlib.sha256(captures[0]).hexdigest(),
                                 len(captures[0]),
                                 len(re.findall(r"^\s+set[a-z]+\s", text, re.M)),
                                 len(re.findall(r"^\s+cmp\s+(?:al|[a-z0-9]+),\s*0\s*$",
                                                text, re.M))))


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--assembly-root", type=Path)
    args = parser.parse_args()
    main()
    if args.assembly_root is not None:
        summarize_assembly(args.assembly_root)
