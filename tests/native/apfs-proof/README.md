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
