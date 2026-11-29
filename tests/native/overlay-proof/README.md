# Controlled redb persistence candidate

Track 005/p1. Evaluate existing redb 4.6.0 (MIT OR Apache-2.0,
upstream cberner/redb exact tag commit 7e54679af1f33e9b22cb0d61e4c2a16d87471113).
Version 5 has changed storage backend APIs; keep the documented 4.6.0 candidate
for this bounded experiment. Default features disabled, std enabled. No root
workspace dependencies, no new WAL, no filesystem or raw-device writer.
The test uses a newly created disposable regular database file and redb's
actual FileBackend/StorageBackend seam, rather than a fake outer device.
Prove acknowledged payload and generation reopen together, dropped transaction
does not persist, and injected sync denial prevents successful acknowledgement.
The post-error state may contain either complete transaction; distinguish
uncertain commit from rollback or hardware power-loss claims. Base identity,
quota, partial-block behavior, real store write/torn/short I/O faults, process
kill, cross-host and export tests remain outstanding. No phase admission.

## Initial executed persistence evidence

[RED 46262278228](https://github.com/edithatogo/dioryx/actions/runs/46262278228) at
`4ccc86ca628dbbaf4dcb29629122edb40f7a970c` failed E0432 (missing adapter),
resolved redb 4.6.0 and libc 0.2.191. Exact generated lock committed.
[GREEN 46262558665](https://github.com/edithatogo/dioryx/actions/runs/46262558665) at
`a86258a0af236fd71935d09dfb36a5563c84332a` passed two actual FileBackend tests and locked Clippy.
The wrapper delegates upstream file locks and I/O, records writes/syncs, and
persistently denies sync after arming. Acknowledged block and generation reopened
together; dropped transaction not persisted; failed actual sync produced no
success receipt and the reopened store held one complete old/new transaction.
This is a Linux regular-file persistence seam, not hardware power-loss or native
filesystem qualification. The exact upstream redb source uses platform locking
and libc on applicable targets; first-party unsafe ban is not a dependency safety
proof. Existing root cargo-deny policy must pass on the isolated lock before
integrating the candidate. No production dependency, writer or overlay admission.
