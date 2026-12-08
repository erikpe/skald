#include "skald_math.h"
#include <math.h>

double ska_rt_math_fma(double x, double y, double z) {
    return fma(x, y, z);
}

double ska_rt_math_rem_trunc(double x, double y) {
    return fmod(x, y);
}

double ska_rt_math_remainder_nearest(double x, double y) {
    return remainder(x, y);
}
