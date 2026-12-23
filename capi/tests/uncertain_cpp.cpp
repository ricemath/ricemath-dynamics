// C++ check: the uncertain header and a second header with the same guarded types.
#include "ricemath_dynamics_uncertain.h"
#include "second_measured.h"
#include <cstdio>

int main(int, char **)
{
    rm_measured_out out = {0, 0, 0};
    rm_dynamics_error_detail detail;
    const int32_t status = rm_dynamics_rayleigh_ratio_u(rm_measured{0.5, 0.01}, rm_measured{0.002, 0},
                                                       rm_measured{10, 0}, &out, &detail);
    const second_pair pair = {out.value, out.std_dev};
    if (status != 0 || out.note != 0 || pair.value != out.value) {
        std::printf("uncertain_cpp: FAILED\n");
        return 1;
    }
    std::printf("uncertain_cpp: ok\n");
    return 0;
}
