"""Rebuild deterministic aggregate and disjoint-family tables from callable metrics."""
import csv
import gzip
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).parent
FIELDS = (
    "immediate candidates",
    "eligible immediate sites",
    "eligible add immediates",
    "eligible subtract immediates",
    "eligible compare immediates",
    "retained immediate nonconstants",
    "retained immediate types",
    "retained immediate cross-block",
    "retained immediate multiple-use",
    "retained immediate unencodable",
)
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

by_callable = defaultdict(dict)
with gzip.open(ROOT / "callable-metrics.tsv.gz", "rt", newline="") as source:
    for row in csv.DictReader(source, delimiter="\t"):
        if row["unit"] != "count":
            continue
        if row["phase"] == "InstructionSelection" and row["metric"] in FIELDS:
            by_callable[row["case"], row["callable"]][row["metric"]] = int(row["value"])
        elif row["phase"] == "PhysicalRealization" and row["metric"] == "instructions":
            by_callable[row["case"], row["callable"]]["physical instructions"] = int(row["value"])

cases = list(dict.fromkeys(case for case, _ in by_callable))
with (ROOT / "summary.tsv").open("w", newline="") as output:
    writer = csv.writer(output, delimiter="\t", lineterminator="\n")
    writer.writerow(["case", "physical_instructions", *FIELDS, "eligible_percent"])
    for case in cases:
        values = [facts for (name, _), facts in by_callable.items() if name == case]
        physical = sum(facts.get("physical instructions", 0) for facts in values)
        counts = [sum(facts.get(field, 0) for facts in values) for field in FIELDS]
        writer.writerow([case, physical, *counts, f"{100 * counts[1] / physical:.2f}"])

with (ROOT / "family.tsv").open("w", newline="") as output:
    writer = csv.writer(output, delimiter="\t", lineterminator="\n")
    writer.writerow(["case", "source_callables", "eligible_sites", "physical_instructions", "eligible_percent"])
    for case, prefix in FAMILIES.items():
        values = [facts for (name, callable_name), facts in by_callable.items()
                  if name == case and callable_name.startswith(prefix)]
        physical = sum(facts.get("physical instructions", 0) for facts in values)
        eligible = sum(facts.get("eligible immediate sites", 0) for facts in values)
        writer.writerow([case, len(values), eligible, physical, f"{100 * eligible / physical:.2f}"])
