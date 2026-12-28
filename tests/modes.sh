#!/usr/bin/env bash
# Run after cargo build --release from the repo root.
set -eu
ctl="$PWD/target/release/singboxctl"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
export HOME="$tmp" PATH="$tmp:$PATH"
mkdir -p "$HOME/.config/sing-box"
cd "$HOME/.config/sing-box"
cat > "$tmp/systemctl" <<'MOCK'
#!/bin/sh
echo "$*" >> calls
[ ! -e fail ] || exit 1
if [ -e once ]; then rm once; exit 1; fi
MOCK
printf '#!/bin/sh\ntest -s "$3"\n' > "$tmp/sing-box"
chmod +x "$tmp/systemctl" "$tmp/sing-box"
expect_failure() { if "$ctl" "$@"; then exit 1; fi; }
echo '{}' > proxy.json
echo '{}' > tun.json
ln -s proxy.json current.json
expect_failure set whitelist
test ! -e calls
test "$(readlink current.json)" = proxy.json
"$ctl" toggle
test "$("$ctl" mode)" = TUN
"$ctl" toggle
test "$("$ctl" mode)" = PROXY
touch once
expect_failure set tun
test "$("$ctl" mode)" = PROXY
test "$(wc -l < calls)" -eq 4
touch fail
expect_failure set tun
test "$("$ctl" mode)" = PROXY
unlink current.json
echo original > current.json
expect_failure set proxy
test "$(cat current.json)" = original
