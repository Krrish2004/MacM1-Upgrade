#include "power_policy.h"
#include "PowerPolicy.hpp"

using namespace m1power;
static_assert(static_cast<uint32_t>(State::on) == M1_ON);
static_assert(static_cast<uint32_t>(Control::device_low) == M1_DEVICE_LOW);
static_assert(static_cast<uint32_t>(Result::ready) == M1_READY);

extern "C" uint32_t m1power_evaluate(uint32_t state, uint32_t control, uint64_t value) {
    return static_cast<uint32_t>(evaluate(static_cast<State>(state),
                                          static_cast<Control>(control), value));
}
