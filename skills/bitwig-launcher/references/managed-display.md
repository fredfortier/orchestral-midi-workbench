# Managed Bitwig on Linux

Use the requested private display and its own i3. Prefer the Workbench CLI or API.
For Xvfb, use a free display and private Xauthority. On a zero-Hz screen, launch Bitwig with
process-scoped `WINEDLLOVERRIDES=dxgi,d3d11=b` for Kontakt. The examples below use the provisioned Xorg display on `:100`; bind each command to the actual display and owning i3 PID.

## Prepare and launch

1. Resolve the saved project path through native controller info, or from the
   user's supplied file when Bitwig is closed. If a restart is authorized,
   reconcile pending operations and save intended work through the controller.
   Stop the owning service or the exact PID after rechecking its start identity.
   Verify zero Bitwig applications before launching.
2. For provisioned Xorg, bring up the `midi-workbench-display.service` and
   `midi-workbench-wm.service`. Verify that `xrandr --display :100 --current`
   reports the active dummy mode at a nonzero refresh rate. Turn off Xorg idle
   blanking with `xset -display :100 s off` and clear existing blanking with
   `xset -display :100 s reset`. Verify the managed server's timeout is zero
   with `xset -display :100 q`. A black editor with a valid window ID can be
   caused by server blanking. Compare `xrandr --display :100 --listmonitors`
   with the active mode. If a stale synthetic monitor has larger bounds,
   remove that exact override with `xrandr --display :100 --delmonitor NAME`
   and verify the managed i3 output now matches the active mode. A larger
   logical monitor can put Bitwig dialogs outside the visible display.
3. Reuse the ready Bitwig on the requested display. When the preflight found zero
   instances, launch the normal Bitwig binary in a fresh user service with
   the explicit X11 environment and exact project. Keep the compatible
   Workbench listener running.

   ```sh
   systemd-run --user --unit="bitwig-managed-$(date -u +%Y%m%dT%H%M%SZ)" \
     --property=KillMode=control-group \
     /usr/bin/env -u WAYLAND_DISPLAY -u SWAYSOCK \
     DISPLAY=:100 XDG_SESSION_TYPE=x11 XAUTHORITY="$HOME/.Xauthority" \
     PULSE_SINK=midi_workbench 'PIPEWIRE_PROPS={ target.object = midi_workbench }' \
     /usr/bin/bitwig-studio "$saved_project"
   ```

4. Verify one new application PID and its start identity and `DISPLAY=:100`.
   Read `midi-bridge controller info` and `controller selection read` for the
   exact open saved project. Confirm the controller's connected host PID.
   Use the bound window observation below to check for a blocking recovery
   dialog and ongoing plug-in loading before assigning a receiver.
   After reactivating the audio engine, wait for Bitwig's loading indicator to
   clear before starting an assignment. A connected engine can still be loading
   the plug-in that will open the editor.
   For audio, use the dedicated `midi_workbench` sink. Verify the managed
   engine's actual links and the sink/monitor IDs without changing the system
   default output. Confirm signal separately from routing.

## Bind Computer Use to the managed display

The Linux Computer Use backend selects X11 from its process environment. Its
i3 backend also resolves a separate IPC socket and can discover one in the
runtime directory. Pin both before issuing even a window inventory. Read
the installed backend's X11 connection, i3 socket resolution, and host launch
source when validating support or diagnosing a change. A window ID belongs
to the session that returned it.

Resolve the managed socket from the root of `:100` and check it against the
running managed i3 service. Use the installed Codex Linux Computer Use
executable, with a clean, private runtime directory and a private D-Bus
session for the managed client. The private runtime prevents discovery of a
different compositor if the managed socket disappears.

```sh
managed_wm_pid=$(systemctl --user show -p MainPID --value midi-workbench-wm.service)
managed_i3_socket=$(xprop -display :100 -root I3_SOCKET_PATH |
  sed -n 's/.*= "\([^"]*\)".*/\1/p')
test "$managed_wm_pid" -gt 0
test -S "$managed_i3_socket"
test "${managed_i3_socket##*/}" = "ipc-socket.$managed_wm_pid"
managed_runtime=$(mktemp -d)
env -i PATH="$PATH" HOME="$HOME" \
  DISPLAY=:100 XAUTHORITY="$HOME/.Xauthority" I3SOCK="$managed_i3_socket" \
  XDG_SESSION_TYPE=x11 XDG_CURRENT_DESKTOP=i3 XDG_RUNTIME_DIR="$managed_runtime" \
  dbus-run-session -- "$computer_use_backend" windows
```

Run these checks as a guarded sequence that stops on failure. Confirm that the
inventory contains the exact Bitwig project window and expected PID. When the
owning skill routes an action to computer interaction, use the same explicitly
bound backend's MCP window, screenshot, and input operations. Bind Kontakt
editors by their qualified track and slot titles. Use the integrated Workbench
assignment operation for patch loading. A Computer Use surface that inherits
the main desktop environment is outside managed mode. If a binding changes
or disappears, resolve the managed PID, display and socket again before input.
