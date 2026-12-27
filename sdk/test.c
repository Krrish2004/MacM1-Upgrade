#include "m1policy.h"
#include <assert.h>
#include <errno.h>
#include <stdio.h>
#include <stdlib.h>

static void work(size_t index, void *data) {
    uint64_t *output=data;
    uint64_t x=index+1;
    for (unsigned i=0;i<30000000;i++) { x^=x<<13; x^=x>>7; x^=x<<17; }
    output[index]=x;
}
static void report(m1_batch b, void *ctx) {
    m1_policy *policy=ctx; unsigned *limit=&policy->max_workers;
    assert(b.workers && b.workers<=*limit);
    printf("%u,%u,%zu,%u,%.6f,%.4f\n",*limit,policy->target_mw,b.completed,b.workers,b.seconds,b.process_watts);
}
int main(void) {
    m1_snapshot s={8,0,0,1,1,1};
    m1_policy p={8,4000};
    assert(m1_workers(p,s,4,4.5)==3);
    assert(m1_workers(p,s,4,3.8)==4);
    assert(m1_workers(p,s,4,2)==5);
    assert(m1_workers(p,s,4,-1)==1);
    assert(m1_workers(p,s,1,6)==1);
    s.thermal=2;
    assert(!m1_workers(p,s,4,2));
    s.thermal=0; s.memory_pressure=4;
    assert(!m1_workers(p,s,4,2));
    s.memory_pressure=2;
    assert(m1_workers(p,s,8,2)==4);
    s.memory_pressure=1; s.low_power=1;
    assert(m1_workers(p,s,8,2)==4);
    size_t done=99;
    assert(m1_run((m1_policy){0,0},0,work,NULL,NULL,NULL,&done)==EINVAL && done==0);
    s=m1_read();
    fprintf(stderr,"PMGR present=%d CLPC present=%d CPUs=%u thermal=%u pressure=%d\n",
            s.pmgr_present,s.clpc_present,s.active_cpus,s.thermal,s.memory_pressure);
    uint64_t reference[32]={0};
    puts("limit,target_mw,completed,workers,seconds,process_watts");
    for (int i=0;i<3;i++) {
        uint64_t output[32]={0};
        m1_policy q=i==0?(m1_policy){1,0}:i==1?(m1_policy){8,0}:p;
        int rc=m1_run(q,32,work,output,report,&q,&done);
        if (rc) {fprintf(stderr,"Stopped after %zu jobs, error %d\n",done,rc);return 1;}
        assert(done==32);
        for(int j=0;j<32;j++) {
            if (!i) reference[j]=output[j];
            assert(output[j] && output[j]==reference[j]);
        }
    }
}
