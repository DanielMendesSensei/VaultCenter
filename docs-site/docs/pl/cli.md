---
title: Terminal
---

# VaultCenter w terminalu

Program `vaultcenter` używa tego samego katalogu, hasła i powiązań co aplikacja desktopowa. Bez `-w` miejscem docelowym jest sejf lokalny. W operacjach chronionych hasło jest czytane z terminala bez echa. Pierwsze użycie chronione pozwala ustawić hasło. Metadane i wykonywanie zadań z obowiązującą autoryzacją pozostają dostępne przy zablokowanym oknie.

Pełny pakiet zawiera dwa programy opcjonalne. Użyj [`vaultcenter-rotate`](rotation.md), aby przetwarzać zatwierdzone już polityki i zarządzać kontem usługowym OpenAI. Użyj [`vaultcenter-session`](temporary-sessions.md), aby autoryzować zadanie z tymczasowymi danymi uwierzytelniającymi AWS. W pakietach RPM i DEB te programy są w `/usr/lib/vaultcenter/bin`.

## Sejf lokalny {#cofre-local}

Uruchom w folderze projektu. Kopia obejmuje wszystkie wersje kluczy lokalnych. Wybierz nowy plik poza projektem.

```sh
vaultcenter save /local/shared/model
vaultcenter -p editor init
vaultcenter -p editor bind MODEL_KEY=/local/shared/model
vaultcenter -p editor doctor
vaultcenter backup "$HOME/VaultCenter.vcbackup"
```

W instalacji z pustym sejfem użyj `vaultcenter recover "$HOME/VaultCenter.vcbackup"`. Przed zmianą komputera zajrzyj do [przewodnika odzyskiwania](local-vault.md).

## Test bez konta AWS {#teste-sem-conta-aws}

W katalogu głównym repozytorium zainstaluj CLI przy użyciu stabilnego Rusta.

```sh
cargo install --locked --path cli
vaultcenter demo
vaultcenter -w demo projects
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

Profil `demo` przechowuje wyłącznie wersje i dane fikcyjne. Polecenie `simular` aktualizuje zużywaną wersję bez uruchamiania procesu. Demo ignoruje dane wejściowe `save` i odmawia odczytu oraz eksportu plików z sekretami.

Każde polecenie przyjmuje `--help`. Użyj `--json`, aby uzyskać jedną linię JSON na wynik. Domyślne środowisko to `dev`. Konta AWS i demo wybieraj jawnie przez `-w`, a projekt przez `-p`. Bieżący katalog nigdy sam nie wyznacza konta.

## Połącz konto {#conectar-uma-conta}

Poniższe przykłady używają fikcyjnych nazw. Skonfiguruj profil w AWS CLI v2 z minimalnymi uprawnieniami dla swojego prefiksu. Użyj `--sso` z IAM Identity Center. Pomiń tę opcję, jeśli profil korzysta z `aws login`. Ustaw `ACCOUNT_ID` na 12 cyfr oczekiwanego konta i porównaj z wynikiem `identify` przed połączeniem.

```sh
vaultcenter profiles
vaultcenter login --profile equipe-dev --region us-east-1 --sso
vaultcenter identify --profile equipe-dev --region us-east-1
vaultcenter -w equipe connect --profile equipe-dev --account "$ACCOUNT_ID" --region us-east-1 --prefix /equipe/dev/
vaultcenter workspaces
vaultcenter -w equipe list
```

VaultCenter weryfikuje tożsamość w STS i ogranicza odniesienia do wybranego prefiksu. Profil AWS i polityka IAM również muszą przestrzegać tego rozdziału. Używaj różnych obszarów roboczych dla kont prywatnych, firmowych i środowisk wymagających różnych poziomów dostępu.

## Utwórz i udostępnij klucz {#criar-e-compartilhar-uma-chave}

Polecenie `save` prosi o wartość bez echa. Nie umieszczaj sekretu w argumentach. Z `--stdin` przekaż wartość bezpośrednio przez prywatny kanał innego procesu. Czytnik odcina końcowy znak nowej linii i przyjmuje do 4096 bajtów. Zwykłe utworzenie kończy się błędem, jeśli ścieżka już istnieje.

```sh
vaultcenter -w equipe save /equipe/dev/shared/model
```

W folderze każdego projektu użyj `init` raz na środowisko. Poniżej pierwszy blok dotyczy folderu edytora, a drugi folderu indeksera.

```sh
vaultcenter -w equipe -p editor init
vaultcenter -w equipe -p editor bind MODEL_KEY=/equipe/dev/shared/model
vaultcenter -w equipe -p editor doctor
```

```sh
vaultcenter -w equipe -p indexador init
vaultcenter -w equipe -p indexador bind API_KEY=/equipe/dev/shared/model
vaultcenter -w equipe -p indexador doctor
```

Aplikacje mogą używać różnych nazw dla tego samego parametru. `bind` scala odniesienia. Aby zmienić ścieżkę istniejącego powiązania, sprawdź źródło i użyj `bind --replace NOME=/caminho`. Aby usunąć tylko powiązanie lokalne, użyj `unbind NOME`. Zmiana folderu lub powiązań unieważnia autoryzacje uruchamiania w tym środowisku.

Aby sprawdzić duplikaty już zapisane pod różnymi ścieżkami, użyj `vaultcenter -w equipe compare --confirm`. Potwierdzenie zezwala na odczyt w postaci odszyfrowanej do 60 powiązanych parametrów na tym koncie. Porównanie odbywa się w pamięci i zwraca tylko grupy równych ścieżek. Żadne odniesienie nie jest zmieniane automatycznie.

## Import i eksport {#importar-e-exportar}

W katalogu głównym projektu użyj `scan`, aby wyświetlić nazwy plików lokalnych, a `import` bez `--apply`, aby zobaczyć podgląd. Sprawdź nazwy, oznaki danych wrażliwych i duplikaty. Klasyfikacja według nazwy jest tylko pomocą przy przeglądzie.

```sh
vaultcenter scan
vaultcenter -w equipe -p editor import .env.local
vaultcenter -w equipe -p editor import .env.local --map DB_PASSWORD=/equipe/dev/editor/db --apply
```

- Czytnik przyjmuje zwykłe pliki UTF-8 do 1 MiB, z maksymalnie 512 zmiennymi, w formatach `.env`, `.env.sufixo` i `nome.env`. Import wymaga pliku wewnątrz projektu. Nie ma wykonywania powłoki ani rozwijania zmiennych.
- Powtórz `--map`, aby wybrać kilka zmiennych. Z `--apply` CLI czyta plik ponownie, sprawdza spójność tego odczytu podczas zapisu i używa wartości obecnych w tym uruchomieniu. Wcześniejszy podgląd nie rezerwuje wersji pliku.
- Taką samą wartość w miejscu docelowym można ponownie wykorzystać. Inna wartość blokuje import. Błąd sieci w trakcie kilku tworzeń może zostawić część parametrów w SSM. Sprawdź `list` i `audit`, zanim powtórzysz. Oryginalny plik pozostaje nietknięty.
- Eksportuj tylko wtedy, gdy program wymaga danych na dysku. `vaultcenter -w equipe -p editor export .env.local --confirm` tworzy nowy plik tekstowy bez szyfrowania w folderze projektu, z trybem `0600` w Uniksie. Istniejące pliki nie są zastępowane. Sprawdź uprawnienia katalogu i reguły wykluczeń Git.

## Autoryzuj i uruchom {#autorizar-e-executar}

Sprawdź plik wykonywalny, katalog, skrypty i zależności. Używaj ścieżki bezwzględnej, kiedy to możliwe. Zatwierdzenie menedżera pakietów daje też dostęp do kodu, który on uruchomi. Argumenty są częścią lokalnego rejestru i nigdy nie powinny zawierać sekretów.

```sh
vaultcenter -w equipe -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -w equipe -p editor run -- /opt/tools/editor check
vaultcenter -w equipe -p editor revoke -- /opt/tools/editor check
```

Zatwierdzenie wymaga hasła i potwierdzenia w terminalu. Obowiązuje 60 minut domyślnie, od 1 do 1440 minut. Wywołanie musi powtórzyć dokładnie to samo polecenie i argumenty po `--`. Rdzeń sprawdza rewizję, folder, powiązania i SHA-256 pliku wykonywalnego. Skrypty ładowane przez interpreter i zależności pozostają na Twojej odpowiedzialności.

Gdy trzy strumienie są podłączone do interaktywnego terminala, program otrzymuje ten terminal. Jeśli któryś strumień jest przekierowany, obowiązuje tryb ograniczony [agentów](agents.md), bez wejścia i wyjścia oraz z limitem pięciu minut. Polecenie `run` zwraca kod wyjścia programu, gdy mieści się między 0 a 255.

## Wymień klucz i znajdź konsumentów {#trocar-a-chave-e-encontrar-os-consumidores}

```sh
vaultcenter -w equipe history /equipe/dev/shared/model
vaultcenter -w equipe save /equipe/dev/shared/model --expected-version 1
vaultcenter -w equipe projects
vaultcenter -w equipe -p editor doctor
vaultcenter -w equipe restore /equipe/dev/shared/model --version 1 --expected-version 2 --confirm
vaultcenter -w equipe audit
```

Używaj rzeczywistych numerów z historii. Przywrócenie tworzy kolejną wersję w SSM. Usługa nie zapewnia atomowej zamiany warunkowej między sprawdzeniem a zapisem. W razie rozbieżności lub błędu sprawdź historię, zanim powtórzysz. Aktualizacja parametru nie tworzy ani nie unieważnia danych uwierzytelniających u zewnętrznego dostawcy.

Diagnostyka porównuje dostępne parametry z ostatnim uruchomieniem zarejestrowanym przez VaultCenter. Nowy klucz dociera do programu dopiero przy następnym starcie. `doctor` kończy się kodem 0, gdy wszystko jest aktualne, 2, gdy brakuje nazw lub są stare wersje, i 1, gdy zapytanie się nie powiedzie.

## Przenoszenie samych odniesień {#transportar-apenas-referencias}

Aby utworzyć nowy `vault.toml` w bieżącym folderze, uruchom `vaultcenter -w equipe -p editor manifest write`. Manifest zawiera zarejestrowane środowiska projektu. Dla projektu z jednym środowiskiem plik może wyglądać tak.

```toml
[project]
name = "editor"
workspace = "equipe"

[dev]
MODEL_KEY = "/equipe/dev/shared/model"
```

Przed udostępnieniem pliku oceń wrażliwość nazw i ścieżek. Nie zawiera on wartości, lokalnych ścieżek uruchamiania ani autoryzacji. Na innej maszynie zarejestruj obszar roboczy, wejdź do folderu projektu i wykonaj sprawdzenie.

```sh
vaultcenter -w equipe -p editor -e dev manifest apply
vaultcenter -w equipe -p editor -e dev manifest apply --confirm
```

Druga linia zastępuje powiązania lokalne **tego środowiska** tymi, które w tym momencie są w pliku. Żadne polecenie nie czyta manifestu automatycznie. Przejrzyj zadanie jeszcze raz, zanim autoryzujesz uruchomienie.

## Opis poleceń {#referencia-de-comandos}

Opcje obowiązujące dla wszystkich poleceń:

| Opcja | Skutek |
| --- | --- |
| `-w`, `--workspace` | Wybiera sejf. Bez niej obowiązuje sejf lokalny. Dla AWS i dema wybór jest zawsze jawny. |
| `-p`, `--project` | Projekt zarejestrowany w VaultCenter. |
| `-e`, `--env` | Środowisko projektu. Domyślnie `dev`. |
| `--json` | Jedna linia JSON na wynik, dla skryptów. |

| Polecenie | Co robi |
| --- | --- |
| `demo` | Przygotowuje izolowane demo, bez dostępu do AWS. |
| `profiles` | Wyświetla lokalne profile AWS CLI. |
| `login --profile P --region R [--sso]` | Otwiera uwierzytelnienie profilu w przeglądarce. |
| `identify --profile P --region R` | Sprawdza przez STS konto profilu. |
| `workspaces` | Wyświetla zarejestrowane sejfy. |
| `connect --profile P --account N --region R --prefix /x/ [--kms-key-id ARN]` | Łączy sejf z `-w` z kontem, regionem i prefiksem, po zweryfikowaniu sesji. |
| `list` | Wyświetla tylko metadane kluczy. |
| `compare --confirm` | Porównuje w pamięci do 60 powiązanych kluczy i pokazuje tylko zduplikowane ścieżki. |
| `save CAMINHO [--expected-version N] [--stdin]` | Tworzy klucz albo zapisuje nową wersję. Czyta wartość bez echa. |
| `history CAMINHO` | Wyświetla wersje, bez wartości. |
| `restore CAMINHO --version N --expected-version M --confirm` | Kopiuje starą wersję jako nową. |
| `projects` | Wyświetla projekty i powiązania. |
| `init` | Rejestruje bieżący folder dla `-w`, `-p` i `-e`. |
| `bind NOME=/caminho... [--replace]` | Dodaje powiązania. Zmiany unieważniają autoryzacje środowiska. |
| `unbind NOME...` | Usuwa powiązanie lokalne bez kasowania klucza. |
| `manifest write` / `manifest apply [--confirm]` | Zapisuje lub stosuje `vault.toml` z bieżącego folderu. |
| `scan` | Wyświetla pliki `.env` z bieżącego folderu, bez ich otwierania. |
| `import [ARQUIVO] [--map NOME=/caminho...] [--apply]` | Pokazuje podgląd importu. Zapisuje tylko z `--map` i `--apply`. |
| `doctor` | Wskazuje brakujące nazwy i stare wersje. Kończy się kodem 2, jeśli są zaległości. |
| `export ARQUIVO --confirm` | Zapisuje wartości jawnym tekstem w nowym pliku, z ograniczonymi uprawnieniami. |
| `backup ARQUIVO` | Tworzy szyfrowaną kopię wszystkich wersji sejfu lokalnego. |
| `recover ARQUIVO` | Przywraca kopię do pustego sejfu lokalnego. |
| `approve [--ttl-minutes N] -- COMANDO...` | Autoryzuje dokładne polecenie, od 1 do 1440 minut (domyślnie 60). |
| `revoke -- COMANDO...` | Unieważnia autoryzację dokładnego polecenia. |
| `run -- COMANDO...` | Wykonuje autoryzowane zadanie. |
| `audit` | Pokazuje zdarzenia lokalne, bez wartości. |
| `request NOME` | Rejestruje prośbę w aktywności lokalnej, bez przyznawania dostępu. |
| `mcp [--project-map ARQUIVO] [--choose-project] [-- COMANDO...]` | Uruchamia serwer MCP przez stdio. Zobacz [Agenci i MCP](agents.md). |

Każde polecenie przyjmuje `--help` z pełnym opisem opcji.
