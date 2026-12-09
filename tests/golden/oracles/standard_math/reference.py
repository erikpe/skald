"""Dependency-free validation of retained standard-math reference records."""
import json
import re
from pathlib import Path

ROOT = Path(__file__).parent
SIGN = 1 << 63
MASK = (1 << 64) - 1


def bits(text):
    if not isinstance(text, str) or len(text) != 16 or any(c not in '0123456789abcdef' for c in text):
        raise ValueError(f'invalid binary64 bits: {text!r}')
    return int(text, 16)


def category(value):
    magnitude = value & (SIGN - 1)
    if magnitude > 0x7ff0000000000000:
        return 'nan'
    if magnitude == 0x7ff0000000000000:
        return 'infinite'
    if magnitude == 0:
        return 'zero'
    return 'finite'


def ordered(value):
    return (~value & MASK) if value & SIGN else value ^ SIGN


def matches(actual, expected, policy, budget=0):
    """Compare representations before distance; never let unordered NaNs pass."""
    a, e = bits(actual), bits(expected)
    if policy == 'bits':
        return a == e
    if policy == 'nan':
        return category(e) == category(a) == 'nan'
    if policy not in ('exact', 'qualified'):
        raise ValueError(f'unknown comparison policy: {policy}')
    if category(a) != category(e):
        return False
    if category(e) == 'nan':
        return True
    if category(e) in ('infinite', 'zero'):
        return a == e
    if (a ^ e) & SIGN:
        return False
    return abs(ordered(a) - ordered(e)) <= (budget if policy == 'qualified' else 0)


def load(name):
    return json.loads((ROOT / name).read_text())


def value_type(signature):
    return signature.split(' -> ')[-1]


def check_value(value, typ):
    if typ == 'f64':
        bits(value)
    elif typ == 'bool':
        if type(value) is not bool:
            raise ValueError('invalid boolean datum')
    elif typ in ('i64', 'u64'):
        lower, upper = (-(1 << 63), (1 << 63) - 1) if typ == 'i64' else (0, MASK)
        if type(value) is not int or not lower <= value <= upper:
            raise ValueError('invalid integer datum')
    else:
        fields = {'SinCos': {'sine': 'f64', 'cosine': 'f64'},
                  'ExponentParts': {'significand': 'f64', 'exponent': 'i64'}}
        if typ not in fields or not isinstance(value, dict) or set(value) != set(fields[typ]):
            raise ValueError('invalid result layout')
        for name, field_type in fields[typ].items():
            check_value(value[name], field_type)


def compare_value(actual, expected, typ, policy, budget=0):
    """Apply a record policy to scalar or inline result data."""
    try:
        check_value(actual, typ)
        check_value(expected, typ)
    except ValueError:
        return False
    if typ == 'f64':
        return matches(actual, expected, policy, budget)
    if typ in ('bool', 'i64', 'u64'):
        return actual == expected
    field_types = {'SinCos': {'sine': 'f64', 'cosine': 'f64'},
                   'ExponentParts': {'significand': 'f64', 'exponent': 'i64'}}
    return all(compare_value(actual[name], expected[name], field_type, policy, budget)
               for name, field_type in field_types[typ].items())


def constant_checks(manifest, corpus):
    """Render the spec-owned source consumer of independently retained constants."""
    expected = {r['identity']: r['expected'] for r in corpus['records']}
    lines = ['// Generated from retained standard-math reference data; see the oracle README.',
             'import std::math as math;', 'import std::f64 as floating;',
             'from std::test import assert_eq_u64, assert_eq_i64;', '',
             'public fn check_constants() -> unit {']
    for entry in manifest['entries']:
        if entry['category'] != 'constant':
            continue
        identity = entry['identity']
        expression = identity.replace('std::math::', 'math::').replace('std::f64::', 'floating::')
        if entry['signature'] == 'f64':
            lines.append(f"    assert_eq_u64(floating::to_bits({expression}), 0x{expected[identity]}u);")
        else:
            kind = entry['signature']
            suffix = 'u' if kind == 'u64' else ''
            lines.append(f"    assert_eq_{kind}({expression}, {entry['value']}{suffix});")
    return '\n'.join(lines + ['}', ''])


def representation_checks(manifest, corpus):
    return function_checks(manifest, corpus, 'representation')


def selection_checks(manifest, corpus):
    return function_checks(manifest, corpus, 'selection')


def function_checks(manifest, corpus, family):
    """Render exact scalar fixtures without computing expected floating results."""
    types = {e['identity']: value_type(e['signature']) for e in manifest['entries']}
    lines = ['// Generated from retained standard-math reference data; see the oracle README.',
             'import std::f64 as f;']
    if family == 'selection':
        lines.append('import std::math as math;')
    lines += ['from std::test import assert_eq_u64, assert_eq_i64, assert_true, assert_false;',
              '', f'public fn check_{family}() -> unit {{']
    for record in corpus['records']:
        if not record['id'].startswith(family + '_'):
            continue
        name = record['identity'].replace('std::f64::', 'f::').replace('std::math::', 'math::')
        arguments = ', '.join(f'f::from_bits(0x{value}u)' for value in record['inputs'])
        call = f'{name}({arguments})'
        expected = record['expected']
        typ = types[record['identity']]
        if record['policy'] == 'nan':
            lines.append(f'    assert_true(f::is_nan({call}));')
        elif typ == 'f64':
            lines.append(f'    assert_eq_u64(f::to_bits({call}), 0x{expected}u);')
        elif typ == 'bool':
            lines.append(f'    assert_{str(expected).lower()}({call});')
        else:
            lines.append(f'    assert_eq_i64({call}, {expected});')
    return '\n'.join(lines + ['}', ''])



def check_enclosure(certificate, expected):
    if (certificate['precision'] not in (128, 256, 512, 1024, 2048, 4096)
            or certificate['lower_bits'] != expected or certificate['upper_bits'] != expected):
        raise ValueError('unresolved reference enclosure')
    bits(expected)


def validate(manifest, corpus):
    if manifest['schema'] != 1 or corpus['schema'] != 1:
        raise ValueError('unsupported schema')
    oracle = corpus['oracle']
    if oracle['library'] != 'MPFR' or not re.fullmatch(r'\d+\.\d+\.\d+', oracle['version']):
        raise ValueError('invalid oracle provenance')
    if oracle['rounding'] != 'nearest-ties-even binary64 conversion of directed endpoints':
        raise ValueError('invalid oracle rounding policy')
    entries = manifest['entries']
    identities = [e['identity'] for e in entries]
    if len(set(identities)) != len(identities):
        raise ValueError('duplicate public identity')
    index = {e['identity']: e for e in entries}
    for entry in entries:
        if not entry['signature'] or entry['category'] not in ('exact', 'qualified', 'composition', 'constant', 'layout'):
            raise ValueError('invalid manifest category/signature')
        if entry['task'] not in {f'M{i:02}' for i in range(1, 18)}:
            raise ValueError('invalid owning task')
        if 'value' in entry:
            check_value(entry['value'], entry['signature'])
    by_id = {record['id']: record for record in corpus['records']}
    seen = set()
    for record in corpus['records']:
        if record['id'] in seen:
            raise ValueError('duplicate case')
        seen.add(record['id'])
        entry = index[record['identity']]
        parameters = re.findall(r': (f64|i64|u64|bool)', entry['signature'])
        if len(parameters) != len(record['inputs']):
            raise ValueError('wrong reference arity')
        for value, typ in zip(record['inputs'], parameters):
            check_value(value, typ)
        result_type = value_type(entry['signature'])
        check_value(record['expected'], result_type)
        policy = record['policy']
        if policy not in ('bits', 'exact', 'qualified', 'nan'):
            raise ValueError('invalid comparison policy')
        if policy in ('bits', 'nan') and result_type != 'f64':
            raise ValueError('comparison policy requires scalar binary64')
        if policy == 'nan' and category(bits(record['expected'])) != 'nan':
            raise ValueError('NaN expectation requires a NaN')
        if policy == 'qualified' and entry['category'] != 'qualified':
            raise ValueError('qualification category mismatch')
        budget = record['budget']
        limit = 8 if record['identity'] == 'std::math::pow' else 4
        if type(budget) is not int or budget != (limit if policy == 'qualified' else 0):
            raise ValueError('invalid acceptance budget')
        if record['provenance'] == 'mpfr-directed-enclosure':
            if result_type != 'f64':
                raise ValueError('scalar enclosure requires binary64 result')
            check_enclosure(record['certificate'], record['expected'])
        elif record['provenance'] == 'mpfr-component-enclosures':
            fields = {'sine': 'std::math::sin', 'cosine': 'std::math::cos'}
            if (result_type != 'SinCos' or not isinstance(record['certificate'], dict)
                    or not isinstance(record['components'], dict)
                    or set(record['certificate']) != set(fields) or set(record['components']) != set(fields)):
                raise ValueError('invalid component enclosure shape')
            for field, identity in fields.items():
                source = by_id[record['components'][field]]
                if (source['identity'] != identity or source['inputs'] != record['inputs']
                        or source['expected'] != record['expected'][field]
                        or source['provenance'] != 'mpfr-directed-enclosure'
                        or source['certificate'] != record['certificate'][field]):
                    raise ValueError('component enclosure does not match scalar evidence')
                check_enclosure(record['certificate'][field], record['expected'][field])
        elif record['provenance'] != 'binary64-definition':
            raise ValueError('missing reference provenance')
    return len(entries), len(seen)


if __name__ == '__main__':
    print('Validated math manifest and reference cases:', validate(load('manifest.json'), load('corpus.json')))
