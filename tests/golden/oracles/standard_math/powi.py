"""Specified integer-power sequence using exact rational binary64 primitives.

Neither Python floating arithmetic nor native pow supplies a sequence result.
Bit-position scheduling differs from the library's mutable low-bit loop.
"""
from fractions import Fraction
from exact_binary64 import SIGN, FRACTION, decode, encode_exact, round_nearest
from reference import ROOT

ONE, INFINITY = 0x3ff0000000000000, 0x7ff0000000000000
MIN_I64, MAX_I64 = -(1 << 63), (1 << 63) - 1


def multiply(x, y):
    if x is None or y is None:
        return None
    a, b = x & (SIGN - 1), y & (SIGN - 1)
    sign = (x ^ y) & SIGN
    if a > INFINITY or b > INFINITY:
        return None
    if a == INFINITY or b == INFINITY:
        return None if a == 0 or b == 0 else sign | INFINITY
    return round_nearest(decode(x) * decode(y), negative_zero=bool(sign))


def reciprocal(bits):
    magnitude, sign = bits & (SIGN - 1), bits & SIGN
    if magnitude > INFINITY:
        return None
    if magnitude == 0:
        return sign | INFINITY
    if magnitude == INFINITY:
        return sign
    return round_nearest(1 / decode(bits))


def sequence(base, exponent):
    if type(exponent) is not int or not MIN_I64 <= exponent <= MAX_I64:
        raise ValueError('integer-power exponent is outside i64')
    magnitude = abs(exponent)
    factor = reciprocal(base) if exponent < 0 else base
    result = ONE
    for position in range(magnitude.bit_length()):
        if magnitude & (1 << position):
            result = multiply(result, factor)
        if position + 1 < magnitude.bit_length():
            factor = multiply(factor, factor)
    return result


def inputs():
    values = {0, 1, 2, FRACTION, 0x0010000000000000, 0x0010000000000001,
              ONE - 2, ONE - 1, ONE, ONE + 1, ONE + 2, 0x3fe0000000000000,
              0x4000000000000000, 0x4008000000000000, 0x7fefffffffffffff,
              0x5ff0000000000000, 0x3ff199999999999a,
              INFINITY, INFINITY | 1, 0x7ff8000000000042}
    exponents = {MIN_I64, MIN_I64 + 1, MAX_I64 - 1, MAX_I64, 0, 1, -1,
                 2, -2, 3, -3, 5, -5, 6, -6, 7, -7, 10, -10, 31, -31,
                 64, -64, 1023, 1024, 1074, 1075, -1023, -1024, -1074, -1075}
    for power in (31, 32, 52, 53, 54, 62):
        for offset in (-1, 0, 1):
            exponent = (1 << power) + offset
            exponents.update((exponent, -exponent))
    cases = {(v | s, e) for v in values for s in (0, SIGN) for e in exponents}
    # Broad base magnitudes and each exponent bit, without losing integer bits.
    for exponent in range(1, 2047, 128):
        for fraction in (0, 1, FRACTION):
            for sign in (0, SIGN):
                bits = (exponent << 52) | fraction | sign
                for e in (-3, -2, -1, 1, 2, 3):
                    cases.add((bits, e))
    for bit in range(63):
        for e in (1 << bit, -(1 << bit)):
            cases.add((ONE + 1, e))
            cases.add((SIGN | ONE, e))
    state = 1717
    for _ in range(96):
        state = (state * 6364136223846793005 + 1442695040888963407) & ((1 << 64) - 1)
        bits = encode_exact(Fraction((state % 8191) + 1, 4096)) | (state & SIGN)
        state = (state * 6364136223846793005 + 1442695040888963407) & ((1 << 64) - 1)
        cases.add((bits, int(state % 2049) - 1024))
    return sorted(cases)


def recipes():
    result = []
    for index, (base, exponent) in enumerate(inputs()):
        output = sequence(base, exponent)
        result.append(dict(id=f'powi_{index:04d}', identity='std::math::powi',
            inputs=[f'{base:016x}', exponent],
            expected='7ff8000000000000' if output is None else f'{output:016x}',
            policy='nan' if output is None else 'bits', budget=0, provenance='binary64-definition'))
    return result


def records(corpus):
    return [r for r in corpus['records'] if r['identity'] == 'std::math::powi']


def consumer_text(corpus):
    cases = records(corpus)
    lines = [f'powi-reference-v1|{len(cases)}']
    for case in cases:
        expected = 'nan' if case['policy'] == 'nan' else str(int(case['expected'], 16))
        lines.append(f'{int(case["inputs"][0], 16)}|{case["inputs"][1]}|{expected}')
    return '\n'.join(lines) + '\n'


def write_consumers(corpus):
    (ROOT.parents[1] / 'standard_math/powi_input.txt').write_text(consumer_text(corpus))


def real_error_cases(corpus):
    bases = {1, 0x0010000000000000, ONE - 1, ONE, ONE + 1, ONE + 2,
             0x3fe0000000000000, 0x4000000000000000, 0x4008000000000000,
             0x7fefffffffffffff}
    exponents = {MIN_I64, MAX_I64, -(1 << 62), 1 << 62, -(1 << 53) - 1, (1 << 53) + 1,
                 -(1 << 52), 1 << 52, -1075, -1074, -1024, -31, -10,
                 -3, -1, 0, 1, 3, 7, 31, 1024, 1074, 1075}
    return [r for r in records(corpus) if int(r['inputs'][0], 16) & (SIGN - 1) in bases
            and r['inputs'][1] in exponents]


def summarize_real_errors(rows):
    from reference import category, ordered
    summary = dict(cases=len(rows), comparable_finite=0, class_or_sign_differences=0,
                   worst_steps=0, worst_case=None)
    for row in rows:
        a, b = int(row['sequence'], 16), int(row['real'], 16)
        if category(a) != category(b) or (a ^ b) & SIGN:
            summary['class_or_sign_differences'] += 1
        elif category(a) == 'finite':
            summary['comparable_finite'] += 1
            steps = abs(ordered(a) - ordered(b))
            if summary['worst_case'] is None or steps > summary['worst_steps']:
                summary['worst_steps'], summary['worst_case'] = steps, row['id']
    return summary


def validate_real_errors(report, corpus):
    from qualification import corpus_digest
    from reference import check_enclosure
    cases = real_error_cases(corpus)
    if (report['schema'] != 1 or report['operation'] != 'mpfr_pow_si'
            or report['oracle'] != corpus['oracle']
            or report['sequence_corpus_sha256'] != corpus_digest(cases)):
        raise ValueError('stale integer-power real-error observations')
    if len(report['observations']) != len(cases):
        raise ValueError('incomplete integer-power real-error observations')
    for row, case in zip(report['observations'], cases):
        if row['id'] != case['id'] or row['inputs'] != case['inputs'] or row['sequence'] != case['expected']:
            raise ValueError('integer-power observation does not match the specified sequence')
        check_enclosure(row['certificate'], row['real'])
    summary = summarize_real_errors(report['observations'])
    if report['summary'] != summary:
        raise ValueError('integer-power real-error summary mismatch')
    return summary  # Deliberately no real-power ULP acceptance threshold.


def write_real_error_observations(oracle, corpus):
    import json
    from qualification import corpus_digest
    cases = real_error_cases(corpus)
    rows = []
    for case in cases:
        certificate = oracle.certify_integer_power(*case['inputs'])
        rows.append(dict(id=case['id'], inputs=case['inputs'], sequence=case['expected'],
                         real=certificate['lower_bits'], certificate=certificate))
    report = dict(schema=1, oracle=corpus['oracle'], operation='mpfr_pow_si',
                  sequence_corpus_sha256=corpus_digest(cases), observations=rows,
                  summary=summarize_real_errors(rows))
    validate_real_errors(report, corpus)
    (ROOT / 'powi_real_error.json').write_text(json.dumps(report, indent=2) + '\n')
