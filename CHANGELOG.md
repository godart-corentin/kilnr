# Changelog

All notable changes to Kilnr will be documented in this file.

Kilnr is currently experimental 0.x software.

## Unreleased

- Add an explicit, confirmation-protected `uninstall.sh --purge` mode for removing all Kilnr data and system identities.

### Added

- An optional `runner.cgroup_parent` in a project's configuration puts its job containers in a systemd slice, so that they share one memory limit with the other containers of that slice.

### Changed

- A newer push to a branch other than the default one now aborts the older CI build of that branch, whether queued or running. Releases and reruns are unaffected.

### Fixed

- Remove a systemd ordering cycle at boot between `kilnr-queue.path` and `kilnr-network.service`. The controller still starts after the network.
- Ignore files without a `.json` extension in `/etc/kilnr/projects` during build cleanup, so a leftover backup no longer makes `kilnr-cleanup.service` fail.

### Security

## 0.1.0 - 2026-08-26

### Added

- Bare Git repositories over restricted SSH.
- Atomic filesystem CI queue.
- Exact-SHA builds with temporary Git pin refs.
- systemd queue activation.
- GNU Make dependency graph execution.
- Parallel CI steps with dependency failure propagation.
- Ephemeral Docker build containers.
- CPU, memory, PID, capability and privilege restrictions.
- Dedicated CI Docker network with private and LAN egress blocking.
- Persistent build logs and artifacts.
- Discord build notifications.
- `kilnr status`, `kilnr logs`, `kilnr watch` and `kilnr rerun`.
- Project create, delete and Discord webhook management.
- Optional read-only Kilnr Web interface behind Caddy.
- Release jobs triggered only from initial `vX.Y.Z` tag creation.
