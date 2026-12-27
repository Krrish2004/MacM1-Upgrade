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

Run `./driverkit/check.zsh` from the repository root. It compiles [DriverPower.cpp](DriverPower.cpp) against macOS DriverKit headers, verifies a reference to the framework's ChangePowerState symbol, then runs [test.cpp](test.cpp) against a simulated provider. The real object is not linked into a driver or executed against hardware. Both installed macOS SDKs (14.5 and 15.5) passed. The [later platform build](../tools/README.md) used the full DriverKit 27.3 SDK.

REA inspected com.apple.AppleUserHIDDrivers.dext metadata (ev_fa41165daa5443733a094ca32ae6da70da5a67e619e2befc8502644dd8729cab). Its personalities illustrate provider matching for HID devices. No Apple matching identity was reused. A deployment requires an actual supported provider, a DriverKit target, appropriate entitlements and signing, a host app and device testing.

Ultracode run wf_7c72bef9-b11 supplied the [policy header](PowerPolicy.hpp) through Plan, Implement and Verify. Three live agents performed static review in 50.823 seconds using 127,090 input and 1,245 output tokens. Compilation and simulated tests ran separately.

## Freestanding policy build

```sh
./driverkit/build-policy.zsh
python3 driverkit/test_verifier.py
```

The build uses Command Line Tools Clang, its built-in headers, nm and libtool. It does not need the Xcode application, a platform SDK or iig for this isolated component. It produces a [C interface](power_policy.h) and a static library in `local-captures/driverkit-policy/`. The target triple is arm64-apple-driverkit24.0. This is a build target choice, not a claim of tested OS compatibility. The host test executes a separate macOS build of the same source.

The archive exports one operation, `m1power_evaluate`. It returns a policy decision without I/O. M1_READY permits an adapter to request a device transition. The decision alone cannot perform the transition. The archive excludes IOService bindings, driver entry points and all firmware logic. The DriverKit host adapter remains a separate build.

The [object checker](verify_object.py) reads Mach-O metadata with Python's standard library. It verifies architecture, object type and build platform. It does not verify executable behavior, signatures or deployment. The negative tests include a normal macOS object, wrong architecture, invalid platform, truncated commands and invalid counts. REA inspected the generated policy.o as an ARM64 object with zero entry points. SHA-256 was b9b4f9ad23514feecc09e0840f94bc0ce8e80b6556428c0284d4a967a0e63191, session evidence ev_4883a6ef0360a9cd6ed19f6a4c61a2a888621ec9da2d0083420718c05246db8b.

## Can this replace the Mac's controllers?

No. The [controller manifests](../evidence/cpu/driver-dependencies.json) show AppleT8103PMGR and AppleT8103CLPCv3 depend on AppleARMPlatform and ApplePMGR. REA traced [three more platform manifests](../evidence/cpu/platform-dependencies.json). AppleARMPlatform, IOReportFamily and IOSlowAdaptiveClockingFamily declare Root loading and private kernel dependencies. These records describe dependencies and do not specify hardware protocols or the order required to initialize the silicon.

The selected toolchain lacks the DriverKit platform SDK and iig. The local code-signing identity check returned zero valid identities. The check cannot determine anyone's Apple Developer account entitlements. [Apple's DriverKit requirements](https://developer.apple.com/documentation/driverkit/requesting-entitlements-for-driverkit-development) govern deployment. A custom build tool cannot grant those permissions. A signed extension would still need a compatible provider. No CPU clock, voltage or package-limit write path, firmware modification or above-stock operating point has been validated.

Ultracode run wf_0b27aa80-c2f provided the independent object checker with static review in Plan, Implement and Verify. Three live agents used 147,678 input and 3,502 output tokens in 99.614 seconds. Local build and validation ran separately.

## Xcode installation follow-up

Xcode 27.3 (27C47), DriverKit27.3.sdk and iig were subsequently installed. The system selector still pointed to Command Line Tools. The preflight now prefers /Applications/Xcode.app for its own process when only Command Line Tools are selected and no explicit DEVELOPER_DIR is set. At verification, xcrun reported an unaccepted Xcode license. Finish first launch in Xcode, then rerun `./driverkit/preflight.zsh`. The full DriverKit build and signing remain unverified.
