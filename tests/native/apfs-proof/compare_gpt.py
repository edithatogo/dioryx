"""Compare strict GPT candidate output with the native discovery oracle."""
import io
import json
import shutil
import subprocess
import sys
import tempfile
import uuid
import zipfile
from pathlib import Path

from compare import ROOT, digest
from candidate_archive import read_archive, verify_candidate


def check(binary, image, expected):
    before = digest(image)
    try:
        result = subprocess.run([str(binary.resolve()), str(image)], check=True,
                                capture_output=True, text=True, timeout=60)
        actual = []
        for line in result.stdout.splitlines():
            index, start, sectors, kind, raw_name = line.split('\t')
            name = bytes.fromhex(raw_name)
            if len(name) != 72:
                raise ValueError('Raw GPT name field not retained')
            actual.append((int(index), int(start), int(sectors),
                           str(uuid.UUID(bytes_le=bytes.fromhex(kind))).upper()))
        if actual != expected:
            raise ValueError(f'GPT candidate differs from native oracle: {actual!r} vs {expected!r}')
        return actual
    finally:
        if digest(image) != before:
            raise ValueError('GPT candidate modified input')


def original(archive_path, binary):
    pin = json.loads((ROOT / 'tests/fixtures/candidate-pins.json').read_text())['candidates']['apfs-compressed']
    data = read_archive(archive_path)
    verify_candidate(data, pin)
    with zipfile.ZipFile(io.BytesIO(data)) as archive, tempfile.TemporaryDirectory() as directory:
        image = Path(directory) / 'apfs-raw.cdr'
        with archive.open('apfs-raw.cdr') as source, image.open('xb') as destination:
            shutil.copyfileobj(source, destination, length=1024 * 1024)
        expected_sha = pin['images']['apfs-raw.cdr']['fixture_sha256']
        if digest(image) != expected_sha:
            raise ValueError('Raw native image digest mismatch')
        geometry = json.loads(archive.read('raw-gpt-geometry.json'))
        if geometry['sector_size'] != 512:
            raise ValueError('Unexpected native geometry')
        image.chmod(0o444)
        observed = check(binary, image, [(1, geometry['partition_start_bytes'] // 512,
                                         geometry['partition_bytes'] // 512,
                                         '7C3457EF-0000-11AA-AA11-00306543ECAC')])
        print(json.dumps({'status': 'controlled_experiment_only', 'fixture_sha256': expected_sha,
                          'native_geometry_match': observed, 'source_unchanged': True}))


if __name__ == '__main__':
    original(Path(sys.argv[1]), Path(sys.argv[2]))
