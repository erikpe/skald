"""Link the captured assembly and record a small native baseline checkpoint."""
import argparse
import csv
import hashlib
import subprocess
import time
from pathlib import Path

parser = argparse.ArgumentParser()
parser.add_argument("assembly_dir", type=Path)
parser.add_argument("runtime_archive", type=Path)
parser.add_argument("--output", type=Path, default=Path(__file__).with_name("binaries.tsv"))
args = parser.parse_args()

cases = ("u64_while", "u8_range", "scalar_omitted", "scalar_enabled",
         "allocation_pilot", "vec_growth", "primitive_profile", "vm_modules")
with args.output.open("w", newline="") as output:
    writer = csv.writer(output, delimiter="\t", lineterminator="\n")
    writer.writerow(("case", "exit_status", "elf_text_bytes", "binary_sha256",
                     "elapsed_ms_3_runs", "link_error"))
    for case in cases:
        executable = args.assembly_dir / case
        linked = subprocess.run(
            ["cc", str(args.assembly_dir / f"{case}.s"), str(args.runtime_archive),
             "-o", str(executable)], capture_output=True, text=True, check=False
        )
        if linked.returncode:
            writer.writerow((case, "link-error", "", "", "", linked.stderr.strip().replace("\n", " ")))
            continue
        sections = subprocess.check_output(["size", "-A", str(executable)], text=True)
        text_bytes = next(int(line.split()[1]) for line in sections.splitlines()
                          if line.startswith(".text "))
        elapsed = []
        status = ""
        for _ in range(3):
            start = time.monotonic()
            try:
                run = subprocess.run([str(executable)], stdout=subprocess.DEVNULL,
                                     stderr=subprocess.DEVNULL, timeout=15, check=False)
                status = str(run.returncode)
                elapsed.append(round((time.monotonic() - start) * 1000, 3))
            except subprocess.TimeoutExpired:
                status = "timeout"
                elapsed.append(">15000")
                break
        writer.writerow((case, status, text_bytes,
                         hashlib.sha256(executable.read_bytes()).hexdigest(),
                         ",".join(map(str, elapsed)), ""))
