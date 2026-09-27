"""Replay the matched integer-immediate capture from typed per-callable reports."""
import csv
import gzip
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).parent
FAMILIES = {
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
    "eligible": ("InstructionSelection", "eligible immediate sites"),
    "retained_nonconstant": ("InstructionSelection", "retained immediate nonconstants"),
    "retained_type": ("InstructionSelection", "retained immediate types"),
    "retained_cross_block": ("InstructionSelection", "retained immediate cross-block"),
    "retained_multiple_use": ("InstructionSelection", "retained immediate multiple-use"),
    "retained_unencodable": ("InstructionSelection", "retained immediate unencodable"),
    "retained_plan_conflict": ("InstructionSelection", "retained immediate plan conflicts"),
    "formed_add": ("InstructionSelection", "formed add immediates"),
    "formed_subtract": ("InstructionSelection", "formed subtract immediates"),
    "formed_compare": ("InstructionSelection", "formed compare immediates"),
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
    with gzip.open(ROOT / f"{side}-metrics-{run}.tsv.gz", "rt", newline="") as source:
        tracked = set(METRICS.values())
        for row in csv.DictReader(source, delimiter="\t"):
            key = (row["phase"], row["metric"])
            if key in tracked:
                result[row["case"], row["callable"]][key] = int(row["value"])
    return dict(result)


def summarize(facts, case, prefix):
    values = [item for (name, callable_name), item in facts.items()
              if name == case and (prefix is None or callable_name.startswith(prefix))]
    if not values:
        raise ValueError(f"missing case {case} / {prefix}")
    result = {name: sum(item.get(key, 0) for item in values) for name, key in METRICS.items()}
    result["frame_max"] = max(item.get(METRICS["frame_bytes"], 0) for item in values)
    result["callables"] = len(values)
    result["formed"] = sum(result[f"formed_{kind}"] for kind in ("add", "subtract", "compare"))
    return result


def main():
    pairs = {side: [read(side, run) for run in (1, 2)] for side in ("baseline", "candidate")}
    for side, runs in pairs.items():
        if runs[0] != runs[1]:
            raise ValueError(f"{side} typed metrics differ between paired captures")
    if pairs["baseline"][0].keys() != pairs["candidate"][0].keys():
        raise ValueError("callable inventory differs")
    fields = ["scope", "case", "side", "callables", *METRICS, "formed", "frame_max"]
    with (ROOT / "metrics.tsv").open("w", newline="") as output:
        writer = csv.DictWriter(output, fields, delimiter="\t", lineterminator="\n")
        writer.writeheader()
        for scope, prefixes in (("all", {case: None for case in FAMILIES}),
                                ("source", FAMILIES)):
            for case, prefix in prefixes.items():
                before = summarize(pairs["baseline"][0], case, prefix)
                after = summarize(pairs["candidate"][0], case, prefix)
                if before["eligible"] != after["eligible"] or after["formed"] > after["eligible"]:
                    raise ValueError(f"eligibility mismatch for {scope} / {case}")
                for side, facts in (("baseline", before), ("candidate", after)):
                    writer.writerow({"scope": scope, "case": case, "side": side, **facts})


if __name__ == "__main__":
    main()
