"""Linux acceptance test. Run via test-keyring.sh, never inside a personal session."""
import json
import os
from pathlib import Path
import secrets
import subprocess
import sys

import pexpect

binary = sys.argv[1]
root = Path.home()
assert Path.cwd() == root and root.parent == Path("/tmp")
assert os.environ["XDG_RUNTIME_DIR"] == str(root / "runtime")
first = root / "first"
second = root / "second"
project = root / "example"
project.mkdir()
os.chdir(project)
os.environ["VAULTCENTER_HOME"] = str(first)
password = secrets.token_urlsafe()
phrase = secrets.token_urlsafe()
value = secrets.token_urlsafe()
new_value = secrets.token_urlsafe()
path = "/local/shared/model"
backup = root / "vault.vcbackup"


def command(args, ok=True, env=None):
    result = subprocess.run([binary, "--json", *args], capture_output=True, env=env,
                            stdin=subprocess.DEVNULL, timeout=30, check=False)
    assert (result.returncode == 0) == ok, f"Unexpected status for {args[0]}"
    for private in (password, phrase, value, new_value):
        assert private.encode() not in result.stdout + result.stderr
    return json.loads(result.stdout) if result.stdout else None


def protected(args, inputs=(), setup=False, ok=True):
    child = pexpect.spawn(binary, ["--json", *args], encoding="utf-8", timeout=35, echo=False)
    # Do not attach the terminal transcript to test failures.
    try:
        prompts = [("Crie sua senha do VaultCenter", password),
                   ("Confirme a senha do VaultCenter", password)] if setup else [
                       ("Senha do VaultCenter", password)]
        for label, answer in prompts + list(inputs):
            child.expect_exact(label)
            child.expect_exact(": ")
            child.sendline(answer)
        child.expect(pexpect.EOF)
        output = child.before
        child.close()
        assert (child.exitstatus == 0) == ok
        assert all(s not in output for s in (password, phrase, value, new_value))
    except Exception:
        child.close(force=True)
        raise RuntimeError(f"Interactive flow failed for {args[0]}") from None


assert command(["workspaces"])[0]["local"] is True
assert command(["list"]) == []
protected(["save", path], [("Novo valor", value)], setup=True)
protected(["save", path, "--expected-version", "1"], [("Novo valor", new_value)])
assert [r["version"] for r in command(["history", path])] == [2, 1]
protected(["-p", "sample", "init"])
protected(["-p", "sample", "bind", "MODEL_KEY=" + path])
assert command(["-p", "sample", "doctor"])["ok"]
# This approved program checks only presence. It emits no values.
program = project / "check.py"
program.write_text("import os\nassert os.environ.get('MODEL_KEY')\nassert 'HOME' not in os.environ\n")
task = ["--", "/usr/bin/python3", str(program)]
protected(["-p", "sample", "approve", "--ttl-minutes", "5", *task],
          [("Digite AUTORIZAR", "AUTORIZAR")])
command(["-p", "sample", "run", *task])
protected(["-p", "sample", "revoke", *task])
command(["-p", "sample", "run", *task], ok=False)
protected(["backup", str(backup)], [("Crie uma frase", phrase), ("Confirme a frase", phrase)])
assert backup.stat().st_mode & 0o777 == 0o600
for file in [*first.iterdir(), backup]:
    assert file.stat().st_mode & 0o077 == 0
    assert all(s.encode() not in file.read_bytes() for s in (value, new_value, password, phrase))
# Unavailable keyring must not create a replacement key or store plaintext.
offline = dict(os.environ, DBUS_SESSION_BUS_ADDRESS="unix:path=/nonexistent/vc-bus")
command(["list"], ok=False, env=offline)
assert len(command(["list"])) == 1
os.environ["VAULTCENTER_HOME"] = str(second)
assert command(["list"]) == []
protected(["recover", str(backup)], [("Frase de recuperação", phrase)], setup=True)
assert command(["projects"]) == []
assert len(command(["history", path])) == 2
protected(["-p", "new", "init"])
protected(["-p", "new", "bind", "RECOVERED=" + path])
protected(["-p", "new", "export", ".env.check", "--confirm"])
envfile = project / ".env.check"
assert new_value in envfile.read_text() and envfile.stat().st_mode & 0o777 == 0o600
envfile.unlink()
print("PASS native Secret Service, multi-process rotation, grant, revocation, missing bus, encrypted recovery, export")
