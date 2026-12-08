#!/usr/bin/env bash
# Run in a disposable HOME with release binaries and simulated download failures.
set -euo pipefail

repo=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
binary=$(realpath "${1:?pass the path to a built Chroma binary}")
previous=''
if [[ $# -ge 2 ]]; then previous=$(realpath "$2"); fi
version=$("$binary" --version)
version=${version#chroma }
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
export HOME=$work/home
export XDG_CONFIG_HOME=$HOME/.config XDG_STATE_HOME=$HOME/.local/state
export XDG_CACHE_HOME=$HOME/.cache
export FIXTURES=$work/releases TEST_LATEST=v$version
export PATH="$work/tools:$HOME/.local/bin:$PATH"
mkdir -p "$work/tools" "$HOME"

same_bytes() { [[ $(sha256sum < "$1") == "$(sha256sum < "$2")" ]]; }

make_release() {
    local input=$1 release=$2 directory archive
    directory=$FIXTURES/$release
    archive=chroma-$release-linux-$(uname -m)-musl.tar.gz
    mkdir -p "$directory" "$work/stage"
    cp "$input" "$work/stage/chroma"
    tar -czf "$directory/$archive" -C "$work/stage" chroma
    (cd "$directory" && sha256sum "$archive" > SHA256SUMS)
}
make_release "$binary" "v$version"
cat > "$work/tools/curl" <<'STUB'
#!/usr/bin/env bash
set -euo pipefail
out=''
url=''
while (( $# )); do
    case "$1" in
        --output) out=$2; shift ;;
        https://github.com/kuroki727/chroma/releases/*) url=$1 ;;
    esac
    shift
done
if [[ ${TEST_FAILURE:-} == offline ]]; then exit 6; fi
if [[ $url == */latest ]]; then
    printf 'https://github.com/kuroki727/chroma/releases/tag/%s' "$TEST_LATEST"
    exit
fi
asset=${url#*/download/}
case "${TEST_FAILURE:-}:$asset" in
    interrupted:*.tar.gz) printf 'partial' > "$out"; exit 18 ;;
    mismatch:*.tar.gz) printf 'changed' > "$out"; exit ;;
    corrupt:*/SHA256SUMS)
        archive=chroma-${asset%%/*}-linux-$(uname -m)-musl.tar.gz
        hash=$(printf 'not a gzip archive' | sha256sum)
        printf '%s  %s\n' "${hash%% *}" "$archive" > "$out"
        exit ;;
    corrupt:*.tar.gz) printf 'not a gzip archive' > "$out"; exit ;;
esac
cp "$FIXTURES/$asset" "$out"
STUB
chmod +x "$work/tools/curl"

bash "$repo/install.sh" > "$work/log"
[[ $(chroma --version) == "chroma $version" ]]
if grep -q 'front of PATH' "$work/log"; then exit 1; fi
chroma --help >/dev/null
chroma init
chroma adapters enable kitty
chroma apply nord --no-reload
test -s "$XDG_CONFIG_HOME/chroma/generated/kitty.conf"
cp "$XDG_CONFIG_HOME/chroma/config.toml" "$work/config.toml"
cp "$XDG_CONFIG_HOME/chroma/palettes/nord.toml" "$work/nord.toml"
if [[ -n $previous ]]; then
    old=$("$previous" --version)
    make_release "$previous" "v${old#chroma }"
    bash "$repo/install.sh" --version "${old#chroma }"
    [[ $(chroma --version) == "$old" ]]
fi
bash "$repo/install.sh" --version "v$version"
[[ $(chroma --version) == "chroma $version" ]]
same_bytes "$binary" "$(command -v chroma)"

for scenario in offline interrupted mismatch corrupt; do
    if TEST_FAILURE=$scenario bash "$repo/install.sh" --version "v$version" > "$work/log" 2>&1; then
        printf 'unexpected successful installation for %s\n' "$scenario" >&2
        exit 1
    fi
    case "$scenario" in
        offline) grep -q 'could not download checksums' "$work/log" ;;
        interrupted) grep -q 'could not download chroma-' "$work/log" ;;
        mismatch) grep -q 'SHA256 mismatch' "$work/log" ;;
        corrupt) grep -q 'could not extract' "$work/log" ;;
    esac
    same_bytes "$binary" "$(command -v chroma)"
    if compgen -G "$HOME/.local/bin/.chroma-install.*" >/dev/null; then
        printf 'leftover staging directory after %s\n' "$scenario" >&2
        exit 1
    fi
done

bash "$repo/uninstall.sh"
bash "$repo/uninstall.sh"
test ! -e "$HOME/.local/bin/chroma"
same_bytes "$work/config.toml" "$XDG_CONFIG_HOME/chroma/config.toml"
same_bytes "$work/nord.toml" "$XDG_CONFIG_HOME/chroma/palettes/nord.toml"
test -s "$XDG_STATE_HOME/chroma/state.toml"
printf 'unrelated binary\n' > "$HOME/.local/bin/chroma"
if bash "$repo/install.sh" || bash "$repo/uninstall.sh"; then exit 1; fi
grep -qx 'unrelated binary' "$HOME/.local/bin/chroma"
rm "$HOME/.local/bin/chroma"
ln -s "$work/config.toml" "$HOME/.local/bin/chroma"
if bash "$repo/install.sh" || bash "$repo/uninstall.sh"; then exit 1; fi
test -L "$HOME/.local/bin/chroma"
rm "$HOME/.local/bin/chroma"

PATH="$work/tools:/usr/bin:/bin" bash "$repo/install.sh" 2> "$work/log"
grep -q 'front of PATH' "$work/log"
[[ $(chroma --version) == "chroma $version" ]]
chroma current | grep -q nord
printf 'Installer tests passed for Chroma %s on %s.\n' "$version" "$(uname -m)"
