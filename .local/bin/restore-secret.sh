#!/bin/bash
# Each item in the Bitwarden folder is named after its path from the home directory.
# Writes only missing files, so local changes are never overwritten.
umask 077

folder_id="$(bw --nointeraction list folders </dev/null \
  | jq -r '.[] | select(.name == "home-tb") | .id')"
if [ -z "$folder_id" ]; then
  echo 'Cannot read the home-tb folder. Run: export BW_SESSION="$(bw unlock --raw)"' >&2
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
