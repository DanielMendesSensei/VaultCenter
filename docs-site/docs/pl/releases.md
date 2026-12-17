# Wersje

VaultCenter stosuje wersjonowanie semantyczne. Pakiety każdej opublikowanej wersji są na [stronie wydań GitHuba](https://github.com/DanielMendesSensei/VaultCenter/releases), razem z plikiem `SHA256SUMS`. Wersje 0.7.3 i 0.7.2 ukazały się 17.12.2026, wersja 0.7.1 dzień wcześniej (16.12.2026), a pozostałe wersje poniżej 15.12.2026.

## 0.7.3 {#0-7-3}

Przegląd komunikatów aplikacji.

- Komunikaty interfejsu zostały przejrzane w 20 językach. Niektóre słowa miały inne znaczenie, niektóre zdania mówiły coś odwrotnego niż oryginał, a niektóre fragmenty napisano w sąsiednim języku standardowym zamiast w danej odmianie języka.
- Strony tej dokumentacji odpowiadają nowym etykietom w 16 językach.

Tłumaczenia nie zostały jeszcze sprawdzone przez rodzimych użytkowników języka.

## 0.7.2 {#0-7-2}

Języki aplikacji i MCP App.

- Karta MCP App wyświetla się teraz w 50 językach aplikacji. Podąża za językiem klienta AI, a w językach, które tego wymagają, jest pisana od prawej do lewej.
- Etykiety interfejsu poprawiono w 46 językach. Niektóre słowa pochodziły z tłumaczenia maszynowego i miały inne znaczenie, a to samo pojęcie miało dwie lub trzy nazwy.
- Przykład w polu Projekt, polecenie `aws login`, plik `desktop.phc` i numer wersji nie są już tłumaczone.

Tłumaczenia nie zostały jeszcze sprawdzone przez rodzimych użytkowników języka. Karta jest wbudowana w `vaultcenter`. Po aktualizacji uruchom klienta AI ponownie, aby proces MCP załadował nową wersję.

## 0.7.1 {#0-7-1}

Poprawka MCP App.

- Karta przeglądu znów działa w Claude i w Codex. W wersjach 0.6.0 i 0.7.0 klient blokował skrypt karty, ponieważ jego skrót w polityce bezpieczeństwa (CSP) był nieaktualny.
- Karta nazywa się teraz MCP App i podąża za design systemem aplikacji.
- Nowy test porównuje skrót skryptu z CSP i z opublikowaną wersją, aby błąd nie wrócił.

Karta jest wbudowana w `vaultcenter`. Po aktualizacji uruchom klienta AI ponownie, aby proces MCP załadował nową wersję.

## 0.7.0 {#0-7-0}

Rotacja i dane uwierzytelniające tymczasowe.

- Alerty o terminach i historia dla każdego klucza w **Sejf lokalny → Klucze → Rotacja i alerty**.
- Okresowe generowanie zgodnych sekretów wewnętrznych, z polityką zatwierdzaną dla każdego klucza.
- Opcjonalna rotacja nowych kluczy kont usługowych OpenAI.
- `vaultcenter-session`: sesje AWS STS od 15 do 60 minut dla programu zatwierdzonego w terminalu.
- Macierz [możliwości według dostawcy](providers.md).

Autoryzacje rotacji i sesji wymagają lokalnego potwierdzenia, poza MCP. Importowane klucze nadal mają tylko przypomnienia.

## 0.6.0 {#0-6-0}

Automatyczna kopia zapasowa w S3.

- Opcjonalna usługa dla Linuksa, która wysyła nową zaszyfrowaną kopię po każdej zmianie w sejfie.
- Instalator usługi jest teraz w RPM, DEB i pełnym pakiecie.
- Poprawka: długie ścieżki nie rozsadzają już wierszy kluczy i projektów.

## 0.5.0 {#0-5-0}

Przegląd na czacie i zbiorczy.

- Karta MCP App, która otwiera przegląd w aplikacji i śledzi stan oraz termin prośby, bez pokazywania wartości.
- Przegląd zbiorczy do 20 projektów deweloperskich jednym hasłem i jednym potwierdzeniem.
- `vaultcenter-app`: autoryzacja programów lokalnych w Linuksie, oddzielona od MCP.

## 0.4.0 {#0-4-0}

Języki i projekty według folderu.

- Interfejs w 50 językach, ze zmianą bez sieci.
- **Ustawienia → O VaultCenter**, z wersją, licencją i kodem źródłowym.
- Prywatna mapa projektów, aby używać tego samego klienta MCP w wielu folderach, z rejestracją zatwierdzaną w aplikacji.

## 0.3.0 {#0-3-0}

Prośby AI.

- Kolejka **Prośby AI**: agent prosi o wygenerowanie, zapisanie, zaimportowanie lub powiązanie, a Ty zatwierdzasz hasłem i potwierdzeniem systemu.
- Prośby wygasają po 15 minutach. Zmiana powiązań unieważnia autoryzacje tego środowiska.

## 0.2.0 {#0-2-0}

Sejf lokalny jako domyślny. Wersja wewnętrzna, bez opublikowanego pakietu.

- Zaszyfrowany sejf lokalny z kluczem w systemowym pęku kluczy. AWS stał się opcjonalny.
- Przenośna kopia zapasowa chroniona frazą odzyskiwania.
- Stare autoryzacje prawdziwych programów wygasają przy migracji.

## 0.1.0 {#0-1-0}

Pierwsza wersja: aplikacja desktopowa w Rust i Tauri, CLI i serwer MCP do porządkowania sekretów projektów w AWS Parameter Store.
