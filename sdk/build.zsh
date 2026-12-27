#!/bin/zsh
set -eu
cd "${0:A:h}"
out=../local-captures/m1policy
mkdir -p "$out"/{include,lib}
flags=(-O2 -Wall -Wextra -Werror)
clang "${flags[@]}" -fobjc-arc -c m1policy.m -o "$out/m1policy.o"
libtool -static -o "$out/lib/libm1policy.a" "$out/m1policy.o"
cp m1policy.h "$out/include/"
clang "${flags[@]}" test.c -L"$out/lib" -lm1policy -framework Foundation -framework IOKit -o "$out/test"
"$out/test"
