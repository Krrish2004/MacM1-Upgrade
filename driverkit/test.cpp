#include "DriverPower.hpp"
#include <cassert>
#include <cstdio>
using namespace m1power;

struct FakeService {
    unsigned calls = 0;
    kern_return_t result = kIOReturnSuccess;
    kern_return_t ChangePowerState(uint32_t flags) {
        assert(flags == kIOServicePowerCapabilityLow);
        ++calls;
        return result;
    }
};

int main() {
    FakeService service;
    DevicePower<FakeService> port(service);
    const auto low = Control::device_low;
    assert(port.state() == State::unknown);
    assert(port.request(low) == kIOReturnNotReady);
    port.observe(kIOServicePowerCapabilityOff);
    assert(port.request(low) == kIOReturnNotReady);
    port.observe(0xdead);
    assert(port.state() == State::unknown);
    port.observe(kIOServicePowerCapabilityOn);
    assert(port.request(low, 1) == kIOReturnBadArgument);
    assert(port.request(static_cast<Control>(99)) == kIOReturnBadArgument);
    assert(port.request(Control::cpu_hz, 3204000000ULL) == kIOReturnUnsupported);
    assert(port.request(Control::voltage_uv, 1) == kIOReturnUnsupported);
    assert(port.request(Control::package_mw, 1) == kIOReturnUnsupported);
    assert(service.calls == 0);
    service.result = kIOReturnError;
    assert(port.request(low) == kIOReturnError);
    assert(!port.awaitingNotification());
    service.result = kIOReturnSuccess;
    assert(port.request(low) == kIOReturnSuccess);
    assert(port.state() == State::on && port.awaitingNotification());
    assert(port.request(low) == kIOReturnBusy);
    assert(service.calls == 2);
    port.observe(kIOServicePowerCapabilityLow);
    assert(port.state() == State::low && !port.awaitingNotification());
    assert(port.request(low) == kIOReturnSuccess && service.calls == 2);
    port.observe(kIOServicePowerCapabilityOn);
    assert(port.request(low) == kIOReturnSuccess && service.calls == 3);
    port.invalidate();
    assert(port.request(low) == kIOReturnNotReady && !port.awaitingNotification());
    std::puts("Device power policy and simulated service tests passed");
}
