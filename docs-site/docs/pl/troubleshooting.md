# Rozwiązywanie problemów

Typowe problemy, co oznaczają i co robić. Jeśli Twojego przypadku tu nie ma, otwórz [zgłoszenie na GitHubie](https://github.com/DanielMendesSensei/VaultCenter/issues) z danymi fikcyjnymi. W sprawie luk w bezpieczeństwie użyj [kanału prywatnego](security.md#comunicar-problemas).

## Pęk kluczy niedostępny {#chaveiro-indisponivel}

Sejf lokalny przechowuje klucz szyfrowania w systemowym pęku kluczy. W Linuksie wymaga to sesji graficznej z Secret Service, na przykład GNOME Keyring.

1. Sprawdź, czy sesja graficzna jest zalogowana, a nie tylko przez SSH.
2. Odblokuj pęk kluczy i spróbuj ponownie.
3. Jeśli wpis w pęku kluczy zniknął, nie kasuj katalogu ani nie instaluj aplikacji ponownie: to nie odzyska klucza. Zachowaj stary folder i odzyskaj kopię zapasową w osobnej instalacji, jak pokazuje [przewodnik po sejfie lokalnym](local-vault.md#recuperar-em-outro-computador).

## Aplikacja się nie otwiera: wersja glibc {#o-app-nao-abre-versao-da-glibc}

Opublikowane buildy wymagają glibc 2.39 lub nowszej. Starsze dystrybucje pokazują błąd z `GLIBC_2.39 not found`. Zaktualizuj dystrybucję albo [skompiluj ze źródeł](install.md#compilar).

## `vaultcenter: command not found` {#vaultcenter-command-not-found}

Pakiety RPM i DEB umieszczają CLI w `/usr/lib/vaultcenter/bin`, poza `PATH`. Utwórz dowiązanie w `~/.local/bin`, jak pokazuje [instalacja](install.md#instalar).

## Agent nie widzi narzędzi VaultCenter {#o-agente-nao-ve-as-ferramentas}

Przy prywatnej mapie projektów serwer MCP oferuje narzędzia tylko wtedy, gdy proces startuje w zarejestrowanym folderze. Poza mapą celowo nie ma narzędzi.

- Sprawdź, czy klient otworzył sesję w folderze projektu.
- Sprawdź, czy folder jest w `~/.config/vaultcenter/projects.json`.
- Po zmianie powiązań uruchom sesję MCP ponownie. Stara sesja nadal używa poprzedniej rewizji.

Szczegóły są w [Agenci i MCP](agents.md#usar-varios-projetos-locais-com-uma-configuracao).

## Prośba AI zniknęła {#o-pedido-da-ia-sumiu}

Oczekujące prośby wygasają po 15 minutach. Poproś agenta ponownie i otwórz **Prośby AI** w odpowiednim sejfie. Jeśli karta przeglądu nie pojawia się na czacie, użyj **Sejf lokalny → Prośby AI → Sprawdź grupę**.

## Karta pojawia się bez przycisków {#o-cartao-aparece-sem-botoes}

W wersjach 0.6.0 i 0.7.0 karta MCP App zatrzymuje się na "Review in VaultCenter", bez **Sprawdź na tym komputerze**. Klient blokuje skrypt karty, ponieważ jego skrót w polityce bezpieczeństwa (CSP) karty był w tych wersjach nieaktualny. Wersja 0.7.1 naprawia ten błąd: zaktualizuj VaultCenter i uruchom klienta AI ponownie. Do czasu aktualizacji prośba pozostaje ważna: otwórz **Sejf lokalny → Prośby AI** w aplikacji i zatwierdź ją tam.

## Selektor projektu się nie pojawia {#o-seletor-de-projeto-nao-aparece}

Tryb `--choose-project`, używany w klientach bez stałego folderu, takich jak Claude Desktop, otwiera selektor przez Zenity. Zainstaluj Zenity i sprawdź, czy klient działa w Twojej sesji graficznej.

## `doctor` kończy się kodem 2 {#doctor-termina-com-codigo-2}

Diagnostyka używa trzech kodów wyjścia:

| Kod | Znaczenie |
| --- | --- |
| `0` | Wszystko aktualne. |
| `2` | Brakuje którejś nazwy albo jakiś program działał na starej wersji. Uruchom program ponownie lub sprawdź powiązania. |
| `1` | Zapytanie się nie powiodło, na przykład przez wygasłą sesję AWS. |

## Uruchomienie zostało odrzucone {#a-execucao-foi-recusada}

Autoryzacja przestaje obowiązywać, gdy zmieni się folder, powiązanie lub plik wykonywalny. Rdzeń porównuje SHA-256 pliku wykonywalnego przy każdym uruchomieniu, więc aktualizacja programu także wymaga nowego zatwierdzenia. Sprawdź polecenie i autoryzuj ponownie.

Poza interaktywnym terminalem uruchomienie działa w trybie ograniczonym: bez wejścia i bez wyjścia, z limitem pięciu minut.

## Sesja AWS wygasła {#a-sessao-aws-expirou}

Odnów logowanie profilu poleceniem `aws sso login --profile <perfil>` albo `aws login --profile <perfil>` i spróbuj ponownie. Profile zależne od `credential_process` nie są obsługiwane, podobnie jak regiony chińskie. Zobacz [AWS Parameter Store](aws.md#perfis).

## Import odrzucił wartość {#a-importacao-recusou-um-valor}

Import nie zastępuje innej wartości, która jest już zapisana w miejscu docelowym. Wybierz inną ścieżkę albo sprawdź, która z dwóch jest właściwa, zanim zapiszesz nową wersję. Jeśli błąd sieci przerwie kilka tworzeń w AWS, sprawdź `list` i `audit`, zanim powtórzysz.

## Tłumaczenie wygląda na błędne {#uma-traducao-parece-errada}

Tłumaczenia aplikacji i tej dokumentacji wykonano z pomocą AI i nie przeszły jeszcze weryfikacji przez native speakerów. W oknach dialogowych aplikacji przycisk **English** pokazuje tekst referencyjny. Zanim cokolwiek zatwierdzisz, sprawdź folder, środowisko, akcję i miejsce docelowe. Poprawki są mile widziane; zobacz [Języki](languages.md#como-contribuir).
