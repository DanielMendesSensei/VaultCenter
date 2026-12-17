---
title: Agenci i MCP
---

# VaultCenter dla agentów przez MCP

Serwer komunikuje się przez [MCP po stdio](https://modelcontextprotocol.io/specification/2025-11-25/basic/transports). W konfiguracji klienta ustalasz obszar roboczy, projekt, środowisko i, jeśli trzeba, jedno zadanie. AI może prosić o zmiany powiązań. Zatwierdzenie odbywa się w aplikacji. Nigdy nie wysyłaj danych uwierzytelniających przez czat.

[Rotacja](rotation.md) i [sesje STS](temporary-sessions.md) wymagają lokalnego zatwierdzenia poza MCP. Agent nie może konfigurować harmonogramów, wydawać sesji AWS ani otrzymywać klucza administracyjnego. Zadanie autoryzowane wcześniej używa obowiązującej wersji przy następnym uruchomieniu. Przed udzieleniem takiego dostępu sprawdź program i jego zależności.

## Użyj wielu projektów lokalnych z jedną konfiguracją {#usar-varios-projetos-locais-com-uma-configuracao}

Jeśli klient uruchamia proces MCP w folderze projektu, zarejestruj serwer z `vaultcenter mcp --project-map /caminho/absoluto/projetos.json`. Ten tryb używa wyłącznie sejfu lokalnego, w środowisku `dev`, bez wykonywania poleceń. Serwer odrzuca `-w`, `-p`, inne środowisko i zadania po `--`.

Mapę trzymaj w prywatnym folderze poza repozytoriami. W Uniksie plik musi należeć do Twojego użytkownika, mieć uprawnienie `0600` i być zwykłym plikiem bez dowiązań. Używaj kanonicznych ścieżek bezwzględnych, takich jak te z `pwd -P`, i unikalnego identyfikatora dla każdego folderu. Umieść tylko te korzenie, które chcesz autoryzować. Limit pliku to 1 MiB.

```json
[
  {"dir": "/home/user/code/editor", "project": "editor"},
  {"dir": "/home/user/code/editor/api", "project": "editor-api"},
  {"dir": "/home/user/code/site", "project": "site", "exact": true}
]
```

W klientach z sekcją `mcpServers` konfiguracja wygląda tak.

```json
{
  "mcpServers": {
    "vaultcenter": {
      "command": "/opt/tools/vaultcenter",
      "args": ["mcp", "--project-map", "/home/user/.config/vaultcenter/projetos.json"]
    }
  }
}
```

Proces wybiera najbardziej szczegółowy korzeń przy starcie. W przykładzie `editor/api/src` używa `editor-api`, `editor/docs` używa `editor`, a `editor-old` zostaje poza mapą. Bez dopasowania MCP łączy się z pustą listą narzędzi, nie otwierając katalogu. Żaden plik w repozytorium nie wybiera zakresu. Agent nie może zmienić go argumentami. Rejestracja z tą samą tożsamością w innym folderze przerywa połączenie.

Domyślnie każdy wpis obejmuje swoje podfoldery. Użyj `"exact": true` w folderach, które grupują niezależne projekty. W przykładzie `site` jest autoryzowany, a `site/cliente` zostaje bez narzędzi, nawet jeśli w mapie jest szerszy korzeń. Jawny, głębszy wpis nadal obowiązuje. Jeśli folder zostanie usunięty, pozostałe trasy pozostają dostępne. Usuń stary wpis, aby ścieżka nie została użyta ponownie.

Przed pierwszą rejestracją dostępne są cztery rodzaje próśb w kolejce, sprawdzenie potwierdzenia i lokalny przegląd. Sprawdź w aplikacji utworzenie projektu, folder i pierwsze powiązanie. Przy zatwierdzeniu aplikacja zapisuje projekt i powiązania razem. Odrzucenie lub wygaśnięcie zostawia folder niezarejestrowany. Po zatwierdzeniu oryginalna sesja nadal sprawdza potwierdzenie. Połącz się ponownie, aby pracować z nowymi powiązaniami.

Zakres podąża za folderem procesu przy starcie. Gdy zmieniasz projekt lub edytujesz mapę, zakończ proces i połącz się ponownie. Jeśli klient zawsze startuje w stałym folderze albo używa tego samego procesu dla różnych projektów, użyj lokalnego selektora albo skonfiguruj osobny serwer dla każdego projektu.

### Wybór projektu przy każdej prośbie w Linuksie {#escolher-o-projeto-a-cada-pedido-no-linux}

W kliencie bez wiarygodnego folderu roboczego, takim jak Claude Desktop, użyj poniższych argumentów zamiast poprzednich.

```json
["mcp", "--project-map", "/home/user/.config/vaultcenter/projetos.json", "--choose-project"]
```

Selektor ignoruje bieżący folder. Przy każdej prośbie o wygenerowanie, rejestrację klucza, import lub powiązanie VaultCenter otwiera lokalną listę projektów przez `/usr/bin/zenity`. Sprawdź projekt i folder. Wybór miejsca docelowego tylko umieszcza prośbę w kolejce. Zatwierdzenie nadal odbywa się w aplikacji. Anulowanie, pozostawienie okna otwartego na 45 sekund albo próba bez interfejsu graficznego przerywa prośbę.

Klient otrzymuje identyfikator, stan i termin. Karta pokazuje też liczbę po zatwierdzeniu. Mapa i powiązania nie trafiają do odpowiedzi. Zapytanie przyjmuje tylko 50 najnowszych identyfikatorów wydanych przez to samo połączenie. Ponowne połączenie kończy to zapytanie. W tym trybie nie ma diagnostyki ogólnej, osobnej prośby o dostęp ani wykonywania zadań.

## MCP App i przegląd zbiorczy {#widget-e-revisao-em-lote}

Od wersji 0.5.0 VaultCenter zawiera [MCP App](https://modelcontextprotocol.io/extensions/apps/overview) w lokalnym serwerze: kartę przeglądu, która pojawia się w rozmowie. We wcześniejszych wersjach nazywała się widget. Zasób `ui://vaultcenter/review.html` używa protokołu MCP Apps i akceptuje mostek widgetów OpenAI, więc ta sama karta działa w Claude i w Codex. Działa bez serwera HTTP, tunelu i konta w chmurze. Wyświetlanie zależy od klienta i wersji: w terminalu prośba pojawia się jako tekst. Lokalna konfiguracja przez `stdio` musi być na komputerze, który ma sejf. Nie łączy zdalnego czatu z komputerem.

Karta używa kolorów, czcionki i ikon aplikacji i podąża za jasnym lub ciemnym motywem klienta. Pokazuje stan prośby, termin i zatwierdzoną liczbę, nigdy nazwy zmiennych, ścieżki ani wartości.

![Karta MCP App z fikcyjną oczekującą prośbą i przyciskiem Sprawdź na tym komputerze](../assets/images/review-widget.png)

1. Poproś o import według projektu albo o powiązanie istniejącego odniesienia. Prośba wygasa po 15 minutach. Wskaż AI VaultCenter i poproś, aby nie otwierała pliku ani nie pokazywała jego zawartości.
2. Na karcie kliknij **Sprawdź na tym komputerze**. Jeśli klient pokazuje tylko tekst, poproś o wywołanie `vaultcenter_review` z identyfikatorem prośby albo otwórz **Sejf lokalny → Prośby AI → Sprawdź grupę**. Odblokuj sejf w natywnym oknie. Sprawdź wyróżniony projekt i pozostałe uwzględnione prośby.
3. Przegląd łączy do 20 różnych projektów lokalnych w `dev`. Dla każdego importu aplikacja próbuje użyć `.env` z korzenia, a gdy go nie ma, jednego pliku z końcówką `.env`. W razie wątpliwości wybierz plik w aplikacji. Użyj **Wybierz sugestie** i sprawdź nazwy. Powiązanie z jawnym odniesieniem wymaga zaznaczenia pola projektu lub zmiennej. Aby wybrać inne odniesienie albo poszukać w sejfie takich samych kluczy, użyj przeglądu indywidualnego.
4. Kliknij **Sprawdź**, zweryfikuj projekty, które zostaną pominięte, pliki i miejsca docelowe. Zaznacz potwierdzenie, wpisz hasło lokalne i wybierz **Zatwierdź grupę**. Sprawdź okno systemowe. Operacja zatrzymuje się na pierwszym błędzie zapisu i zachowuje to, co już zatwierdzono. Prośby spoza zaznaczenia zostają w kolejce, dopóki nie zostaną obsłużone albo nie wygasną.
5. Odśwież kartę, aby sprawdzić tę prośbę. Narzędzie `vaultcenter_review_status` zwraca tylko identyfikator, stan, termin i zatwierdzoną liczbę. Ogólne zapytanie `vaultcenter_request_status` dla projektu przypiętego na stałe może też zwrócić zatwierdzone nazwy i odniesienia. Żadne z tych narzędzi nie dostarcza wartości ani nie autoryzuje poleceń.

![Przegląd w aplikacji z jednym z trzech fikcyjnych projektów zaznaczonym](../assets/images/review-batch.png)

### Instalacja w klientach lokalnych {#instalar-nos-clientes-locais}

- **Codex i Claude Code** mogą używać mapy folderów opisanej wyżej. Po aktualizacji plików binarnych uruchom ponownie proces MCP. Aby uzyskać automatyczne otwieranie, zainstaluj `vaultcenter` i `vaultcenter-desktop` w tej samej wersji w tym samym zaufanym folderze.
- **Claude Desktop** pokazuje kartę z konfiguracją `mcpServers` i selektorem dla Linuksa opisanym wyżej. W Linuksie plikiem jest `~/.config/Claude/claude_desktop_config.json`. Może on przechowywać sekrety innych serwerów, więc edytuj go samodzielnie i nie wklejaj zawartości do rozmowy. Jeśli klient zrestartuje połączenie, śledź wcześniejsze prośby bezpośrednio w VaultCenter.
- **ChatGPT Desktop i Codex** z obsługą [wtyczek lokalnych](https://developers.openai.com/plugins/deploy/desktop-only) używają pakietu `vaultcenter-widget` ze strony wydań, który zawiera MCP App jako wtyczkę. Przy każdym żądaniu pyta o projekt przez Zenity. Najpierw utwórz mapę w `~/.config/vaultcenter/projects.json` z uprawnieniem `0600` i sprawdź pakiet przez `SHA256SUMS`.

```sh
tar -xzf vaultcenter-widget-0.7.1-linux-x86_64.tar.gz -C "$HOME/.local/share"
codex plugin marketplace add "$HOME/.local/share/vaultcenter-plugins-0.7.1"
codex plugin add vaultcenter@vaultcenter-local
codex plugin list --marketplace vaultcenter-local
```

Otwórz klienta ponownie i sprawdź, czy wtyczka jest włączona. Jeśli istnieje już serwer dla folderu, wybierz tylko jeden z nich do wysyłania każdej prośby. Pakiet zawiera pliki binarne i publiczne konfiguracje wtyczki. Mapę trzymaj prywatnie, poza nim. Instaluj nowy pakiet przy każdej wersji. Aby zbudować pakiet ze źródeł, skompiluj oba pliki wykonywalne według [przewodnika kompilacji](install.md#compilar) i uruchom `bash scripts/package-widget.sh` z nowym folderem poza repozytorium.

## Połącz projekt lokalny {#conectar-um-projeto-local}

Zarejestruj projekt i środowisko w aplikacji albo uruchom `vaultcenter -p editor -e dev init` w folderze projektu. Skonfiguruj klienta MCP ze ścieżką bezwzględną zainstalowanego pliku binarnego. Przykład używa domyślnego sejfu lokalnego, bez dostępu do zadania.

```json
{
  "mcpServers": {
    "vaultcenter-editor": {
      "command": "/opt/tools/vaultcenter",
      "args": ["-p", "editor", "-e", "dev", "mcp"]
    }
  }
}
```

Używaj tego samego użytkownika i katalogu danych co aplikacja. Dla już zarejestrowanego obszaru roboczego AWS dodaj `"-w", "equipe"` przed `"-p"`. Utwórz jedną konfigurację na projekt i środowisko.

## Zatwierdź prośbę {#aprovar-um-pedido}

Na przykład poproś AI o wygenerowanie `JWT_SECRET` przez VaultCenter i o poczekanie na Twoje zatwierdzenie. Dla danych uwierzytelniających wydanych przez inną usługę poproś o rejestrację zmiennej według nazwy.

1. AI otrzymuje identyfikator, stan prośby i termin w sekundach Uniksa. Prośba może dotrzeć przy zamkniętej aplikacji.
2. Otwórz odpowiedni obszar roboczy w aplikacji, wejdź w **Prośby AI** i sprawdź akcję, projekt, folder, środowisko i powiązania. Aby odrzucić, użyj **Odrzuć**.
3. Aby zapisać zewnętrzne dane uwierzytelniające, wpisz wartość w chronionym polu aplikacji. Aby zaimportować, wybierz plik w projekcie i zaznacz zmienne w podglądzie. Aby powiązać, wybierz istniejący klucz albo sprawdź sugerowane odniesienie.
4. Sprawdź miejsce docelowe i potwierdź zatwierdzenie hasłem i oknem systemowym. AI może sprawdzić potwierdzenie po identyfikatorze. Tylko zapytanie o zatwierdzoną prośbę w sesji projektu przypiętego na stałe zawiera nazwy i ścieżki autoryzowanych powiązań.

| Narzędzie | Przykładowe dane wejściowe | Skutek po zatwierdzeniu |
| --- | --- | --- |
| `vaultcenter_generate` | `{"name":"JWT_SECRET"}` | Generuje 32 losowe bajty w VaultCenter, zapisuje jako 64 znaki szesnastkowe i wiąże zmienną. |
| `vaultcenter_save` | `{"name":"MODEL_KEY"}` | Zapisuje i wiąże wartość, którą podajesz w aplikacji. |
| `vaultcenter_import` | `{}` | Importuje i wiąże wybór dokonany w aplikacji. Agent nie podaje ścieżki pliku ani nie dostaje podglądu. |
| `vaultcenter_bind` | `{"name":"API_KEY"}` | Wiąże klucz z tego samego obszaru roboczego. AI może zasugerować znane odniesienie, na przykład `{"name":"API_KEY","reference":"/local/shared/api"}`. |
| `vaultcenter_request_status` | `{"id":"44444444-3333-4222-a111-000000000000"}` | Sprawdza prośbę w tym samym obszarze roboczym, projekcie i środowisku. Nie zatwierdza ani nie odnawia prośby. |

Aby wygenerować, zapisać lub powiązać klucz, wybierz nazwę zmiennej, która jest jeszcze wolna w środowisku. Import zachowuje istniejące powiązania i pozwala ponownie użyć odniesień z tą samą wartością. W sejfie lokalnym podgląd porównuje do 60 kluczy, aby zasugerować duplikaty. W obszarze roboczym AWS podgląd nie przeszukuje sejfu w poszukiwaniu równych wartości.

Na poniższym ekranie pierwsza zmienna ponownie używa istniejącego klucza, druga tworzy klucz, a trzecia zostaje poza importem. Klient MCP otrzymuje dwa wybrane powiązania dopiero po zatwierdzeniu.

![Podgląd importu w aplikacji z fikcyjnym projektem i ukrytymi wartościami](../assets/images/pedidos-da-ia.png)

Prośba może być oczekująca (`pending`), w toku (`processing`), zatwierdzona (`approved`), odrzucona (`rejected`), wygasła (`expired`), nieaktualna (`stale`) lub zakończona błędem (`failed`). Oczekujące prośby wygasają po 15 minutach. Limit to 50 otwartych próśb na obszar roboczy. Potwierdzenie jest dostępne do 24 godzin od utworzenia. W razie błędu sprawdź sejf, zanim powtórzysz operację.

Zmiana powiązań unieważnia autoryzacje poleceń w tym środowisku. Uruchom ponownie serwer MCP, aby pracować z nową rewizją. Poprzednia sesja nadal może sprawdzić potwierdzenie po identyfikatorze. Prośby nie pozwalają odczytywać wartości, zatwierdzać, wyświetlać kluczy, wybierać plików ani zapisywać wartości otrzymanych przez protokół.

## Test na danych fikcyjnych {#testar-com-dados-ficticios}

Zainstaluj [CLI](cli.md), uruchom raz `vaultcenter demo` i zarejestruj serwer lokalny w kliencie MCP. Poniższy przykład używa formatu klientów z sekcją `mcpServers`. Użyj ścieżki bezwzględnej zaufanej instalacji pliku binarnego.

```json
{
  "mcpServers": {
    "vaultcenter-demo": {
      "command": "/opt/tools/vaultcenter",
      "args": ["-w", "demo", "-p", "transcritor", "-e", "dev", "mcp", "--", "simular"]
    }
  }
}
```

Poproś agenta o wywołanie `vaultcenter_status`. Demo zaczyna od jednej zmiennej. Uruchom `vaultcenter -w demo save /demo/shared/openai --expected-version 1` w nowym profilu demo, aby zasymulować rotację. Następna diagnostyka wskaże nieaktualne odniesienie. `vaultcenter_run` aktualizuje wersję syntetyczną. Pięć narzędzi kolejki zatwierdzania pojawia się tylko w obszarach lokalnych lub AWS.

## Inne narzędzia {#outras-ferramentas}

| Narzędzie | Dane wejściowe | Skutek |
| --- | --- | --- |
| `vaultcenter_status` | `{}` | Zwraca `ok`, liczbę i nazwy brakujących lub nieaktualnych zmiennych. |
| `vaultcenter_request_access` | `{"name":"MODEL_KEY"}` | Rejestruje imienną prośbę w lokalnej aktywności. Nie przyznaje dostępu ani nie wysyła wiadomości. |
| `vaultcenter_run` | `{}` | Pojawia się tylko wtedy, gdy w konfiguracji jest zadanie przypięte na stałe. Zwraca sukces lub błąd, bez wyjścia procesu. |

W prośbach używaj identyfikatorów takich jak `MODEL_KEY`. Dawne narzędzie `vaultcenter_request_access` tworzy tylko wpis w aktywności. Aby poprosić o zmianę z zatwierdzeniem w aplikacji, użyj narzędzi kolejki.

## Powiąż zadanie {#vincular-uma-tarefa}

Wybierz program o ograniczonym czasie działania, bez interaktywnego wejścia. Sprawdź repozytorium, plik wykonywalny, skrypty i zależności. Polecenie otrzymuje wartości w środowisku, tak samo jak każdy proces potomny, który je odziedziczy. Nadal będzie mogło korzystać z plików i sieci zgodnie z uprawnieniami systemu operacyjnego.

```sh
vaultcenter -w equipe -p editor -e dev approve -- /opt/tools/editor check
```

Potem użyj tych samych argumentów w konfiguracji serwera.

```json
["-w", "equipe", "-p", "editor", "-e", "dev", "mcp", "--", "/opt/tools/editor", "check"]
```

Przy każdym uruchomieniu rdzeń sprawdza rewizję projektu, tożsamość folderu, plik wykonywalny i jego SHA-256, argumenty, zmienne i termin. Zatwierdzenie domyślnie obowiązuje 60 minut. Ustaw przedział od 1 do 1440 przez `approve --ttl-minutes 15 -- ...`. Zablokowanie okna nie anuluje obowiązującej autoryzacji. Serwer utrwala rewizję przy starcie. Jeśli powiązania się zmienią, uruchom MCP ponownie i sprawdź uprawnienia.

Proces startuje z czystym środowiskiem, tylko z autoryzowanymi zmiennymi i, w Uniksie, ze stałym `PATH`. Tryb agenta odrzuca zmienne sterujące, porzuca trzy strumienie procesu i ogranicza wykonanie do pięciu minut. Agent otrzymuje tylko wynik. Operacja jest zapisywana w katalogu lokalnym.

Aby zapobiec nowym uruchomieniom, uruchom `vaultcenter -w equipe -p editor -e dev revoke -- /opt/tools/editor check`. Unieważnienie nie kończy procesu, który już otrzymał zmienne. Zmiana powiązań także unieważnia wcześniejsze zatwierdzenia.

## Granica zaufania {#fronteira-de-confianca}

- Skonfiguruj serwer w lokalizacji kontrolowanej przez właściciela, poza cudzymi repozytoriami. Używaj jednego procesu na środowisko i tożsamości AWS z minimalnym dostępem.
- Jeśli agent ma też nieograniczony dostęp do terminala, profilu AWS lub plików użytkownika, może działać poza ograniczeniami protokołu. Oddziel agenta od użytkownika, który utrzymuje dane uwierzytelniające, zawsze gdy to jest ryzykiem.
- Używaj `vaultcenter_run` tylko z zadaniami zaufanymi. Serwer obsługuje jedno żądanie naraz i czeka na zakończenie zadania albo na limit pięciu minut.
- Komunikacja używa jednej wiadomości JSON-RPC na linię, z limitem 64 KiB na odebraną wiadomość. Klient zaczyna od `initialize` i `notifications/initialized`. Serwer nie otwiera portu sieciowego.
