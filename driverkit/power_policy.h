#ifndef M1POWER_POLICY_C_H
#define M1POWER_POLICY_C_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* Stable library values, not Apple flags. This function makes no I/O calls. */
enum m1power_state { M1_UNKNOWN = 0, M1_OFF = 1, M1_LOW = 2, M1_ON = 3 };
enum m1power_control { M1_DEVICE_LOW = 0, M1_CPU_HZ = 1, M1_VOLTAGE_UV = 2, M1_PACKAGE_MW = 3 };
enum m1power_result { M1_READY = 0, M1_ALREADY_LOW = 1, M1_UNAVAILABLE = 2,
                      M1_UNSUPPORTED = 3, M1_INVALID = 4 };

uint32_t m1power_evaluate(uint32_t state, uint32_t control, uint64_t value);

#ifdef __cplusplus
}
#endif
#endif
