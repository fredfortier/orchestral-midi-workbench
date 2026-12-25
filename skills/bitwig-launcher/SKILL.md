---
name: bitwig-launcher
description: Reuse the running Bitwig Studio on Linux, launch on the main display by default, or use the requested private display. Apply the single-instance preflight to production, controller development and smoke tests.
---

# Manage Bitwig Studio


## Single-instance preflight

**Reuse the running Bitwig Studio. At most one application instance may run on
this machine.** Count across all displays, profiles, services and launch
methods. Apply this before production work, adapter development, qualification
and smoke tests. Xpra is prohibited.

1. Inspect Bitwig application PIDs, start identities and displays before any
   launch or host change. Launcher wrappers, splash screens, audio engines
   and plug-in hosts do not count as application instances.
2. If one instance is running, verify its project through
   `midi-bridge controller info` and reuse it by default. A different display,
   disposable project, fixture, listener port, extension build or wire version
   does not permit a second instance.
3. Open and activate the project required by the requested work, keeping other
   projects open. Diagnose failures and use the recovery authorized by the task.
4. If multiple application instances exist, pause live work until the conflict
   is resolved within the user's authorization. Stop only a specifically
   identified process when authorized.
5. Launch only after verifying zero application instances. Use the normal
   Bitwig launcher on the main display by default.

Verify after launch that exactly one Bitwig application instance is running and
that it is on the intended display. Launcher wrappers, splash screens, audio
engines and plug-in hosts are not separate application instances.

## Managed display mode

When the user requests a managed display, use [the managed display procedure](references/managed-display.md).
From that point, direct all desktop discovery, screenshots, focus, and input
exclusively to the managed display. Never attempt an action or an inventory
against the main display in this mode. To move the session to the requested
display, preserve open work and restart the identified instance through its owner.

## Ensure Controller Listener Service

Keep one controller listener running independently of agent turns. Observe actual
native application/project readiness; a successful launcher or fixed delay is
insufficient. 


## Open and select

Resolve the requested saved project using file metadata and native identity.
Record the chosen source. Use an isolated project copy for experiments that may
change content/history; do not save over the user's source without authorization.
Opening and selecting in the agent-owned instance is part of this workflow.

Use [bitwig-explore](../bitwig-explore/SKILL.md) for native arranger discovery
and deliberate selection. Independently verify native Object/Time/note selection
and every intended clip/track owner; screenshots and injected input are not a fallback.

Use `midi-bridge controller selection read` to confirm native project and
selection readiness for either kind of host. When the task requires a musical
read, use the selected note clips or pass exact clip paths to
`midi-bridge controller content read --paths paths.json`. Count the actual
note and automation arrays with jq.

Open [troubleshooting](references/troubleshooting.md) whenever launch, project
open, controller access or recording fails. Fix the durable cause and verify the
ordinary command again; do not turn an unexplained setup ritual into the UX.
