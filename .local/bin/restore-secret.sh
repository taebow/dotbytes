#!/bin/bash
# Restores the files of the yadm archive, then the items of the Bitwarden folder home-tb.
# Each item in the Bitwarden folder is named after its path from the home directory.
# Writes only missing files, so local changes are never overwritten.
umask 077
# The first login uses bash, where yadm would not find yadm-gpg-wrapper
export PATH="$HOME/.local/bin:$PATH"

# Unlocked here and not in the bootstrap, so that the AUR build scripts never see the session
vault_status="$(bw --nointeraction status </dev/null | jq -r .status)"
case "$vault_status" in
  unauthenticated) BW_SESSION="$(bw login --raw)" ;;
  locked) BW_SESSION="$(bw unlock --raw)" ;;
esac || {
  echo 'Bitwarden is not unlocked: no secrets restored. To try again, run: restore-secret.sh' >&2
  exit 1
}
export BW_SESSION
# A session that was already open in the terminal stays open
if [ "$vault_status" != unlocked ]; then
  trap 'bw lock </dev/null >/dev/null' EXIT
fi

# secrets.env comes from the archive: if it exists, the archive was already decrypted
if [ ! -e "$HOME/.config/yadm/secrets.env" ]; then
  yadm decrypt
fi

folder_id="$(bw --nointeraction list folders </dev/null \
  | jq -r '.[] | select(.name == "home-tb") | .id')"
if [ -z "$folder_id" ]; then
  echo 'Cannot find the home-tb folder in Bitwarden.' >&2
  exit 1
fi
items="$(bw --nointeraction list items --folderid "$folder_id" </dev/null)"

jq -r '.[].name' <<<"$items" | while read -r file; do
  # yadm-gpg-wrapper reads this passphrase directly from Bitwarden.
  [ "$file" = yadm ] && continue
  path="$HOME/$file"
  [ -e "$path" ] && continue
  content="$(jq -r --arg name "$file" '.[] | select(.name == $name)
    | .sshKey.privateKey // .login.password // .notes // empty' <<<"$items")"
  if [ -z "$content" ]; then
    echo "FAILED   $file (empty item)" >&2
    continue
  fi
  mkdir -p "$(dirname "$path")"
  printf '%s\n' "$content" > "$path"
  echo "RESTORED $file"
done
