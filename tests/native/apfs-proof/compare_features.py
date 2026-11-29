"""Compare pinned native extended-feature candidates; not production admission."""
import hashlib
import io
import json
import shutil
import struct
import subprocess
import sys
import tempfile
import zipfile
from pathlib import Path

from compare import ROOT, digest, reject_variant
from candidate_archive import read_archive, verify_candidate


def execute(binary, mode, image, tail, oracle, feature):
    result = subprocess.run([str(binary.resolve()), mode, str(image), *tail],
                            capture_output=True, text=True, timeout=60)
    if result.returncode != 0:
        raise ValueError(f'{feature}: reader exited {result.returncode}: {result.stderr[:1024].strip()}')
    # One line, one named file, no output interpreted as successful emptiness.
    lines = result.stdout.splitlines()
    if len(lines) != 1:
        raise ValueError(f'{feature}: expected one complete observation')
    name, size, mode, mtime, data = lines[0].split('\t')
    payload = bytes.fromhex(data)
    if (bytes.fromhex(name).decode('utf-8') != oracle['name']
            or int(size) != oracle['size'] or len(payload) != oracle['size']
            or hashlib.sha256(payload).hexdigest() != oracle['sha256']):
        raise ValueError(f'{feature}: native decoded content mismatch')
    if feature == 'apfs-compressed':
        if int(mode) & 0o7777 != oracle['os_mode'] & 0o7777 or int(mtime) != oracle['os_mtime_ns']:
            raise ValueError('APFS compressed metadata mismatch')
    elif mode != '-' or mtime != '-':
        raise ValueError('exFAT unsupported metadata must not be fabricated')
    return {'name': oracle['name'], 'size': len(payload), 'sha256': oracle['sha256']}


def run(kind, archive_path, binary):
    pin = json.loads((ROOT / 'tests/fixtures/candidate-pins.json').read_text())['candidates'][kind]
    data = read_archive(archive_path)
    verify_candidate(data, pin)
    apfs = kind == 'apfs-compressed'
    member = 'apfs-raw.cdr' if apfs else 'exfat.img'
    expected = pin['images'][member]['fixture_sha256']
    with zipfile.ZipFile(io.BytesIO(data)) as archive:
        oracle = json.loads(archive.read('apfs-raw.cdr-compression.json' if apfs else 'fragmented-oracle.json'))
        if apfs:
            geometry = json.loads(archive.read('raw-gpt-geometry.json'))
            if geometry['sector_size'] != 512:
                raise ValueError('unexpected native sector size')
            tail = [str(geometry['partition_start_bytes']), str(geometry['partition_bytes'])]
            if not oracle['flags'] & 32 or oracle['codec'] != 8:
                raise ValueError('missing native codec-8 evidence')
        else:
            layout = json.loads(archive.read('fragmented-layout.json'))
            chain = layout['clusters']
            if (len(chain) != 8 or len(set(chain)) != 8
                    or not any(b != a + 1 for a, b in zip(chain, chain[1:]))
                    or layout['sha256'] != oracle['sha256']):
                raise ValueError('missing verified fragmentation')
            tail = []
        with tempfile.TemporaryDirectory(prefix='dioryx-feature-') as directory:
            image = Path(directory) / member
            with archive.open(member) as source, image.open('xb') as destination:
                shutil.copyfileobj(source, destination, length=1024 * 1024)
            if digest(image) != expected:
                raise ValueError('extracted candidate mismatch')
            image.chmod(0o444)
            try:
                observation = execute(binary, 'feature-compressed' if apfs else 'feature-fragmented',
                                      image, tail, oracle, kind)
                # The ordinary streaming API must not silently return an empty compressed file.
                if apfs:
                    denied = subprocess.run([str(binary.resolve()), 'feature-stream-compressed',
                                             str(image), *tail], capture_output=True, text=True, timeout=60)
                    if denied.returncode != 1 or denied.stdout or 'compressed streaming unsupported' not in denied.stderr:
                        raise ValueError('compressed streaming did not produce the expected explicit rejection')
                else:
                    # Mutate only disposable native-derived copies; retain the
                    # independent known allocation and require an actual error.
                    with image.open('rb') as stream:
                        boot = stream.read(512)
                        fat_offset = struct.unpack_from('<I', boot, 80)[0] * 512
                        for first, second in zip(chain, chain[1:]):
                            stream.seek(fat_offset + first * 4)
                            if struct.unpack('<I', stream.read(4))[0] != second:
                                raise ValueError('FAT allocation disagrees with pinned layout')
                    args = [str(binary.resolve()), 'feature-fragmented', str(image)]

                    def link(cluster, value):
                        def change(stream):
                            stream.seek(fat_offset + cluster * 4)
                            stream.write(struct.pack('<I', value))
                        return change

                    rejections = [
                        reject_variant(args, image, 'fragment-short-chain', link(chain[0], 0xffffffff)),
                        reject_variant(args, image, 'fragment-cycle-chain', link(chain[1], chain[0])),
                    ]
                    observation['malformed_chain_rejections'] = rejections
            finally:
                if digest(image) != expected:
                    raise ValueError('extended source changed')
    return {'status': 'controlled_experiment_only', 'feature': kind,
            'fixture_sha256': expected, 'observation': observation, 'source_unchanged': True}


if __name__ == '__main__':
    kind, archive, binary = sys.argv[1:]
    if kind not in ('apfs-compressed', 'exfat-fragmented'):
        raise SystemExit('unexpected feature')
    print(json.dumps(run(kind, Path(archive), Path(binary)), indent=2))
