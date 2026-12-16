# Pojęcia

VaultCenter rozdziela trzy rzeczy, które w pliku `.env` zwykle się mieszają: wartość sekretną, nazwę, jakiej oczekuje każdy program, i pozwolenie na użycie tej wartości. Ta strona objaśnia terminy, które pojawiają się w aplikacji, w CLI i w MCP.

## Sejf {#cofre}

Sejf (w CLI: obszar roboczy, wybierany przez `-w`) to miejsce, w którym leżą klucze. Są trzy rodzaje:

| Sejf | Gdzie leżą wartości | Kiedy używać |
| --- | --- | --- |
| **Sejf lokalny** | W pliku `local.sqlite3` na tym komputerze, zaszyfrowane kluczem przechowywanym w systemowym pęku kluczy | Domyślny. Działa offline. Ścieżki zaczynają się od `/local/`. |
| **Konto AWS** | W AWS Systems Manager Parameter Store, jako `SecureString` | Do dzielenia kluczy z zespołem. Każdy sejf AWS jest przypisany do jednego profilu, konta, regionu i prefiksu. |
| **Demo** | Nigdzie: wartości są syntetyczne | Do poznania aplikacji bez danych uwierzytelniających. |

W CLI pominięcie `-w` zawsze wybiera sejf lokalny. Bieżący folder nigdy sam nie wybiera konta AWS.

## Klucz i wersja {#chave-e-versao}

Klucz to wartość sekretna zapisana pod ścieżką, na przykład `/local/shared/model` albo `/equipe/dev/shared/model`. Każdy zapis tworzy nową wersję (`v1`, `v2`...). Historia przechowuje poprzednie wersje, a przywrócenie kopiuje starą wersję jako nową, niczego nie usuwając.

Zmiana wartości w VaultCenter nie wydaje ani nie unieważnia danych uwierzytelniających w usłudze źródłowej. Ta część zależy od dostawcy, zobacz [Dostawcy](providers.md).

## Projekt, środowisko i powiązanie {#projeto-ambiente-e-vinculo}

- **Projekt** to zarejestrowany folder z nazwą, na przykład `editor`.
- **Środowisko** rozdziela konfiguracje tego samego projektu, na przykład `dev` i `prod`. Domyślne to `dev`.
- **Powiązanie** łączy nazwę zmiennej ze ścieżką klucza, na przykład `MODEL_KEY=/local/shared/model`.

Wiele projektów może wskazywać ten sam klucz pod różnymi nazwami. Gdy klucz się zmienia, wszystkie dostają nową wersję przy następnym uruchomieniu, a diagnostyka pokazuje, kto nadal działał na poprzedniej.

## Autoryzacja {#autorizacao}

Autoryzacja zezwala konkretnemu poleceniu (plik wykonywalny, argumenty i folder) na otrzymywanie wartości z danego projektu i środowiska. Ma termin ważności i przestaje obowiązywać, gdy zmieni się folder, powiązania albo plik wykonywalny. Rdzeń sprawdza SHA-256 pliku wykonywalnego przed każdym uruchomieniem.

Istnieją trzy niezależne od siebie ścieżki autoryzacji:

| Ścieżka | Kto używa | Gdzie jest zatwierdzana |
| --- | --- | --- |
| Zadania CLI | `vaultcenter run` | Hasło i potwierdzenie w terminalu, od 1 do 1440 minut |
| Stałe zadanie MCP | Agent AI, przez `vaultcenter_run` | Zatwierdzenie tego samego zadania przez CLI |
| Programy lokalne | `vaultcenter-app` w Linuksie | Przegląd w terminalu, domyślnie 24 godziny |

## Prośby AI {#pedidos-da-ia}

Agent połączony przez MCP może prosić o wygenerowanie, zapisanie, zaimportowanie lub powiązanie kluczy. Prośba trafia do kolejki **Prośby AI** w aplikacji i wygasa po 15 minutach. Zatwierdzasz ją lokalnym hasłem i potwierdzeniem systemu. Agent otrzymuje tylko wynik: zatwierdzone nazwy i ścieżki, nigdy wartości. Zobacz [Agenci i MCP](agents.md).

## Przenośna kopia zapasowa i manifest {#backup-portatil-e-manifesto}

- **Przenośna kopia zapasowa** (`.vcbackup`) zawiera wszystkie wersje kluczy lokalnych, chroniona frazą odzyskiwania. Nie zawiera projektów, powiązań ani autoryzacji.
- **Manifest** (`vault.toml`) zawiera tylko odniesienia projektu: nazwy zmiennych i ścieżki, bez wartości. Służy do odtworzenia powiązań na innej maszynie.

## Gdzie są dane {#onde-ficam-os-dados}

- **Sejf lokalny:** każda wersja leży w `local.sqlite3`, z wartością zaszyfrowaną XChaCha20-Poly1305. Losowy 256-bitowy klucz jest w systemowym pęku kluczy.
- **AWS:** parametry leżą w Parameter Store jako `SecureString`. VaultCenter sprawdza konto przez STS, zanim sięgnie do SSM. Nowe parametry używają warstwy Standard oraz klucza KMS skonfigurowanego do zapisu albo domyślnego klucza SSM.
- **Na tym komputerze:** SQLite przechowuje profile według nazwy, konta, regionu, ścieżki, powiązania, zaobserwowane wersje, autoryzacje i zdarzenia. Historia zachowuje do 200 zdarzeń na sejf. W Linuksie domyślny folder to `~/.local/share/vaultcenter`.
- **Hasło lokalne** chroni okno i uprzywilejowane operacje w terminalu. Obowiązujące autoryzacje działają dalej przy zablokowanym oknie.

Autoryzowany program może odczytać i przesłać dalej otrzymywane zmienne. Jawny eksport tworzy plik tekstowy bez szyfrowania. Pełne ograniczenia opisuje [model bezpieczeństwa](security.md).
