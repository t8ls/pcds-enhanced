"""Run the snapshot and wreck release checks with the builder's own game tables."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile


SERVER = Path(__file__).resolve().parents[1] / "server"
CHECKS = (
    "bench::budget::the_snapshot_the_save_and_the_join_stay_within_their_budget",
    "handoff::tests::water_index_and_full_format_8_cache_restore_the_same_scene",
    "water::tests::fast_rise_requires_a_known_basin_and_snapshot_reloads_scene_geometry",
    "instances::tests::wrecks_generate_what_the_game_generates_from_the_seed",
    "instances::tests::wrecks_of_any_seed_come_out_as_the_game_lays_them",
)


def main():
    data = os.environ.get("PCDS_TEST_DATA")
    if not data or data == "none":
        sys.exit("Set PCDS_TEST_DATA to a local export from the target game build.")
    root = Path(data).resolve()
    for name in ("netdata.json", "gamedata.json", "rpcs.json", "wrecks.json", "scenes/Prime.json"):
        if not (root / name).is_file():
            sys.exit(f"Missing game data: {root / name}")
    env = dict(os.environ, PCDS_TEST_DATA=str(root))
    command = ["cargo", "test", "--locked", "--release", "--bin", "pcds",
               "--no-run", "--message-format=json-render-diagnostics", *sys.argv[1:]]
    build = subprocess.run(command, cwd=SERVER, env=env, stdout=subprocess.PIPE)
    if build.returncode:
        return build.returncode
    binary = None
    library = "steam_api64.dll" if os.name == "nt" else "libsteam_api.so"
    steam = None
    for line in build.stdout.splitlines():
        event = json.loads(line)
        if event["reason"] == "compiler-artifact" and event["target"]["name"] == "pcds" and event["profile"]["test"]:
            binary = event["executable"]
        if event["reason"] == "build-script-executed" and "steamworks-sys" in event["package_id"]:
            directory = Path(event["out_dir"])
            if (directory / library).is_file():
                steam = directory
    if not binary or not steam:
        sys.exit(f"Cargo did not report both the pcds test binary and {library}.")
    if os.name == "nt":
        # Windows can restrict DLL lookup to the executable's directory. Keep both
        # files together for this run only, away from the distributable binary.
        with tempfile.TemporaryDirectory(dir=Path(binary).parent) as tmp:
            shutil.copyfile(steam / library, Path(tmp) / library)
            test = shutil.copyfile(binary, Path(tmp) / "pcds-test.exe")
            return run_checks(test, env)
    env["LD_LIBRARY_PATH"] = os.pathsep.join(filter(None, (str(steam), env.get("LD_LIBRARY_PATH"))))
    return run_checks(binary, env)


def run_checks(binary, env):
    listed = subprocess.check_output([binary, "--list"], cwd=SERVER, env=env, text=True).splitlines()
    for name in CHECKS:
        if listed.count(name + ": test") != 1:
            sys.exit(f"Expected one test named {name}")
    return subprocess.call([binary, "--exact", "--include-ignored", "--nocapture",
                            "--test-threads=1", *CHECKS], cwd=SERVER, env=env)


if __name__ == "__main__":
    sys.exit(main())
