#!/usr/bin/env bash
# Admin wrapper for the exact, separately supplied 2.210 binary delta.
set -euo pipefail
umask 077
[[ -x /usr/bin/python3 ]] || { printf '%s\n' 'PCDS: /usr/bin/python3 fehlt.' >&2; exit 1; }
exec /usr/bin/python3 -I -B - "$@" <<'PY'
import contextlib
import fcntl
import hashlib
import os
import pwd
import re
import secrets
import stat
import subprocess
import sys
import time

PACKAGE = "PCDS-Linux-2.210-Fahrstuhl-Toxicity"
ARCHIVE_SIZE = 6313187
ARCHIVE_SHA = "fcf5a2b2987ee2f30fef62ff459123592b9f5253f0cdd9188346d21c2d9d47d7"
LAUNCHER_SHA = "b6b6f3301f96ee5f8286c69f727358c248a18fda5673b01b592b8f0ac1f9701e"
OLD_SHA = "0fd98e0320aeab9ea25f233c3ab9dbd50d48deec048a72227eddc7faa8aec153"
NEW_SHA = "14589a8aa213303fa41d8fbe94829b5fe07fc58b54b027cfed6d2c986636937b"
HOME = "/home/steam"
ROOT = HOME + "/pcds"
RUNTIME = ".pcds-runtime-2210"
SERVICE = "pcds-enhanced-steam.service"
RUNUSER = "/usr/sbin/runuser"
SYSTEMCTL = "/usr/bin/systemctl"
PYTHON = "/usr/bin/python3"
BASH = "/usr/bin/bash"
ENV = {"PATH": "/usr/sbin:/usr/bin:/sbin:/bin", "LANG": "C.UTF-8"}
NOFOLLOW = os.O_NOFOLLOW | os.O_CLOEXEC
FILES = ("LICENSE", "SHA256SUMS", "START-DE.txt", "STEAMWORKS-LINKING-EXCEPTION.txt",
         "THIRD_PARTY_LICENSES", "install.sh", "pcds")
STAGED_ARCHIVE = PACKAGE + ".tar.gz"

# Executed as steam. It reads the exact bytes verified by this wrapper, not the
# user-writable staged copy. No tar metadata, links or paths are restored.
EXTRACTOR = r'''
import io, os, sys, tarfile
p, d, *names = sys.argv[1:]
assert os.geteuid() != 0
with tarfile.open(fileobj=io.BytesIO(sys.stdin.buffer.read()), mode="r:gz") as a:
    all_members = a.getmembers()
    assert len(all_members) == len(names) + 1
    assert {m.name for m in all_members} == {p} | {p + "/" + n for n in names}
    assert a.getmember(p).isdir()
    assert all(a.getmember(p + "/" + n).isfile() for n in names)
    os.chdir(d)
    os.mkdir(p, 0o700)
    for n in names:
        with a.extractfile(p + "/" + n) as src, open(p + "/" + n, "xb") as dst:
            for chunk in iter(lambda: src.read(1048576), b""):
                dst.write(chunk)
        os.chmod(p + "/" + n, 0o755 if n == "pcds" else 0o644)
'''


class Error(Exception):
    pass


def require(ok, message):
    if not ok:
        raise Error(message)


def info(message):
    print(message, flush=True)


def call(argv, *, data=None, timeout=None, capture=False, okay=(0,)):
    # Do not let caller-controlled PATH, PYTHONPATH, DBUS or LD_* reach root tools.
    p = subprocess.run(argv, input=data, env=ENV, cwd="/", timeout=timeout,
                       stdout=subprocess.PIPE if capture else None,
                       stderr=subprocess.PIPE if capture else None, check=False)
    require(p.returncode in okay, f"{argv[0]} meldet Fehler (Exit {p.returncode}).")
    return p


def read_archive(path):
    fd = os.open(path, os.O_RDONLY | NOFOLLOW | os.O_NONBLOCK)
    with os.fdopen(fd, "rb") as f:
        st = os.fstat(f.fileno())
        require(stat.S_ISREG(st.st_mode) and st.st_size == ARCHIVE_SIZE,
                "Falsche Archivgröße, Link oder keine reguläre Archivdatei.")
        b = f.read(ARCHIVE_SIZE + 1)
    require(len(b) == ARCHIVE_SIZE and hashlib.sha256(b).hexdigest() == ARCHIVE_SHA,
            "Archiv-Prüfsumme falsch. Nichts installiert.")
    return b


def own_dir(fd, uid, name, strict=True):
    s = os.fstat(fd)
    require(s.st_uid == uid and (not strict or not (s.st_mode & 0o022)),
            f"Unerwarteter Besitzer oder Schreibrechte: {name}.")
    return s


def at_dir(parent, name, stack):
    fd = os.open(name, os.O_RDONLY | os.O_DIRECTORY | NOFOLLOW, dir_fd=parent)
    stack.callback(os.close, fd)
    return fd


def inode(st):
    return st.st_dev, st.st_ino


def secure_file(fd, uid, name):
    s = os.fstat(fd)
    require(stat.S_ISREG(s.st_mode) and s.st_uid == uid and s.st_nlink == 1 and
            not (s.st_mode & 0o022), f"Unerwartete Datei, Rechte oder Besitzer: {name}.")
    return s


def file_sha(dfd, uid, name):
    fd = os.open(name, os.O_RDONLY | NOFOLLOW | os.O_NONBLOCK, dir_fd=dfd)
    with os.fdopen(fd, "rb") as f:
        s = secure_file(f.fileno(), uid, name)
        h = hashlib.sha256()
        for b in iter(lambda: f.read(1048576), b""):
            h.update(b)
        require(inode(s) == inode(os.stat(name, dir_fd=dfd, follow_symlinks=False)),
                "Serverdatei wurde während der Prüfung gewechselt.")
    return h.hexdigest()


def installed_sha(runtime, uid):
    return file_sha(runtime, uid, "pcds")


def verify_build(tables, uid):
    for name, value in (("buildid", b"4ebc5a11f68e91db"), ("tables-format", b"5")):
        fd = os.open(name, os.O_RDONLY | NOFOLLOW | os.O_NONBLOCK, dir_fd=tables)
        with os.fdopen(fd, "rb") as f:
            secure_file(f.fileno(), uid, name)
            require(f.read(80) in {value, value + b"\n"}, "Erwarteter Build 2.210 / Tabellenformat 5 fehlt.")


def acquire_admin_lock(stack):
    run = at_dir(None, "/run", stack)
    own_dir(run, 0, "/run")
    fd = os.open("pcds-fahrstuhl-toxicity-install.lock", os.O_RDWR | os.O_CREAT | NOFOLLOW |
                 os.O_NONBLOCK, 0o600, dir_fd=run)
    stack.callback(os.close, fd)
    secure_file(fd, 0, "Admin-Sperre")
    try:
        fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except BlockingIOError:
        raise Error("Ein anderes Admin-Update läuft bereits.") from None


def show_unit():
    r = call([SYSTEMCTL, "--no-pager", "show", "--property=LoadState,User,ExecStart,ActiveState,SubState,MainPID",
              SERVICE], timeout=15, capture=True)
    fields = dict(l.split("=", 1) for l in r.stdout.decode("utf-8").splitlines() if "=" in l)
    validate_unit(fields)
    return fields


def validate_unit(fields):
    require(fields.get("LoadState") == "loaded" and fields.get("User") == "steam",
            f"Erwarteter Dienst {SERVICE} mit User=steam fehlt.")
    entry = fields.get("ExecStart", "")
    match = re.fullmatch(r"\{ path=(/usr/bin/bash|/bin/bash) ; argv\[\]=(\1) (/home/steam/pcds/pcds-setup\.sh) run ; [^{}]+ \}", entry)
    require(match is not None, "Unerwarteter Startbefehl des Dienstes.")


def system(command):
    show_unit()
    call([SYSTEMCTL, command, SERVICE], timeout=180, capture=True)


def stopped():
    return show_unit().get("ActiveState") == "inactive"


def running(expected, runtime, uid, samples=3):
    previous = None
    good = 0
    for _ in range(20):
        u = show_unit()
        p = u.get("MainPID", "")
        if u.get("ActiveState") == "active" and u.get("SubState") == "running" and p.isdecimal() and int(p) > 0:
            try:
                current = os.stat("pcds", dir_fd=runtime, follow_symlinks=False)
                running_exe = os.stat(f"/proc/{int(p)}/exe")
                if current.st_uid == uid and inode(current) == inode(running_exe):
                    good = good + 1 if p == previous else 1
                    previous = p
                    if good >= samples and installed_sha(runtime, uid) == expected:
                        return
                else:
                    good = 0
            except FileNotFoundError:
                good = 0
        else:
            good = 0
        time.sleep(0.5)
    raise Error("Dienst ist nicht nachweislich stabil mit der erwarteten Serverdatei aktiv.")


def steam(argv, *, data=None, timeout=30):
    call([RUNUSER, "-u", "steam", "--"] + argv, data=data, timeout=timeout)


def installer(stage, action):
    steam([BASH, "-c", 'cd -- "$1"; shift; exec /usr/bin/bash ./install.sh "$@"',
           "pcds-installer", stage + "/" + PACKAGE, action], timeout=60)


def clean_stage(home, name, fd):
    # No recursive root deletion. Only the exact whitelisted staging entries on anchored FDs.
    try:
        stage = os.stat(name, dir_fd=home, follow_symlinks=False)
        if inode(stage) != inode(os.fstat(fd)):
            info("PCDS: Temporärordner wurde umbenannt; nichts automatisch gelöscht.")
            return
        try:
            extracted = os.open(PACKAGE, os.O_DIRECTORY | NOFOLLOW, dir_fd=fd)
        except FileNotFoundError:
            pass
        else:
            try:
                for f in FILES:
                    try:
                        os.unlink(f, dir_fd=extracted)
                    except FileNotFoundError:
                        pass
                if inode(os.stat(PACKAGE, dir_fd=fd, follow_symlinks=False)) == inode(os.fstat(extracted)):
                    os.rmdir(PACKAGE, dir_fd=fd)
            finally:
                os.close(extracted)
        try:
            os.unlink(STAGED_ARCHIVE, dir_fd=fd)
        except FileNotFoundError:
            pass
        if inode(os.stat(name, dir_fd=home, follow_symlinks=False)) == inode(os.fstat(fd)):
            os.rmdir(name, dir_fd=home)
    except OSError:
        info(f"PCDS: Temporärordner {HOME}/{name} konnte nicht sicher entfernt werden.")


@contextlib.contextmanager
def stage_package(home, uid, gid, data):
    name = ".pcds-admin-" + secrets.token_hex(16)
    os.mkdir(name, 0o700, dir_fd=home)
    fd = os.open(name, os.O_DIRECTORY | NOFOLLOW, dir_fd=home)
    record = {"path": HOME + "/" + name, "keep": False}
    try:
        own_dir(fd, 0, "Temporärordner")
        a = os.open(STAGED_ARCHIVE, os.O_WRONLY | os.O_CREAT | os.O_EXCL | NOFOLLOW, 0o600, dir_fd=fd)
        with os.fdopen(a, "wb") as target:
            target.write(data)
            target.flush()
            os.fchown(target.fileno(), uid, gid)
            os.fchmod(target.fileno(), 0o644)
            os.fsync(target.fileno())
        os.fchown(fd, uid, gid)
        os.fchmod(fd, 0o700)
        steam([PYTHON, "-I", "-B", "-c", EXTRACTOR, PACKAGE, record["path"], *FILES], data=data)
        yield record
    finally:
        if not record["keep"]:
            clean_stage(home, name, fd)
        os.close(fd)


def transact(stage, runtime, uid, before, initially_active):
    db = lambda: installed_sha(runtime, uid)
    if before == NEW_SHA and initially_active:
        running(NEW_SHA, runtime, uid, samples=1)
        info(f"{SERVICE}: bereits aktiv, Patch läuft. Kein Neustart.")
        return
    if initially_active:
        try:
            system("stop")
            require(stopped(), "Dienst ist nach dem Stopp nicht eindeutig inaktiv.")
        except (Error, OSError, subprocess.SubprocessError, KeyboardInterrupt) as cause:
            try:
                require(db() == before, "Ursprüngliche Serverdatei nicht bestätigt.")
                state = show_unit().get("ActiveState")
                if state == "inactive":
                    system("start")
                    running(before, runtime, uid)
                    info(f"Stopp nicht bestätigt; {SERVICE} ist wieder mit dem vorherigen Stand aktiv.")
                elif state == "active":
                    running(before, runtime, uid, samples=1)
                    info(f"Stopp nicht bestätigt; {SERVICE} läuft im vorherigen Stand weiter.")
                else:
                    raise Error("Dienstzustand nach dem fehlgeschlagenen Stopp ist unklar.")
            except (Error, OSError, subprocess.SubprocessError, KeyboardInterrupt) as recovery:
                raise Error(f"Stopp fehlgeschlagen, keine Serverdatei ersetzt: {recovery}") from cause
            raise Error("Stopp fehlgeschlagen; keine Serverdatei ersetzt.") from cause
    else:
        require(stopped(), "Dienst ist nicht eindeutig gestoppt. Nichts ersetzt.")
    try:
        if before == OLD_SHA:
            installer(stage["path"], "apply")
        require(db() == NEW_SHA, "Patchdatei wurde nicht bestätigt.")
        system("start")
        running(NEW_SHA, runtime, uid)
    except (Error, OSError, subprocess.SubprocessError, KeyboardInterrupt) as cause:
        info(f"Update nicht abgeschlossen: {cause}")
        try:
            current = db()
            require(current in {OLD_SHA, NEW_SHA}, "Serverdatei hat einen unerwarteten Stand.")
            want_rollback = before == OLD_SHA and current == NEW_SHA
            if not stopped():
                system("stop")
            require(stopped(), "Dienst konnte für die Wiederherstellung nicht gestoppt werden.")
            require(db() == current, "Serverdatei hat sich vor der Wiederherstellung geändert.")
            if want_rollback:
                installer(stage["path"], "rollback")
            require(db() == before, "Ursprüngliche Serverdatei nicht bestätigt.")
            if initially_active:
                system("start")
                running(before, runtime, uid)
                info(f"Vorheriger Stand wiederhergestellt; {SERVICE} ist aktiv.")
            else:
                info("Vorheriger Stand bestätigt; Dienst bleibt wie zuvor gestoppt.")
        except (Error, OSError, subprocess.SubprocessError, KeyboardInterrupt) as recovery:
            stage["keep"] = True
            raise Error(f"Wiederherstellung nicht bestätigt: {recovery}. "
                        f"Prüfdateien verbleiben in {stage['path']}/{PACKAGE}.") from cause
        raise Error("Update fehlgeschlagen und wurde nicht übernommen.") from cause
    info(f"{SERVICE}: aktiv. Serverdatei SHA-256 {NEW_SHA}")


def main(argv):
    require(os.geteuid() == 0, "Als root ausführen (sudo).")
    require(sys.platform.startswith("linux") and sys.version_info >= (3, 9),
            "Linux und Python 3.9 oder neuer sind erforderlich.")
    check = len(argv) == 2 and argv[0] == "--check"
    require((check or len(argv) == 1) and not argv[-1].startswith("--"),
            f"Aufruf: sudo bash install-admin.sh [--check] /pfad/{STAGED_ARCHIVE}")
    data = read_archive(argv[-1])
    entry = pwd.getpwnam("steam")
    require(entry.pw_uid != 0 and entry.pw_dir == HOME, "Serverkonto steam oder erwartetes Home fehlt.")
    with contextlib.ExitStack() as stack:
        if not check:
            acquire_admin_lock(stack)
        homebase = at_dir(None, "/home", stack)
        own_dir(homebase, 0, "/home")
        home = at_dir(homebase, "steam", stack)
        own_dir(home, entry.pw_uid, HOME)
        root = at_dir(home, "pcds", stack)
        rs = own_dir(root, entry.pw_uid, ROOT, strict=False)
        require(file_sha(root, entry.pw_uid, "pcds-setup.sh") == LAUNCHER_SHA,
                "Startskript ist nicht die geprüfte 2.210-Version.")
        runtime = at_dir(root, RUNTIME, stack)
        own_dir(runtime, entry.pw_uid, ROOT + "/" + RUNTIME)
        tables = at_dir(runtime, "tables", stack)
        own_dir(tables, entry.pw_uid, ROOT + "/" + RUNTIME + "/tables")
        verify_build(tables, entry.pw_uid)
        initial = show_unit().get("ActiveState")
        require(initial in {"active", "inactive"}, "Dienstzustand ist nicht eindeutig aktiv oder gestoppt.")
        before = installed_sha(runtime, entry.pw_uid)
        require(before in {OLD_SHA, NEW_SHA},
                f"Unbekannter Stand von {ROOT}/{RUNTIME}/pcds (SHA-256 {before}).")
        if rs.st_mode & 0o022:
            require(inode(os.stat("pcds", dir_fd=home, follow_symlinks=False)) == inode(rs),
                    "Zielordner wurde während der Prüfung gewechselt.")
            if check:
                raise Error(f"{ROOT} gehört steam, ist aber für Gruppe/Andere schreibbar. "
                            "Der Installationslauf entfernt nur diese Schreibrechte; --check hat nichts geändert.")
            os.fchmod(root, stat.S_IMODE(rs.st_mode) & ~0o022)
            own_dir(root, entry.pw_uid, ROOT)
            info(f"Schreibrechte für Gruppe/Andere nur an {ROOT} entfernt.")
        with stage_package(home, entry.pw_uid, entry.pw_gid, data) as stage:
            installer(stage["path"], "check")
            require(show_unit().get("ActiveState") == initial and installed_sha(runtime, entry.pw_uid) == before,
                    "Server oder Dienst änderte sich während der Prüfung. Nichts ersetzt.")
            if check:
                info(f"{SERVICE}: {initial}. Erst die Installation benötigt einen Dienststopp.")
                return
            transact(stage, runtime, entry.pw_uid, before, initial == "active")


try:
    main(sys.argv[1:])
except (Error, OSError, KeyError, subprocess.SubprocessError, KeyboardInterrupt) as exc:
    print(f"PCDS: {exc}", file=sys.stderr)
    sys.exit(1)
PY
