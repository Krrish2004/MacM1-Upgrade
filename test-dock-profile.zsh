#!/bin/zsh
set -eu
script=${0:A:h}/dock-profile.zsh
tmp=$(mktemp -d)
cd "$tmp"
trap 'rm -rf "$tmp"' EXIT
domain=$tmp/preferences
defaults write "$domain" other -bool true
sed "s|^domain=com.apple.dock|domain=$domain|" "$script" > script.zsh
grep -Fxq "domain=$domain" script.zsh
if grep -Eq "com.apple.dock|/[^ ]*/killall" script.zsh; then exit 1; fi
printf '#!/bin/zsh\necho restart >> "$PWD/restarts"\n' >killall
chmod +x killall
export PATH=$tmp:$PATH
zsh script.zsh apply
zsh script.zsh apply
[[ $(defaults read "$domain" launchanim) == 0 && $(defaults read "$domain" mineffect) == scale ]]
defaults write "$domain" mineffect -string genie
zsh script.zsh undo
zsh script.zsh undo
[[ $(defaults read "$domain" mineffect) == genie ]]
if defaults read "$domain" launchanim 2>/dev/null; then exit 1; fi
[[ $(wc -l < restarts) -eq 2 ]]
echo "Repeated apply and undo PASS"
defaults write "$domain" launchanim -bool false
mkdir -p local-captures/dock-profile-active
zsh script.zsh undo
[[ $(defaults read "$domain" mineffect) == genie ]]
if defaults read "$domain" launchanim 2>/dev/null; then exit 1; fi
[[ $(wc -l < restarts) -eq 3 ]]
echo 'Legacy marker PASS'
defaults delete "$domain" mineffect
cat > defaults <<'MOCK'
#!/bin/zsh
if [[ $1 == write && $3 == mineffect && ! -e interrupted ]]; then
  touch interrupted
  exit 9
fi
exec /usr/bin/defaults "$@"
MOCK
chmod +x defaults
if zsh script.zsh apply; then exit 1; fi
zsh script.zsh apply
[[ $(defaults read "$domain" launchanim) == 0 && $(defaults read "$domain" mineffect) == scale ]]
zsh script.zsh undo
[[ $(defaults read "$domain" other) == 1 ]]
echo 'Interrupted apply PASS'
zsh script.zsh apply
before=$(wc -l < restarts)
cat > defaults <<'MOCK'
#!/bin/zsh
if [[ $1 == delete && $3 == launchanim ]]; then
  /usr/bin/defaults "$@" || exit 1
  touch read-failure
  exit 0
fi
if [[ $1 == export && -e read-failure ]]; then exit 9; fi
exec /usr/bin/defaults "$@"
MOCK
chmod +x defaults
if zsh script.zsh undo 2>/dev/null; then exit 1; fi
[[ $(wc -l < restarts) -eq $((before+1)) ]]
rm read-failure
zsh script.zsh undo
[[ ! -d local-captures/dock-profile-active ]]
echo 'Failed read after successful deletion PASS'
