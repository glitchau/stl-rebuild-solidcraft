"""Run a command list inside a plugin run with the probe plugin, and print each step's outcome.

    python -I tools/probe/run_probe.py steps.json

steps.json is {"commands": [...]} as solidcraft-cli scripts are. Prints the plugin's reply, or
the error that ended the run.
"""
import json
import os
import subprocess
import sys
import tempfile
import zipfile

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
CLI = os.environ.get("SOLIDCRAFT_CLI", os.path.join(ROOT, "..", "solidcraft-0.52.0", "app", "solidcraft-0.52.0-windows-x64-portable", "solidcraft-cli.exe"))


def cli(plugins, *args):
    return subprocess.run([CLI, "--plugins-dir", plugins, "--keep-plugin-approvals", *args], capture_output=True, text=True, encoding="utf-8")


def main():
    steps = json.load(open(sys.argv[1], encoding="utf-8"))["commands"]
    with tempfile.TemporaryDirectory() as tmp:
        zip_path = os.path.join(tmp, "probe.zip")
        with zipfile.ZipFile(zip_path, "w") as z:
            for f in ("plugin.json", "probe.wasm"):
                z.write(os.path.join(HERE, "package", f), f)
        plugins = os.path.join(tmp, "plugins")
        review = json.loads(cli(plugins, "exec", "plugin.install", json.dumps({"path": zip_path, "dry_run": True})).stdout)
        cli(plugins, "exec", "plugin.install", json.dumps({"path": zip_path, "approval": review["approval"], "archive": review["archive"], "approve": {}}))
        run = {"path": os.path.join(plugins, "probe"), "approval": review["approval"], "entry": "steps", "params": {"steps": json.dumps(steps)}}
        script = os.path.join(tmp, "run.json")
        json.dump({"commands": [{"command": "plugin.run", "params": run}]}, open(script, "w"))
        done = cli(plugins, "run", script, "--results", "--quiet", "--allow-errors")
        print(done.stdout.strip() or done.stderr.strip())


if __name__ == "__main__":
    main()
