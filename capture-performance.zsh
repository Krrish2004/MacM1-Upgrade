#!/bin/zsh
# Read-only performance sample. Reports contain process names, never arguments.
set -eu
umask 077
seconds_to_run=${1:-30}
if [[ $seconds_to_run != <1-300> ]]; then
  print -u2 'Choose a duration from 1 to 300 seconds.'
  exit 1
fi
out=$(mktemp -d "${TMPDIR:-/tmp}/mac-performance.XXXXXXXX")
print "Recording for $seconds_to_run seconds in $out"
snapshot() {
  date
  pmset -g therm
  sysctl vm.swapusage
  ioreg -r -c IOBlockStorageDriver -l | grep '"Statistics" =' | head -1
}
snapshot > "$out/start.txt"
top -l $((seconds_to_run+1)) -s 1 -o cpu -n 12 -stats pid,command,cpu,mem,state | awk '/^Processes:/ {n++} n>1' > "$out/processes.txt" &
topjob=$!
iostat -w 1 -c $((seconds_to_run+1)) | awk 'NR!=3' > "$out/disk-cpu.txt" &
diskjob=$!
{
  print 'time,pressure_level,swapins_total,swapouts_total,decompressions_total,gpu_percent,gpu_recoveries'
  for ((i=0;i<=seconds_to_run;i++)); do
    stamp=$(date +%T)
    pressure=$(sysctl -n kern.memorystatus_vm_pressure_level)
    pages=$(vm_stat | awk '/^Swapins:/{a=int($2)} /^Swapouts:/{b=int($2)} /^Decompressions:/{c=int($2)} END{print a","b","c}')
    gpu=$(ioreg -r -c IOAccelerator -l | awk -F'"' '/"PerformanceStatistics" =/ {for(j=1;j<NF;j++){if($j=="Device Utilization %") u=int(substr($(j+1),2)); if($j=="recoveryCount") r=int(substr($(j+1),2))}} END{print u","r}')
    print "$stamp,$pressure,$pages,$gpu"
    if ((i<seconds_to_run)); then sleep 1; fi
  done
} > "$out/memory-gpu.csv"
wait $topjob
wait $diskjob
snapshot > "$out/end.txt"
print "Done. Local report folder: $out"
