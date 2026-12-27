#!/bin/zsh
# Both keys were absent on this Mac. Refuse to replace custom values.
set -eu
domain=com.apple.dock
state=${0:A:h}/local-captures/dock-profile-active
umask 077
case ${1:-} in
  apply)
    defaults read "$domain" >/dev/null
    for key in launchanim mineffect; do
      if defaults read "$domain" "$key" >/dev/null 2>&1; then
        print -u2 "Existing $key preference. No changes made."
        exit 1
      fi
    done
    mkdir -p "${state:h}"
    mkdir "$state"
    defaults write "$domain" launchanim -bool false
    defaults write "$domain" mineffect -string scale
    ;;
  undo)
    [[ -d $state ]] || { print -u2 'No local profile marker.'; exit 1; }
    for key in launchanim mineffect; do
      current=$(defaults read "$domain" "$key" 2>/dev/null) || continue
      if [[ "$key:$current" == launchanim:0 || "$key:$current" == mineffect:scale ]]; then
        defaults delete "$domain" "$key"
      else
        print "Keeping changed preference $key"
      fi
    done
    rmdir "$state"
    ;;
  *) print -u2 'Usage: ./dock-profile.zsh apply|undo'; exit 2 ;;
esac
# Only restart the current user's Dock to reload the preferences.
killall -u "$USER" Dock || print 'Dock preferences will reload at next login.'
