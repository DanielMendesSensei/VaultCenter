"""Linux only. Run via systemd --user or use 'seed' with the verified initial copy."""
import base64
import datetime as dt
import fcntl
import hashlib
import json
import os
from pathlib import Path
import re
import resource
import sqlite3
import stat
import subprocess
import sys
import tempfile
import time

HOME = Path.home()
DATA = HOME / ".local/share/vaultcenter"
STATE = HOME / ".local/state/vaultcenter-s3"
CONFIG = HOME / ".config/vaultcenter-s3/config.json"
EXPORT = HOME / ".local/libexec/vaultcenter-backup"
AWS = HOME / ".local/bin/aws"
LOCAL = HOME / "Backups/VaultCenter/Automatico"
LATEST = LOCAL / "VaultCenter.vcbackup"
GRANT = DATA / "portable-backup.grant"
RECEIPT = STATE / "latest.json"
KEY = "portable/VaultCenter.vcbackup"
MAX = 64 * 1024 * 1024


class Failure(Exception):
    pass


def require(condition, message="Dados locais inválidos"):
    if not condition:
        raise Failure(message)


def directory(folder):
    info = folder.lstat()
    require(folder.resolve() == folder and stat.S_ISDIR(info.st_mode)
            and info.st_uid == os.getuid() and not info.st_mode & 0o077,
            "Verifique o proprietário e as permissões da pasta privada")


def secure_file(path, limit):
    require(path.resolve() == path)
    info = path.lstat()
    require(stat.S_ISREG(info.st_mode) and info.st_uid == os.getuid()
            and not info.st_mode & 0o077 and info.st_nlink == 1
            and 0 < info.st_size <= limit, "Arquivo privado inválido")
    return info


def read(path, limit):
    info = secure_file(path, limit)
    with os.fdopen(os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK), "rb") as f:
        require(os.path.samestat(info, os.fstat(f.fileno())))
        data = f.read(limit + 1)
        require(len(data) == info.st_size and info.st_mtime_ns == os.fstat(f.fileno()).st_mtime_ns)
        return data


def replace(source, dest):
    os.replace(source, dest)
    fd = os.open(dest.parent, os.O_RDONLY | os.O_DIRECTORY)
    try:
        os.fsync(fd)
    finally:
        os.close(fd)


def write(path, data):
    with tempfile.NamedTemporaryFile(dir=path.parent, delete=False) as f:
        f.write(data)
        f.flush()
        os.fsync(f.fileno())
    replace(Path(f.name), path)


def config():
    directory(CONFIG.parent)
    c = json.loads(read(CONFIG, 4096))
    for field, pat in {"bucket": r"[a-z0-9][a-z0-9-]{1,61}[a-z0-9]",
                       "account": r"\d{12}", "region": r"[a-z]{2}-[a-z]+-\d+",
                       "user": r"[\w-]{1,64}", "original": r"[a-f0-9]{64}",
                       "initial": r"[a-f0-9]{64}"}.items():
        require(re.fullmatch(pat, c[field], re.ASCII), "Configuração inválida")
    c["uri"] = "s3://" + c["bucket"] + "/" + KEY
    return c


def fingerprint():
    # Read ciphertext only, inside a consistent read transaction. Never open a
    # second SQLite handle in this process while another transaction is active.
    path = DATA / "local.sqlite3"
    secure_file(path, 2**40)
    digest = hashlib.sha256()
    db = sqlite3.connect(path.as_uri() + "?mode=ro", uri=True, timeout=5)
    try:
        db.execute("PRAGMA trusted_schema=OFF")
        db.execute("BEGIN")
        uid, verifier = db.execute("SELECT id,verifier FROM identity WHERE singleton=1").fetchone()
        digest.update(uid.encode() + verifier)
        count, versions = db.execute("SELECT count(DISTINCT path),count(*) FROM secrets").fetchone()
        require(count > 0, "Cofre vazio, cópia anterior preservada")
        for version, updated, sealed in db.execute(
                "SELECT version,updated,sealed FROM secrets ORDER BY path,version"):
            digest.update(version.to_bytes(8, "big") + updated.to_bytes(8, "big"))
            digest.update(len(sealed).to_bytes(8, "big"))
            digest.update(sealed)
        return {"fingerprint": digest.hexdigest(), "count": count, "versions": versions}
    finally:
        db.close()


def run(args, message, env=None, pass_fds=()):
    # Do not relay subprocess output, arguments, paths or response bodies.
    try:
        result = subprocess.run(args, stdin=subprocess.DEVNULL, capture_output=True,
                                timeout=90, env=env, pass_fds=pass_fds)
    except (OSError, subprocess.SubprocessError):
        raise Failure(message) from None
    require(result.returncode == 0, message)
    return result.stdout


def session():
    return dict(HOME=str(HOME), PATH="/usr/bin:/bin", LANG="C.UTF-8",
                XDG_RUNTIME_DIR="/run/user/" + str(os.getuid()),
                DBUS_SESSION_BUS_ADDRESS=f"unix:path=/run/user/{os.getuid()}/bus")


def aws(c, args):
    # An anonymous, sealed descriptor avoids persistent credential files,
    # shell quoting, credentials in argv/environ and the user's AWS profiles.
    raw = run(["/usr/bin/secret-tool", "lookup", "application", "vaultcenter-s3",
               "bucket", c["bucket"], "principal", c["user"]],
              "Desbloqueie o chaveiro do sistema", env=session()).strip()
    require(re.fullmatch(rb"[A-Z0-9]{20}:[A-Za-z0-9+/=]{40}", raw),
            "Credencial de envio inválida")
    access, secret = raw.split(b":")
    fd = os.memfd_create("vc-publisher", os.MFD_ALLOW_SEALING | os.MFD_CLOEXEC)
    try:
        payload = b"[publisher]\naws_access_key_id=" + access + b"\naws_secret_access_key=" + secret + b"\n"
        require(os.write(fd, payload) == len(payload))
        os.lseek(fd, 0, os.SEEK_SET)
        fcntl.fcntl(fd, fcntl.F_ADD_SEALS, fcntl.F_SEAL_WRITE | fcntl.F_SEAL_GROW
                    | fcntl.F_SEAL_SHRINK | fcntl.F_SEAL_SEAL)
        env = dict(HOME=str(STATE), PATH="/usr/bin:/bin", LANG="C.UTF-8",
                   AWS_CONFIG_FILE="/dev/null", AWS_SHARED_CREDENTIALS_FILE=f"/proc/self/fd/{fd}",
                   AWS_EC2_METADATA_DISABLED="true", AWS_IGNORE_CONFIGURED_ENDPOINT_URLS="true",
                   AWS_MAX_ATTEMPTS="3", AWS_CLI_AUTO_PROMPT="off", AWS_PAGER="")
        data = run([AWS, "--region", c["region"], "--profile", "publisher", "--no-cli-pager",
                    "--cli-connect-timeout", "6", "--cli-read-timeout", "15", "--output",
                    "json", *args], "AWS indisponível ou acesso de envio recusado", env, (fd,))
        return json.loads(data)
    finally:
        os.close(fd)


def check_identity(c):
    who = aws(c, ["sts", "get-caller-identity"])
    require(who["Account"] == c["account"]
            and who["Arn"] == f"arn:aws:iam::{c['account']}:user/{c['user']}",
            "Identidade AWS divergente, envio bloqueado")


def checksum(path):
    blob = read(path, MAX)
    require(len(blob) > 64 and blob.startswith(b"VCBACK01"), "Formato de backup inválido")
    return hashlib.sha256(blob).hexdigest()


def series():
    # The sealed authorization changes on re-enrollment even if no values did.
    return hashlib.sha256(read(GRANT, 65536)).hexdigest()


def put(c, file, sha, first, approved):
    check_identity(c)
    if not first:
        require(approved == series(), "A autorização mudou antes do envio")
    encoded = base64.b64encode(bytes.fromhex(sha)).decode()
    args = ["s3api", "put-object", "--bucket", c["bucket"], "--key", KEY,
            "--expected-bucket-owner", c["account"], "--body", str(file),
            "--checksum-algorithm", "SHA256", "--checksum-sha256", encoded,
            "--server-side-encryption", "AES256", "--content-type", "application/octet-stream"]
    if first:
        args.extend(["--if-none-match", "*"])
    result = aws(c, args)
    require(result.get("ChecksumSHA256") == encoded and result.get("ServerSideEncryption") == "AES256"
            and result.get("VersionId") not in (None, "null", ""),
            "S3 não confirmou integridade, criptografia e versionamento")
    return result["VersionId"]


def sync(c, seed=None):
    directory(STATE)
    directory(LOCAL)
    directory(DATA)
    with (STATE / "sync.lock").open("a") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        prior = json.loads(read(RECEIPT, 4096)) if RECEIPT.exists() else None
        if seed is not None:
            require(not prior and not os.path.lexists(LATEST), "Já existe uma cópia inicial")
        else:
            require(prior and prior["uri"] == c["uri"] and prior["account"] == c["account"],
                    "Recibo inicial ausente ou destino alterado")
        state = fingerprint()
        approved = series() if seed is None or GRANT.exists() else None
        if (prior and prior["fingerprint"] == state["fingerprint"]
                and prior.get("series") == approved):
            require(checksum(LATEST) == prior["sha256"], "Verifique a cópia local automática")
            return False
        with tempfile.TemporaryDirectory(dir=LOCAL) as tmp:
            file = Path(tmp) / "backup.vcbackup"
            if seed is not None:
                require(state["fingerprint"] == c["initial"], "Cofre alterado antes do envio inicial")
                write(file, read(seed, MAX))
                require(checksum(file) == c["original"], "Arquivo diferente da cópia recuperada")
            else:
                env = session()
                env["VAULTCENTER_HOME"] = str(DATA)
                result = json.loads(run([EXPORT, "export", c["uri"], file],
                                    "Exportação não autorizada ou chaveiro bloqueado", env))
                require(result["count"] == state["count"])
                require(series() == approved, "A autorização mudou durante a geração")
            sha = checksum(file)
            require(state == fingerprint(), "O cofre mudou durante a geração, nova tentativa pendente")
            version = put(c, file, sha, seed is not None, approved)
            require(checksum(file) == sha)
            replace(file, LATEST)
            state.update(uri=c["uri"], account=c["account"], version=version, sha256=sha,
                         series=approved,
                         sent=dt.datetime.now(dt.timezone.utc).isoformat(timespec="seconds"))
            write(RECEIPT, json.dumps(state, sort_keys=True).encode() + b"\n")
        return True


def notify(message):
    try:
        subprocess.run(["/usr/bin/notify-send", "--app-name=VaultCenter",
                        "Backup do VaultCenter pendente", message],
                       timeout=6, capture_output=True)
    except (OSError, subprocess.SubprocessError):
        pass


def main():
    os.umask(0o077)
    resource.setrlimit(resource.RLIMIT_CORE, (0, 0))
    marker = STATE / "pending"
    try:
        seed = None
        if len(sys.argv) == 3 and sys.argv[1] == "seed":
            seed = Path(sys.argv[2])
        elif len(sys.argv) != 1:
            raise Failure("Uso: portable_s3.py [seed arquivo.vcbackup]")
        changed = sync(config(), seed)
        marker.unlink(missing_ok=True)
        if changed:
            print("Cópia do VaultCenter confirmada no S3 com versão e SHA-256.")
        return 0
    except Exception as exc:
        msg = str(exc) if isinstance(exc, Failure) else "Confira a configuração e as permissões locais"
        print(msg, file=sys.stderr)
        try:
            if not marker.exists() or time.time() - marker.stat().st_mtime > 3600:
                write(marker, b"pending\n")
                notify(msg)
        except OSError:
            pass
        return 1


if __name__ == "__main__":
    sys.exit(main())
