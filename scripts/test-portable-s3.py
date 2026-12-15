"""Run only through test-portable-s3.sh with disposable storage and no network."""
import base64
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import secrets
import subprocess
import pexpect

assert Path.home() == Path("/tmp/test") and Path.cwd() == Path.home()
assert os.environ["XDG_RUNTIME_DIR"] == "/tmp/test/runtime"
spec = importlib.util.spec_from_file_location("portable_s3", "/opt/portable_s3.py")
p = importlib.util.module_from_spec(spec)
spec.loader.exec_module(p)
p.EXPORT = Path("/opt/backup")
p.session = lambda: dict(os.environ)
os.environ["VAULTCENTER_HOME"] = str(p.DATA)
for folder in (p.STATE, p.LOCAL, p.CONFIG.parent, p.DATA):
    folder.mkdir(parents=True, mode=0o700)
phrase, password, first, rotated, other = [secrets.token_urlsafe() for _ in range(5)]
secret_values = (password, phrase, first, rotated, other)
manual = Path.home() / "original.vcbackup"
one, two = "/local/shared/first", "/local/shared/second"
dest = "s3://test-backup/portable/VaultCenter.vcbackup"
account, user = "111122223333", "fixture"
vault = "/opt/vault"
worker = str(p.EXPORT)


def tty(binary, args, prompts):
    child = pexpect.spawn(binary, args, echo=False, encoding="utf-8", timeout=16)
    step = 0
    try:
        for step, (prompt, answer) in enumerate(prompts, start=1):
            child.expect_exact(prompt)
            child.expect_exact(": ")
            child.sendline(answer)
        child.expect(pexpect.EOF)
        output = child.before
        child.close()
        assert child.exitstatus == 0 and all(s not in output for s in secret_values)
    except Exception:
        child.close(force=True)
        raise RuntimeError(f"Unexpected interaction in {args[0]}, step {step}") from None


setup = [("Crie sua senha do VaultCenter", password), ("Confirme a senha", password)]
login = [("Senha do VaultCenter", password)]
tty(vault, ["--json", "save", one], setup + [("Novo valor", first)])
tty(vault, ["--json", "backup", str(manual)], login + [
    ("Crie uma frase", phrase), ("Confirme a frase", phrase)])
tty(worker, ["enable", dest, str(manual)], [
    ("Digite ATIVAR", "ATIVAR"), ("Senha local", "incorrect"),
    ("Senha local", password), ("Frase de recuperação", "incorrect test phrase"),
    ("Frase de recuperação", phrase)])
cfg = dict(bucket="test-backup", account=account, region="us-east-1", user=user,
           original=p.checksum(manual), initial=p.fingerprint()["fingerprint"])
p.write(p.CONFIG, json.dumps(cfg).encode())
c = p.config()
assert c["uri"] == dest
uploads = []
fail = None


def mock_aws(config, args):
    if args[:2] == ["sts", "get-caller-identity"]:
        return {"Account": account if fail != "account" else "111122223334",
                "Arn": f"arn:aws:iam::{account}:user/{user}"}
    assert args[:2] == ["s3api", "put-object"]
    opts = dict(zip(args[2::2], args[3::2], strict=True))
    assert opts["--bucket"] == c["bucket"] and opts["--expected-bucket-owner"] == account
    assert opts["--key"] == p.KEY and opts["--server-side-encryption"] == "AES256"
    assert (opts.get("--if-none-match") == "*") == (not uploads)
    data = Path(opts["--body"]).read_bytes()
    assert data.startswith(b"VCBACK01") and not any(s.encode() in data for s in secret_values)
    digest = base64.b64encode(hashlib.sha256(data).digest()).decode()
    assert digest == opts["--checksum-sha256"]
    if fail == "offline":
        raise p.Failure("offline")
    if not fail:
        uploads.append(data)
    return {"ChecksumSHA256": digest if fail != "checksum" else "",
            "ServerSideEncryption": "AES256", "VersionId": "null" if fail == "version" else str(len(uploads))}


p.aws = mock_aws
assert p.sync(c, manual) and not p.sync(c)
assert len(uploads) == 1 and uploads[0] == manual.read_bytes()
tty(vault, ["--json", "save", two], login + [("Novo valor", other)])
before = p.RECEIPT.read_bytes()
for fail in ("account", "offline", "checksum", "version"):
    try:
        p.sync(c)
    except p.Failure:
        pass
    else:
        raise AssertionError(f"Unexpected success: {fail}")
    assert p.RECEIPT.read_bytes() == before and p.LATEST.read_bytes() == uploads[0]
fail = None
assert p.sync(c) and not p.sync(c) and len(uploads) == 2
tty(vault, ["--json", "save", one, "--expected-version", "1"], login + [("Novo valor", rotated)])
assert p.sync(c) and not p.sync(c) and len(uploads) == 3
receipt = json.loads(p.RECEIPT.read_bytes())
assert (receipt["count"], receipt["versions"]) == (2, 3)
assert uploads[1][8:24] == uploads[2][8:24] != uploads[0][8:24]
assert uploads[1][24:48] != uploads[2][24:48]
assert p.LATEST.read_bytes() == uploads[-1] and p.LATEST.stat().st_mode & 0o777 == 0o600
for file in (p.GRANT, p.CONFIG, p.RECEIPT, p.LATEST):
    assert all(s.encode() not in file.read_bytes() for s in secret_values)
tty(worker, ["revoke"], [("Senha local", password)])
assert not p.GRANT.exists()
assert subprocess.run([worker, "export", dest, str(Path.home() / "denied")],
                      capture_output=True, check=False).returncode != 0
next_phrase = secrets.token_urlsafe()
next_manual = Path.home() / "next.vcbackup"
tty(vault, ["--json", "backup", str(next_manual)], login + [
    ("Crie uma frase", next_phrase), ("Confirme a frase", next_phrase)])
tty(worker, ["enable", dest, str(next_manual)], [
    ("Digite ATIVAR", "ATIVAR"), ("Senha local", password),
    ("Frase de recuperação", next_phrase)])
assert p.sync(c) and not p.sync(c) and len(uploads) == 4
assert uploads[3][8:24] != uploads[2][8:24]
assert json.loads(p.RECEIPT.read_bytes())["series"] != receipt["series"]
p.RECEIPT.unlink()
try:
    p.sync(c)
except p.Failure:
    pass
else:
    raise AssertionError("Missing receipt was ignored")
os.environ["VAULTCENTER_HOME"] = str(Path.home() / "recovered")
tty(vault, ["--json", "recover", str(p.LATEST)], setup + [("Frase de recuperação", next_phrase)])
result = json.loads(subprocess.check_output([vault, "--json", "list"], stderr=subprocess.DEVNULL))
assert {r["path"]: r["version"] for r in result} == {one: 2, two: 1}
print("PASS: isolated real keyring, wrong-password retries, initial backup, addition, rotation,")
print("account guard, network retry, checksums, versioning, deduplication, revocation, new phrase, missing receipt and recovery on 0.5.0.")
