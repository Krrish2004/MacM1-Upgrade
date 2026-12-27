#!/bin/zsh
set -eu
cd "${0:A:h}"
out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT
flags=(-std=c++17 -fno-exceptions -fno-rtti -Wall -Wextra -Werror)
if [[ -n ${SDKROOT:-} ]]; then flags+=(-isysroot "$SDKROOT"); fi
clang++ "${flags[@]}" -c DriverPower.cpp -o "$out/driver.o"
nm -u "$out/driver.o" | grep 'IOService.*ChangePowerState'
clang++ "${flags[@]}" test.cpp -o "$out/test"
"$out/test"
