#!/usr/bin/env python3
"""Install the optional user service from the extracted Linux distribution."""
import argparse
import fcntl
import getpass
import importlib.util
import json
import os
from pathlib import Path
import re
import resource
import stat
import subprocess
import sys
import tempfile
import warnings

SCRIPTS = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("portable_s3", SCRIPTS / "portable_s3.py")
p = importlib.util.module_from_spec(spec)
spec.loader.exec_module(p)
require = p.require
UNITS = ("vaultcenter-s3.path", "vaultcenter-s3.timer")
KEYRING = "/usr/bin/secret-tool"
SYSTEMCTL = "/usr/bin/systemctl"


class Parser(argparse.ArgumentParser):
    def error(self, message):
        # Do not echo rejected arguments, which might contain credentials.
        raise p.Failure("Argumentos inválidos. Use --help e digite credenciais apenas nos campos ocultos.")


def arguments(argv):
    parser = Parser(allow_abbrev=False, description="Ativar cópias criptografadas no S3 pelo Linux.")
    for name in ("bucket", "account", "region", "user"):
        parser.add_argument("--" + name, required=True)
    parser.add_argument("--backup", type=Path, required=True, help="Backup portátil atual do cofre local")
    parser.add_argument("--resume", action="store_true", help="Retomar a instalação interrompida")
    args = parser.parse_args(argv)
    for value, pattern in ((args.account, r"\d{12}"), (args.region, r"[a-z]{2}-[a-z]+-\d+"),
                           (args.bucket, r"[a-z0-9][a-z0-9-]{1,61}[a-z0-9]"),
                           (args.user, r"[\w-]{1,64}")):
        require(re.fullmatch(pattern, value, re.ASCII), "Confira a conta, a região, o bucket e o usuário IAM.")
    args.backup = args.backup.expanduser().absolute()
    return args


def terminal():
    require(sys.platform == "linux" and os.getuid() != 0,
            "Execute na sessão Linux do usuário, sem sudo.")
    require(all(fd.isatty() for fd in (sys.stdin, sys.stdout, sys.stderr)),
            "Abra o instalador em um terminal local interativo.")
    with open("/dev/tty", "rb") as tty:
        require(os.tcgetpgrp(tty.fileno()) == os.getpgrp(), "Traga o terminal para o primeiro plano.")
    for name, expected in (("VAULTCENTER_HOME", p.DATA), ("XDG_CONFIG_HOME", p.HOME / ".config"),
                           ("XDG_DATA_HOME", p.HOME / ".local/share")):
        require(not os.getenv(name) or Path(os.environ[name]) == expected,
                "O serviço requer o cofre e os diretórios padrão desta sessão.")
    require(all(os.access(path, os.X_OK) for path in (p.AWS, SYSTEMCTL, KEYRING)),
            "Confira ~/.local/bin/aws, systemctl e secret-tool.")


def systemctl(*args):
    return p.run([SYSTEMCTL, "--user", *args], "Verifique o systemd do usuário.", env=p.session())


def keyring(c, action, payload=None):
    args = [KEYRING, action]
    if action == "store":
        args += ["--label=VaultCenter • S3 • somente envio"]
    args += ["application", "vaultcenter-s3", "bucket", c["bucket"], "principal", c["user"]]
    result = subprocess.run(args, input=payload or b"", capture_output=True, timeout=60, env=p.session())
    if action == "lookup" and result.returncode == 1 and not result.stdout and not result.stderr:
        return None
    require(result.returncode == 0, "Desbloqueie o chaveiro da sessão.")
    return result.stdout.strip()


def credentials(c):
    with warnings.catch_warnings():
        warnings.simplefilter("error", getpass.GetPassWarning)
        access = getpass.getpass("ID da chave IAM de envio (oculto): ")
        secret = getpass.getpass("Chave secreta IAM de envio (oculta): ")
    require(re.fullmatch(r"[A-Z0-9]{20}", access) and re.fullmatch(r"[A-Za-z0-9+/=]{40}", secret),
            "Formato de credencial inválido.")
    payload = (access + ":" + secret).encode("ascii")
    require(keyring(c, "lookup") is None, "Já existe uma credencial de envio no chaveiro.")
    keyring(c, "store", payload)
    try:
        require(keyring(c, "lookup") == payload, "Não foi possível confirmar a gravação no chaveiro.")
        p.check_identity(c)
    except (Exception, KeyboardInterrupt):
        if keyring(c, "lookup") == payload:
            keyring(c, "clear")
        raise


def create(path, data, mode=0o600):
    # Publish a complete file with no replacement, including dangling links.
    with tempfile.NamedTemporaryFile(dir=path.parent) as temp:
        os.fchmod(temp.fileno(), mode)
        temp.write(data)
        temp.flush()
        os.fsync(temp.fileno())
        os.link(temp.name, path)


def folders(paths):
    for path in paths:
        require(path.resolve() == path, "Não use links para as pastas do serviço.")
        path.mkdir(mode=0o700, parents=True, exist_ok=True)
        info = path.lstat()
        require(stat.S_ISDIR(info.st_mode) and info.st_uid == os.getuid() and not info.st_mode & 0o022,
                "Verifique a propriedade e as permissões das pastas de instalação.")
    for path in (p.CONFIG.parent, p.LOCAL, p.STATE):
        p.directory(path)


def install(args):
    terminal()
    p.directory(p.DATA)
    binary = SCRIPTS.parent / "bin/vaultcenter-backup"
    require(binary.is_file() and os.access(binary, os.X_OK), "Use o pacote Linux completo extraído.")
    units = p.HOME / ".config/systemd/user"
    alias = p.HOME / ".local/bin/vaultcenter-backup"
    marker = p.STATE / "installing.json"
    files = {p.EXPORT: binary, p.EXPORT.parent / "vaultcenter-s3.py": SCRIPTS / "portable_s3.py"}
    for name in (*UNITS, "vaultcenter-s3.service"):
        files[units / name] = SCRIPTS / "systemd" / name
    require(all(src.is_file() and not src.is_symlink() for src in files.values()), "Pacote incompleto.")
    folders((p.EXPORT.parent, alias.parent, units, p.CONFIG.parent, p.STATE, p.LOCAL))
    fd = os.open(p.STATE, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW)
    try:
        fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
        requested = dict(bucket=args.bucket, account=args.account, region=args.region, user=args.user,
                         original=p.checksum(args.backup))
        if args.resume:
            require(marker.is_file(), "Não há instalação interrompida para retomar.")
            saved = json.loads(p.read(marker, 4096))
            c = p.config()
            require(saved == {"config": c, "series": p.series()}
                    and all(c.get(k) == v for k, v in requested.items()),
                    "Configuração, backup ou autorização alterados. Retomada cancelada.")
            require(alias.is_symlink() and alias.readlink() == p.EXPORT and
                    all(p.read(dest, 128 * 1024 * 1024) == src.read_bytes() for dest, src in files.items()),
                    "A instalação local não corresponde ao pacote original.")
        else:
            targets = [*files, alias, p.CONFIG, p.GRANT, p.LATEST, p.RECEIPT, marker]
            require(not any(os.path.lexists(f) for f in targets),
                    "Já há uma instalação ou autorização. Se foi interrompida, use --resume.")
            # Some systemctl versions exit 1 for an unmatched glob. Read the
            # unfiltered list so a fresh installation isn't mistaken for a bus error.
            listing = systemctl("list-unit-files", "--no-legend", "--no-pager", "--plain")
            require(not any(line.lstrip().startswith(b"vaultcenter-s3.") for line in listing.splitlines()),
                    "O systemd já tem uma unidade do VaultCenter para S3.")
            require(keyring(requested, "lookup") is None, "Já existe uma credencial de envio no chaveiro.")
            requested["initial"] = p.fingerprint()["fingerprint"]
            uri = "s3://" + args.bucket + "/" + p.KEY
            print("Confirme o backup no terminal. Depois, informe a credencial IAM exclusiva de envio.",
                  flush=True)
            result = subprocess.run([binary, "enable", uri, args.backup], env=p.session())
            require(result.returncode == 0, "Autorização não concluída.")
            for dest, src in files.items():
                create(dest, src.read_bytes(), 0o700 if dest == p.EXPORT else 0o600)
            alias.symlink_to(p.EXPORT)
            create(p.CONFIG, json.dumps(requested).encode())
            c = p.config()
            create(marker, json.dumps({"config": c, "series": p.series()}).encode())
        if keyring(c, "lookup") is None:
            credentials(c)
        else:
            require(args.resume, "A credencial de envio mudou durante a instalação.")
            p.check_identity(c)
        systemctl("daemon-reload")
        if not os.path.lexists(p.RECEIPT):
            p.sync(c, seed=args.backup)
        receipt = json.loads(p.read(p.RECEIPT, 4096))
        require(receipt["uri"] == c["uri"] and receipt["account"] == c["account"]
                and receipt["series"] == p.series() and receipt.get("version") not in (None, "", "null")
                and receipt["sha256"] == p.checksum(p.LATEST), "Recibo de envio inválido.")
        systemctl("enable", "--now", *UNITS)
        systemctl("start", "vaultcenter-s3.service")
        for name in UNITS:
            systemctl("is-active", "--quiet", name)
        marker.unlink()
    finally:
        os.close(fd)


def main(argv):
    os.umask(0o077)
    resource.setrlimit(resource.RLIMIT_CORE, (0, 0))
    try:
        install(arguments(argv))
    except (Exception, KeyboardInterrupt) as exc:
        print(str(exc) if isinstance(exc, p.Failure) else "Instalação interrompida ou sessão indisponível.",
              file=sys.stderr)
        if (p.STATE / "installing.json").is_file():
            print("Confira o destino e repita o comando com --resume.", file=sys.stderr)
        return 1
    print("Backup confirmado no S3. Monitor e verificação periódica ativos.")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
