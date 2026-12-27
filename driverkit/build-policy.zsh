#!/bin/zsh -f
set -euo pipefail
cd "${0:A:h}"
out=../local-captures/driverkit-policy
mkdir -p "$out"
flags=(-std=c++17 -O2 -Wall -Wextra -Werror -fno-exceptions -fno-rtti)
# Freestanding: only builtin compiler headers and project headers.
clang++ -target arm64-apple-driverkit24.0 -isysroot / -ffreestanding -nostdinc \
    -isystem "$(clang++ -print-resource-dir)/include" "${flags[@]}" \
    -c power_policy.cpp -o "$out/policy.o"
python3 verify_object.py "$out/policy.o"
[[ -z $(nm -u "$out/policy.o") ]] || { print -u2 'Unexpected external dependency'; exit 1; }
nm -g "$out/policy.o" | grep ' T _m1power_evaluate$'
libtool -static -o "$out/libm1power_policy.a" "$out/policy.o"
cp power_policy.h "$out/"
# Execute a separately compiled native host build, never a DriverKit object.
clang++ "${flags[@]}" -c power_policy.cpp -o "$out/host.o"
clang -std=c11 -Wall -Wextra -Werror test_policy.c "$out/host.o" -o "$out/test"
"$out/test"
if python3 verify_object.py "$out/host.o" >/dev/null 2>&1; then
    print -u2 'Verifier accepted the macOS object'
    exit 1
fi
print "Host policy tests passed. DriverKit policy archive: $out/libm1power_policy.a"
