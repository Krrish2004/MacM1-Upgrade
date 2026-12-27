// Build with clang -O2 -fobjc-arc -framework Foundation -framework IOKit power-check.m -o /tmp/power-check
#import <Foundation/Foundation.h>
#import <IOKit/pwr_mgt/IOPMLib.h>
#include <time.h>
#include <stdatomic.h>

static atomic_ulong sink;
static double now(void) {return clock_gettime_nsec_np(CLOCK_MONOTONIC_RAW)*1e-9;}
static void report(void) {
    NSProcessInfo *p = NSProcessInfo.processInfo;
    CFDictionaryRef status = NULL;
    IOReturn result = IOPMCopyCPUPowerStatus(&status);
    uint32_t level = 0;
    IOReturn warn = IOPMGetThermalWarningLevel(&level);
    int lowPower = -1; // Unavailable on macOS 11.
    if (@available(macOS 12.0, *)) lowPower = p.lowPowerModeEnabled;
    printf("thermal=%ld lowPower=%d activeCPUs=%lu warning=%s CPUstatus=%s\n",
        (long)p.thermalState,lowPower,(unsigned long)p.activeProcessorCount,
        warn ? (warn==kIOReturnNotFound ? "unpublished" : "unknown") : @(level).stringValue.UTF8String,
        result ? (result==kIOReturnNotFound ? "unpublished" : "unknown") :
        [(__bridge NSDictionary *)status description].UTF8String);
    if (status) CFRelease(status);
}
int main(int argc, char **argv) {
    @autoreleasepool {
        report();
        if (argc==1) return 0;
        if (argc!=2 || strcmp(argv[1],"--probe")) return 2;
        // Fixed 64-bit arithmetic loop. Stop at serious thermal pressure.
        for(int pass=0;pass<9;pass++) {
            if (NSProcessInfo.processInfo.thermalState>=NSProcessInfoThermalStateSerious) return 3;
            int jobs=pass<3 ? 1 : 8;
            double start=now();
            dispatch_apply(jobs,dispatch_get_global_queue(QOS_CLASS_USER_INITIATED,0),^(size_t i){
                unsigned long v=i+1;
                for(unsigned j=0;j<300000000;j++) { v^=v<<13; v^=v>>7; v^=v<<17; }
                atomic_fetch_xor(&sink,v);
            });
            printf("pass=%d jobs=%d seconds=%.4f ",pass+1,jobs,now()-start);
            report();
        }
    }
}
