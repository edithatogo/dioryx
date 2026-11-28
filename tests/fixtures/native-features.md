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
