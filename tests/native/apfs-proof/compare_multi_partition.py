"""Controlled multi-partition derivative; native GPT tool is the discovery oracle.

Only a scratch regular file made from independently pinned native archive bytes
is used. Never accepts a device or user destination path. No GPT backend claim.
"""
import hashlib
import io
import json
import os
import subprocess
import sys
import tempfile
import zipfile
from pathlib import Path

from compare import ROOT, digest
from compare_features import execute
from candidate_archive import read_archive, verify_candidate

SECTOR = 512
APFS_TYPE = '7C3457EF-0000-11AA-AA11-00306543ECAC'
EXFAT_TYPE = 'EBD0A0A2-B9E5-4433-87C0-68B6B72699C7'


def native_tool(args):
    result = subprocess.run(args, check=True, capture_output=True, text=True, timeout=30)
    return result.stdout


def copy_range(source, destination, start, offset, length):
    source.seek(start)
    destination.seek(offset)
    while length:
        data = source.read(min(length, 1024 * 1024))
        if not data:
            raise ValueError('Truncated native source')
        destination.write(data)
        length -= len(data)


def run(apfs_path, exfat_path, apfs_binary, exfat_binary, gpt_binary=None):
    pins = json.loads((ROOT / 'tests/fixtures/candidate-pins.json').read_text())['candidates']
    apfs_data, exfat_data = read_archive(apfs_path), read_archive(exfat_path)
    verify_candidate(apfs_data, pins['apfs-compressed'])
    verify_candidate(exfat_data, pins['exfat-fragmented'])
    with (zipfile.ZipFile(io.BytesIO(apfs_data)) as apfs_zip,
          zipfile.ZipFile(io.BytesIO(exfat_data)) as exfat_zip,
          tempfile.TemporaryDirectory(prefix='dioryx-gpt-') as directory):
        geometry = json.loads(apfs_zip.read('raw-gpt-geometry.json'))
        if geometry['sector_size'] != SECTOR or geometry['partition_bytes'] % SECTOR:
            raise ValueError('Unsupported controlled geometry')
        apfs_size = geometry['partition_bytes'] // SECTOR
        exfat_size = exfat_zip.getinfo('exfat.img').file_size // SECTOR
        parts = [(2048, apfs_size, APFS_TYPE), (528384, exfat_size, EXFAT_TYPE)]
        if parts[0][0] + parts[0][1] > parts[1][0] or parts[1][0] + parts[1][1] >= 1048543:
            raise ValueError('Unexpected controlled partition bounds')
        image = Path(directory) / 'multi.img'
        with image.open('xb') as stream:
            stream.truncate(512 * 1024 * 1024)
        cmd = ['sgdisk', '--clear', '--set-alignment=1']
        for i, (start, count, kind) in enumerate(parts, 1):
            cmd += [f'--new={i}:{start}:{start + count - 1}', f'--typecode={i}:{kind}']
        native_tool(cmd + [str(image)])
        with image.open('r+b') as destination, apfs_zip.open('apfs-raw.cdr') as apfs, exfat_zip.open('exfat.img') as exfat:
            copy_range(apfs, destination, geometry['partition_start_bytes'], parts[0][0] * SECTOR, parts[0][1] * SECTOR)
            copy_range(exfat, destination, 0, parts[1][0] * SECTOR, parts[1][1] * SECTOR)
            destination.flush()
            os.fsync(destination.fileno())
        checker = native_tool(['sgdisk', '--verify', str(image)])
        if 'No problems found' not in checker:
            raise ValueError('Native GPT verification did not establish a clean layout')
        table = json.loads(native_tool(['sfdisk', '--json', str(image)]))['partitiontable']
        if table['label'] != 'gpt' or table['sectorsize'] != SECTOR:
            raise ValueError('Native discovery did not identify GPT geometry')
        observed = [(p['start'], p['size'], p['type'].upper()) for p in table['partitions']]
        if observed != parts:
            raise ValueError('Native discovery differs from the intended derivative layout')
        before = digest(image)
        image.chmod(0o444)
        try:
            if gpt_binary is not None:
                from compare_gpt import check
                checked = check(gpt_binary, image, [(i, *part) for i, part in enumerate(observed, 1)])
                observed = [part[1:] for part in checked]
            # Native oracle checks the selected bounded slices; no first-partition fallback.
            apfs = execute(apfs_binary, 'feature-compressed', image,
                           [str(observed[0][0]*SECTOR), str(observed[0][1]*SECTOR)],
                           json.loads(apfs_zip.read('apfs-raw.cdr-compression.json')),
                           'apfs-compressed')
            exfat = execute(exfat_binary, 'feature-fragmented', image,
                            [str(observed[1][0]*SECTOR), str(observed[1][1]*SECTOR)],
                            json.loads(exfat_zip.read('fragmented-oracle.json')), 'exfat-fragmented')
            denials = []
            for binary, mode, start, length, label in (
                (apfs_binary, 'feature-compressed', observed[1][0]*SECTOR, observed[1][1]*SECTOR, 'APFS wrong partition'),
                (exfat_binary, 'feature-fragmented', observed[0][0]*SECTOR, observed[0][1]*SECTOR, 'exFAT wrong partition'),
                (exfat_binary, 'feature-fragmented', image.stat().st_size, SECTOR, 'out of bounds'),
            ):
                denied = subprocess.run([str(binary.resolve()), mode, str(image), str(start), str(length)],
                                        capture_output=True, text=True, timeout=60)
                if denied.returncode != 1 or denied.stdout:
                    raise ValueError(f'{label}: expected clean failure')
                denials.append({'case': label, 'diagnostic': denied.stderr[:1024].strip()})
        finally:
            if digest(image) != before:
                raise ValueError('Multi-partition derivative changed during reader execution')
        return {'status': 'controlled_experiment_only', 'derivative_sha256': before,
                'source_archives': [hashlib.sha256(apfs_data).hexdigest(), hashlib.sha256(exfat_data).hexdigest()],
                'partition_oracle': observed, 'sector_size': SECTOR,
                'observations': [apfs, exfat], 'rejected_selections': denials, 'source_unchanged': True,
                'discovery': ('strict candidate compared with native sfdisk JSON' if gpt_binary is not None
                              else 'native sfdisk JSON; not a production GPT parser')}


if __name__ == '__main__':
    print(json.dumps(run(*(Path(arg) for arg in sys.argv[1:])), indent=2))
