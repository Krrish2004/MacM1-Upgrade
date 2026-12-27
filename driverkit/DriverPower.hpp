#pragma once

#include <DriverKit/IOService.h>
#include <DriverKit/IOReturn.h>
#include "PowerPolicy.hpp"

namespace m1power {

// Call only on the service's serialized queue. The owner manages service lifetime.
template<class Service>
class DevicePower final {
    Service& service;
    State observed = State::unknown;
    bool pending = false;

public:
    explicit DevicePower(Service& owner) noexcept : service(owner) {}
    DevicePower(const DevicePower&) = delete;
    DevicePower& operator=(const DevicePower&) = delete;

    // Provider notifications are authoritative. A request alone never changes state.
    void observe(uint32_t flags) noexcept {
        pending = false;
        switch (flags) {
            case kIOServicePowerCapabilityOff: observed = State::off; break;
            case kIOServicePowerCapabilityLow: observed = State::low; break;
            case kIOServicePowerCapabilityOn: observed = State::on; break;
            default: observed = State::unknown;
        }
    }

    State state() const noexcept { return observed; }
    bool awaitingNotification() const noexcept { return pending; }

    // A provider may decline a request without notifying us. Call on timeout or stop.
    // Require a fresh provider notification before allowing another request.
    void invalidate() noexcept {
        pending = false;
        observed = State::unknown;
    }

    kern_return_t request(Control control, uint64_t value = 0) noexcept {
        switch (evaluate(observed, control, value)) {
            case Result::unsupported: return kIOReturnUnsupported;
            case Result::unavailable: return kIOReturnNotReady;
            case Result::invalid: return kIOReturnBadArgument;
            case Result::already_low: return kIOReturnSuccess;
            case Result::ready: break;
            default: return kIOReturnBadArgument;
        }
        if (pending) return kIOReturnBusy;
        pending = true;
        const auto rc = service.ChangePowerState(kIOServicePowerCapabilityLow);
        if (rc != kIOReturnSuccess) pending = false;
        return rc;
    }
};

using PowerPort = DevicePower<IOService>;
} // namespace m1power
