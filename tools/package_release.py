#!/usr/bin/env python3
"""package_release.py - makes the release files of a tagged version from the git tree. Standard library only.

  python tools/package_release.py [--ref v0.1.2] [--out dist]

Writes three files into --out (default: dist), each with everything inside one top folder rac-rs2-<VERSION>/:
  rac-rs2-<VERSION>.zip                the whole release, as before: the files release_files.txt lists, and release_files.txt
                                       (the one the RAC-RS Launcher installs)
  rac-rs2-<VERSION>-Windows-x64.zip    the same without the Linux scripts (setup.sh, play.sh, clean.sh)
  rac-rs2-<VERSION>-Linux-x64.tar.gz   the same without Setup.cmd
The two named for a system are for RecompLauncher, which picks the file for the player's PC by those words and runs the first
program of recomplauncher.json's prepare.program that the folder has: Setup.cmd on Windows, setup.sh on Linux. Their
release_files.txt lists exactly the files they hold. Upload all three to the GitHub release.

The files are taken from git (git archive of --ref, default HEAD), not from the working folder: the same bytes and the same
executable bits as the repository, whatever line ends (core.autocrlf is turned off for it) or file modes the checkout has.
Only the Windows scripts (.cmd, .ps1) are changed: they get CRLF line ends, as in the earlier releases. The .sh scripts keep LF.
"""
import argparse
import io
import os
import subprocess
import sys
import tarfile
import time
import zipfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
NAME = 'rac-rs2'
# What each system's file leaves out: the other system's programs.
LINUX_ONLY = {'setup.sh', 'play.sh', 'clean.sh'}
WINDOWS_ONLY = {'Setup.cmd'}
# The Windows scripts get CRLF line ends, as in the earlier releases (cmd.exe can misread labels in a batch file with LF only).
CRLF = ('.cmd', '.ps1')


def fail(msg):
    print('ERROR: %s' % msg, file=sys.stderr)
    sys.exit(1)


def tree(ref):
    """Every file of the git tree at ref: {path: (mode, mtime, bytes)}."""
    try:
        raw = subprocess.run(['git', '-C', ROOT, '-c', 'core.autocrlf=false', '-c', 'core.eol=lf', 'archive', '--format=tar', ref], check=True, capture_output=True).stdout
    except (OSError, subprocess.CalledProcessError) as e:
        fail('git archive %s failed (%s)' % (ref, getattr(e, 'stderr', b'').decode(errors='replace').strip() or e))
    files = {}
    with tarfile.open(fileobj=io.BytesIO(raw)) as t:
        for m in t.getmembers():
            if m.isfile():
                # 755 for the scripts git marks executable, 644 for the rest (git archive's modes follow its umask)
                data = t.extractfile(m).read()
                if m.name.lower().endswith(CRLF):
                    data = data.replace(b'\r\n', b'\n').replace(b'\n', b'\r\n')
                files[m.name] = (0o755 if m.mode & 0o111 else 0o644, m.mtime, data)
    return files


def write_zip(path, top, entries):
    with zipfile.ZipFile(path, 'w', zipfile.ZIP_DEFLATED) as z:
        for name, (mode, mtime, data) in entries:
            zi = zipfile.ZipInfo(top + name, date_time=time.localtime(mtime)[:6])
            zi.create_system = 3                               # unix: the executable bits stay (setup.sh, play.sh, clean.sh)
            zi.external_attr = (0o100000 | mode) << 16
            zi.compress_type = zipfile.ZIP_DEFLATED
            z.writestr(zi, data)


def write_tgz(path, top, entries):
    with tarfile.open(path, 'w:gz', format=tarfile.PAX_FORMAT) as t:
        for name, (mode, mtime, data) in entries:
            ti = tarfile.TarInfo(top + name)
            ti.size, ti.mode, ti.mtime = len(data), mode, mtime
            t.addfile(ti, io.BytesIO(data))


def main():
    ap = argparse.ArgumentParser(description='Makes the release files of a version from the git tree.')
    ap.add_argument('--ref', default='HEAD', help='the tag or commit to package (default HEAD)')
    ap.add_argument('--out', default=os.path.join(ROOT, 'dist'), help='the folder to write them to (default dist)')
    a = ap.parse_args()
    files = tree(a.ref)
    for need in ('VERSION', 'release_files.txt', 'recomplauncher.json'):
        if need not in files:
            fail('%s is not in %s' % (need, a.ref))
    version = files['VERSION'][2].decode('utf-8-sig').strip()
    listed = [l.strip() for l in files['release_files.txt'][2].decode('utf-8-sig').splitlines() if l.strip()]
    missing = [p for p in listed if p not in files]
    if missing:
        fail('release_files.txt lists files that %s does not have: %s' % (a.ref, ', '.join(missing[:10])))
    if 'recomplauncher.json' not in listed:
        fail('release_files.txt does not list recomplauncher.json (RecompLauncher reads it from the top of the release)')
    os.makedirs(a.out, exist_ok=True)
    top = '%s-%s/' % (NAME, version)

    def entries(leave_out, own_list):
        keep = [p for p in listed if p not in leave_out]
        out = [(p, files[p]) for p in keep]
        lst = files['release_files.txt']
        if own_list:
            lst = (lst[0], lst[1], ''.join(p + '\n' for p in keep).encode())
        return out + [('release_files.txt', lst)]

    made = []
    for fname, leave_out, own_list, write in (
        ('%s-%s.zip' % (NAME, version), set(), False, write_zip),
        ('%s-%s-Windows-x64.zip' % (NAME, version), LINUX_ONLY, True, write_zip),
        ('%s-%s-Linux-x64.tar.gz' % (NAME, version), WINDOWS_ONLY, True, write_tgz),
    ):
        path = os.path.join(a.out, fname)
        write(path + '.part', top, entries(leave_out, own_list))
        os.replace(path + '.part', path)
        made.append(path)
    for p in made:
        print('  %s (%d bytes)' % (p, os.path.getsize(p)))


if __name__ == '__main__':
    main()
