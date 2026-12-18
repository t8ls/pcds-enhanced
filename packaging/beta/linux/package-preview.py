#!/usr/bin/env python3
"""Stage a Linux 2.210 preview, exact source and checksums; never publish."""
import argparse
import gzip
import hashlib
import json
from pathlib import Path
import re
import subprocess
import zipfile


def digest(data):
    return hashlib.sha256(data).hexdigest()


def git(root, *args):
    return subprocess.check_output(['git', '-C', str(root), *args])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('verified_linux_binary', type=Path)
    parser.add_argument('binary_sha256', help='SHA-256 recorded by the exact build and QA')
    parser.add_argument('version', help='preview label, for example v0.9.0-preview.2')
    parser.add_argument('output_dir', type=Path, help='new directory')
    args = parser.parse_args()
    if not re.fullmatch(r'v\d+\.\d+\.\d+-preview\.\d+', args.version):
        parser.error('expected a versioned preview label')
    here = Path(__file__).resolve().parent
    root = here.parents[2]
    if git(root, 'status', '--porcelain', '--untracked-files=normal'):
        parser.error('package only from a clean checkout of the exact source')
    commit = git(root, 'rev-parse', 'HEAD').decode().strip()
    runtime = args.verified_linux_binary.read_bytes()
    if digest(runtime) != args.binary_sha256:
        parser.error('binary does not match the recorded SHA-256')
    if not runtime.startswith(b'\x7fELF\x02\x01') or runtime[18:20] != b'\x3e\x00':
        parser.error('expected a Linux x86-64 ELF executable')
    helper = (here / 'prepare-steam-api.sh').read_text(encoding='utf-8').encode()
    label = f'{args.version}-{commit[:12]}'
    prefix = f'pcds-enhanced-{args.version}-tpc2.210-steam27444506-g{commit[:12]}'
    source_name = prefix + '-source.tar.gz'
    runtime_name = prefix + '-linux-x86_64.zip'
    source = gzip.compress(git(root, 'archive', '--format=tar', f'--prefix={prefix}/', commit), mtime=0)
    # Copy the existing upstream linking permission verbatim, not a new grant.
    readme = (root / 'README.upstream.md').read_text(encoding='utf-8')
    permission = next(p for p in readme.split('\n\n') if p.startswith('As an additional permission under section 7'))
    files = {'pcds': runtime, 'prepare-steam-api.sh': helper,
             'STEAMWORKS-LINKING-EXCEPTION.txt': (permission + '\n').encode()}
    for name in ('pcds-install-service.sh', 'START-HERE.de.txt', 'PREVIEW.md', 'check-tables.py'):
        files[name] = (here / name).read_text(encoding='utf-8').encode()
    setup = (here / 'pcds-setup.sh').read_text(encoding='utf-8')
    for key, value in {'PCDS_BINARY_SHA': digest(runtime), 'STEAM_HELPER_SHA': digest(helper),
                       'PCDS_BUILD_LABEL': label}.items():
        marker = f'@{key}@'
        if setup.count(marker) != 1:
            raise SystemExit(f'Expected exactly one {marker}')
        setup = setup.replace(marker, value)
    files['pcds-setup.sh'] = setup.encode()
    update = (here / 'update.sh').read_text(encoding='utf-8')
    if update.count('@PCDS_BINARY_SHA@') != 1:
        raise SystemExit('Expected exactly one update binary marker')
    files['update.sh'] = update.replace('@PCDS_BINARY_SHA@', digest(runtime)).encode()
    files['launcher-2210.sh'] = (here / 'launcher-2210.sh').read_text(encoding='utf-8').encode()
    for name in ('INSTALL.md', 'INSTALL.de.md', 'LICENSE', 'THIRD_PARTY_LICENSES'):
        files[name] = (root / name).read_bytes()
    files['web/index.html'] = (root / 'server/web/index.html').read_bytes()
    files['BUILD-INFO.json'] = (json.dumps({
        'project': 'PCDS Enhanced', 'version': args.version, 'source_commit': commit,
        'game': '2.210', 'steam_app': 1284190, 'steam_build': 27444506,
        'platform': 'linux-x86_64', 'binary_sha256': digest(runtime),
        'matching_source_archive': source_name,
    }, indent=2) + '\n').encode()
    out = args.output_dir
    out.mkdir()
    with zipfile.ZipFile(out / runtime_name, 'x', compression=zipfile.ZIP_DEFLATED) as z:
        for name, data in sorted(files.items()):
            entry = zipfile.ZipInfo(name, date_time=(2026, 12, 16, 0, 0, 0))
            entry.create_system = 3
            mode = 0o755 if name == 'pcds' or name.endswith('.sh') else 0o644
            entry.external_attr = (0o100000 | mode) << 16
            z.writestr(entry, data, compress_type=zipfile.ZIP_DEFLATED)
    (out / source_name).write_bytes(source)
    (out / 'SHA256SUMS').write_text(''.join(f'{digest((out / f).read_bytes())}  {f}\n'
                                          for f in (runtime_name, source_name)), encoding='ascii')
    print(out)


if __name__ == '__main__':
    main()
