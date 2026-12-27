# DriverKit device power interface

[DriverPower.hpp](DriverPower.hpp) exposes a C++17 service-side adapter called `m1power::PowerPort`. It wraps a driver's own `IOService`. It has no system-wide endpoint and requires a host driver with a compatible device. The repository does not contain a signed or installed extension.

## Using the interface

Include the header in the C++ implementation of the owning DriverKit service. Construct one port per service and retain it across callbacks. The service must outlive the port. Serialize notifications, requests, timeout and shutdown on the same service queue.

```cpp
#include "DriverPower.hpp"

struct DeviceContext {
    m1power::PowerPort power;
    explicit DeviceContext(IOService& owner) : power(owner) {}

    void providerChanged(uint32_t flags) { power.observe(flags); }
    kern_return_t allowLowPower() {
        return power.request(m1power::Control::device_low);
    }
    void stop() { power.invalidate(); }
};
```

Forward flags from the service's [SetPowerState](https://developer.apple.com/documentation/driverkit/ioservice/setpowerstate) callback. The owner must still handle its hardware transition and required superclass call. The adapter maps [device capabilities](https://developer.apple.com/documentation/driverkit/3325571-service_power_capabilities) to off, low, on or unknown. Never convert the internal enum directly to Apple flags.

| Request or event | Behavior |
|---|---|
| Low request while on | Calls `IOService::ChangePowerState(kIOServicePowerCapabilityLow)` and returns the provider result |
| Accepted request | State stays unchanged until a provider notification. Check `awaitingNotification()`. |
| Duplicate pending request | Returns `kIOReturnBusy` |
| Already low | Success without another call |
| Off or unknown | Returns `kIOReturnNotReady` |
| Timeout or shutdown | The owner calls `invalidate()`. A new notification is required before retrying. |
| CPU frequency, voltage or package power request | Returns `kIOReturnUnsupported` without calling the provider |

A low request allows the device to reduce power. It cannot force a transition. The host owns timeout policy. The adapter has no CPU register access. See the [interface review](../evidence/cpu/interface-review.md) for the hardware limitations.

## Verification

Run `./driverkit/check.zsh` from the repository root. It compiles [DriverPower.cpp](DriverPower.cpp) against macOS DriverKit headers, verifies a reference to the framework's ChangePowerState symbol, then runs [test.cpp](test.cpp) against a simulated provider. The real object is not linked into a driver or executed against hardware. Both installed macOS SDKs (14.5 and 15.5) passed. The DriverKit platform SDK and iig compiler were unavailable.

REA inspected com.apple.AppleUserHIDDrivers.dext metadata (ev_fa41165daa5443733a094ca32ae6da70da5a67e619e2befc8502644dd8729cab). Its personalities illustrate provider matching for HID devices. No Apple matching identity was reused. A deployment requires an actual supported provider, a DriverKit target, appropriate entitlements and signing, a host app and device testing.

Ultracode run wf_7c72bef9-b11 supplied the [policy header](PowerPolicy.hpp) through Plan, Implement and Verify. Three live agents performed static review in 50.823 seconds using 127,090 input and 1,245 output tokens. Compilation and simulated tests ran separately.
