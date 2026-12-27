#!/bin/zsh
set -eu
set -o pipefail
umask 077
cd "${0:A:h}"
mkdir -p local-captures
dir=$(mktemp -d "$PWD/local-captures/probe.XXXXXXXX")
clang -O2 -fobjc-arc -framework Foundation -framework IOKit power-check.m -o "$dir/probe"
{
  date
  pmset -g batt | head -1
  "$dir/probe" --probe
  pmset -g batt | head -1
} | tee "$dir/results.txt"
print "Saved $dir/results.txt"
