#ifndef M1POWER_POWER_POLICY_HPP
#define M1POWER_POWER_POLICY_HPP

#include <stdint.h>

namespace m1power {

enum class State : uint32_t { unknown, off, low, on };
enum class Control : uint32_t { device_low, cpu_hz, voltage_uv, package_mw };
enum class Result : uint32_t { ready, already_low, unavailable, unsupported, invalid };

constexpr Result evaluate(State state, Control control, uint64_t value) noexcept {
    switch (control) {
    case Control::cpu_hz:
    case Control::voltage_uv:
    case Control::package_mw:
        return Result::unsupported;
    case Control::device_low:
        break;
    default:
        return Result::invalid;
    }

    if (value != 0) {
        return Result::invalid;
    }

    switch (state) {
    case State::on:
        return Result::ready;
    case State::low:
        return Result::already_low;
    case State::unknown:
    case State::off:
        return Result::unavailable;
    }

    return Result::invalid;
}

} // namespace m1power

#endif
