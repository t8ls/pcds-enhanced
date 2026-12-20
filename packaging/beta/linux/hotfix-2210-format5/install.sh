#!/usr/bin/env bash
# Private 2.210 binary-only patch for the verified migrated installation.
set -euo pipefail
umask 077
if ! command -v python3 >/dev/null 2>&1; then
    printf '%s\n' 'PCDS: Python 3 fehlt. Nichts geändert.' >&2
    exit 1
fi
exec python3 -B - "$0" "$@" <<'PY'
import contextlib
import fcntl
import hashlib
import os
import platform
import re
import secrets
import stat
import sys

ROOT = "/home/steam/pcds"
LAUNCHER_SHA = "b6b6f3301f96ee5f8286c69f727358c248a18fda5673b01b592b8f0ac1f9701e"
OLD_SHA = "0fd98e0320aeab9ea25f233c3ab9dbd50d48deec048a72227eddc7faa8aec153"
NEW_SHA = "14589a8aa213303fa41d8fbe94829b5fe07fc58b54b027cfed6d2c986636937b"
BUILD = b"4ebc5a11f68e91db"
TABLE_FORMAT = b"5"
UID = os.geteuid()
FLAGS = os.O_CLOEXEC | os.O_NOFOLLOW
RUNTIME = ".pcds-runtime-2210"
BINARY = "pcds"
BACKUP = "pcds.pre-gameplay-fix-" + OLD_SHA[:12]


class GuardError(Exception):
    pass


def require(ok, why):
    if not ok:
        raise GuardError(why)


def safe_dir(fd, name):
    s = os.fstat(fd)
    require(s.st_uid == UID and not (s.st_mode & 0o022),
            f"Falscher Besitzer oder unsichere Verzeichnisrechte: {name}.")


def open_dir(path, stack):
    require(path.startswith("/") and path == os.path.normpath(path) and
            not path.startswith("//") and path != "/", "Kein eindeutiger absoluter Pfad.")
    fd = os.open("/", os.O_DIRECTORY | FLAGS)
    try:
        for part in path.split("/")[1:]:
            new = os.open(part, os.O_DIRECTORY | FLAGS, dir_fd=fd)
            os.close(fd)
            fd = new
        safe_dir(fd, path)
        stack.callback(os.close, fd)
        return fd
    except BaseException:
        os.close(fd)
        raise


def open_child_dir(dfd, name, stack):
    fd = os.open(name, os.O_DIRECTORY | FLAGS, dir_fd=dfd)
    stack.callback(os.close, fd)
    safe_dir(fd, name)
    return fd


def file_info(fd, name):
    s = os.fstat(fd)
    require(stat.S_ISREG(s.st_mode) and s.st_uid == UID and s.st_nlink == 1 and
            not (s.st_mode & 0o022), f"Unerwarteter Dateityp, Link, Besitzer oder Rechte: {name}.")
    return s


def open_file(dfd, name, stack, locking=False):
    mode = os.O_RDWR | os.O_CREAT if locking else os.O_RDONLY
    fd = os.open(name, mode | FLAGS | os.O_NONBLOCK, 0o600, dir_fd=dfd)
    stack.callback(os.close, fd)
    file_info(fd, name)
    return fd


def identity(s):
    return s.st_dev, s.st_ino


def check_name(fd, dfd, name):
    a = file_info(fd, name)
    b = os.stat(name, dir_fd=dfd, follow_symlinks=False)
    require(identity(a) == identity(b), f"{name} wurde während der Prüfung ausgetauscht.")
    return a


def digest(fd):
    md = hashlib.sha256()
    os.lseek(fd, 0, os.SEEK_SET)
    for block in iter(lambda: os.read(fd, 1024 * 1024), b""):
        md.update(block)
    return md.hexdigest()


def linux_elf(fd, name):
    os.lseek(fd, 0, os.SEEK_SET)
    header = os.read(fd, 64)
    require(len(header) == 64 and header[:7] == b"\x7fELF\x02\x01\x01" and
            int.from_bytes(header[16:18], "little") in {2, 3} and
            int.from_bytes(header[18:20], "little") == 62,
            f"Keine passende Linux-x86_64-ELF-Datei: {name}.")


def read_line(dfd, name, stack):
    fd = open_file(dfd, name, stack)
    raw = os.read(fd, 8193)
    require(0 < len(raw) < 8193 and len(raw.splitlines()) == 1 and
            b"\x00" not in raw and b"\r" not in raw, f"Ungültiger Inhalt: {name}.")
    check_name(fd, dfd, name)
    return raw.removesuffix(b"\n")


def lock(dfd, name, stack):
    fd = open_file(dfd, name, stack, locking=True)
    try:
        fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except BlockingIOError:
        raise GuardError(f"{name} ist belegt. Dienst und alle Serverprozesse erst stoppen.") from None
    check_name(fd, dfd, name)
    return fd


def new_stage(runtime, source, expected, mode):
    name = ".pcds-gameplay." + secrets.token_hex(16)
    fd = os.open(name, os.O_RDWR | os.O_CREAT | os.O_EXCL | FLAGS, 0o600, dir_fd=runtime)
    try:
        with os.fdopen(os.dup(fd), "wb") as out:
            os.lseek(source, 0, os.SEEK_SET)
            while True:
                block = os.read(source, 1024 * 1024)
                if not block:
                    break
                out.write(block)
        require(digest(fd) == expected, "Kopie hat nicht die erwartete SHA-256.")
        os.fchmod(fd, mode)
        os.fsync(fd)
        check_name(fd, runtime, name)
        return name, fd
    except BaseException:
        os.close(fd)
        os.unlink(name, dir_fd=runtime)
        raise


def cleanup_stage(runtime, name, fd):
    try:
        attached = os.stat(name, dir_fd=runtime, follow_symlinks=False)
        if identity(attached) == identity(os.fstat(fd)):
            os.unlink(name, dir_fd=runtime)
    except FileNotFoundError:
        pass
    finally:
        os.close(fd)


def open_backup(runtime, stack):
    fd = open_file(runtime, BACKUP, stack)
    require(digest(fd) == OLD_SHA, "Originalsicherung hat nicht die erwartete SHA-256.")
    check_name(fd, runtime, BACKUP)
    return fd


def backup_original(runtime, target, stack):
    try:
        return open_backup(runtime, stack)
    except FileNotFoundError:
        pass
    name, staged = new_stage(runtime, target, OLD_SHA, 0o600)
    try:
        # Publish the already synced independent copy without clobbering any existing backup.
        os.link(name, BACKUP, src_dir_fd=runtime, dst_dir_fd=runtime, follow_symlinks=False)
    finally:
        cleanup_stage(runtime, name, staged)
    os.fsync(runtime)
    return open_backup(runtime, stack)


def replace(runtime, target, before, source, expected):
    name, staged = new_stage(runtime, source, expected, 0o755)
    try:
        check_name(target, runtime, BINARY)
        require(digest(target) == before, "Serverdatei hat sich während der Prüfung geändert.")
        check_name(staged, runtime, name)
        os.replace(name, BINARY, src_dir_fd=runtime, dst_dir_fd=runtime)
        os.fsync(runtime)
        check_name(staged, runtime, BINARY)
        require(digest(staged) == expected, "Prüfsumme nach dem Austausch stimmt nicht.")
    finally:
        cleanup_stage(runtime, name, staged)


def main():
    require(len(sys.argv) == 3 and sys.argv[2] in {"check", "apply", "rollback"},
            "Aufruf: bash install.sh check|apply|rollback.")
    require(UID != 0, "Als Servernutzer (steam), nicht als root ausführen.")
    require(sys.platform.startswith("linux") and platform.machine() == "x86_64", "Linux x86_64 ist erforderlich.")
    require(sys.version_info >= (3, 9), "Python 3.9 oder neuer ist erforderlich.")
    libc = re.fullmatch(r"glibc (\d+)\.(\d+)(?:\.\d+)?", os.confstr("CS_GNU_LIBC_VERSION") or "")
    require(libc is not None and tuple(map(int, libc.groups())) >= (2, 35),
            "glibc 2.35 oder neuer ist erforderlich.")
    require(all(re.fullmatch(r"[a-f0-9]{64}", s) for s in (LAUNCHER_SHA, OLD_SHA, NEW_SHA)) and OLD_SHA != NEW_SHA,
            "Paket hat keine eindeutigen, fest eingebauten Prüfsummen.")
    action = sys.argv[2]
    with contextlib.ExitStack() as stack:
        root = open_dir(ROOT, stack)
        launcher = open_file(root, "pcds-setup.sh", stack)
        require(digest(launcher) == LAUNCHER_SHA, "Startskript ist nicht die geprüfte 2.210-Version.")
        runtime = open_child_dir(root, RUNTIME, stack)
        tables = open_child_dir(runtime, "tables", stack)
        require(read_line(tables, "buildid", stack) == BUILD, "Spieldaten sind nicht Build 2.210.")
        require(read_line(tables, "tables-format", stack) == TABLE_FORMAT,
                "Spieldaten sind nicht im Format 5.")
        state_value = os.fsdecode(read_line(runtime, "state-path", stack))
        state = open_dir(state_value, stack)
        world = open_file(state, "world.json", stack)
        require(file_info(world, "world.json").st_size > 0, "Spielstand ist leer.")
        target = open_file(runtime, BINARY, stack)
        before = digest(target)
        require(before in {OLD_SHA, NEW_SHA},
                f"Unbekannter Stand von {ROOT}/{RUNTIME}/pcds (SHA-256 {before}).")
        payload = None
        if action in {"check", "apply"}:
            package = open_dir(os.path.realpath(os.path.dirname(sys.argv[1]) or "."), stack)
            payload = open_file(package, BINARY, stack)
            require(digest(payload) == NEW_SHA, "Patchdatei hat nicht die erwartete SHA-256.")
            linux_elf(payload, BINARY)
        if action == "check":
            # Advisory only: never create or acquire the stopped-world locks here.
            try:
                backup = open_backup(runtime, stack)
            except FileNotFoundError:
                require(before == OLD_SHA, "Zur installierten Patchdatei fehlt die Originalsicherung.")
            else:
                require(identity(os.fstat(target)) != identity(os.fstat(backup)),
                        "Sicherung ist keine unabhängige Kopie.")
            print("Kompatibel: Paket und Installation passen. Es wurde nichts geändert.")
            print(f"Aktuelle Serverdatei: {ROOT}/{RUNTIME}/pcds")
            print(f"SHA-256: {before}")
            print("Den Dienst erst vor apply stoppen; apply prüft dann erneut.")
            return
        run_lock = lock(state, ".run.lock", stack)
        world_lock = lock(state, "world.json.lock", stack)
        require(os.fsdecode(read_line(runtime, "state-path", stack)) == state_value,
                "Spielstand-Pfad wurde während der Prüfung geändert.")
        check_name(world, state, "world.json")
        check_name(launcher, root, "pcds-setup.sh")
        require(digest(launcher) == LAUNCHER_SHA, "Startskript hat sich geändert.")
        require(read_line(tables, "buildid", stack) == BUILD and read_line(tables, "tables-format", stack) == TABLE_FORMAT,
                "Spieldaten wurden während der Prüfung geändert.")
        check_name(run_lock, state, ".run.lock")
        check_name(world_lock, state, "world.json.lock")
        check_name(target, runtime, BINARY)
        require(digest(target) == before, "Serverdatei hat sich geändert.")

        if action == "apply" and before == OLD_SHA:
            verify = backup_original(runtime, target, stack)
        else:
            verify = open_backup(runtime, stack)
        require(identity(os.fstat(target)) != identity(os.fstat(verify)),
                "Sicherung ist keine unabhängige Kopie.")
        expected = NEW_SHA if action == "apply" else OLD_SHA
        if before != expected:
            replace(runtime, target, before, payload if action == "apply" else verify, expected)
        print(f"{'Patch aktiv' if action == 'apply' else 'Original wieder aktiv'}: {ROOT}/{RUNTIME}/pcds")
        print(f"SHA-256: {expected}")
        print(f"Originalsicherung: {ROOT}/{RUNTIME}/{BACKUP}")


try:
    main()
except (GuardError, OSError) as exc:
    print(f"PCDS: {exc}", file=sys.stderr)
    sys.exit(1)
PY
