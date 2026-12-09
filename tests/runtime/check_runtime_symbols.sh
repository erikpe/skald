set -eu

nm_command=$1
archive=$2

actual=$(
    "$nm_command" -g --defined-only "$archive" |
        awk 'NF >= 3 { print $NF }' |
        LC_ALL=C sort
)
expected='ska_rt_abi_v9
ska_rt_abi_version
ska_rt_alloc
ska_rt_free
ska_rt_io_close
ska_rt_io_open
ska_rt_io_read
ska_rt_io_standard_handle
ska_rt_io_write
ska_rt_math_acos
ska_rt_math_acosh
ska_rt_math_asin
ska_rt_math_asinh
ska_rt_math_atan
ska_rt_math_atan2
ska_rt_math_atanh
ska_rt_math_cbrt
ska_rt_math_cos
ska_rt_math_cosh
ska_rt_math_erf
ska_rt_math_erfc
ska_rt_math_exp
ska_rt_math_exp2
ska_rt_math_exp_m1
ska_rt_math_fma
ska_rt_math_hypot
ska_rt_math_ln
ska_rt_math_ln_1p
ska_rt_math_log10
ska_rt_math_log2
ska_rt_math_pow
ska_rt_math_rem_trunc
ska_rt_math_remainder_nearest
ska_rt_math_scale_pow2
ska_rt_math_sin
ska_rt_math_sinh
ska_rt_math_tan
ska_rt_math_tanh
ska_rt_panic
ska_rt_trace_top'

if [ "$actual" != "$expected" ]; then
    printf '%s\n' 'runtime archive exports do not match the version-9 ABI' >&2
    printf '%s\n' 'expected:' "$expected" 'actual:' "$actual" >&2
    exit 1
fi
