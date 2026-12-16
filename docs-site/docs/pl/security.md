---
title: Bezpieczeństwo
---

# Bezpieczeństwo VaultCenter

VaultCenter nie ma niezależnej certyfikacji bezpieczeństwa. Zanim zaufasz sejfowi, przetestuj odzyskiwanie na danych fikcyjnych. Dla opcjonalnego AWS używaj tożsamości deweloperskiej z minimalnymi uprawnieniami i rozdzielaj konta, środowiska i zespoły.

## Granice zaufania {#limites-de-confianca}

- Używaj własnego użytkownika systemowego, blokady ekranu, szyfrowania dysku i tymczasowej sesji AWS. Unikaj konta root. Aplikacja ufa systemowi operacyjnemu, zainstalowanym plikom binarnym, profilom AWS i integralności folderu projektów.
- Interfejs i terminal używają tego samego weryfikatora Argon2id z losową solą i hasłem co najmniej 12 znaków. Okno blokuje się po pięciu minutach bez aktywności i ogranicza błędne próby. CLI wymaga interaktywnego uwierzytelnienia dla zapisów, zatwierdzeń, porównań i eksportów. Metadane, prośby o dostęp i już autoryzowane uruchomienia pozostają dostępne. Zablokowanie okna nie unieważnia tych uprawnień.
- W [sejfie lokalnym](local-vault.md) klucz szyfrowania przechowuje system. Inna aplikacja z tymi samymi uprawnieniami użytkownika może mieć dostęp do pęku kluczy, plików lub sesji AWS. Dla agentów bez zaufania rozdziel użytkowników i dane uwierzytelniające oraz ogranicz dostęp do systemu plików. Protokół MCP i ograniczone środowisko procesu nie są piaskownicą.
- Katalog zawiera potencjalnie wrażliwe metadane, w tym dokładne argumenty zadań. Nigdy nie umieszczaj tokenów, haseł ani wartości środowiska w nazwach, ścieżkach ani argumentach. Chroń także kopie zapasowe i manifesty.
- Serwer MCP może wykonać tylko jedno zatwierdzone wcześniej, stałe zadanie. Jeśli agent ma niezależny dostęp do terminala, profilu AWS lub plików użytkownika, te dostępy pozostają dostępne poza MCP.
- W Linuksie [opcjonalny launcher programów lokalnych](local-apps.md) ma własne zatwierdzenia, domyślnie na 24 godziny albo do unieważnienia, jeśli właściciel wyraźnie tak wybierze. Nie włączają one narzędzi MCP. Proces z tego samego konta może wywołać zatwierdzony profil. Adaptery przyjmujące argumenty muszą je zweryfikować, zanim uruchomią aplikację. Przypięte pliki są sprawdzane według ścieżki i skrótu przed uruchomieniem, bez gwarancji niezmienności między sprawdzeniem a otwarciem przez interpreter.
- Każda autoryzacja identyfikuje sejf, rewizję projektu, środowisko, powiązania, folder, program, jego SHA-256 i argumenty. Rdzeń odrzuca potwierdzenia zmienione, powtórzone albo starsze niż pięć minut. Uprawnienia trwają od 1 do 1440 minut, domyślnie 60. Zmiana klucza zachowuje powiązanie i pozwala zadaniu odczytać nową wersję przy następnym uruchomieniu. Zmiana folderu lub powiązań unieważnia zatwierdzenie.
- Sprawdzenie pliku wykonywalnego nie obejmuje wszystkiego, co on ładuje. Przejrzyj skrypty, kod projektu, biblioteki i zależności. Program i jego procesy potomne mogą przesłać wartości dalej. Unieważnienie zadania blokuje nowe uruchomienia, nie cofając już przekazanych wartości. W Linuksie pliki ELF są uruchamiane przez sprawdzony deskryptor. Skrypty nadal zależą od integralności ścieżki.
- Demo jest dostępne przed odblokowaniem. Nie używaj w nim nazw ani innych danych prywatnych.

## Rotacja i sesje tymczasowe {#rotacao-e-sessoes-temporarias}

[Rotacja](rotation.md) trwa przy zablokowanym oknie, gdy jest autoryzacja i dostęp do pęku kluczy. Sejf uwierzytelnia politykę, wersję i, dla sekretów wewnętrznych, zatwierdzony zestaw powiązań. Kwalifikująca się nazwa nie dowodzi, że aplikacja akceptuje wymianę. Zaplanuj ponowne uruchomienie wszystkich konsumentów. Wiek lokalny jest liczony od ostatniego zapisu w sejfie, który może być późniejszy niż pierwotne wydanie.

Opcjonalna integracja z OpenAI przechowuje zaszyfrowane dane administracyjne poza wersjami projektów i przenośną kopią zapasową. Mogą one dawać szeroki dostęp do organizacji. Używaj najmniejszych dostępnych uprawnień i, gdy to możliwe, preferuj tożsamości tymczasowe. Wersje wydane dla aplikacji trafiają do kopii zapasowej. Zapisy sukcesu są lokalne i wskazują wyjście polecenia dla projektu i środowiska. Nie dowodzą prawidłowego użycia każdego uprawnienia ani migracji niezależnych procesów. Błędy z niepewnym wynikiem po stronie zdalnej wymagają uzgodnienia u dostawcy.

[Tymczasowa sesja AWS](temporary-sessions.md) dziedziczy uprawnienia tożsamości w IAM. Prefiks Parameter Store nie ogranicza sesji przekazanej programowi. Proces i jego potomkowie mogą kopiować dane uwierzytelniające do czasu ich wygaśnięcia. Użyj roli przeznaczonej do zadania i sprawdź plik wykonywalny, ładowany kod i argumenty.

## Opcjonalna automatyczna kopia zapasowa {#backup-automatico-opcional}

Włączając [serię kopii w S3](s3-backup.md), autoryzujesz lokalny proces do odczytu i szyfrowania zawartości całego sejfu, w tym wcześniejszych wersji, dopóki pęk kluczy jest dostępny. Autoryzacja jest niezależna od MCP i pozostaje aktywna do unieważnienia. Program z dostępem do pęku kluczy i plików użytkownika może uzyskać klucz wyprowadzony serii.

Wysyłanie używa dedykowanych danych uwierzytelniających IAM, przechowywanych w Secret Service. Przyznaj tylko zapis do obiektu docelowego i utrzymuj bucket prywatny oraz wersjonowany. Każde wysłanie sprawdza konto i podmiot w STS, właściciela bucketu, sumę kontrolną pliku i wersję zwróconą przez S3. Kto zdobędzie dane do wysyłania, będzie mógł zapisywać nowe wersje i generować koszty. Sprawdzaj kopie okresowo i dezaktywuj dane uwierzytelniające w IAM przy wycofywaniu instalacji.

## Prośby AI {#pedidos-da-ia}

[MCP](agents.md) przyjmuje prośby o wygenerowanie, rejestrację, import i powiązanie dla skonfigurowanego projektu i środowiska. Żadne narzędzie nie przyjmuje wartości sekretnej ani pliku jako danych wejściowych. Klient może zasugerować odniesienie wewnątrz sejfu. Traktuj prośby jak propozycje z niezweryfikowanego źródła. Sprawdź każde miejsce docelowe w natywnym oknie, nawet gdy rozpoznajesz nazwę zmiennej.

- Kolejka przechowuje metadane w SQLite, w tym identyfikator, folder, rewizję, termin, operację i sugerowane odniesienie. Zapytanie przez MCP wymaga identyfikatora oraz tego samego sejfu, projektu i środowiska. Potwierdzenie zatwierdzenia zawiera tylko wybrane powiązania. Wpisy przestają być dostępne po 24 godzinach i są czyszczone przy następnym dostępie do kolejki. Aktywność ma osobną retencję.
- Indywidualny podgląd importu i zatwierdzenie wymagają odblokowania, hasła i natywnego potwierdzenia. Rdzeń sprawdza tożsamość folderu i rewizję przed zapisem. Odrzucenie lub anulowanie potwierdzenia nie tworzy kluczy. Po anulowaniu prośba pozostaje oczekująca do odrzucenia, zatwierdzenia lub wygaśnięcia.
- Import wymaga pliku wewnątrz projektu. Aplikacja sprawdza w pamięci, czy plik zmienił się od podglądu. Autoryzując lokalny podgląd indywidualny, zezwalasz na porównanie z maksymalnie 60 kluczami. Podgląd w AWS porównuje tylko wartości z pliku. Przy imporcie aplikacja sprawdza konflikty w wybranych ścieżkach i weryfikuje nowe wartości po zapisie.
- Karta MCP Apps otrzymuje identyfikator prośby, stan, termin i, po zatwierdzeniu, liczbę. Serwer weryfikuje sesję i miejsce docelowe, zanim zasygnalizuje oknu. Sygnał lokalny zawiera tylko UUID, wygasa po minucie i nigdy nie odblokowuje aplikacji. Okno ponownie sprawdza kolejkę. Każde nieoczekiwane żądanie traktuj jako niegodne zaufania.
- W trybie zbiorczym odblokowane okno może czytać pliki projektów objętych przeglądem, aby pokazać nazwy i miejsca docelowe. Rdzeń oblicza sugestie lokalnie, bez porównywania wartości z sejfem. Potwierdzenie wymaga hasła i okna systemowego dla całego wyboru. Przyjmuje do 20 różnych projektów lokalnych w środowisku `dev`. Sprawdź wszystkie wiersze, także te z innych oczekujących próśb. Klasyfikacja według nazwy może się mylić i nie zastępuje ludzkiego przeglądu.
- Identyfikatory podglądów zbiorczych są tymczasowe i jednorazowe. Wybór może zawierać tylko miejsca docelowe zaoferowane w podglądzie. Rdzeń ponownie weryfikuje prośby, pliki i wersje przed zapisem. Błąd podczas zapisu może pozostawić wcześniejsze projekty zatwierdzone. Pozostałe operacje zatrzymują się. Sprawdź wynik dla każdego projektu i już utworzone klucze, zanim spróbujesz ponownie.
- Prośba nie zastępuje kluczy ani nie przekierowuje powiązań. Aby uniknąć dostępu pośredniego, VaultCenter nie pozwala utworzyć w tym przepływie brakującej ścieżki, do której już odwołują się projekty z katalogu. Nie zna konsumentów spoza katalogu. Autoryzowane powiązanie może dostarczyć klucz projektowi przy następnym autoryzowanym uruchomieniu.
- Oczekująca prośba wygasa po 15 minutach. Operacja, która już się rozpoczęła, może zakończyć się po terminie. Po przerwaniu aplikacja nie powtarza zapisów sama z siebie. Sprawdź sejf i powiązania, zanim złożysz kolejną prośbę.

## Operacje na prawdziwych wartościach {#operacoes-com-valores-reais}

- Sejf lokalny nie wykonuje wywołań do AWS. Każdy obszar roboczy AWS jest powiązany z profilem, oczekiwanym kontem, regionem i prefiksem. STS i SSM otrzymują te same dane uwierzytelniające rozwiązane przez SDK w każdej operacji. Skuteczną barierą są uprawnienia IAM. Zobacz [AWS i IAM](aws.md).
- Wyświetlanie listy używa metadanych. Odczyt wartości następuje w operacjach, które go wymagają, w tym porównaniu, uruchomieniu, eksporcie, przywracaniu, weryfikacji zapisu i sprawdzaniu konfliktów przy imporcie. Wartości przechodzą przez pamięć zaangażowanych komponentów. Nie ma gwarancji wyczyszczenia kopii wykonanych przez biblioteki, system operacyjny lub WebView.
- Pokazanie i skopiowanie ponownie wymagają hasła okna. Pokazanie trwa do 15 sekund i jest ukrywane po utracie fokusu. Aplikacja próbuje wyczyścić kopię po 30 sekundach albo przy blokowaniu i wyjściu, jeśli zawartość nadal jest taka sama. Inne menedżery mogą przechowywać historię.
- Eksport tworzy nowy plik tekstowy bez szyfrowania w folderze projektu, z uprawnieniami `0600` w Uniksie. Trzymaj go poza Git i synchronizatorami. Import nie usuwa oryginalnego pliku. Sprawdź format cudzysłowów i znaków ucieczki w docelowym czytniku. Nigdy nie uruchamiaj pliku zmiennych jako skryptu.
- Import lokalny zapisuje zestaw wartości w jednej transakcji. Rejestracja powiązań to osobny etap. Jeśli ten etap się nie powiedzie, sprawdź już zapisane klucze i powtórz podgląd.
- W SSM tworzenie używa `Overwrite=false`. Aby wymienić klucz, aplikacja sprawdza wersję przed zapisem, zachowuje identyfikator KMS i weryfikuje zapisaną wersję przez ponowny odczyt. SSM nie oferuje atomowej operacji porównaj i wymień. Unikaj równoczesnych edycji. Po błędzie sprawdź historię, zanim spróbujesz ponownie. Importy wielu kluczy mogą zakończyć się częściowo.
- Przywrócenie tworzy kolejną wersję parametru. Ważność danych uwierzytelniających zależy od tego, kto je wydał. Jeśli podejrzewasz ujawnienie, unieważnij je u źródła, wydaj zamiennik i uruchom konsumentów ponownie. Ostrzeżenie po 90 dniach to tylko przypomnienie.
- Aktywność przechowuje ostatnie 200 zdarzeń na sejf i może być zmieniona przez użytkownika systemu. Do niezależnego dochodzenia użyj kontroli audytu konta AWS.

## Dystrybucja {#distribuicao}

W lokalnej weryfikacji wersji 0.7.0 z 15.12.2026 `cargo audit` zarejestrował trzy alerty konserwacyjne w `Cargo.lock` dla `zbus_names`, `zvariant` i `zvariant_derive`. Drzewo zależności buildu dla Linuksa x86-64 używa `dbus-secret-service` i wyklucza te trzy biblioteki. Sprawdź ponownie przy zmianie platformy lub włączeniu asynchronicznego backendu pęku kluczy.

Oficjalne pakiety są kompilowane i testowane lokalnie. Opublikowanie tagu ani pull requesta nie uruchamia buildów. Plik `SHA256SUMS` towarzyszy dystrybucji dla Linuksa. Pobierz go razem z pakietami i uruchom `sha256sum --check --ignore-missing SHA256SUMS` w folderze z pobranymi plikami. Porównaj nazwę i wynik każdego pobranego pliku.

Dla osób utrzymujących fork z dostępnym GitHub Actions opcjonalny przepływ `checks.yml` przyjmuje tylko ręczne uruchomienie. Przypina akcje do commitów, odpytuje npm i RustSec i testuje jednorazowy pęk kluczy. Ręczne uruchomienie na tagu wersji może też wytworzyć atestację. Publikacja lokalna nie otrzymuje tej atestacji. Sprawdź pochodzenie opisane w notatkach wydania.

W przypadku pakietu dystrybuowanego z atestacją sprawdź plik i oczekiwany tag przez GitHub CLI. Zamień pola na te z pobranej wersji.

```sh
gh attestation verify ARQUIVO --repo DanielMendesSensei/VaultCenter --source-ref refs/tags/vVERSAO --signer-workflow DanielMendesSensei/VaultCenter/.github/workflows/checks.yml
```

Porównaj zatestowany commit z rewizją, którą zamierzasz zainstalować. Sama suma kontrolna potwierdza integralność kopii, nie wskazując, kto ją wytworzył.

## Zgłaszanie problemów {#comunicar-problemas}

Użyj [prywatnego kanału bezpieczeństwa GitHub](https://github.com/DanielMendesSensei/VaultCenter/security/advisories/new), aby opisać wersję, skutki i odtworzenie na danych fikcyjnych. Nie publikuj w zgłoszeniach kluczy, prawdziwych identyfikatorów kont, plików konfiguracji, lokalnych baz, pełnych logów ani zrzutów z profili osobistych.
