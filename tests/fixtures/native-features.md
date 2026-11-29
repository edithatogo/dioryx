# Native feature candidates (Track 006/p1)

Independent hosted lanes for compressed and snapshot-bearing APFS, and an actual
fragmented exFAT file. Reuse the existing disposable-image generator and
baseline expanded oracle. Compression requires native UF_COMPRESSED, hidden
decmpfs header and decoded file equality, not just success of ditto.
Snapshot creation targets only the verified new disposable hdiutil mount; the
known live content changes after creation, and a separately mounted read-only
snapshot must supply the earlier content. Every retained master/copy is hashed
before and after native checking. The Linux fixture interleaves fsynced writes
with blocker files; both native file readback and a bounded independent
root-file allocation check must demonstrate a noncontiguous FAT chain and
matching content. No claim follows if a native job fails.

The narrow raw allocation check is an oracle for one generated regular image,
not an alternate exFAT backend. All image and snapshot work is confined to
GitHub-hosted scratch fixtures. No user devices, public binary publication,
filesystem engine admission, or native feature qualification. Original masters
remain private candidate artifacts, and exact pins/rights/acceptance follow
successful acquisition. Multiple GPT partitions and parser-level support for
these features remain later gates.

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
