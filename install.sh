#!/usr/bin/env bash
set -euo pipefail

fail() { printf 'chroma installer: %s\n' "$*" >&2; exit 1; }

usage() {
    printf '%s\n' 'Usage: bash install.sh [--version vMAJOR.MINOR.PATCH]' \
        'Install or update Chroma in ~/.local/bin from GitHub Releases.'
}

version=''
while (( $# )); do
    case "$1" in
        --version)
            [[ $# -ge 2 && -z $version && -n $2 ]] || fail 'supply one version after --version'
            version=$2
            shift 2
            ;;
        -h|--help) usage; exit 0 ;;
        *) usage >&2; fail "unknown argument: $1" ;;
    esac
done

export LC_ALL=C
[[ ${HOME:-} == /* && $HOME != / ]] || fail 'HOME must be an absolute home directory'
for command in uname curl tar gzip sha256sum awk grep mkdir mktemp chmod mv rm; do
    command -v "$command" >/dev/null || fail "missing dependency: $command"
done
[[ $(uname -s) == Linux ]] || fail 'this installer supports Linux'
case "$(uname -m)" in
    x86_64|amd64) arch=x86_64 ;;
    aarch64|arm64) arch=aarch64 ;;
    *) fail "unsupported CPU architecture: $(uname -m)" ;;
esac

bin_dir=${HOME%/}/.local/bin
destination=$bin_dir/chroma
check_destination() {
    if [[ -L $destination || ( -e $destination && ! -f $destination ) ]]; then
        fail "refusing to replace a symlink or non-file: $destination"
    fi
    if [[ -f $destination ]] &&
        ! grep -aFq 'A local, template-driven Linux desktop color engine' "$destination"; then
        fail "another program already occupies $destination"
    fi
}
check_destination

release_url=https://github.com/kuroki727/chroma/releases
download=(curl --disable --fail --silent --show-error --location --proto '=https'
    --proto-redir '=https' --connect-timeout 10 --max-time 120)
if [[ -z $version ]]; then
    latest=$("${download[@]}" --output /dev/null --write-out '%{url_effective}' "$release_url/latest") ||
        fail 'could not resolve the latest GitHub release'
    [[ $latest == "$release_url/tag/"* ]] || fail 'unexpected redirect for the latest GitHub release'
    version=${latest#"$release_url/tag/"}
fi
version=v${version#v}
[[ $version =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ ]] || fail 'expected a version such as v0.3.1'

umask 077
mkdir -p -- "$bin_dir" || fail "could not create $bin_dir"
workspace=$(mktemp -d "$bin_dir/.chroma-install.XXXXXXXX") || fail 'could not stage the installation'
trap 'rm -rf -- "$workspace"' EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
trap 'exit 129' HUP

archive=chroma-$version-linux-$arch-musl.tar.gz
base_url=$release_url/download/$version
"${download[@]}" --output "$workspace/SHA256SUMS" "$base_url/SHA256SUMS" ||
    fail "could not download checksums for $version"
expected=$(awk -v asset="$archive" '$2 == asset || $2 == "*" asset { count++; hash = $1 }
    END { if (count != 1) exit 1; print hash }' "$workspace/SHA256SUMS") ||
    fail "release $version does not have a unique checksum for $archive"
[[ $expected =~ ^[[:xdigit:]]{64}$ ]] || fail 'invalid SHA256 in release manifest'
"${download[@]}" --output "$workspace/$archive" "$base_url/$archive" ||
    fail "could not download $archive"
actual=$(sha256sum < "$workspace/$archive") || fail 'could not hash the archive'
[[ ${actual%% *} == "${expected,,}" ]] || fail 'SHA256 mismatch'

# Stream only the binary member. Archive paths and metadata stay out of HOME.
tar -xOzf "$workspace/$archive" chroma > "$workspace/chroma" ||
    fail 'could not extract chroma from the verified archive'
chmod 0755 "$workspace/chroma" || fail 'could not make the staged binary executable'
installed_version=$("$workspace/chroma" --version) || fail 'the staged binary could not run'
[[ $installed_version == "chroma ${version#v}" ]] || fail 'the staged binary reports the wrong version'
grep -aFq 'A local, template-driven Linux desktop color engine' "$workspace/chroma" ||
    fail 'the staged binary is not Chroma Desktop'

check_destination
# The staged file is on the destination filesystem, so replacement is atomic.
mv -fT -- "$workspace/chroma" "$destination" || fail "could not install to $destination"
printf 'Installed %s at %s\n' "$installed_version" "$destination"
resolved=$(command -v chroma || true)
if [[ $resolved != "$destination" && ! $destination -ef ${resolved:-/dev/null} ]]; then
    if [[ -n $resolved ]]; then
        printf 'Another chroma is first on PATH: %s\n' "$resolved" >&2
    fi
    printf '%s\n' 'Add ~/.local/bin at the front of PATH in your shell startup file:' \
        "  export PATH=\"\$HOME/.local/bin:\$PATH\"" >&2
fi
printf 'Run chroma --help (or use %s --help).\n' "$destination"
