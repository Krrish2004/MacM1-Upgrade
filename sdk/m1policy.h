#ifndef M1POLICY_H
#define M1POLICY_H
#include <stdint.h>
#include <stddef.h>
#ifdef __cplusplus
extern "C" {
#endif

typedef struct {
    unsigned active_cpus, thermal, low_power;
    int memory_pressure;
    int pmgr_present, clpc_present;
} m1_snapshot;

typedef struct {
    unsigned max_workers;       /* 1..8 */
    unsigned target_mw;         /* soft process CPU budget, 0 disables feedback */
} m1_policy;

typedef void (*m1_job)(size_t index, void *context);
typedef struct {
    size_t completed;
    unsigned workers;
    double seconds;
    double process_watts;      /* negative when unavailable */
} m1_batch;

m1_snapshot m1_read(void);
unsigned m1_workers(m1_policy policy, m1_snapshot state, unsigned previous,
                    double previous_watts);
/* Synchronous. Jobs may run concurrently. Returns errno and progress on failure. */
int m1_run(m1_policy policy, size_t count, m1_job job, void *context,
           void (*report)(m1_batch, void *), void *report_context, size_t *completed);

#ifdef __cplusplus
}
#endif
#endif
