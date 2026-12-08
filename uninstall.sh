#!/usr/bin/env bash
set -euo pipefail

fail() { printf 'chroma uninstaller: %s\n' "$*" >&2; exit 1; }

case "${1:-}" in
    -h|--help)
        printf '%s\n' 'Usage: bash uninstall.sh' \
            'Remove the Chroma binary from ~/.local/bin. Keep all user data.'
        exit 0
        ;;
esac
[[ $# == 0 ]] || fail 'this script takes no arguments'
[[ ${HOME:-} == /* && $HOME != / ]] || fail 'HOME must be an absolute home directory'
for command in grep rm; do
    command -v "$command" >/dev/null || fail "missing dependency: $command"
done

destination=${HOME%/}/.local/bin/chroma
if [[ -L $destination || ( -e $destination && ! -f $destination ) ]]; then
    fail "refusing to remove a symlink or non-file: $destination"
fi
if [[ ! -e $destination ]]; then
    printf 'No Chroma binary at %s\n' "$destination"
    exit 0
fi
grep -aFq 'A local, template-driven Linux desktop color engine' "$destination" ||
    fail "refusing to remove another program: $destination"
rm -- "$destination" || fail "could not remove $destination"
printf 'Removed %s. Configuration, palettes, and state were kept.\n' "$destination"
