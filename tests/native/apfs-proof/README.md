# Controlled APFS read proof (not admitted)

Track 002/p1, issue #16. This standalone Cargo workspace is deliberately outside
the production dependency graph. Native source is the exact expanded raw GPT
candidate from run 46090612295, pinned by the merged candidate archive verifier.
The independently acquired partition geometry selects an existing SliceDevice;
the experiment does not implement general GPT discovery. It uses the read-only
FileDevice and a bounded Read+Seek cursor. Upstream apfs 0.4.1 was selected for
evaluation only. The lockfile is the actual Cargo output of RED run 46196748278,
which failed with E0432 before implementation. Registry checksums are retained.

The Python comparison verifies all six files from the native readback oracle:
exact inventory, byte hashes, lengths, OS-visible UTF-8 names, modification time
and permission bits. It verifies preservation and rejects snapshot requests.
Only a known immutable fixture in a disposable hosted Linux process is allowed;
no hostile-image, all-feature, multi-volume, compressed, or production claim.
I/O limits do not bound all parser allocations or internal loops, so the runner
also uses a process memory limit and timeout. No physical devices or writes.

No fixture or parser admission, public binary redistribution, writer, or
release follows from this experiment. Before production integration resolve
durable storage/rights, r0 checkpoint scope and independent source lineage,
transitive dependency safety, unsupported-feature handling and real native
corruption/fuzzing. Do not change the main Cargo lock or the six-crate inventory
before the candidate passes and its exact scope is accepted.

## Execution record and further controlled checks

Initial exact head `b20fd555e0d9ee1882df5f1ca3443f24232684c4`:
[hosted native proof](https://github.com/edithatogo/dioryx/actions/runs/46197019385)
passed locked build, Clippy, two Rust boundary tests, actual six-file byte and
native metadata comparison, snapshot request denial and source preservation.
Native fixture SHA-256 `73fcddcba062325184c05c8f5776c6995b959a852137e4049923513c0b3eb044`,
oracle SHA-256 `d167d0e173cc33013fce7645d750a8532f71bab313412c4f60a73fcdd269f755`.
The exact observed native file hashes, sizes and timestamps are in job 141140420316.

RED follow-on `a45baa2e2ffdc27369a5dfaa042e2afe4f55177f`:
[run 46197288483](https://github.com/edithatogo/dioryx/actions/runs/46197288483)
reproduced a generation change during a read returning success (two tests passed,
one failed). The correction checks generation after the underlying read before
advancing the cursor or returning success. Buffers from an errored read are
not valid data, consistent with the existing BlockDevice contract. The controlled
native harness also creates separate disposable bad-NXSB and truncated-partition
copies and requires a clean error exit without output or source modification.
These are separate parser-open and slice-boundary cases, not general GPT
validation or hostile-image qualification. Fresh hosted evidence required.

## Second candidate: controlled exFAT

Track 003/p1, issue #16. APFS isolated experiment merged in #18. Reuse its
bounded cursor rather than introduce a second storage layer. The exact
fstool v0.5.4 source (MIT, upstream KarpelesLab/fstool commit
1a1bd0272e7e76997f8023a5414f590242683e60) exposes inherent read-only call
paths Exfat::open, list_path and open_file_reader. The more generic Filesystem
trait can materialize staged mutations; do not call it for this experiment.
The first-party adapter denies write, flush, positional write, zero and sync.
The source is additionally a read-only FileDevice. RED 46197635534 reproduced
the missing authority adapter; Cargo generated the exact isolated expanded lock.
The fstool candidate is optional (std/exfat, default features disabled); fs-pc
remains a candidate pending exact-source review. Neither is admitted.
Compare the six files against the pinned native Linux kernel/exfatprogs oracle,
including names, size and content. Do not assert POSIX permissions or nanosecond
timestamp semantics on exFAT. Test invalid boot signature, truncated volume,
write-mode denial and source preservation on disposable copies only.
Re-run APFS proof using the expanded isolated lock, separate feature selections.
No production dependency, writer, raw-device access, release or qualification.

## NoFatChain correction experiment

[Original native failure](https://github.com/edithatogo/dioryx/actions/runs/46197869621):
the genuine native exFAT directory has NoFatChain set and FAT[6]=FREE. The
hosted reader at v0.5.4 discards that directory's Stream Extension on both
listing and file resolution. Do not repair the fixture to accommodate it.
`prepare_fstool.py` applies a narrowly scoped deterministic source patch to
an exact checksum-pinned published crate in the runner's disposable directory.
The original MIT license remains intact; upstream
https://github.com/KarpelesLab/fstool/tree/1a1bd0272e7e76997f8023a5414f590242683e60.
The patch replaces duplicate read traversal with one directory reader retaining
NoFatChain, DataLength and ValidDataLength; the root still follows its FAT.
Reject inconsistent geometry and short directory streams. No writer code is
changed or enabled. The runner checks that the temporary Cargo resolution
changes only the fstool source identity and then builds with --locked --offline.
No publication, upstream submission or production admission is implied.

## Strict GPT controlled evaluation

Track 001/p3. Upstream gptman =3.1.1, default features disabled, exact
registry lock obtained from RED run 46261213846 (missing adapter; also
corrected upstream protective MBR test helper signature). The strict wrapper
uses the existing shared bounded cursor. Both upstream header and partition
CRC validation, exact raw table equality, protective MBR, reciprocal LBAs,
checked array geometry, unique partition GUIDs, nonoverlap and usable bounds
are required. It preserves the entire 72-byte raw partition name field.
Controlled scope: 512-byte sectors, revision 1, 128-byte entries, up to 4096
entries, conventional primary and backup placement. No fallback, repair or
device access. Initial locked structural tests, build and Clippy succeeded
in run 46261767108 on `d756058e198d4a27135ea5bc7cac7183f07aa589`. Additional CRC-valid invalid-layout
regressions and native original/mixed-partition oracle comparisons are
required on the current head. Existing dependency policy must pass on the
expanded isolated lock; source/unsafe review remains necessary for admission.
No new production dependency or production GPT/profile acceptance.

[Native GREEN 46261979744](https://github.com/edithatogo/dioryx/actions/runs/46261979744) on `2dc3eeb1bb4519c8d138bd95d071ea3a2a984caa`: four structural tests, Clippy, native raw APFS geometry (LBA 40, 524208 sectors), mixed GPT derivative SHA-256 `1b9a3761c77b43c9a2a5b15763693ec058d885469998a41df64de1266d475962` and both native decoded-file oracles matched. Wrong selections rejected and original/derivative hashes preserved. Candidate graph policy passed using root deny.toml; isolated lock SHA-256 `b43c290c6296d44691791768bc67b41d10c7a76c2faeddd64a35fa068b01ca6f`; review 7255789262 clean. This is controlled scope, no native admission. Reconcile receiving main after #23.
