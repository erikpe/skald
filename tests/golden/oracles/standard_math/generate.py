"""Optional MPFR oracle; directed enclosures certify final binary64 rounding.

Only regeneration loads libmpfr. No host transcendental function supplies results.
"""
import ctypes as C
from ctypes.util import find_library
import json
import struct

from reference import ROOT, constant_checks, representation_checks, selection_checks, load, validate


class Number(C.Structure):
    _fields_ = [('precision', C.c_long), ('sign', C.c_int),
                ('exponent', C.c_long), ('limbs', C.POINTER(C.c_ulong))]


def encoding(value):
    return struct.pack('>d', value).hex()


def validate_expression(expression, nested=False):
    if isinstance(expression, str):
        from reference import bits
        value = bits(expression)
        if not 0 < value < 0x7ff0000000000000:
            raise ValueError('expression requires a positive finite input')
        return
    if not isinstance(expression, list) or not expression:
        raise ValueError('invalid MPFR expression')
    operation, *arguments = expression
    if operation == 'pi' and not arguments:
        return
    unary = {'exp', 'log', 'log2', 'log10', 'sqrt'}
    literal_only = {'sin', 'cos', 'tan', 'cbrt', 'erf', 'erfc'}
    if nested and operation in literal_only:
        raise ValueError('literal-only functions cannot supply positive expression bounds')
    if operation in unary | literal_only and len(arguments) == 1:
        if operation in literal_only and not isinstance(arguments[0], str):
            raise ValueError('non-monotone expression requires exact literal input')
    elif operation in {'div', 'mul'} and len(arguments) == 2:
        pass
    else:
        raise ValueError('unsupported MPFR expression operation/arity')
    for argument in arguments:
        validate_expression(argument, nested=True)
    # The current constants use logs only on exact inputs greater than one or
    # exp(1). Restrict nested logs so positive interval arithmetic stays sound.
    if operation in {'log', 'log2', 'log10'}:
        arg = arguments[0]
        if isinstance(arg, str):
            if int(arg, 16) <= 0x3ff0000000000000:
                raise ValueError('positive expression log requires input > 1')
        elif arg != ['exp', '3ff0000000000000']:
            raise ValueError('unsupported positive logarithm enclosure')


class Oracle:
    def __init__(self):
        library = find_library('mpfr')
        if not library:
            raise RuntimeError('regeneration requires MPFR; ordinary checks do not')
        self.lib = C.CDLL(library)
        ptr = C.POINTER(Number)
        self.lib.mpfr_init2.argtypes = [ptr, C.c_long]
        self.lib.mpfr_init2.restype = None
        self.lib.mpfr_clear.argtypes = [ptr]
        self.lib.mpfr_clear.restype = None
        self.lib.mpfr_set_d.argtypes = [ptr, C.c_double, C.c_int]
        self.lib.mpfr_get_d.argtypes = [ptr, C.c_int]
        self.lib.mpfr_get_d.restype = C.c_double
        self.lib.mpfr_get_version.argtypes = []
        self.lib.mpfr_get_version.restype = C.c_char_p
        self.version = self.lib.mpfr_get_version().decode()
        for name in ('const_pi', 'exp', 'exp2', 'expm1', 'log', 'log2', 'log10', 'log1p', 'sqrt', 'sin', 'cos', 'tan', 'asin', 'acos', 'atan', 'sinh', 'cosh', 'tanh', 'asinh', 'acosh', 'atanh', 'cbrt', 'erf', 'erfc'):
            fn = getattr(self.lib, 'mpfr_' + name)
            fn.argtypes = [ptr, C.c_int] if name == 'const_pi' else [ptr, ptr, C.c_int]
        self.lib.mpfr_pow_si.argtypes = [ptr, ptr, C.c_long, C.c_int]
        for name in ('div', 'mul', 'hypot', 'pow', 'atan2'):
            getattr(self.lib, 'mpfr_' + name).argtypes = [ptr, ptr, ptr, C.c_int]

    def evaluate(self, expression, precision, rounding):
        number = Number()
        self.lib.mpfr_init2(C.byref(number), precision)
        children = []
        try:
            if isinstance(expression, str):
                self.lib.mpfr_set_d(C.byref(number), struct.unpack('>d', bytes.fromhex(expression))[0], rounding)
            elif expression[0] == 'pi':
                self.lib.mpfr_const_pi(C.byref(number), rounding)
            else:
                operation, *arguments = expression
                # Positive monotone expressions only. Division reverses the
                # denominator's enclosure direction, including nested roots.
                for i, arg in enumerate(arguments):
                    direction = (3 if rounding == 2 else 2) if operation == 'div' and i == 1 else rounding
                    children.append(self.evaluate(arg, precision, direction))
                getattr(self.lib, 'mpfr_' + operation)(C.byref(number), *[C.byref(x) for x in children], rounding)
            return number
        except BaseException:
            self.lib.mpfr_clear(C.byref(number))
            raise
        finally:
            for child in children:
                self.lib.mpfr_clear(C.byref(child))

    def evaluate_unary(self, operation, input_bits, precision, rounding):
        if operation not in {'exp', 'exp2', 'expm1', 'log', 'log2', 'log10', 'log1p', 'cbrt', 'sin', 'cos', 'tan', 'asin', 'acos', 'atan', 'sinh', 'cosh', 'tanh', 'asinh', 'acosh', 'atanh', 'erf', 'erfc'}:
            raise ValueError('unsupported unary MPFR operation')
        return self._evaluate_flat(operation, [input_bits], precision, rounding)

    def evaluate_binary(self, operation, input_bits, precision, rounding):
        if operation not in {'hypot', 'pow', 'atan2'} or len(input_bits) != 2:
            raise ValueError('unsupported binary MPFR operation/arity')
        return self._evaluate_flat(operation, input_bits, precision, rounding)

    def _evaluate_flat(self, operation, input_bits, precision, rounding, integer_exponent=None):
        # Flat primitives receive exact finite operands; signed results need
        # no nested-expression monotonicity assumptions or rounded children.
        from reference import bits
        for value in input_bits:
            if (bits(value) & 0x7fffffffffffffff) >= 0x7ff0000000000000:
                raise ValueError('flat MPFR inputs must be finite')
        result = Number()
        self.lib.mpfr_init2(C.byref(result), precision)
        operands = []
        try:
            for value in input_bits:
                operand = Number()
                self.lib.mpfr_init2(C.byref(operand), precision)
                operands.append(operand)
                self.lib.mpfr_set_d(C.byref(operand), struct.unpack('>d', bytes.fromhex(value))[0], 0)
            arguments = [C.byref(x) for x in operands]
            if integer_exponent is not None:
                arguments.append(C.c_long(integer_exponent))
            getattr(self.lib, 'mpfr_' + operation)(C.byref(result), *arguments, rounding)
            return result
        except BaseException:
            self.lib.mpfr_clear(C.byref(result))
            raise
        finally:
            for operand in operands:
                self.lib.mpfr_clear(C.byref(operand))

    def certify_unary(self, operation, input_bits):
        return self._certify(lambda precision, rounding:
                             self.evaluate_unary(operation, input_bits, precision, rounding))

    def certify_binary(self, operation, input_bits):
        return self._certify(lambda precision, rounding:
                             self.evaluate_binary(operation, input_bits, precision, rounding))

    def certify_integer_power(self, input_bits, exponent):
        # MPFR receives the integer exactly, including values beyond 2^53.
        if C.sizeof(C.c_long) != 8 or type(exponent) is not int or not -(1 << 63) <= exponent < (1 << 63):
            raise ValueError('integer-power regeneration requires an exact signed 64-bit long')
        return self._certify(lambda precision, rounding:
                             self._evaluate_flat('pow_si', [input_bits], precision, rounding, exponent))

    def certify(self, expression):
        return self._certify(lambda precision, rounding:
                             self.evaluate(expression, precision, rounding))

    def _certify(self, evaluate):
        # MPFR_RNDU=2, MPFR_RNDD=3. Conversion with MPFR_RNDN=0
        # rounds each endpoint directly to binary64, including subnormals.
        for precision in (128, 256, 512, 1024, 2048, 4096):
            endpoints = []
            try:
                for rounding in (3, 2):
                    endpoints.append(evaluate(precision, rounding))
                lower, upper = [encoding(self.lib.mpfr_get_d(C.byref(x), 0)) for x in endpoints]
            finally:
                for endpoint in endpoints:
                    self.lib.mpfr_clear(C.byref(endpoint))
            if lower == upper:
                return {'precision': precision, 'lower_bits': lower, 'upper_bits': upper}
        raise ValueError('unresolved reference enclosure')


def generate():
    from remainders import write_consumers as write_remainder_consumers
    from exponents import write_consumers as write_exponent_consumers
    from fma import write_consumers as write_fma_consumers
    from rounding import write_sweep
    from square_root import write_sweep as write_square_root_sweep
    oracle = Oracle()
    recipe = load('recipes.json')
    records = list(recipe['exact'])
    for case in recipe['mpfr']:
        validate_expression(case['expression'])
        certificate = oracle.certify(case['expression'])
        records.append({**{k: v for k, v in case.items() if k != 'expression'},
                        'expected': certificate['lower_bits'], 'certificate': certificate,
                        'provenance': 'mpfr-directed-enclosure'})
    for case in recipe.get('unary', []):
        operation = case['operation']
        certificate = oracle.certify_unary(operation, case['inputs'][0])
        records.append({**{k: v for k, v in case.items() if k != 'operation'},
                        'expected': certificate['lower_bits'], 'certificate': certificate,
                        'provenance': 'mpfr-directed-enclosure'})
    for case in recipe.get('binary', []):
        certificate = oracle.certify_binary(case['operation'], case['inputs'])
        records.append({**{k: v for k, v in case.items() if k != 'operation'},
                        'expected': certificate['lower_bits'], 'certificate': certificate,
                        'provenance': 'mpfr-directed-enclosure'})
    by_id = {record['id']: record for record in records}
    for case in recipe.get('paired', []):
        components = {field: by_id[identifier] for field, identifier in case['components'].items()}
        records.append({**case, 'expected': {field: source['expected'] for field, source in components.items()},
                        'certificate': {field: source['certificate'] for field, source in components.items()},
                        'provenance': 'mpfr-component-enclosures'})
    corpus = {'schema': 1, 'oracle': {'library': 'MPFR', 'version': oracle.version,
              'rounding': 'nearest-ties-even binary64 conversion of directed endpoints'}, 'records': records}
    validate(load('manifest.json'), corpus)
    (ROOT / 'corpus.json').write_text(json.dumps(corpus, indent=2) + '\n')
    consumer = ROOT.parents[1] / 'standard_math/cases/constant_checks.ska'
    consumer.write_text(constant_checks(load('manifest.json'), corpus))
    representation = ROOT.parents[1] / 'standard_math/cases/representation_checks.ska'
    representation.write_text(representation_checks(load('manifest.json'), corpus))
    selection = ROOT.parents[1] / 'standard_math/cases/selection_checks.ska'
    selection.write_text(selection_checks(load('manifest.json'), corpus))
    write_sweep()
    write_square_root_sweep()
    write_fma_consumers()
    write_exponent_consumers()
    from exp_log import write_consumers as write_exp_log_consumers
    write_exp_log_consumers(corpus)
    from roots_power import write_consumers as write_roots_power_consumers
    write_roots_power_consumers(corpus)
    from trigonometry import FACTORS, write_consumers as write_trigonometry_consumers
    factors = {}
    for name, factor in FACTORS.items():
        validate_expression(factor['expression'])
        certificate = oracle.certify(factor['expression'])
        if certificate['lower_bits'] != f'{factor["bits"]:016x}':
            raise ValueError('angle factor requires source/design review')
        factors[name] = dict(expression=factor['expression'], expected=certificate['lower_bits'], certificate=certificate)
    (ROOT / 'angle_factors.json').write_text(json.dumps(dict(schema=1, oracle=corpus['oracle'], factors=factors), indent=2) + '\n')
    write_trigonometry_consumers(corpus)
    from inverse_angles import ANGLES, write_consumers as write_inverse_angle_consumers
    angles = {}
    for name, angle in ANGLES.items():
        certificate = oracle.certify(angle['expression'])
        if certificate['lower_bits'] != f'{angle["bits"]:016x}':
            raise ValueError('angular constant requires source/design review')
        angles[name] = dict(expression=angle['expression'], expected=certificate['lower_bits'], certificate=certificate)
    (ROOT / 'inverse_angle_constants.json').write_text(json.dumps(dict(schema=1, oracle=corpus['oracle'], angles=angles), indent=2) + '\n')
    write_inverse_angle_consumers(corpus)
    from hyperbolic import write_consumers as write_hyperbolic_consumers
    write_hyperbolic_consumers(corpus)
    from error_functions import write_consumers as write_error_function_consumers
    write_error_function_consumers(corpus)
    from powi import write_consumers as write_powi_consumers, write_real_error_observations
    write_powi_consumers(corpus)
    write_real_error_observations(oracle, corpus)
    from audit_inventory import write_consumers as write_audit_consumers
    write_audit_consumers(load("manifest.json"), corpus)
    write_remainder_consumers()


if __name__ == '__main__':
    generate()
