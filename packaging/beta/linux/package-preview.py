#!/usr/bin/env python3
"""Stage a Linux preview from the verified Jammy binary; never publishes."""
import argparse
import hashlib
import io
import json
from pathlib import Path
import tarfile
import zipfile

BASE_SHA = 'bdecaf0db1b02de22c2b5b41b2e30bbde53ececc2402163de5915a1b4af51fb8'
BIN_SHA = '60cb82f159d1d3a830c057221d60da44d86f3e2da6130e2d2fca45840d68cb1c'
SOURCE_SHA = 'ddc5aa0b05fbc19cb247e51fd131a75f02204c411463ac5221baacf02f6b7356'
STEM = 'pcds-enhanced-qa-tpc2.208-steam27285103-gb8ea0605242a-linux-x86_64'
ZIP = 'pcds-enhanced-linux-x86_64-tpc2.208-steam27285103-gb8ea0605242a-preview-candidate.zip'
SOURCE = 'pcds-enhanced-source-b8ea0605242a.tar.gz'


def digest(data):
    return hashlib.sha256(data).hexdigest()


def must_match(data, expected, what):
    if digest(data) != expected:
        raise SystemExit(f'SHA-256 check failed: {what}')


def main():
    arg = argparse.ArgumentParser(description=__doc__)
    arg.add_argument('verified_jammy_zip', type=Path)
    arg.add_argument('output_dir', type=Path, help='a new directory')
    args = arg.parse_args()
    base = args.verified_jammy_zip.read_bytes()
    must_match(base, BASE_SHA, args.verified_jammy_zip)
    with zipfile.ZipFile(io.BytesIO(base)) as z:
        artifact = z.read(STEM + '.tar.gz')
        source = z.read(STEM + '-source.tar.gz')
    must_match(source, SOURCE_SHA, SOURCE)
    base_files = ('pcds', 'prepare-steam-api.sh', 'web/index.html', 'LICENSE',
                  'THIRD_PARTY_LICENSES', 'STEAMWORKS-LINKING-EXCEPTION.txt', 'BUILD-INFO.json')
    with tarfile.open(fileobj=io.BytesIO(artifact), mode='r:gz') as t:
        files = {}
        for name in base_files:
            member = t.getmember(STEM + '/' + name)
            if not member.isfile():
                raise SystemExit(f'Not a regular package file: {name}')
            stream = t.extractfile(member)
            if stream is None:
                raise SystemExit(f'Missing package file: {name}')
            with stream:
                files[name] = stream.read()
    must_match(files['pcds'], BIN_SHA, 'pcds')
    info = json.loads(files['BUILD-INFO.json'])
    info['kind'] = 'Linux preview candidate; not published by this script'
    info['matching_source_archive'] = SOURCE
    info['verified_game_builds'] = [{
        'version': '2.208', 'steam_build': 27285103,
        'verified': ['game table extraction', 'imported world start',
                     'systemd service start', 'Steam invite issuance'],
        'not_verified': ['exact-build stock client rejoin with a persisted marker',
                         'service running after host reboot'],
    }]
    files['BUILD-INFO.json'] = (json.dumps(info, indent=2) + '\n').encode()
    here = Path(__file__).resolve().parent
    for name in ('pcds-setup.sh', 'pcds-install-service.sh', 'START-HERE.de.txt', 'PREVIEW.md'):
        files[name] = (here / name).read_bytes()
    for name in ('INSTALL.md', 'INSTALL.de.md'):
        files[name] = (here.parents[2] / name).read_bytes()
    # Sources and checksum manifest are separate release files, not nested in the user's ZIP.
    out = args.output_dir
    out.mkdir()
    with zipfile.ZipFile(out / ZIP, 'x', compression=zipfile.ZIP_DEFLATED) as z:
        for name, data in sorted(files.items()):
            entry = zipfile.ZipInfo(name, date_time=(2026, 12, 15, 0, 0, 0))
            entry.create_system = 3
            mode = 0o755 if name == 'pcds' or name.endswith('.sh') else 0o644
            entry.external_attr = (0o100000 | mode) << 16
            z.writestr(entry, data, compress_type=zipfile.ZIP_DEFLATED)
    (out / SOURCE).write_bytes(source)
    (out / 'SHA256SUMS').write_text(''.join(f'{digest((out / f).read_bytes())}  {f}\n' for f in (ZIP, SOURCE)), encoding='ascii')
    print(out)


if __name__ == '__main__':
    main()
