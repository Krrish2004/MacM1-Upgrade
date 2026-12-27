#!/bin/zsh
set -eu
domain=com.apple.dock
state=${0:A:h}/local-captures/dock-profile-active
keys=(launchanim mineffect)
types=(-bool -string)
values=(false scale)
umask 077

fail() { print -ru2 -- "$*"; exit 1; }

case ${1:-} in
  apply|undo) action=$1 ;;
  *) print -u2 'Usage: ./dock-profile.zsh apply|undo'; exit 2 ;;
esac
[[ $action == undo && ! -e $state && ! -L $state ]] && exit 0
mkdir -p "${state:h}"
: >> "$state.lock"
zmodload zsh/system
zsystem flock "$state.lock"

inspect() {
  local name=$1 plist kind value
  if ! plist=$(LC_ALL=C NO_COLOR=1 defaults export "$domain" - 2>&1); then
    if [[ $plist == *"The domain $domain does not exist" || $plist == *"Domain $domain does not exist" ]]; then
      current=missing
      return
    fi
    print -ru2 -- "Cannot read $domain: $plist"
    return 1
  fi
  if ! kind=$(LC_ALL=C plutil -type "$name" - 2>&1 <<< "$plist"); then
    if [[ $kind == *"No value at that key path or invalid key path: $name" ]]; then
      current=missing
      return
    fi
    print -ru2 -- "Cannot read $name: $kind"
    return 1
  fi
  current=custom
  case "$name:$kind" in
    launchanim:bool|mineffect:string)
      # The sentinel preserves trailing newlines in a custom string.
      value=$(plutil -extract "$name" raw -n -o - - <<< "$plist" && print -rn .) || return 1
      if [[ "$name:$value" == (launchanim:false.|mineffect:scale.) ]]; then
        current=profile
      fi
      ;;
  esac
}

phase=inactive
ownership=(new new)
if [[ -e $state || -L $state ]]; then
  [[ -d $state && ! -L $state ]] || fail "Invalid Dock profile marker."
  entries=("$state"/*(DN))
  if (( $#entries == 0 )); then
    # The original profile used an empty directory.
    phase=active
    ownership=(owned owned)
  else
    [[ $#entries == 1 && -f $state/journal && ! -L $state/journal ]] &&
      read -r phase first second < "$state/journal" &&
      [[ $phase == (applying|active|undoing) &&
         $first == (new|pending|owned|released) &&
         $second == (new|pending|owned|released) ]] || fail "Invalid Dock profile journal."
    ownership=("$first" "$second")
  fi
fi

case "$action:$phase" in
  apply:active|undo:inactive) exit 0 ;;
  apply:undoing) fail "Run undo to finish restoring the Dock preferences." ;;
  apply:inactive)
    for key in "${keys[@]}"; do
      inspect "$key"
      [[ $current == missing ]] || fail "Existing $key preference. No changes made."
    done
    ;;
esac

# Rename journal updates into place. Stage marker creation and removal so an
# interruption cannot leave a new empty directory looking like a legacy marker.
scratch=$(mktemp -d "${state:h}/.dock-profile.XXXXXXXX")
save() {
  print -r -- "$phase ${ownership[1]} ${ownership[2]}" > "$scratch/journal"
  mv -f "$scratch/journal" "${1:-$state}/journal"
}

changed=0
in_flight=
finish() {
  local owner
  if [[ -n $in_flight ]] && inspect "$key" && [[ $current == "$in_flight" ]]; then
    changed=1
  fi
  if (( changed )); then
    if ! owner=$(id -un) || [[ -z $owner ]] || ! killall -e -u "$owner" -c Dock; then
      print 'Dock preferences will reload at next login.'
    fi
  fi
  rm -f "$scratch/journal" "$scratch/marker/journal" || :
  if [[ -d $scratch/marker ]]; then rmdir "$scratch/marker" || :; fi
  rmdir "$scratch" || :
}
trap 'result=$?; finish; exit "$result"' EXIT
trap 'exit 129' HUP
trap 'exit 130' INT
trap 'exit 143' TERM

change() {
  in_flight=$1
  shift
  defaults "$@" || exit 1
  # A later read failure must not suppress a required reload.
  changed=1
  inspect "$key" || exit 1
  [[ $current == "$in_flight" ]] || fail "Could not verify the change to $key."
  in_flight=
}

if [[ $action == apply ]]; then
  if [[ $phase == inactive ]]; then
    phase=applying
    mkdir "$scratch/marker"
    save "$scratch/marker"
    mv "$scratch/marker" "$state"
  fi
  for index in 1 2; do
    prior=${ownership[index]}
    [[ $prior == (new|pending) ]] || continue
    key=${keys[index]}
    inspect "$key"
    if [[ $prior == new && $current == missing ]]; then
      ownership[index]=pending
      save
      inspect "$key"
    fi
    if [[ $current == custom || ( $prior == new && $current == profile ) ]]; then
      print "Keeping changed preference $key"
      ownership[index]=released
    else
      if [[ $current == missing ]]; then
        change profile write "$domain" "$key" "${types[index]}" "${values[index]}"
      fi
      ownership[index]=owned
    fi
    save
  done
  phase=active
  save
else
  if [[ $phase != undoing ]]; then
    phase=undoing
    save
  fi
  for index in 1 2; do
    [[ ${ownership[index]} == (pending|owned) ]] || continue
    key=${keys[index]}
    inspect "$key"
    case $current in
      profile) change missing delete "$domain" "$key" ;;
      custom) print "Keeping changed preference $key" ;;
    esac
    ownership[index]=released
    save
  done
  mv "$state" "$scratch/marker"
fi
