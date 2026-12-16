---
title: Sejf lokalny
---

# Sejf lokalny i odzyskiwanie

Aby podłączyć programy deweloperskie w Linuksie, zobacz [lokalne autoryzacje aplikacji](local-apps.md).

## Pierwsze uruchomienie {#primeira-abertura}

Otwórz VaultCenter w sesji graficznej. Hasło lokalne, co najmniej 12 znaków, kontroluje odblokowanie i operacje chronione. System operacyjny przechowuje losowy klucz szyfrowania osobno dla każdej instalacji. Aplikacja nie wymaga rejestracji, serwera ani profilu AWS. Przy pierwszym dostępie do sejfu może pojawić się prośba o odblokowanie pęku kluczy sesji.

| System | Usługa pęku kluczy | Weryfikacja |
| --- | --- | --- |
| Linux | Secret Service przez sesję D-Bus, na przykład GNOME Keyring | Przetestowane na Fedorze |
| macOS | Keychain | Integracja skonfigurowana, test natywny w toku |
| Windows | Menedżer poświadczeń | Integracja skonfigurowana, test natywny w toku |

Jeśli pęk kluczy jest niedostępny, sprawdź logowanie w sesji graficznej, odblokuj pęk kluczy i spróbuj ponownie. Aplikacja odmawia zapisywania wartości bez ochrony. Jeśli oryginalny wpis w pęku kluczy zniknął, zachowaj stary folder i użyj kopii zapasowej w innej instalacji. Skasowanie katalogu ani ponowna instalacja aplikacji nie odzyskają klucza.

## Utwórz kopię {#criar-uma-copia}

1. Wybierz **Sejf lokalny** i otwórz **Ustawienia → Utwórz kopię zapasową**.
2. Potwierdź hasło lokalne. Wybierz długą, unikalną frazę odzyskiwania, co najmniej 16 znaków, i potwierdź ją.
3. Wybierz nowy plik z rozszerzeniem `.vcbackup`. Kopię zachowaj na innym urządzeniu, a frazę osobno. Odświeżaj kopię po wymianie kluczy.
4. Aby przetestować, odzyskaj kopię do pustego sejfu. Sprawdź liczbę kluczy i wersje w historii.

Plik zawiera ścieżki, wartości, numery wersji i daty wszystkich wersji lokalnych. Poza kopią zostają profile AWS, parametry SSM, klucz systemowy, weryfikator hasła, zdarzenia, foldery, projekty, powiązania i autoryzowane polecenia. Użyj [manifestu odniesień](cli.md#transportar-apenas-referencias), jeśli musisz przenieść także powiązania. Przejrzyj każdy projekt, zanim ponownie zaautoryzujesz polecenia.

## Odzyskiwanie na innym komputerze {#recuperar-em-outro-computador}

Ustaw hasło w nowej instalacji. Na ekranie pustego sejfu lokalnego wybierz **Przywróć kopię zapasową**. Wpisz hasło tej instalacji i frazę, która chroniła kopię. Wybierz plik i potwierdź. Przywracanie sprawdza autentyczność pliku, szyfruje ponownie wszystkie wersje kluczem miejsca docelowego i zapisuje cały zestaw w jednej transakcji. Błędna fraza, uszkodzony plik albo sejf, który już ma klucze, przerywają operację.

Jeśli oryginalny komputer utracił dostęp do pęku kluczy, zachowaj stare pliki. Możesz otworzyć inną instalację bez ich nadpisywania. W Linuksie wybierz nowy katalog i zawsze używaj tej samej ścieżki bezwzględnej, gdy wracasz do tej instalacji.

```sh
install -d -m 700 "$HOME/.local/share/vaultcenter-recovery"
VAULTCENTER_HOME="$HOME/.local/share/vaultcenter-recovery" vaultcenter-desktop
```

Hasło VaultCenter, plik bazy lub kopia bez frazy nie wystarczą do odzyskania wartości. Nie publikuj kopii zapasowej, nawet zaszyfrowanej.

## Automatyczne kopie w Linuksie {#copias-automaticas-no-linux}

[Opcjonalna usługa dla S3](s3-backup.md) tworzy kopie, które da się odzyskać tą samą frazą serii. Włączenie wymaga świeżej kopii, hasła lokalnego i niezależnej autoryzacji w terminalu. Usługę trzeba zainstalować i skonfigurować osobno.

## Aktualizacja z wersji 0.1 {#atualizar-da-versao-0-1}

Aplikacja zachowuje rejestry kont, projekty, odniesienia i hasło. Sejf lokalny zaczyna jako pusty. Jeśli `local` było już nazwą konta AWS, aplikacja wybiera następną wolną nazwę, na przykład `local-2`. W CLI pominięcie `-w` zawsze wybiera sejf urządzenia. Ścieżki lokalne zaczynają się od `/local/`.

Pierwsze otwarcie katalogu usuwa stare zatwierdzenia prawdziwych poleceń i ogranicza historię do ostatnich 200 zdarzeń na sejf. Syntetyczna baza dema może mieć uprawnienia obniżone z 0644 do 0600. W przypadku prawdziwego katalogu odtworzonego w Linuksie aplikacja wymaga prywatnego folderu użytkownika, zwykle 0700, i prywatnych plików, zwykle 0600. Przed poprawianiem uprawnień sprawdź właściciela i pochodzenie kopii zapasowej. Dowiązania do tych plików nie są akceptowane.

## Format wersji 1 {#formato-da-versao-1}

Wartości w SQLite używają XChaCha20-Poly1305 z kluczem 256-bitowym i losowym 192-bitowym nonce przy każdym zapisie. Uwierzytelnienie wiąże każdą wartość z tożsamością instalacji, ścieżką, wersją i datą. Nazwy, wersje i daty są widoczne w lokalnej bazie. Weryfikacja chroni odczytywane rekordy, ale nie przeszkadza komuś, kto kontroluje dysk, usunąć plik albo przywrócić wcześniejszą wersję całej bazy.

Kopia zapasowa o rozmiarze do 64 MiB zaczyna się od `VCBACK01`, soli 16 bajtów i nonce 24 bajty. Sól jest losowana przy każdej kopii ręcznej i raz dla serii automatycznej. Każdy plik dostaje nowy losowy nonce. Profil Argon2id v19 używa 64 MiB, trzech iteracji, jednej ścieżki i wyjścia 32 bajty. Cała zawartość jest uwierzytelniana przez XChaCha20-Poly1305. Aplikacja otwiera plik w pamięci i nie zapisuje tymczasowego pliku z tekstem jawnym.
