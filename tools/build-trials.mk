# Invoked in an empty temporary directory by build_trials.py.
all: power-check.o power-scale.o m1policy.o test.o

%.o: ../source/%.m
	/usr/bin/clang -O2 -fobjc-arc -c "$<" -o "$@"

m1policy.o: ../source/sdk/m1policy.m
	/usr/bin/clang -O2 -fobjc-arc -c "$<" -o "$@"

test.o: ../source/sdk/test.c
	/usr/bin/clang -O2 -c "$<" -o "$@"
