"""Capture/replay complete source-level numerical qualification without a live oracle."""
import argparse
import hashlib
import json
import platform
import shlex
import subprocess
from datetime import date
from pathlib import Path
from audit_inventory import REPO, PROFILES, reconcile
from qualification import corpus_digest
from reference import ROOT, category, check_value, compare_value, load, ordered, value_type, validate as validate_reference

SOURCE_PATHS = ('std/std/math.ska', 'std/std/f64.ska', 'runtime/src/math.c',
                'runtime/include/skald_math.h', 'tests/golden/standard_math/complete_corpus.ska',
                'tests/golden/standard_math/results.ska')


def source_digests():
    return {path: hashlib.sha256((REPO / path).read_bytes()).hexdigest() for path in SOURCE_PATHS}


def decode_observation(text, typ):
    if typ == 'f64':
        value = int(text)
        if not 0 <= value < 1 << 64:
            raise ValueError('invalid native binary64 observation')
        return f'{value:016x}'
    if typ == 'bool':
        if text not in ('true', 'false'):
            raise ValueError('invalid native bool observation')
        return text == 'true'
    if typ in ('i64', 'u64'):
        return int(text)
    a, b = text.split(',')
    if typ == 'SinCos':
        return dict(sine=decode_observation(a, 'f64'), cosine=decode_observation(b, 'f64'))
    return dict(significand=decode_observation(a, 'f64'), exponent=int(b))


def floating_fields(value, typ):
    if typ == 'f64':
        return [value]
    if typ == 'SinCos':
        return [value['sine'], value['cosine']]
    if typ == 'ExponentParts':
        return [value['significand']]
    return []


def summarize(manifest, corpus, observations):
    if len(observations) != len(corpus['records']):
        raise ValueError('incomplete complete-corpus observations')
    entries = {e['identity']: e for e in manifest['entries']}
    summary = {}
    for case, actual in zip(corpus['records'], observations):
        identity = case['identity']
        typ = value_type(entries[identity]['signature'])
        row = summary.setdefault(identity, dict(cases=0, exact_cases=0, floating_components=0,
            worst_steps=0, classification_or_sign_failures=0, accuracy_or_exact_failures=0, range_failures=0))
        row['cases'] += 1
        row['exact_cases'] += int(case['budget'] == 0)
        check_value(actual, typ)
        good = compare_value(actual, case['expected'], typ, case['policy'], case['budget'])
        class_failure = False
        for a, e in zip(floating_fields(actual, typ), floating_fields(case['expected'], typ)):
            a, e = int(a, 16), int(e, 16)
            if category(a) != category(e) or category(e) != 'nan' and (a ^ e) >> 63:
                class_failure = True
            elif category(e) == 'finite':
                row['floating_components'] += 1
                row['worst_steps'] = max(row['worst_steps'], abs(ordered(a) - ordered(e)))
        if not good:
            row['classification_or_sign_failures' if class_failure else 'accuracy_or_exact_failures'] += 1
    # Reuse the established family range policies instead of defining a second
    # set of angular, hyperbolic and error-function endpoint rules here.
    import inverse_angles
    import hyperbolic
    import error_functions
    for family in (inverse_angles, hyperbolic, error_functions):
        identities = {f'std::math::{n}' for n in family.BUDGETS}
        selected = [(c, a) for c, a in zip(corpus['records'], observations)
                    if c['identity'] in identities]
        failures = family.range_failures([c for c, _ in selected], [a for _, a in selected])
        for name, count in failures.items():
            summary[f'std::math::{name}']['range_failures'] = count
    return summary


def validate_report(report, manifest, corpus):
    validate_reference(manifest, corpus)
    inventory = reconcile(manifest, corpus)
    if (report['schema'] != 1 or report['target'] != 'x86_64-sysv' or report['machine'] != 'x86_64'
            or report['corpus_sha256'] != corpus_digest(corpus['records'])
            or report['source_sha256'] != source_digests() or report['inventory'] != inventory
            or report['oracle'] != corpus['oracle']):
        raise ValueError('stale complete math qualification')
    bindings = {(r['profile'], r['form']) for r in report['runs']}
    if len(report['runs']) != 6 or bindings != {(p, f) for p in PROFILES for f in ('direct', 'indirect')}:
        raise ValueError('incomplete profile/call-form qualification')
    if (len(report['layout_runs']) != 3 or {r['profile'] for r in report['layout_runs']} != set(PROFILES)
            or any(r['exit'] != 0 or r['compiler_args'] != PROFILES[r['profile']] for r in report['layout_runs'])):
        raise ValueError('incomplete typed-layout execution')
    summaries = {}
    for identifier, stream in report['streams'].items():
        if identifier != corpus_digest(stream):
            raise ValueError('corrupt native observation stream')
        summaries[identifier] = summarize(manifest, corpus, stream)
        if any(v['classification_or_sign_failures'] or v['accuracy_or_exact_failures'] or v['range_failures'] for v in summaries[identifier].values()):
            raise ValueError('complete numerical qualification failed')
    for run in report['runs']:
        if run['compiler_args'] != PROFILES[run['profile']] or run['summary'] != summaries[run['stream']]:
            raise ValueError('native qualification summary/arguments mismatch')
    if set(report['streams']) != {r['stream'] for r in report['runs']}:
        raise ValueError('unreferenced qualification stream')
    return inventory


def capture(compiler, directory, captured_on):
    manifest, corpus = load('manifest.json'), load('corpus.json')
    validate_reference(manifest, corpus)
    inventory = reconcile(manifest, corpus)
    directory.mkdir(parents=True, exist_ok=True)
    stdin = (REPO / 'tests/golden/standard_math/complete_corpus_input.txt').read_text()
    stdin = stdin.replace('|check\n', '|observe\n', 1)
    entries = {e['identity']: e for e in manifest['entries']}
    streams, runs, layout_runs = {}, [], []
    for profile, arguments in PROFILES.items():
        executable = directory / profile
        command = [str(compiler.resolve()), 'tests/golden/standard_math/complete_corpus.ska',
                   '--module-root', 'tests/golden/standard_math/cases', *arguments, '-o', str(executable.resolve())]
        subprocess.run(command, cwd=REPO, check=True, capture_output=True, text=True)
        process = subprocess.run([str(executable.resolve())], input=stdin, check=True,
                                 capture_output=True, text=True)
        if process.stderr:
            raise ValueError('unexpected native audit stderr')
        output = process.stdout.splitlines()
        if len(output) != len(corpus['records']):
            raise ValueError('incomplete native audit output')
        forms = [[], []]
        for index, (case, line) in enumerate(zip(corpus['records'], output)):
            position, *values = line.split('|')
            if int(position) != index or len(values) != 2:
                raise ValueError('invalid native audit output')
            typ = value_type(entries[case['identity']]['signature'])
            for i, value in enumerate(values):
                forms[i].append(decode_observation(value, typ))
        layout = directory / (profile + '-layouts')
        subprocess.run([str(compiler.resolve()), 'tests/golden/standard_math/results.ska', *arguments,
                        '-o', str(layout.resolve())], cwd=REPO, check=True, capture_output=True, text=True)
        process = subprocess.run([str(layout.resolve())], check=True, capture_output=True, text=True)
        if process.stdout or process.stderr:
            raise ValueError('unexpected typed-layout output')
        layout_runs.append(dict(profile=profile, compiler_args=arguments, exit=0))
        for form, values in zip(('direct', 'indirect'), forms):
            identifier = corpus_digest(values)
            streams[identifier] = values
            runs.append(dict(profile=profile, form=form, compiler_args=arguments, stream=identifier,
                             summary=summarize(manifest, corpus, values)))
    config = dict(line.split('=', 1) for line in (REPO / 'build/runtime/build-config.txt').read_text().splitlines())
    cc = subprocess.run(shlex.split(config['cc']) + ['--version'], check=True, capture_output=True, text=True).stdout.splitlines()[0]
    revision = subprocess.run(['git', 'rev-parse', 'HEAD'], cwd=REPO, check=True, capture_output=True, text=True).stdout.strip()
    report = dict(schema=1, captured_on=captured_on, target='x86_64-sysv', host=platform.platform(), machine=platform.machine(),
                  libc=list(platform.libc_ver()), c_compiler=cc, runtime_build=config,
                  skald_compiler=str(compiler.resolve().relative_to(REPO)) if compiler.resolve().is_relative_to(REPO) else str(compiler.resolve()), implementation_baseline=revision,
                  oracle=corpus['oracle'], inventory=inventory, source_sha256=source_digests(),
                  corpus_sha256=corpus_digest(corpus['records']), streams=streams, runs=runs, layout_runs=layout_runs)
    validate_report(report, manifest, corpus)
    return report


def markdown(report, manifest):
    lines = ['# Complete standard math numerical audit', '',
             'Captured on ' + report['captured_on'] + '; implementation baseline `' + report['implementation_baseline'][:8] + '`.',
             'The [observation record](complete_qualification.json) retains exact host, libc,',
             'compiler, runtime flags, source/corpus digests and deduplicated native streams.',
             'Source digests identify the captured library and consumers, including uncommitted changes.',
             'All entries below use that provenance. This is sampled qualification, without',
             'a universal correct-rounding or cross-libc last-bit promise.', '',
             f'Target: `{report["target"]}`; libc: {" ".join(report["libc"])}; C compiler: {report["c_compiler"]}.',
             'All three profiles (default, optimization-none, reachability-disabled) execute',
             'all functions through direct/function-value calls; constants are read in each run.',
             'No acceptance limit was changed. MPFR is a regeneration-only dependency.', '',
             '| Entry | Class | Cases per run | Exact cases | Worst finite steps | Class/sign failures | Accuracy/exact failures | Range failures |',
             '| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |']
    for entry in manifest['entries']:
        identity = entry['identity']
        if entry['category'] == 'layout':
            lines.append(f'| `{identity}` | typed layout | results golden | typed fields/copies | n/a | n/a | 0 | n/a |')
            continue
        rows = [r['summary'][identity] for r in report['runs']]
        values = [max(row[k] for row in rows) for k in ('cases', 'exact_cases', 'worst_steps', 'classification_or_sign_failures', 'accuracy_or_exact_failures', 'range_failures')]
        lines.append(f'| `{identity}` | {entry["category"]} | ' + ' | '.join(str(v) for v in values) + ' |')
    lines += ['', '## Scope and reproducibility', '',
              'The frozen inventory reconciles 60 functions, 24 constants, two result layouts',
              'and four fields with source signatures, private leaves, C declarations/definitions',
              'and exact runtime exports. Existing f64 to_bits/from_bits and BoxF64 precede',
              'the frozen additions and remain outside this inventory.', '',
              'Exact cases compare specified bits/values (numerical NaN encodings remain free',
              'where the policy permits). Finite qualified scalar/component results retain',
              'their frozen four-step limit, or eight for real pow. Composition rows compare',
              'the specified binary64 sequence/factors exactly, not mathematical real power.',
              'See [powi evidence](POWI_COMPOSITION_EVIDENCE.md) for separate real-power error,',
              'and [error-function evidence](ERROR_FUNCTIONS_QUALIFICATION.md) for the certified',
              'erfc zero correction. Range-specific family replays remain enforced separately.', '',
              'Layout/field execution is captured from the results program in all three profiles,',
              'including signaling-NaN bits, constructor/copy/assignment, transport and statics.',
              'Complete-corpus aggregate calls additionally observe every returned field.',
              'Earlier broad sweeps and owner-local malformed-product tests remain required;',
              'this table reports the common retained corpus, not an exhaustive input space.', '',
              'Capture after `make runtime-test golden-tools`:', '', '```sh',
              'python3 tests/golden/oracles/standard_math/audit_qualification.py',
              'make math-reference-test', "make golden-filter GOLDEN_FILTER='standard_math/**'", '```', '',
              'Ordinary checks replay observations without executing a compiler or MPFR.',
              'Source goldens execute current code against the same independent expectations.',
              'Full source/compiler-owner verification and composition audit findings are',
              'recorded in the completed math roadmap. The separately retained efficiency',
              'evidence owns timings and allocation counts; this audit establishes numerical behavior.', '']
    lines += [
        '## Compiler and integration owner audit', '',
        '| Boundary | Reviewed owner and evidence |',
        '| --- | --- |',
        '| Canonical declarations | [Closed registry](../../../../crates/skald-compiler/src/resolve/resolver/program/intrinsic_registry.rs) and [scalar signatures](../../../../crates/skald-compiler/src/resolve/resolver/program/intrinsic_registry/scalar_family.rs); family malformed/private/spoof tests retain exact module, modes, arity and types. |',
        '| Typed publication and ordinary bodies | [Call lowering](../../../../crates/skald-compiler/src/typeck/expression/call.rs) and [forwarder certification](../../../../crates/skald-compiler/src/typeck/expression/intrinsic_forwarder.rs); unchanged original bindings are required, changed provider bodies/effects and source compositions remain ordinary. |',
        '| Independent MIR verification | [Rvalue verification](../../../../crates/skald-compiler/src/mir/verify/instructions.rs) checks unary/binary operand/result types, all FMA operands and mixed f64/i64 scaling. Family corruption tests reject malformed products. |',
        '| Evaluation and identity traversal | [Control-effect discovery](../../../../crates/skald-compiler/src/mir/lower/control_effect.rs) and [shared identity mapping](../../../../crates/skald-compiler/src/mir/rewrite/map/instruction/operation.rs) visit unary, binary, FMA and scaling operands; snapshots/optional arguments and managed cleanup are exercised by context and composition goldens. |',
        '| Retention and static activation | [Reachability extraction](../../../../crates/skald-compiler/src/passes/reachability/extract.rs) and ordinary source/aggregate paths retain static and callable dependencies; all-profile static, inline and function-value consumers execute them together. |',
        '| Dumps | [HIR expressions](../../../../crates/skald-compiler/src/hir/dump/expression.rs) and [MIR values](../../../../crates/skald-compiler/src/mir/dump/value.rs) cover the complete typed math vocabulary through exhaustive matches, including FMA and scaling. Existing deterministic phase-product tests remain required. |',
        '| Effects and optimization | [Runtime effects](../../../../crates/skald-compiler/src/backend/plan/services.rs) give math services only Call; [primitive evaluation](../../../../crates/skald-compiler/src/passes/pipeline/optimizations/primitive_evaluation.rs) and [floating CSE exclusions](../../../../crates/skald-compiler/src/passes/redundancy/local_cse.rs) retain qualified operations and specified order. Numeric domains add no language panic. |',
        '| Checked native ABI | [Shared call tests](../../../../crates/skald-compiler/src/backend/lir/tests/calls.rs) and [selected math tests](../../../../crates/skald-compiler/src/backend/x86_64_sysv/native/selected/tests/math.rs) cover all 29 runtime signatures, pure effects, ABI locations and full caller clobbers, with corrupt-call rejection. |',
        '| Runtime and observable integration | Strict C/build/export tests, complete native source observations, typed layout execution, changed providers, detailed trace goldens and the new cross-family cast/panic compositions retain the frozen behavior. No compiler verifier or numerical threshold was relaxed. |', '',
    ]
    return '\n'.join(lines)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--compiler', type=Path, default=REPO / 'target/golden/skac')
    parser.add_argument('--build-dir', type=Path, default=REPO / 'build/standard_math_audit')
    parser.add_argument('--captured-on', type=date.fromisoformat, default=date.today())
    args = parser.parse_args()
    report = capture(args.compiler, args.build_dir, args.captured_on.isoformat())
    (ROOT / 'complete_qualification.json').write_text(json.dumps(report, indent=2) + '\n')
    (ROOT / 'COMPLETE_NUMERICAL_AUDIT.md').write_text(markdown(report, load('manifest.json')))
    print('Qualified', report['inventory'], 'across', len(report['runs']), 'profile/call-form runs.')
