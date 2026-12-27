#!/bin/zsh -f
# Run from the repository root on macOS. Mount this image read-only, no user writes.
set -euo pipefail
umask 077
image=${1:?Pass the path of the packaged disk image}
tmp=$(mktemp -d)
mkdir "$tmp/volume"
mounted=0
cleanup() {
    if (( mounted )); then
        /usr/bin/hdiutil detach "$tmp/volume" -quiet || { print -u2 "Detach $tmp/volume manually"; return 1; }
    fi
    rm -rf "$tmp"
}
trap cleanup EXIT
/usr/bin/hdiutil verify -quiet "$image"
/usr/bin/hdiutil attach -readonly -nobrowse -quiet -mountpoint "$tmp/volume" "$image"
mounted=1
cli="$tmp/volume/m1-air"
for f in "$cli" "$tmp/volume/libexec/"*; do
    /usr/bin/codesign --verify --strict "$f"
done
isolated() { /usr/bin/env -i PATH=/usr/bin:/bin:/usr/sbin:/sbin "$cli" "$@"; }
isolated doctor >"$tmp/doctor.json"
for probe in check_probe scale_probe; do
    [[ $(plutil -extract "$probe" raw "$tmp/doctor.json") == true ]]
done
isolated plan
isolated status --json >"$tmp/initial.json"
for action in apply undo; do
    for flag in "" -y; do
        rc=0
        isolated "$action" ${flag:+"$flag"} </dev/null >"$tmp/out" 2>&1 || rc=$?
        [[ $rc == 2 ]]
        grep -Fq 'Use a foreground local Terminal' "$tmp/out"
        isolated status --json >"$tmp/current.json"
        cmp "$tmp/initial.json" "$tmp/current.json"
    done
done
mkdir -p "$tmp/legacy/local-captures/dock-profile-active" "$tmp/fresh"
for location in legacy fresh; do
    expected=false
    if [[ $location == legacy ]]; then expected=true; fi
    (cd "$tmp/$location" && isolated status --json) >"$tmp/marker.json"
    [[ $(plutil -extract legacy_in_current_directory raw "$tmp/marker.json") == $expected ]]
done
isolated replay-power >/dev/null
isolated replay evidence/hardware/passes.csv >"$tmp/replay.json"
[[ $(plutil -extract fastest_workers raw "$tmp/replay.json") == 8 ]]
[[ $(isolated run --jobs 4 -- /usr/bin/printenv CARGO_BUILD_JOBS) == 4 ]]
isolated measure snapshot >"$tmp/snapshot"
isolated measure capture --seconds 2 >"$tmp/before"
isolated measure capture --seconds 2 >"$tmp/after"
isolated compare "$tmp/before" "$tmp/after" >/dev/null
# Only corrupt a detached test copy.
mkdir "$tmp/copy"
cp -R "$tmp/volume/libexec" "$tmp/copy/"
cp "$cli" "$tmp/copy/"
print -rn x >> "$tmp/copy/libexec/air-scale"
if "$tmp/copy/m1-air" measure bench >"$tmp/out" 2>&1; then exit 1; fi
grep -q 'digest mismatch' "$tmp/out"
print 'Read-only image, native probes, replay, isolated execution, comparison and tamper rejection passed.'
