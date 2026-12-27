#!/bin/zsh -f
# Compile and authenticate evidence locally. No signing or installation.
set -euo pipefail
cd "${0:A:h:h}"
[[ $# == 0 || ( $# == 1 && $1 == --attach ) ]] || { print -u2 'Usage: rea-driverkit.zsh [--attach]'; exit 2; }
rea69="$PWD/local-captures/rea69/node_modules/.bin/rea"
[[ -x $rea69 ]] || { print -u2 'Install the isolated REA version per tools/README.md'; exit 1; }
if [[ -z ${DEVELOPER_DIR:-} && $(xcode-select -p) == /Library/Developer/CommandLineTools ]]; then
    export DEVELOPER_DIR=/Applications/Xcode.app/Contents/Developer
fi
out=$(mktemp -d "$PWD/local-captures/driverkit.XXXXXXXX")
sdk=$(xcrun --sdk driverkit --show-sdk-path)
version=$(xcrun --sdk driverkit --show-sdk-version)
xcrun --sdk driverkit clang++ -std=c++17 -target "arm64-apple-driverkit$version" \
    -isysroot "$sdk" -fno-exceptions -fno-rtti -Wall -Wextra -Werror \
    -c driverkit/DriverPower.cpp -o "$out/driver.o"
python3 driverkit/verify_object.py "$out/driver.o"
"$rea69" inspect-macho "$out/driver.o" --json > "$out/record.json"
node --input-type=module - "$out" <<'JS'
import {createEvidenceBundle, serializeEvidenceBundle} from './local-captures/rea69/node_modules/rea-agents/dist/domain/evidenceBundle.js'
import {readFileSync, writeFileSync} from 'node:fs'
import {createHash} from 'node:crypto'
const out = process.argv[2]
const record = JSON.parse(readFileSync(out+'/record.json'))
const r = record.normalized_result
const digest = createHash('sha256').update(readFileSync(out+'/driver.o')).digest('hex')
if (r.format !== 'mach-o' || r.selected_architecture.name !== 'arm64' ||
    String(r.file_type) !== '1' || digest !== record.subject.digest.sha256) throw Error('Object mismatch')
const bundle = out+'/bundle.json'
writeFileSync(bundle,serializeEvidenceBundle(createEvidenceBundle([record])))
writeFileSync(out+'/attach.json',JSON.stringify({workspace:process.cwd(),bundle,reference:'DriverPower.cpp compiled for DriverKit via REA 6.9.0'}))
console.log('Verified adapter SHA-256',digest)
JS
"$rea69" evidence-import "$out/bundle.json" --json
print "Local capture $out"
if [[ ${1:-} == --attach ]]; then
    node tools/ia-mcp.mjs call attach_project_evidence < "$out/attach.json"
fi
