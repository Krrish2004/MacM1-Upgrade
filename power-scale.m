// clang -O2 -fobjc-arc -framework Foundation power-scale.m -o local-captures/power-scale
#import <Foundation/Foundation.h>
#include <libproc.h>
#include <sys/resource.h>
#include <unistd.h>
#include <time.h>
#include <mach/mach_time.h>

static int snapshot(struct rusage_info_v6 *s) {
    return proc_pid_rusage(getpid(), RUSAGE_INFO_V6, (rusage_info_t *)s);
}

int main(void) {
    @autoreleasepool {
        NSProcessInfo *info = NSProcessInfo.processInfo;
        const int order[] = {1, 4, 8, 4, 8, 1, 8, 1, 4};
        mach_timebase_info_data_t timebase;
        if (mach_timebase_info(&timebase)!=KERN_SUCCESS) return 2;
        double tick=(double)timebase.numer/timebase.denom*1e-9;
        unsigned long reference = 0;
        printf("workers,seconds,cpu_seconds,energy_nj,thermal_start,thermal_end,checksum,cycles,instructions,pcycles,ptime_seconds\n");
        for (int r=0; r<9; r++) {
            long thermal = info.thermalState;
            if (thermal >= NSProcessInfoThermalStateSerious) return 3;
            int n=order[r];
            unsigned long results[8], *out=results;
            struct rusage_info_v6 before={0}, after={0};
            if (snapshot(&before)) return 2;
            uint64_t start=clock_gettime_nsec_np(CLOCK_MONOTONIC_RAW);
            dispatch_apply(n,dispatch_get_global_queue(QOS_CLASS_USER_INITIATED,0),^(size_t worker){
                for (size_t task=worker; task<8; task+=n) {
                    unsigned long v=task+1;
                    for (unsigned j=0;j<150000000;j++) {v^=v<<13; v^=v>>7; v^=v<<17;}
                    out[task]=v;
                }
            });
            double elapsed=(clock_gettime_nsec_np(CLOCK_MONOTONIC_RAW)-start)*1e-9;
            if (snapshot(&after)) return 2;
            unsigned long sum=0;
            for (int i=0;i<8;i++) sum+=results[i];
            if (r && sum!=reference) return 4;
            reference=sum;
            double cpu=((after.ri_user_time-before.ri_user_time)+(after.ri_system_time-before.ri_system_time))*tick;
            printf("%d,%.6f,%.6f,",n,elapsed,cpu);
            if (after.ri_energy_nj>before.ri_energy_nj)
                printf("%llu", (unsigned long long)(after.ri_energy_nj-before.ri_energy_nj));
            printf(",%ld,%ld,%lx",thermal,(long)info.thermalState,sum);
            // Empty fields preserve unavailable counters.
            #define DELTA(field) do { \
                putchar(','); \
                if (after.field > before.field) \
                    printf("%llu", (unsigned long long)(after.field - before.field)); \
            } while (0)
            DELTA(ri_cycles);
            DELTA(ri_instructions);
            DELTA(ri_pcycles);
            #undef DELTA
            putchar(',');
            if (after.ri_user_ptime >= before.ri_user_ptime &&
                after.ri_system_ptime >= before.ri_system_ptime) {
                double pt = ((after.ri_user_ptime - before.ri_user_ptime) +
                             (after.ri_system_ptime - before.ri_system_ptime)) * tick;
                if (pt > 0) printf("%.6f",pt);
            }
            putchar('\n');
            fflush(stdout);
        }
    }
}
