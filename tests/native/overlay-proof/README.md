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
