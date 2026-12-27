#!/bin/zsh -f

exit_code=0

# Prefer an installed Xcode over standalone CLT only for this process.
if [[ -z ${DEVELOPER_DIR:-} && $(xcode-select -p 2>/dev/null) == /Library/Developer/CommandLineTools &&
      -x /Applications/Xcode.app/Contents/Developer/usr/bin/xcodebuild ]]; then
    export DEVELOPER_DIR=/Applications/Xcode.app/Contents/Developer
    print -r -- "Using Xcode for this check only."
fi

missing() {
    print -r -- "$1: unavailable"
    exit_code=1
}

check_version() {
    local version
    if version=$("$@" 2>/dev/null); then
        print -r -- "$1: ${version%%$'\n'*}"
    else
        missing "$1"
    fi
}

if developer_dir=$(xcode-select -p 2>/dev/null) && [[ -d $developer_dir ]]; then
    print -r -- "Active developer directory: $developer_dir"
else
    missing 'Active developer directory'
fi

check_version xcodebuild -version
if driverkit_sdk=$(LC_ALL=C xcrun --sdk driverkit --show-sdk-path 2>&1) && [[ -d $driverkit_sdk ]]; then
    print -r -- "DriverKit SDK: $driverkit_sdk"
elif [[ $driverkit_sdk == *"not agreed to the Xcode license"* ]]; then
    for item in "$developer_dir"/Platforms/DriverKit.platform/Developer/SDKs/DriverKit[0-9]*.sdk(N) \
                "$developer_dir"/Toolchains/XcodeDefault.xctoolchain/usr/bin/iig(N); do
        print -r -- "Installed: $item"
    done
    print -ru2 -- "SDK access blocked. Open Xcode to review the license and finish first launch."
    exit 1
else
    missing 'DriverKit SDK'
    [[ -z $driverkit_sdk ]] || print -ru2 -- "$driverkit_sdk"
fi

if iig=$(xcrun --sdk driverkit --find iig 2>/dev/null) && [[ -f $iig && -x $iig ]]; then
    print -r -- "iig: $iig"
else
    missing 'iig'
fi

check_version clang++ --version

if macos_sdk=$(xcrun --sdk macosx --show-sdk-path 2>/dev/null) && [[ -d $macos_sdk ]]; then
    header="$macos_sdk/System/Library/Frameworks/DriverKit.framework/Headers/IOService.h"
    if [[ -f $header ]]; then
        print -r -- "macOS SDK header (informational): found $header"
    else
        print -r -- "macOS SDK header (informational): missing $header"
    fi
else
    print -r -- 'macOS SDK header (informational): IOService.h could not be checked because the macOS SDK is unavailable.'
fi

print -r -- 'Signing, hardware provider compatibility, and M1 clock, voltage, and power controls remain unverified.'
exit "$exit_code"
