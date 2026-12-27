#import <Foundation/Foundation.h>
#import <IOKit/IOKitLib.h>
#include <libproc.h>
#include <sys/resource.h>
#include <sys/sysctl.h>
#include <unistd.h>
#include <time.h>
#include <errno.h>
#include "m1policy.h"

static int present(const char *name) {
    CFMutableDictionaryRef match = IOServiceMatching(name);
    if (!match) return 0;
    io_service_t service = IOServiceGetMatchingService(kIOMainPortDefault, match);
    if (!service) return 0;
    IOObjectRelease(service);
    return 1;
}

static m1_snapshot conditions(void) {
    @autoreleasepool {
        NSProcessInfo *p = NSProcessInfo.processInfo;
        int pressure = 0;
        size_t len = sizeof pressure;
        if (sysctlbyname("kern.memorystatus_vm_pressure_level", &pressure, &len, NULL, 0))
            pressure = 0;
        return (m1_snapshot){(unsigned)p.activeProcessorCount, (unsigned)p.thermalState,
                             p.lowPowerModeEnabled, pressure, 0, 0};
    }
}

m1_snapshot m1_read(void) {
    m1_snapshot s = conditions();
    s.pmgr_present = present("AppleT8103PMGR");
    s.clpc_present = present("AppleCLPC");
    return s;
}

unsigned m1_workers(m1_policy p, m1_snapshot s, unsigned prev, double watts) {
    if (!p.max_workers || p.max_workers > 8 || !s.active_cpus ||
        s.thermal >= NSProcessInfoThermalStateSerious || s.memory_pressure >= 4)
        return 0;
    unsigned cap = MIN(p.max_workers, s.active_cpus);
    if (s.low_power || s.thermal || s.memory_pressure != 1) cap = MIN(cap, 4u);
    if (!p.target_mw) return cap;
    if (!prev || !(watts > 0)) return 1;
    if (watts * 1000 > p.target_mw) return MIN(cap, prev > 1 ? prev - 1 : 1);
    if (watts * 1000 < 0.9 * p.target_mw && prev < cap) return prev + 1;
    return MIN(cap, prev);
}

static uint64_t energy(void) {
    struct rusage_info_v6 usage = {0};
    return proc_pid_rusage(getpid(), RUSAGE_INFO_V6, (rusage_info_t *)&usage)
        ? 0 : usage.ri_energy_nj;
}

int m1_run(m1_policy policy, size_t count, m1_job job, void *context,
           void (*report)(m1_batch, void *), void *report_context, size_t *completed) {
    if (!completed) return EINVAL;
    *completed = 0;
    if (!job || !policy.max_workers || policy.max_workers > 8) return EINVAL;
    size_t offset = 0;
    unsigned workers = 0;
    double watts = -1;
    while (offset < count) {
        workers = m1_workers(policy, conditions(), workers, watts);
        if (!workers) return EAGAIN;
        if (count-offset < workers) workers = (unsigned)(count-offset);
        uint64_t before = energy(), start = clock_gettime_nsec_np(CLOCK_MONOTONIC_RAW);
        dispatch_apply(workers, dispatch_get_global_queue(QOS_CLASS_USER_INITIATED, 0),
                       ^(size_t i) { @autoreleasepool { job(offset+i, context); } });
        double elapsed = (clock_gettime_nsec_np(CLOCK_MONOTONIC_RAW)-start)*1e-9;
        uint64_t after = energy();
        watts = before && after > before && elapsed > 0 ? (after-before)*1e-9/elapsed : -1;
        offset += workers;
        *completed = offset;
        if (report) report((m1_batch){offset, workers, elapsed, watts}, report_context);
    }
    return 0;
}
