"""Run a pinned, controlled APFS experiment; no native admission or extraction."""
import argparse
import hashlib
import io
import json
import shutil
import subprocess
import sys
import tempfile
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / 'tests' / 'conformance'))
from candidate_archive import read_archive, verify_candidate


def digest(path):
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def compare(stdout, oracle, *, metadata=True):
    expected = {item['os_name_hex']: item for item in oracle}
    actual = {}
    for line in stdout.splitlines():
        name, size, mode, mtime, payload = line.split('\t')
        if name not in expected or name in actual:
            raise ValueError('Unexpected/duplicate native directory entry')
        data = bytes.fromhex(payload)
        ref = expected[name]
        if (int(size) != len(data) or len(data) != ref['size']
                or hashlib.sha256(data).hexdigest() != ref['sha256']
                or (metadata and (int(mode) & 0o7777 != ref['os_mode'] & 0o7777
                                  or int(mtime) != ref['os_mtime_ns']))
                or (not metadata and (mode != '-' or mtime != '-'))):
            raise ValueError(f'Native content or metadata mismatch: {ref["name"]}')
        actual[name] = {'name': ref['name'], 'size': len(data),
                        'sha256': ref['sha256']}
        if metadata:
            actual[name].update(mtime_ns=int(mtime), permissions=int(mode) & 0o7777)
    if set(actual) != set(expected) or len(actual) != 6:
        raise ValueError('Native directory inventory mismatch')
    return list(actual.values())


def reject_variant(args, image, label, change):
    """Mutate only a separately created regular-file derivative."""
    variant = image.with_name(label + '.cdr')
    shutil.copyfile(image, variant)
    variant.chmod(0o600)
    with variant.open('r+b') as stream:
        change(stream)
    before = digest(variant)
    variant.chmod(0o444)
    try:
        result = subprocess.run([args[0], args[1], str(variant), *args[3:]],
                                capture_output=True, text=True, timeout=60)
        if result.returncode != 1 or result.stdout:
            raise ValueError(f'{label}: expected a clean nonzero rejection without partial output; '
                             f'got {result.returncode}')
        return {'case': label, 'sha256': before, 'exit_code': result.returncode,
                'diagnostic': result.stderr[:1024].strip()}
    finally:
        if digest(variant) != before:
            raise ValueError(f'{label}: derivative changed during read')


def run(archive_path, binary):
    pin = json.loads((ROOT / 'tests/fixtures/candidate-pins.json').read_text())['candidates']['apfs-expanded']
    data = read_archive(archive_path)
    verify_candidate(data, pin)
    image_pin = pin['images']['apfs-raw.cdr']
    with zipfile.ZipFile(io.BytesIO(data)) as archive:
        geometry = json.loads(archive.read('raw-gpt-geometry.json'))
        if geometry != {'image_bytes': 268435456, 'partition_bytes': 268394496,
                        'partition_start_bytes': 20480, 'sector_size': 512}:
            raise ValueError('Unexpected native geometry')
        oracle = json.loads(archive.read(image_pin['oracle_member']))
        with tempfile.TemporaryDirectory(prefix='dioryx-proof-') as directory:
            image = Path(directory) / 'apfs-raw.cdr'
            with archive.open('apfs-raw.cdr') as source, image.open('xb') as destination:
                shutil.copyfileobj(source, destination, length=1024 * 1024)
            if digest(image) != image_pin['fixture_sha256']:
                raise ValueError('Image changed before execution')
            image.chmod(0o444)
            args = [str(binary.resolve()), 'live-uncompressed', str(image),
                    str(geometry['partition_start_bytes']), str(geometry['partition_bytes'])]
            try:
                result = subprocess.run(args, capture_output=True, text=True, timeout=60)
                if result.returncode:
                    raise ValueError(f'Native reader exit {result.returncode}: {result.stderr[:2048].strip()}')
                observations = compare(result.stdout, oracle)
                denied = subprocess.run([args[0], 'snapshot', str(image), *args[3:]],
                                        capture_output=True, text=True, timeout=10)
                if denied.returncode != 1 or denied.stdout:
                    raise ValueError('Unsupported snapshot request was not rejected cleanly')

                def corrupt_nxsb(stream):
                    stream.seek(geometry['partition_start_bytes'] + 32)
                    stream.write(b'BAD!')

                def truncate_partition(stream):
                    stream.truncate(geometry['partition_start_bytes'] + geometry['partition_bytes'] - 512)

                rejections = [
                    reject_variant(args, image, 'bad-nxsb-magic', corrupt_nxsb),
                    reject_variant(args, image, 'truncated-partition', truncate_partition),
                ]
            finally:
                if digest(image) != image_pin['fixture_sha256']:
                    raise ValueError('Source changed during experiment')
            return {'status': 'controlled_experiment_only', 'fixture_sha256': image_pin['fixture_sha256'],
                    'oracle_sha256': image_pin['oracle_sha256'], 'files': observations,
                    'snapshot_request_rejected': True, 'source_unchanged': True,
                    'controlled_rejections': rejections}


def run_exfat(archive_path, binary):
    pin = json.loads((ROOT / 'tests/fixtures/candidate-pins.json').read_text())['candidates']['exfat-expanded']
    data = read_archive(archive_path)
    verify_candidate(data, pin)
    image_pin = pin['images']['exfat.img']
    with zipfile.ZipFile(io.BytesIO(data)) as archive:
        oracle = json.loads(archive.read(image_pin['oracle_member']))
        with tempfile.TemporaryDirectory(prefix='dioryx-exfat-proof-') as directory:
            image = Path(directory) / 'exfat.img'
            with archive.open('exfat.img') as source, image.open('xb') as destination:
                shutil.copyfileobj(source, destination, length=1024 * 1024)
            if digest(image) != image_pin['fixture_sha256']:
                raise ValueError('Image changed before execution')
            image.chmod(0o444)
            args = [str(binary.resolve()), 'read-only', str(image)]
            try:
                result = subprocess.run(args, capture_output=True, text=True, timeout=60)
                if result.returncode:
                    raise ValueError(f'Native reader exit {result.returncode}: {result.stderr[:2048].strip()}')
                observations = compare(result.stdout, oracle, metadata=False)
                denied = subprocess.run([args[0], 'write', str(image)], capture_output=True,
                                        text=True, timeout=10)
                if denied.returncode != 1 or denied.stdout:
                    raise ValueError('Unsupported write request was not rejected cleanly')

                def corrupt_boot(stream):
                    stream.seek(3)
                    stream.write(b'BADFS   ')

                def truncate_volume(stream):
                    stream.truncate(image.stat().st_size - 512)

                rejections = [
                    reject_variant(args, image, 'bad-exfat-boot', corrupt_boot),
                    reject_variant(args, image, 'truncated-exfat', truncate_volume),
                ]
            finally:
                if digest(image) != image_pin['fixture_sha256']:
                    raise ValueError('Source changed during experiment')
            return {'status': 'controlled_experiment_only', 'filesystem': 'exfat',
                    'fixture_sha256': image_pin['fixture_sha256'],
                    'oracle_sha256': image_pin['oracle_sha256'], 'files': observations,
                    'metadata_scope': 'names, lengths, contents only; timestamps and POSIX permissions not compared',
                    'write_request_rejected': True, 'source_unchanged': True,
                    'controlled_rejections': rejections}


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('archive', type=Path)
    parser.add_argument('binary', type=Path)
    parser.add_argument('--kind', choices=('apfs', 'exfat'), default='apfs')
    args = parser.parse_args()
    runner = run if args.kind == 'apfs' else run_exfat
    print(json.dumps(runner(args.archive, args.binary), indent=2, ensure_ascii=True))
