# Managed-host observation rationale

Use the [launcher procedure](SKILL.md) and [production troubleshooting](references/troubleshooting.md)
for readiness. Verify the intended display, controller connection and project.
Verify the exact monitor path and actual signal when assessing audio capture.

The Codex Linux Computer Use backend reads the X server from `DISPLAY`
in `computer-use-linux/src/x11_display.rs`. Its i3 backend in
`computer-use-linux/src/windowing/backends/i3.rs` can fall back to the
newest compositor socket in the runtime directory. The Codex desktop bridge
in `linux-features/computer-use-linux/native-service.mjs` reaches its
configured host service through a native pipe. Window IDs are scoped to
that service's desktop, so managed sessions bind the native backend
separately and pin the X server and i3 socket together.
