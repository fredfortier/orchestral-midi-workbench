# Kontakt loader

- Follow the [loader contract](../../../../docs/architecture/kontakt-loader.md) for hosted loads and the [preprocessing contract](../../../../docs/architecture/kontakt-loader.md#standalone-library-preprocessing) for standalone batch resave.
- When changing the loader's shipped files, check the [controller's embedded file list](../../src/kontakt_process.rs). Check the Rust caller as well when changing the JSON result.

## Frozen loader paths

- Freeze the standalone transaction in [batch_resave.py](kontakt_ctl/batch_resave.py)
  and [resave_native.py](kontakt_ctl/resave_native.py), including the runtime inputs
  and assets it uses from [config.py](kontakt_ctl/config.py) and
  [assets/targets](assets/targets). The qualified path covers direct resave,
  missing-content recovery at the original 750×550 dialog geometry, both exact
  folder readbacks, complete rewrites, owned-process exit, and receipt reuse.
- Freeze the hosted load and rack path in [load_nki.py](kontakt_ctl/load_nki.py)
  and [rack.py](kontakt_ctl/rack.py). Standalone recovery work does not authorize
  edits to the hosted path. The same freeze applies to changes in shared helpers
  that affect either transaction.
- Keep frozen code intact during intake, cleanup, refactoring, migration and
  unrelated fixes. Change a frozen path only when the user explicitly authorizes
  work on that path. Before editing, record the failing command, exact UI or
  process state, and evidence from the last working path. Make the smallest
  change that addresses the observed failure.
- Preserve the distinction between identifying the Browse control and verifying
  the selected folder. Original successful resaves used the Browse position
  when image matching failed. In the predecessor checkout `../MIDI2.0Workbench`,
  commit `336cc0f` removed that path while adding native picker readback.
  Use the qualified dialog geometry and foreground/PID hit check for Browse,
  then use native readback for the folder. A screenshot template match alone
  cannot replace the Browse path, and a pointer hit cannot prove folder identity.
- Qualify an authorized standalone change on a disposable copy that exercises
  the affected branch. Record exact folder readback, rewrites, clean exit and
  `--check` reuse as applicable. Compilation provides a source check.

## Provisioned Windows runtime

Use the existing Windows Python and `uv.exe` in the hosted Wine prefix. From
this directory, set `KONTAKT_RUNTIME` to the parent of the provisioned Windows
`.venv`. Set `WINEPREFIX` and `DISPLAY` to the hosted runtime and inherit its
`WINEESYNC`/`WINEFSYNC` mode. Keep the shared Wine server running and keep the
loader source, virtualenv and `X:` library mapping distinct.

```bash
KONTAKT_SOURCE_WIN=$(winepath -w "$PWD")
KONTAKT_VENV_WIN=$(winepath -w "$KONTAKT_RUNTIME/.venv")

kontakt_run() {
  env PYTHONPATH="$KONTAKT_SOURCE_WIN" UV_PROJECT_ENVIRONMENT="$KONTAKT_VENV_WIN" \
    wine start /wait /b /d "$KONTAKT_SOURCE_WIN" /unix \
    "$KONTAKT_RUNTIME/.venv/Scripts/uv.exe" run --no-sync "$@"
}
kontakt_run python -m compileall -q kontakt_ctl
kontakt_run kontakt-ctl --help
```

`/d` selects this checkout's assets. `/wait /b` preserves exit status and JSON.
Use ephemeral Windows checks and disposable instruments for live verification.
The controller invokes `load-nki --use-running-window --headless`. Retain
submission evidence and reconcile unknown outcomes before retrying.
