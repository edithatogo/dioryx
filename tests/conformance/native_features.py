"""Independent checks for native, disposable feature fixtures; not a backend."""
import ctypes
import hashlib
import json
import os
import stat
import struct
import sys
from pathlib import Path

SNAPSHOT = b'dioryx-before'
BEFORE = b'before snapshot\n'
AFTER = b'after snapshot\n'
COMPRESSED = b'Dioryx compression fixture\n' * 4096
FRAGMENTS = tuple(bytes([i + 1]) * 4096 for i in range(8))
FRAGMENTED = b''.join(FRAGMENTS)


def fat_chain(start, cluster_count, expected, lookup):
    result = []
    seen = set()
    cluster = start
    while 2 <= cluster < cluster_count + 2 and cluster not in seen and len(result) < 128:
        seen.add(cluster)
        result.append(cluster)
        cluster = lookup(cluster)
        if cluster == 0xffffffff:
            if expected is not None and len(result) != expected:
                raise ValueError('Unexpected FAT chain length')
            return result
    raise ValueError('Free, cyclic, out-of-range or over-budget FAT chain')


def require_fragmented(chain, expected):
    if (len(chain) != expected or len(set(chain)) != len(chain)
            or not any(b != a + 1 for a, b in zip(chain, chain[1:]))):
        raise ValueError('Native file is not a verified fragmented allocation')
    return chain


def parse_decmpfs(raw, size):
    if len(raw) < 16:
        raise ValueError('Truncated compression header')
    magic, codec, length = struct.unpack_from('<IIQ', raw)
    if magic != 0x636d7066 or codec == 0 or length != size:
        raise ValueError('Compression header differs from native decoded file')
    return codec


def observe_file(path, expected):
    meta = path.lstat()
    if not stat.S_ISREG(meta.st_mode) or meta.st_size != len(expected):
        raise ValueError('Unexpected native feature file')
    with path.open('rb') as stream:
        actual = stream.read(len(expected) + 1)
    if actual != expected:
        raise ValueError('Native feature bytes differ from the known answer')
    return {'name': path.name, 'size': len(actual), 'sha256': hashlib.sha256(actual).hexdigest(),
            'os_mtime_ns': meta.st_mtime_ns, 'os_mode': meta.st_mode}


def populate_fragmented(mount):
    blockers = mount / 'blockers'
    blockers.mkdir()
    with (mount / 'fragmented.bin').open('xb') as target:
        for i, block in enumerate(FRAGMENTS):
            target.write(block)
            target.flush()
            os.fsync(target.fileno())
            with (blockers / f'{i}.bin').open('xb') as blocker:
                blocker.write(b'B' * 4096)
                blocker.flush()
                os.fsync(blocker.fileno())


def fragmented_layout(image):
    """Check only the fixed root-level native fixture allocation, not arbitrary filesystems."""
    meta = image.lstat()
    if not stat.S_ISREG(meta.st_mode) or meta.st_size != 128 * 1024 * 1024:
        raise ValueError('Unexpected exFAT fixture size or type')
    with image.open('rb') as stream:
        def read(offset, size):
            if offset < 0 or size < 0 or offset + size > meta.st_size:
                raise ValueError('Out-of-bounds feature oracle read')
            stream.seek(offset)
            data = stream.read(size)
            if len(data) != size:
                raise ValueError('Truncated feature oracle read')
            return data

        boot = read(0, 512)
        if boot[3:11] != b'EXFAT   ' or tuple(boot[108:111]) != (9, 3, 1):
            raise ValueError('Only the controlled 512/4096/single-FAT fixture is supported')
        volume = struct.unpack_from('<Q', boot, 72)[0] * 512
        fat, fat_len, heap, count, root = struct.unpack_from('<IIIII', boot, 80)
        if (volume != meta.st_size or fat < 24 or fat + fat_len > heap
                or fat_len * 512 < (count + 2) * 4
                or heap * 512 + count * 4096 > volume):
            raise ValueError('Invalid fixture allocation geometry')

        def lookup(cluster):
            return struct.unpack('<I', read(fat * 512 + cluster * 4, 4))[0]

        def block(cluster):
            return read(heap * 512 + (cluster - 2) * 4096, 4096)

        entries = b''.join(block(c) for c in fat_chain(root, count, None, lookup))
        i = 0
        found = []
        while i + 32 <= len(entries):
            entry_type = entries[i]
            if entry_type == 0:
                break
            if entry_type != 0x85:
                i += 32
                continue
            size = (entries[i + 1] + 1) * 32
            record = entries[i:i + size]
            i += size
            if len(record) != size or size < 96 or record[32] != 0xc0:
                raise ValueError('Invalid fixture file entry set')
            checksum = 0
            for index, byte in enumerate(record):
                if index not in (2, 3):
                    checksum = (((checksum >> 1) | ((checksum & 1) << 15)) + byte) & 0xffff
            if checksum != struct.unpack_from('<H', record, 2)[0]:
                raise ValueError('Invalid fixture file set checksum')
            name_length = record[35]
            name_bytes = b''.join(record[j + 2:j + 32] for j in range(64, size, 32)
                                  if record[j] == 0xc1)
            if name_length * 2 > len(name_bytes):
                raise ValueError('Truncated fixture name')
            name = name_bytes[:name_length * 2].decode('utf-16le')
            if name != 'fragmented.bin':
                continue
            flags = record[33]
            valid = struct.unpack_from('<Q', record, 40)[0]
            first = struct.unpack_from('<I', record, 52)[0]
            length = struct.unpack_from('<Q', record, 56)[0]
            if flags != 1 or valid != length or length != len(FRAGMENTED):
                raise ValueError('Fragmented file does not have an explicit FAT chain and known size')
            chain = require_fragmented(fat_chain(first, count, len(FRAGMENTS), lookup), len(FRAGMENTS))
            if b''.join(block(c) for c in chain) != FRAGMENTED:
                raise ValueError('Raw allocation bytes differ from known answer')
            found.append({'flags': flags, 'clusters': chain, 'size': length,
                          'sector_size': 512, 'cluster_size': 4096,
                          'sha256': hashlib.sha256(FRAGMENTED).hexdigest()})
        if len(found) != 1:
            raise ValueError('Expected one fragmented root fixture')
        return found[0]


def snapshot_create(mount):
    if sys.platform != 'darwin' or not os.path.ismount(mount):
        raise ValueError('A native disposable APFS mount is required')
    observe_file(mount / 'features/state.txt', BEFORE)
    libc = ctypes.CDLL(None, use_errno=True)
    fn = libc.fs_snapshot_create
    fn.argtypes = [ctypes.c_int, ctypes.c_char_p, ctypes.c_uint32]
    fn.restype = ctypes.c_int
    fd = os.open(mount, os.O_RDONLY | os.O_DIRECTORY)
    try:
        if fn(fd, SNAPSHOT, 0) != 0:
            code = ctypes.get_errno()
            raise OSError(code, os.strerror(code))
    finally:
        os.close(fd)


def compression_observe(mount):
    path = mount / 'features/compressed.bin'
    result = observe_file(path, COMPRESSED)
    flags = path.stat().st_flags
    if not flags & 0x20:
        raise ValueError('UF_COMPRESSED is absent; ditto alone is not evidence')
    libc = ctypes.CDLL(None, use_errno=True)
    get = libc.getxattr
    get.argtypes = [ctypes.c_char_p, ctypes.c_char_p, ctypes.c_void_p,
                    ctypes.c_size_t, ctypes.c_uint32, ctypes.c_int]
    get.restype = ctypes.c_ssize_t
    args = (os.fsencode(path), b'com.apple.decmpfs')
    length = get(*args, None, 0, 0, 0x20 | 1)
    if not 16 <= length <= 1024 * 1024:
        raise ValueError('Missing or excessive native compression attribute')
    buffer = ctypes.create_string_buffer(length)
    if get(*args, buffer, length, 0, 0x20 | 1) != length:
        raise ValueError('Compression attribute changed during read')
    raw = buffer.raw
    result.update(flags=flags, codec=parse_decmpfs(raw, len(COMPRESSED)),
                  decmpfs_sha256=hashlib.sha256(raw).hexdigest(), decmpfs_header_hex=raw[:16].hex())
    return result


if __name__ == '__main__':
    action, name = sys.argv[1:]
    path = Path(name)
    if action == 'fragment-populate':
        populate_fragmented(path)
    elif action == 'fragment-layout':
        print(json.dumps(fragmented_layout(path), indent=2))
    elif action == 'fragment-observe':
        print(json.dumps(observe_file(path / 'fragmented.bin', FRAGMENTED), indent=2))
    elif action == 'snapshot-before':
        (path / 'features').mkdir()
        (path / 'features/state.txt').write_bytes(BEFORE)
    elif action == 'snapshot-create':
        snapshot_create(path)
    elif action == 'snapshot-after':
        (path / 'features/state.txt').write_bytes(AFTER)
    elif action in ('snapshot-observe-before', 'snapshot-observe-after'):
        print(json.dumps(observe_file(path / 'features/state.txt',
                                     BEFORE if action.endswith('before') else AFTER), indent=2))
    elif action == 'compression-input':
        with path.open('xb') as stream:
            stream.write(COMPRESSED)
    elif action == 'compression-observe':
        print(json.dumps(compression_observe(path), indent=2))
    else:
        raise SystemExit('Unsupported fixture action')
