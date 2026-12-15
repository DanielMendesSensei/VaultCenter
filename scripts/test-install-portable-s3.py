"""No external processes, AWS, user bus or real keyring. Run with python3 -I -B."""
from contextlib import redirect_stderr, redirect_stdout
import hashlib
import importlib.util
import io
import json
import os
from pathlib import Path
import secrets
import subprocess
import tempfile
import unittest
from unittest.mock import patch
import warnings

HERE = Path(__file__).resolve().parent


class InstallTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name).resolve()
        self.home = self.root / "home"
        self.home.mkdir(mode=0o700)
        previous = os.umask(0o077)
        self.addCleanup(os.umask, previous)
        self.start(patch.dict(os.environ, {"HOME": str(self.home)}))
        spec = importlib.util.spec_from_file_location("install_s3", HERE / "install-portable-s3.py")
        self.i = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(self.i)
        self.p = self.i.p
        self.assertEqual(self.p.HOME, self.home)
        self.i.SCRIPTS = self.root / "pkg/scripts"
        units = self.i.SCRIPTS / "systemd"
        units.mkdir(parents=True)
        for name in (*self.i.UNITS, "vaultcenter-s3.service"):
            (units / name).write_bytes((HERE / "systemd" / name).read_bytes())
        (self.i.SCRIPTS / "portable_s3.py").write_bytes((HERE / "portable_s3.py").read_bytes())
        binary = self.root / "pkg/bin/vaultcenter-backup"
        binary.parent.mkdir()
        binary.write_bytes(b"mock generator")
        binary.chmod(0o700)
        self.p.DATA.mkdir(parents=True)
        self.backup = self.home / "example.vcbackup"
        self.backup.write_bytes(b"VCBACK01" + secrets.token_bytes(120))
        self.argv = ["--bucket", "example-backups", "--region", "us-east-1", "--account",
                     "111122223333", "--user", "publisher", "--backup", str(self.backup)]
        self.iam = [secrets.token_hex(10).upper(), secrets.token_hex(20)]
        self.calls = []
        self.secret = None
        self.fault = None
        self.start(patch.object(self.i, "terminal"))
        self.start(patch.object(self.i.getpass, "getpass", side_effect=self.iam))
        self.start(patch.object(self.p, "fingerprint", return_value={
            "fingerprint": "0" * 64, "count": 1, "versions": 2}))
        self.start(patch.object(self.p, "aws", side_effect=self.cloud))
        self.start(patch.object(self.i.subprocess, "run", side_effect=self.local))

    def start(self, target):
        self.addCleanup(target.stop)
        return target.start()

    def local(self, args, **kw):
        self.assertFalse(any(s in repr(args) + repr(kw.get("env")) for s in self.iam))
        command = Path(args[0]).name
        rc, data = 0, b""
        if command == "secret-tool":
            action = args[1]
            self.calls.append(action)
            if action == "lookup":
                rc, data = (0, self.secret) if self.secret else (1, b"")
            elif action == "store":
                self.assertIsNone(self.secret)
                self.secret = kw["input"]
                self.assertEqual(self.secret, ":".join(self.iam).encode())
            elif action == "clear":
                self.secret = None
            else:
                raise AssertionError("unexpected keyring action")
        elif command == "systemctl":
            self.calls.append(args[2])
            if args[2] == "list-unit-files":
                if "vaultcenter-s3.*" in args:
                    rc = 1
                data = b"other.service enabled enabled\n"
                if self.fault == "installed":
                    data += b"vaultcenter-s3.timer enabled enabled\n"
            if args[2] == "enable":
                self.assertTrue(self.p.RECEIPT.is_file())
                if self.fault == "activation":
                    rc = 1
        elif command == "vaultcenter-backup":
            self.assertEqual(args[1:3], ["enable", "s3://example-backups/portable/VaultCenter.vcbackup"])
            self.calls.append("authorize")
            self.assertFalse(self.p.GRANT.exists())
            if self.fault == "decline":
                rc = 1
            else:
                self.p.GRANT.write_bytes(secrets.token_bytes(88))
        else:
            raise AssertionError("unexpected external command")
        return subprocess.CompletedProcess(args, rc, data, b"")

    def cloud(self, config, args):
        self.assertIsNotNone(self.secret)
        if args[:2] == ["sts", "get-caller-identity"]:
            self.calls.append("identity")
            return {"Account": config["account"] if self.fault != "identity" else "111122223334",
                    "Arn": "arn:aws:iam::111122223333:user/publisher"}
        self.assertEqual(args[:2], ["s3api", "put-object"])
        self.calls.append("seed")
        opts = dict(zip(args[2::2], args[3::2], strict=True))
        self.assertEqual(opts["--if-none-match"], "*")
        self.assertEqual(opts["--expected-bucket-owner"], config["account"])
        self.assertEqual(Path(opts["--body"]).read_bytes(), self.backup.read_bytes())
        if self.fault == "network":
            raise self.p.Failure("Offline")
        return {"VersionId": "fixture", "ChecksumSHA256": opts["--checksum-sha256"],
                "ServerSideEncryption": "AES256"}

    def execute(self, *extra):
        output = io.StringIO()
        with redirect_stdout(output), redirect_stderr(output):
            rc = self.i.main(self.argv + list(extra))
        for value in self.iam:
            self.assertNotIn(value, output.getvalue())
            for f in self.home.rglob("*"):
                if f.is_file():
                    self.assertNotIn(value.encode(), f.read_bytes())
        return rc

    def test_install_and_no_replacement(self):
        self.assertEqual(self.execute(), 0)
        self.assertLess(self.calls.index("authorize"), self.calls.index("seed"))
        self.assertLess(self.calls.index("identity"), self.calls.index("seed"))
        self.assertLess(self.calls.index("seed"), self.calls.index("enable"))
        self.assertEqual(self.calls.count("is-active"), 2)
        self.assertEqual(self.p.EXPORT.stat().st_mode & 0o777, 0o700)
        self.assertEqual(self.p.CONFIG.stat().st_mode & 0o777, 0o600)
        self.assertEqual(json.loads(self.p.RECEIPT.read_bytes())["sha256"],
                         hashlib.sha256(self.backup.read_bytes()).hexdigest())
        self.assertEqual(self.execute(), 1)
        self.assertEqual(self.execute("--resume"), 1)
        self.assertEqual(self.calls.count("seed"), 1)

    def test_preexisting_keyring_or_grant(self):
        self.secret = b"existing"
        self.assertEqual(self.execute(), 1)
        self.assertEqual(self.secret, b"existing")
        self.secret = None
        self.p.GRANT.write_bytes(b"old")
        self.assertEqual(self.execute(), 1)
        self.assertEqual(self.p.GRANT.read_bytes(), b"old")
        self.assertNotIn("authorize", self.calls)
        self.assertNotIn("store", self.calls)

    def test_conflicting_symlink(self):
        self.p.EXPORT.parent.mkdir(parents=True)
        self.p.EXPORT.symlink_to(self.root / "missing")
        self.assertEqual(self.execute(), 1)
        self.assertTrue(self.p.EXPORT.is_symlink())
        self.assertEqual(self.calls, [])

    def test_system_wide_unit_conflict(self):
        self.fault = "installed"
        self.assertEqual(self.execute(), 1)
        self.assertNotIn("authorize", self.calls)
        self.assertNotIn("store", self.calls)

    def test_wrong_account_and_refused_approval(self):
        self.fault = "decline"
        self.assertEqual(self.execute(), 1)
        self.assertFalse(self.p.GRANT.exists())
        self.assertNotIn("store", self.calls)
        self.fault = "identity"
        self.assertEqual(self.execute(), 1)
        self.assertIsNone(self.secret)
        self.assertNotIn("seed", self.calls)
        self.assertNotIn("enable", self.calls)

    def test_network_retry_and_changed_arguments(self):
        self.fault = "network"
        self.assertEqual(self.execute(), 1)
        self.assertNotIn("enable", self.calls)
        self.fault = None
        self.assertEqual(self.execute("--resume", "--bucket", "other-bucket"), 1)
        self.assertEqual(self.calls.count("seed"), 1)
        self.assertEqual(self.execute("--resume"), 0)
        self.assertEqual(self.calls.count("store"), 1)
        self.assertEqual(self.calls.count("authorize"), 1)

    def test_resume_after_failed_activation(self):
        self.fault = "activation"
        self.assertEqual(self.execute(), 1)
        self.fault = None
        self.assertEqual(self.execute("--resume"), 0)
        self.assertEqual(self.calls.count("seed"), 1)

    def test_no_echo_fallback(self):
        def unsafe_prompt(_):
            warnings.warn("echo", self.i.getpass.GetPassWarning)
            raise AssertionError("echo fallback was allowed")
        self.i.getpass.getpass.side_effect = unsafe_prompt
        with self.assertRaises(self.i.getpass.GetPassWarning):
            self.i.credentials({})
        self.assertNotIn("store", self.calls)

    def test_bad_arguments_do_not_echo(self):
        self.assertEqual(self.execute("--secret", self.iam[1]), 1)
        self.assertEqual(self.calls, [])


if __name__ == "__main__":
    unittest.main()
