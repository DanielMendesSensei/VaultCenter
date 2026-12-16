---
title: Kopia zapasowa w S3
---

# Przenośne kopie zapasowe w S3 w Linuksie

Usługa śledzi sejf lokalny, dopóki użytkownik jest zalogowany. Po zapisie w SQLite czeka dwie sekundy, porównuje stan z ostatnim potwierdzonym wysłaniem i tworzy kopię, gdy są zmiany. Sprawdzenie działa też po zalogowaniu i mniej więcej co pięć minut. Szybkie zmiany mogą dać jedną kopię z kilkoma wersjami kluczy.

Plik pozostaje w formacie `VCBACK01`. Użyj tej samej frazy odzyskiwania, wybraną przy aktywacji serii. Aby przywrócić, pobierz wybraną wersję i otwórz **Przywróć kopię zapasową** w pustym sejfie. Kopia zawiera odniesienia, wartości i historię wersji. Manifesty projektów i uprawnienia uruchamiania są trzymane osobno. Usługa nie kopiuje do AWS bazy SQLite, danych uwierzytelniania ani wpisów pęku kluczy.

## Pierwsza instalacja {#primeira-instalacao}

Ta konfiguracja jest opcjonalna. Instalator nie tworzy kont, bucketów ani użytkowników IAM. Używa domyślnego sejfu lokalnego w sesji graficznej Linuksa z systemd użytkownika i odblokowanym Secret Service. Jeśli maszyna ma już tę usługę, sprawdź jej stan w sekcji [Obsługa](#operacao-no-computador-configurado). Nie powtarzaj instalacji na istniejącej konfiguracji.

1. W VaultCenter utwórz aktualną kopię przenośną i sprawdź odzyskiwanie w pustym sejfie. Frazę zachowaj osobno. Do końca konfiguracji unikaj edycji kluczy.
2. Na docelowym koncie AWS przygotuj prywatny bucket S3 ogólnego przeznaczenia, z wyłączonymi ACL, wszystkimi blokadami dostępu publicznego, SSE-S3 i [włączonym wersjonowaniem](https://docs.aws.amazon.com/AmazonS3/latest/userguide/manage-versioning-examples.html). Po pierwszym włączeniu wersjonowania odczekaj 15 minut. Użyj nazwy bez kropek. Obiekt `portable/VaultCenter.vcbackup` musi być wolny. Dla każdego sejfu używaj innego bucketu.
3. Utwórz wyłącznego użytkownika IAM do wysyłania, bez własnej ścieżki, logowania do konsoli, grup ani innych uprawnień. Zamień poniżej `meu-bucket-de-backup` na wybraną nazwę i przypisz politykę użytkownikowi. Utwórz wyłączny klucz dostępu i miej go pod ręką, aby wpisać go w terminalu. Nie używaj danych administracyjnych.

```json
{
  "Version": "2012-10-17",
  "Statement": [{
    "Effect": "Allow",
    "Action": "s3:PutObject",
    "Resource": "arn:aws:s3:::meu-bucket-de-backup/portable/VaultCenter.vcbackup",
    "Condition": {
      "Bool": { "aws:SecureTransport": "true" },
      "StringEquals": { "s3:x-amz-server-side-encryption": "AES256" }
    }
  }]
}
```

4. Sprawdź, czy masz Pythona 3.11 lub nowszego, `/usr/bin/secret-tool`, `/usr/bin/systemctl` i AWS CLI v2 w `~/.local/bin/aws`. Jeśli używasz już AWS CLI v2 w innej ścieżce, utwórz dowiązanie do tego pliku wykonywalnego w oczekiwanym miejscu. Użyj tego samego konta Linuksa, które jest właścicielem sejfu, bez `sudo`.
5. Przy zainstalowanym RPM lub DEB wejdź do `/usr/lib/vaultcenter`. Przy pełnym pakiecie `.tar.gz` wejdź do rozpakowanego folderu zawierającego `bin/` i `scripts/`. Uruchom poniższe polecenie w Bashu. Pierwsze cztery pola identyfikują miejsce docelowe. Żadne z nich nie jest ID klucza dostępu.

```bash
read -r -p 'Nome do bucket S3: ' bucket
read -r -p 'Número da conta AWS (12 dígitos): ' account
read -r -p 'Região do bucket: ' region
read -r -p 'Nome do usuário IAM exclusivo: ' uploader
read -r -p 'Caminho absoluto do backup portátil: ' backup
python3 -I -B scripts/install-portable-s3.py \
  --bucket "$bucket" --account "$account" --region "$region" \
  --user "$uploader" --backup "$backup"
```

Sprawdź miejsce docelowe, wpisz `ATIVAR` i podaj hasło lokalne oraz frazę kopii w ukrytych polach. Następnie wpisz ID i tajny klucz dostępu IAM w dwóch ukrytych polach instalatora. Nigdy nie umieszczaj tych wartości w wierszu poleceń. Pierwsze wysłanie używa samej sprawdzonej kopii. Monitor włącza się dopiero po potwierdzeniu zapisu przez S3.

Jeśli instalator wskaże, że można wznowić, powtórz polecenie z tymi samymi parametrami i `--resume` w tej samej dystrybucji. Jeśli obiekt już istnieje bez lokalnego potwierdzenia, sprawdź wersję i plik w AWS przed kolejną próbą. Pierwsze wysłanie nigdy nie zastępuje istniejącego obiektu.

## Autoryzacja i ograniczenia {#autorizacao-e-limites}

- Autoryzacja jest lokalna i niezależna od MCP. Polecenie `vaultcenter-backup enable` prosi o potwierdzenie w terminalu, hasło lokalne i frazę już przetestowanej kopii. Uwierzytelnia plik i porównuje jego zawartość z sejfem, zanim autoryzuje.
- Seria używa nowej soli Argon2id. VaultCenter przechowuje tylko sól i klucz wyprowadzony serii, zaszyfrowane kluczem systemowym i powiązane z tożsamością sejfu oraz miejscem docelowym S3. Każdy plik używa losowego 192-bitowego nonce i XChaCha20-Poly1305. Hasło i fraza odzyskiwania nie trafiają do konfiguracji.
- Klucz wyprowadzony pozwala otwierać automatyczne kopie tej serii. Chroń sesję lokalną i pęk kluczy. Proces generujący pliki musi mieć dostęp do wartości w pamięci. Integracja z S3 otrzymuje plik zaszyfrowany.
- Autoryzacja trwa do unieważnienia. Wykonanie nowej kopii ręcznej ani zmiana hasła lokalnego nie zmieniają frazy serii automatycznej. Aby zmienić frazę, unieważnij dostęp i autoryzuj nową serię na podstawie świeżej kopii tego samego sejfu. Stare wersje nadal wymagają frazy, która je utworzyła.
- Nadawca używa dedykowanych danych uwierzytelniających w Secret Service i zapieczętowanego anonimowego deskryptora dla AWS CLI. Nie używa profilu administracyjnego maszyny. Wymagane uprawnienie IAM to `s3:PutObject` na obiekcie `portable/VaultCenter.vcbackup`, z HTTPS i SSE-S3 AES256. Nie przyznawaj nadawcy odczytu, wyświetlania ani usuwania. Odzyskiwanie wymaga osobnego logowania z uprawnieniem do odczytu.
- Używaj prywatnego bucketu z wyłączonymi ACL, włączonym wersjonowaniem i blokadą dostępu publicznego. System sprawdza konto i użytkownika przez STS, oczekiwanego właściciela bucketu, odpowiedź z sumą kontrolną SHA-256 i identyfikator wersji. Plik i lokalne potwierdzenie są aktualizowane dopiero po potwierdzeniu przez S3. Utracona odpowiedź może spowodować nową wersję przy ponownym wysłaniu.
- Wersjonowanie zachowuje wcześniejsze generacje. Osoba z uprawnieniami administracyjnymi nadal może je usunąć. Usługa nie używa Object Lock i nie ustawia wygasania ani automatycznego usuwania.

## Obsługa na skonfigurowanym komputerze {#operacao-no-computador-configurado}

Pomocnicze polecenie `vaultcenter-backup` jest kompilowane osobno w Linuksie. Instalacja usługi jest opcjonalna i lokalna. Domyślna aplikacja nie aktywuje konta AWS ani nie tworzy zasobów w chmurze.

| Składnik | Lokalizacja |
| --- | --- |
| Polecenie autoryzacji | `~/.local/bin/vaultcenter-backup` |
| Generator i nadawca | `~/.local/libexec/vaultcenter-backup` i `~/.local/libexec/vaultcenter-s3.py` |
| Konfiguracja prywatna | `~/.config/vaultcenter-s3/config.json` |
| Ostatnia potwierdzona kopia | `~/Backups/VaultCenter/Automatico/VaultCenter.vcbackup` |
| Potwierdzenie S3 | `~/.local/state/vaultcenter-s3/latest.json` |
| Jednostki użytkownika | `~/.config/systemd/user/vaultcenter-s3.{path,timer,service}` |

Potwierdzenie zapisuje datę UTC, liczniki, identyfikator wersji S3, miejsce docelowe i skrót zaszyfrowanego pliku. Znacznik `~/.local/state/vaultcenter-s3/pending` wskazuje błąd ostatniej próby. Przy otwartej sesji usługa wyświetla powiadomienie o błędzie najwyżej raz na godzinę. Kopia bez zmian nie generuje ruchu do AWS.

Aby sprawdzić monitor i ostatnie próby, użyj

```sh
systemctl --user is-active vaultcenter-s3.path vaultcenter-s3.timer
journalctl --user -u vaultcenter-s3.service -n 10 --no-pager
```

Aby wstrzymać wysyłanie, użyj

```sh
systemctl --user disable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user stop vaultcenter-s3.service
```

Aby wznowić, gdy autoryzacja jest jeszcze ważna, użyj

```sh
systemctl --user enable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user start vaultcenter-s3.service
```

Aby anulować serię, wstrzymaj wysyłanie i uruchom `vaultcenter-backup revoke` w lokalnym terminalu. Polecenie usuwa zaszyfrowaną autoryzację. Wcześniejsze kopie pozostają. Przy ostatecznym wycofaniu maszyny dezaktywuj też dedykowane dane uwierzytelniające w IAM i usuń wpis z Secret Service. Unieważnienie dostępu lokalnego nie unieważnia danych uwierzytelniających sieciowych.

## Test izolowany {#teste-isolado}

Test używa tymczasowego folderu w pamięci, innego pęku kluczy i symulacji API S3 bez połączenia sieciowego. Wymaga Linuksa, Bubblewrap, Secret Service z GNOME, D-Bus, Pythona 3 i pexpect.

```sh
cargo build --locked --release -p vaultcenter --bin vaultcenter-backup --bin vaultcenter
bash scripts/test-portable-s3.sh target/release/vaultcenter target/release/vaultcenter-backup
```
