#!/usr/bin/env bash
# Exercise the real editor shortcuts without touching a user's desktop.
set -euo pipefail
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET SWAYSOCK
export XDG_RUNTIME_DIR
XDG_RUNTIME_DIR=$(mktemp -d)
cleanup() {
  if [[ -n ${compositor:-} ]]; then
    kill "$compositor" 2>/dev/null || true
    wait "$compositor" || true
  fi
  rm -rf "$XDG_RUNTIME_DIR"
}
trap cleanup EXIT

test_args=(--release --locked --bin eldiron-first-light "$@")
cargo test "${test_args[@]}" --no-run
run=(cargo test "${test_args[@]}" -- --ignored --exact linux_desktop_clipboard --nocapture)
echo 'Checking PNG artwork and UTF-8 text on X11'
FL_CLIPBOARD_TEST=x11 timeout 60 xvfb-run -a "${run[@]}"

echo 'Checking PNG artwork and UTF-8 text on native Wayland'
printf 'xwayland disable\noutput * mode 1280x720\n' > "$XDG_RUNTIME_DIR/config"
WLR_BACKENDS=headless WLR_RENDERER=pixman WLR_LIBINPUT_NO_DEVICES=1 \
  sway -c "$XDG_RUNTIME_DIR/config" > "$XDG_RUNTIME_DIR/sway.log" 2>&1 &
compositor=$!
for _ in {1..100}; do
  for socket in "$XDG_RUNTIME_DIR"/wayland-*; do
    if [[ -S $socket ]]; then
      export WAYLAND_DISPLAY=${socket##*/}
      break 2
    fi
  done
  sleep 0.1
done
if [[ -z ${WAYLAND_DISPLAY:-} ]]; then
  cat "$XDG_RUNTIME_DIR/sway.log"
  exit 1
fi
FL_CLIPBOARD_TEST=wayland timeout 60 "${run[@]}"
