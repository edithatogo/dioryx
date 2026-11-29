# Native feature candidates (Track 006/p1)

Independent hosted lanes for compressed APFS and an actual fragmented exFAT
file. Snapshot acquisition remains a separate, explicitly blocked experiment. Reuse the existing disposable-image generator and
baseline expanded oracle. Compression requires native UF_COMPRESSED, hidden
decmpfs header and decoded file equality, not just success of ditto.
The held snapshot experiment must target a verified disposable hdiutil mount,
with independently observed earlier versus live content. It did not succeed. Every retained master/copy is hashed
before and after native checking. The Linux fixture interleaves fsynced writes
with blocker files; both native file readback and a bounded independent
root-file allocation check must demonstrate a noncontiguous FAT chain and
matching content. No claim follows if a native job fails.

The narrow raw allocation check is an oracle for one generated regular image,
not an alternate exFAT backend. All integrated acquisition work is confined to GitHub-hosted scratch fixtures. No user devices, public binary publication,
filesystem engine admission, or native feature qualification. Original masters
remain private candidate artifacts, and exact pins/rights/acceptance follow
successful acquisition. Controlled reader and two-partition derivative results are recorded below; production admission remains a later gate.

## Acquisition receipt — 2026-11-29

Source: `13c65c06498ab6252c84ea3acd6067183e95f7a7`; [native run 46202632720](https://github.com/edithatogo/dioryx/actions/runs/46202632720) has **mixed results / overall failure**. Linux fragmented exFAT job 141158073015 and macOS compressed APFS job 141158072862 succeeded. macOS snapshot job 141158073062 failed at `fs_snapshot_create` with EPERM on a verified disposable mount; no successful snapshot artifact exists. Retain that gate, do not bypass host entitlement restrictions. [Initial receiving G 46202636692](https://github.com/edithatogo/dioryx/actions/runs/46202636692) passed; it does not supersede the native failure.

Both successful archives were downloaded, independently verified against archive and all manifest member digests (30 APFS + 15 exFAT), and copied to local checksum-addressed scratch storage without replacing existing bytes. Their archive, manifest, image and base oracle pins are recorded in `candidate-pins.json`. Supplemental feature oracles are bound by the pinned manifests:

- APFS artifact 15286053005: 110592 decoded bytes of `compressed.bin`, SHA-256 `cdb702a6337849dabe68cb8fec5cda16aac0d8d2b2051a153ab9cfcb589874f2`; native flags 32 (UF_COMPRESSED), decmpfs codec 8, header `66706d630800000000b0010000000000`, hidden attribute digest `a53a1ef10d8477263797171ee8fdc7cbf4e18da7e0d4bdca0f8f8b138c36936a`. Three image compression oracle JSON members and create-compression.json SHA-256 `1dfb956794998dcda200bb593fab96d20d2effb320c980375a8a8312e659e6f4`. Native readback/checker and master/copy preservation passed.
- exFAT artifact 15285843736: 32768 bytes of `fragmented.bin`, SHA-256 `5653a0fe4088b21c2d630fde39b697b8b2462c6163d98e2b5ea7754ba55bd79d`; explicit FAT chain [14,16,18,20,22,24,26,28], stream flags 1, sectors 512 and clusters 4096. `fragmented-oracle.json` SHA-256 `e8597bbe7e2af6783a68711bf2aa9c78855a798bfb2aae2589825231ab9302c0`; `fragmented-layout.json` SHA-256 `aab4b27d1e242706c79ac21490eaa40d59b4c91cd67fec04811de33eb5cd6f0a`. Native readback/checker, independent allocation readback and source preservation passed.

Actions retention expires 2026-12-28 23:39 UTC for both artifacts. Local scratch is not a durable private remote store. No fixture rights, durable-store, production reader, snapshot, or profile admission decision follows. The complete snapshot lane remains blocked; subsequent code must execute parser-level feature tests rather than promote these acquisition receipts.

## Controlled extended reader execution

The exact [RED run 46214912477](https://github.com/edithatogo/dioryx/actions/runs/46214912477)
on `c99b42f8a2ba1d7491005fb055ecb8fe86e953a8` passed the baseline
native comparisons but failed the extended compression request because the
original binary lacked the feature mode.

[GREEN 46215069104](https://github.com/edithatogo/dioryx/actions/runs/46215069104)
on `162037de7c2d27bd11f738f1a7a44ce20c382f5b` passed both baseline native readers and the two actual extended
feature comparisons on hosted Linux. APFS codec 8 decoded 110592 bytes with
SHA-256 `cdb702a6337849dabe68cb8fec5cda16aac0d8d2b2051a153ab9cfcb589874f2`,
permissions/mtime matched, and the upstream compressed-stream API rejected
rather than returning an empty file. Patched fstool read all 32768 bytes of
the independently established fragmented allocation, SHA-256
`5653a0fe4088b21c2d630fde39b697b8b2462c6163d98e2b5ea7754ba55bd79d`.
All original image hashes remained unchanged. The experiments use fixed
controlled paths, output bounds, process memory/time limits and the exact
pinned archives; they are not hostile-image protection or production feature
admission. Snapshot acquisition remains EPERM, deeper directory traversal,
multiple partitions, generalized metadata and malformed feature cases remain
open. No production dependency or writer enabled.

## Scoped integration — snapshot remains blocked

To integrate the successful compression and fragmentation increment without treating the failed snapshot gate as a pass, the original full experimental tree is retained at [a2282d6](https://github.com/edithatogo/dioryx/tree/a2282d6f69dcdf6688a6450a74ea1ed73a98af23) on `fixture/track006-snapshot-held-20261129`. Its failed macOS snapshot receipt above remains binding. The unqualified snapshot creation/mount implementation is excluded from this receiving increment; the generator rejects that profile rather than silently claiming success. Do not run the held experiment on an unapproved host or infer snapshot support from the live-tree reader. Track 006/p1 and all qualification profiles remain unaccepted.

[Controlled native proof 46216277427](https://github.com/edithatogo/dioryx/actions/runs/46216277427) at `a2282d6f69dcdf6688a6450a74ea1ed73a98af23` passed the compressed APFS and fragmented exFAT oracle checks using the shared cursor, malformed short/cyclic FAT chain rejection, native-verified two-partition derivative reads (APFS LBA 2048/524208 sectors, exFAT LBA 528384/262144 sectors, 512-byte sectors), wrong/out-of-bounds partition rejection and unchanged source hashes. General Dioryx GPT discovery is not established. Exact isolated original registry graph assurance passed at the same head against the unchanged root policy; fstool patch provenance is separate. Final receiving G, review and the now-scoped native acquisition/consumer checks must pass on the new tree. New generated artifacts are candidates only; existing independent pins must not be replaced by regenerated ones.

[Scoped native acquisition 46259978870](https://github.com/edithatogo/dioryx/actions/runs/46259978870) on `95db8aa1469550a50a0e1d7768a0f9872c42182f` succeeded for both compression and fragmentation after excluding unqualified snapshot implementation. This receipt is not an admission of those new image bytes; the previously pinned native candidates remain the reader inputs. Extend the reader workflow's path filter to re-execute the pinned comparisons when fixture input/generator/oracle source changes. No new workflow or dependency.
