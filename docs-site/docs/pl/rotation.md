---
title: Rotacja i alerty
---

# Rotacja i alerty w sejfie lokalnym

Aktualizacja zachowuje istniejące klucze. **Żadna automatyczna rotacja nie jest domyślnie włączona.** VaultCenter pokazuje wiek kluczy lokalnych i pozwala wybrać politykę dla każdego odniesienia. Samo połączenie z Parameter Store nie daje uprawnienia do wydawania ani unieważniania danych uwierzytelniających.

## Śledź terminy ważności {#acompanhar-vencimentos}

1. Otwórz **Sejf lokalny → Klucze → Rotacja i alerty** dla wybranego klucza. Sprawdź ścieżkę, wersję i powiązane aplikacje.
2. Włącz harmonogram i użyj przypomnienia dla danych uwierzytelniających wydawanych przez usługi zewnętrzne. Ustaw odstęp od 1 do 365 dni i wyprzedzenie mniejsze niż odstęp. Możesz też podać termin ważności bieżącej wersji u dostawcy.
3. Sprawdź rewizję, wpisz hasło lokalne i zatwierdź natywne potwierdzenie. Historia polityki pokazuje 50 najnowszych zdarzeń z datą, wynikiem i wersjami. Historia wartości jest oddzielna.

Następne ostrzeżenie uwzględnia pierwszy termin, który nadejdzie, spośród wieku wersji lokalnej i podanej daty. Wiek liczy się od zapisu lokalnego, który mógł nastąpić po wydaniu. Podany termin obowiązuje do końca dnia w strefie lokalnej i przestaje obowiązywać, gdy zmieni się wersja. Nie czekaj do ostatniego dnia z wymianą danych uwierzytelniających, które mogą wygasnąć wcześniej. Ekran sygnalizuje też odniesienia bez polityki od 83 dni, z przeglądem po 90 dniach. To ostrzeżenie o wieku, bez usuwania ani zmiany wartości.

## Wygeneruj sekret do użytku wewnętrznego {#gerar-um-segredo-de-uso-interno}

Używaj **Wygeneruj nowy sekret wewnętrzny** tylko wtedy, gdy wszystkie strony integracji czytają to samo odniesienie i możesz je uruchomić ponownie w skoordynowany sposób. Ostatni element ścieżki musi być jednym z: `internal_service_token`, `internal_token`, `internal_shared_secret`, `local_service_token` lub `landing_bff_service_token`. Nazwa jest tylko wstępnym filtrem. Sprawdź przeznaczenie i format wymagany przez program.

Opcja generuje 32 losowe bajty zapisane jako 64 znaki szesnastkowe. Sejf uwierzytelnia bieżącą wersję, zapisuje kandydata, odczytuje i sprawdza wartość w tej samej transakcji. Błąd anuluje zapis. Przegląd obejmuje powiązane projekty, środowiska i zmienne. Zmiany wersji lub powiązań wymagają nowego przeglądu. Aby przyspieszyć rotację, użyj **Wykonaj rotację teraz** w zatwierdzonej już polityce generowania.

**Uruchom konsumentów ponownie.** Istniejące procesy zachowują stare środowisko. Kontrola lokalna chroni zapis, ale nie testuje usług zewnętrznych. Unikaj automatyzacji integracji, która nie toleruje przejścia między wersjami. W przypadku JWT, szyfrowania danych, webhooków, baz danych i haseł stron trzecich używaj przypomnień i procedury wystawcy.

## OpenAI z kontem usługowym {#openai-com-conta-de-servico}

Ta integracja jest opcjonalna i wymaga dedykowanego konta usługowego w projekcie OpenAI. Gdy Twoje środowisko może obejść się bez stałych danych administracyjnych, wybierz [federację tożsamości](https://developers.openai.com/api/docs/guides/workload-identity-federation). VaultCenter 0.7.0 używa [Admin API](https://developers.openai.com/api/docs/guides/api-keys), aby utworzyć nowe odniesienie. Nie przejmuje kluczy osobistych ani już istniejących. Przed włączeniem sprawdź uprawnienia organizacji i limity ważności.

Przykład używa fikcyjnych identyfikatorów i przyznaje tylko odczyt modeli. W prawdziwej aplikacji sprawdź potrzebne zakresy i powtarzaj `--scope` dla każdego dodatkowego uprawnienia. Rola konta i klucz muszą dopuszczać `api.model.read`. Nigdy nie umieszczaj danych administracyjnych w argumentach, plikach projektu ani na czacie.

```sh
vaultcenter-rotate enable-openai --alias exemplo \
  --project proj_exemplo --service-account svc_acct_exemplo \
  --scope api.model.read --interval-days 30 --lifetime-days 45 --warning-days 7
```

1. Sprawdź plan w lokalnym terminalu. Zatwierdzenie przez `ATIVAR` i hasło sejfu autoryzuje pierwsze wydanie natychmiast i kolejne wymiany. Klucz administracyjny wpisz wyłącznie w ukrytym polu. Pozostaje zaszyfrowany w tej instalacji, poza powiązaniami, MCP i przenośną kopią zapasową.
2. Klient wymaga potwierdzenia ważności, weryfikuje projekt, właściciela i stan oraz testuje uwierzytelnienie, wyświetlając modele. To zapytanie nie wykonuje wnioskowania. Dostawca może pominąć zakresy w odpowiedzi. Przed zmianą polityki dostępu sprawdź też uprawnienia w panelu.
3. Powiąż `/local/managed/openai/exemplo` w aplikacji. Przetestuj autoryzowane polecenie w każdym projekcie i środowisku, które naprawdę wykorzystuje integrację. W launcherze lokalnym użyj weryfikacji, która otrzymuje wszystkie powiązania. Pierwszy cykl czeka na co najmniej jedno powiązanie i zapisy sukcesu z bieżącą wersją.
4. W terminie VaultCenter wydaje, weryfikuje i zapisuje kolejną wersję. Poprzednia pozostaje oczekująca. Uruchom ponownie pozostałe procesy, zanim zakończysz weryfikacje. **Polecenie z kodem wyjścia zero w danym projekcie i środowisku nie dowodzi, że wszystkie procesy przeszły na nową wersję.** Ponowne sprawdzenie uwierzytelnienia i powiązań poprzedza wyłączne unieważnienie poprzedniego klucza wygenerowanego przez VaultCenter.
5. Termin ważności u dostawcy nadal obowiązuje, jeśli komputer będzie wyłączony, sieć zawiedzie, pęk kluczy będzie zablokowany albo konsument pozostanie oczekujący. Wybierz ważność dłuższą niż odstęp, z zapasem na testy. Nie nastąpi kolejne wydanie, dopóki poprzednia wymiana jest oczekująca.

### Przerwij lub uzgodnij po błędzie {#interromper-ou-reconciliar-uma-falha}

Jeśli dostawca nie potwierdzi wydania ani usunięcia, automatyzacja wstrzymuje kolejne próby tej operacji. Sprawdź w panelu konto usługowe i nazwę `VaultCenter-<alias>-v<N>`. Niepełna odpowiedź może oznaczać, że klucz został utworzony. Ustal, która wersja jest używana, zanim wycofasz dane uwierzytelniające. Nigdy nie powtarzaj wydania na ślepo.

```sh
vaultcenter-rotate disable-openai --alias exemplo
```

Wyłączenie wymaga potwierdzenia i hasła. Usuwa lokalną autoryzację administracyjną i zachowuje już wydane klucze. Aby zacząć od nowa po wyłączeniu, sprawdź dostawcę, użyj innego aliasu i przenieś powiązania. Po odzyskaniu kopii w innej instalacji szyfrowana historia pozostaje dostępna bez importowania polityk i autoryzacji poprzedniej maszyny.

## Kiedy działa harmonogram {#quando-o-agendador-roda}

Przy otwartej aplikacji desktopowej harmonogram sprawdza polityki przy starcie, a potem co 15 minut. Okno może być zablokowane. Pęk kluczy sesji musi być dostępny. Zamknięcie aplikacji zatrzymuje ten harmonogram. W Linuksie opcjonalny timer użytkownika sprawdza co godzinę, także przy zamkniętej aplikacji. Aktualizacja nie instaluje ani nie włącza żadnego timera.

Polecenie `vaultcenter-rotate tick --notify` przetwarza autoryzowane akcje, których termin już minął. **Może wykonać prawdziwe wymiany.** Wyjście zawiera tylko liczby. Opcjonalne powiadomienia używają `/usr/bin/notify-send`. Oba sposoby uruchamiania używają tej samej blokady, aby uniknąć równoczesnych cykli.

Aby zainstalować opcjonalny timer z plikami pakietu RPM lub DEB, sprawdź zawartość jednostek, zanim je włączysz. W pakiecie przenośnym zamień pierwszą linię na rozpakowany folder. Jeśli w `~/.local/bin` jest już plik wykonywalny o tej samej nazwie, sprawdź jego pochodzenie, zanim go zastąpisz.

```sh
base=/usr/lib/vaultcenter
mkdir -p "$HOME/.local/bin" "$HOME/.config/systemd/user"
install -m 700 "$base/bin/vaultcenter-rotate" "$HOME/.local/bin/"
install -m 600 "$base"/scripts/systemd/vaultcenter-rotate.{service,timer} "$HOME/.config/systemd/user/"
systemctl --user daemon-reload
systemctl --user enable --now vaultcenter-rotate.timer
systemctl --user list-timers vaultcenter-rotate.timer
```

Aby zatrzymać timer, uruchom `systemctl --user disable --now vaultcenter-rotate.timer`. Wyłącz też politykę każdego klucza, aby zatrzymać wykonywanie przez aplikację desktopową. Dystrybuowany timer zakłada domyślny folder danych w Linuksie.

Zobacz też [tymczasowe sesje AWS](temporary-sessions.md), [możliwości według dostawcy](providers.md) i [ograniczenia bezpieczeństwa](security.md).
