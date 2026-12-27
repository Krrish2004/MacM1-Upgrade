#!/bin/zsh -f
set -euo pipefail
cd "${0:A:h}"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
for n in 1 8; do
  {
    sed -e '/^# Median/,/^axis =/d' -e 's/0.16,0.21,0.28/0.32,0.40,0.51/' -e 's/0.13,0.18,0.27/0.30,0.38,0.51/' air.sculta
    cat cpu.sculta
    for i in {0..7}; do
      color='0.22,0.33,0.48'
      if (( n == 8 )); then color='0.32,1,0.78'
      elif (( i == 0 )); then color='1,0.52,0.31'
      fi
      echo "tile$i = tile(tx($i),ty($i)) | mat(\"worker$i\",color=($color))"
    done
  } > "$tmp/$n.sculta"
  sculta eval --strict --scene --critique --render "$tmp/$n.png" --view iso --size 1400 "$tmp/$n.sculta" > "$tmp/log" 2>&1 || { cat "$tmp/log"; exit 1; }
  if grep -E 'lint\[|WARN|ERR' "$tmp/log"; then exit 1; fi
done
export FIG_DIR="$tmp"
chrome="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
for format in linkedin readme; do
  if [[ $format == linkedin ]]; then size=1200,1500; else size=1680,960; fi
  sed "s/FORMAT/$format/g" layout.html | perl -MMIME::Base64 -0777 -pe '
    sub png {
      open my $file, "<", shift or die $!;
      return "data:image/png;base64," . encode_base64(scalar <$file>,"");
    }
    s/ONEPNG/png("$ENV{FIG_DIR}\/1.png")/e;
    s/EIGHTPNG/png("$ENV{FIG_DIR}\/8.png")/e;
  ' > "$tmp/index.html"
  "$chrome" --headless --disable-background-networking --no-first-run --disable-gpu \
    --user-data-dir="$tmp/profile" --force-device-scale-factor=1 --window-size="$size" \
    --screenshot="$tmp/$format.png" --virtual-time-budget=3000 "file://$tmp/index.html" > "$tmp/chrome.log" 2>&1 || { cat "$tmp/chrome.log"; exit 1; }
  cp "$tmp/$format.png" "$format.png"
done
