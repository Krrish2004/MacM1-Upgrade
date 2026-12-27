#include "power_policy.h"
#include <assert.h>
int main(void) {
    assert(m1power_evaluate(M1_ON, M1_DEVICE_LOW, 0) == M1_READY);
    assert(m1power_evaluate(M1_LOW, M1_DEVICE_LOW, 0) == M1_ALREADY_LOW);
    assert(m1power_evaluate(M1_OFF, M1_DEVICE_LOW, 0) == M1_UNAVAILABLE);
    assert(m1power_evaluate(M1_UNKNOWN, M1_DEVICE_LOW, 0) == M1_UNAVAILABLE);
    assert(m1power_evaluate(UINT32_MAX, M1_DEVICE_LOW, 0) == M1_INVALID);
    assert(m1power_evaluate(M1_ON, UINT32_MAX, 0) == M1_INVALID);
    assert(m1power_evaluate(M1_ON, M1_DEVICE_LOW, 1) == M1_INVALID);
    for (unsigned op = M1_CPU_HZ; op <= M1_PACKAGE_MW; ++op)
        for (unsigned state = M1_UNKNOWN; state <= M1_ON; ++state)
            assert(m1power_evaluate(state, op, UINT64_MAX) == M1_UNSUPPORTED);
}
