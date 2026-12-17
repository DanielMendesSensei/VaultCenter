# Pierwsze kroki

Ten przewodnik prowadzi od pierwszego odblokowania do programu, który dostaje właściwy klucz. Zajmuje około dziesięciu minut. Jeśli wolisz najpierw zobaczyć działającą aplikację, zacznij od [dema z przykładowymi danymi](#experimentar-com-dados-de-exemplo).

## Utwórz hasło lokalne {#criar-a-senha-local}

Otwórz VaultCenter w sesji graficznej i utwórz hasło o długości co najmniej 12 znaków. Odblokowuje ono okno i chroni operacje wrażliwe, w aplikacji i w terminalu. Kto używał wersji 0.1, loguje się tym samym hasłem.

Przy pierwszym uruchomieniu język podąża za językiem systemu. Aby go zmienić, użyj selektora na samym ekranie logowania albo później w sekcji **Ustawienia**.

## Zapisz pierwszy klucz {#guardar-a-primeira-chave}

1. W sekcji **Sejf lokalny** otwórz **Klucze** i kliknij **Nowy klucz**. Gdy sejf jest pusty, przycisk nazywa się **Utwórz klucz**.
2. W polu **Ścieżka w sejfie** wybierz nazwę mówiącą, do czego służy klucz, na przykład `/local/shared/model`. Wklej wartość w polu **Wartość klucza**.
3. Zapisz. Klucz pojawi się na liście w wersji `v1`.

Aby później sprawdzić wartość, **Pokaż klucz** wyświetla zawartość przez 15 sekund, a **Kopiuj klucz** próbuje wyczyścić schowek po 30 sekundach. Obie akcje wymagają hasła lokalnego.

Aby wczytać cały plik, użyj **Import pliku .env**. Aplikacja pokazuje nazwy, wskazuje duplikaty i pozwala wybrać miejsce docelowe każdej zmiennej. Oryginalny plik zostaje na miejscu, a import odmawia nadpisania innej wartości, która jest już zapisana.

!!! warning "Pęk kluczy musi być dostępny"
    W Linuksie sejf korzysta z Secret Service sesji, na przykład GNOME Keyring. Jeśli aplikacja zgłasza, że pęk kluczy jest niedostępny, odblokuj go i spróbuj ponownie. Zobacz [Rozwiązywanie problemów](troubleshooting.md#chaveiro-indisponivel).

## Powiąż klucz z projektem {#ligar-a-chave-a-um-projeto}

1. W sekcji **Projekty** zarejestruj folder projektu i środowisko, zwykle `dev`.
2. Kliknij **Powiąż** i powiąż nazwę, jakiej oczekuje program, na przykład `MODEL_KEY`, ze ścieżką `/local/shared/model`.
3. Powtórz to w innym projekcie, jeśli chcesz. Każdy projekt może używać innej nazwy dla tego samego klucza.

| Projekt | Otrzymana zmienna | Źródło |
| --- | --- | --- |
| Edytor | `MODEL_KEY` | `/local/shared/model` |
| Indekser | `API_KEY` | `/local/shared/model` |

## Autoryzuj i uruchom {#autorizar-e-executar}

VaultCenter przekazuje wartości tylko poleceniu, które zostało sprawdzone. Przed autoryzacją sprawdź plik wykonywalny, folder i argumenty. Autoryzacja obowiązuje przez ograniczony czas i sama wygasa, gdy zmienisz folder albo powiązania projektu.

W terminalu przebieg wygląda tak:

```sh
vaultcenter -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -p editor run -- /opt/tools/editor check
```

Program otrzymuje zmienne w środowisku. Gdy klucz dostanie nową wersję, program otrzyma ją przy następnym uruchomieniu. Polecenie `vaultcenter -p editor doctor` wskazuje, kto nadal ma starą wersję. Szczegóły są w [VaultCenter w terminalu](cli.md#autorizar-e-executar).

## Utwórz pierwszą kopię zapasową {#criar-o-primeiro-backup}

Otwórz **Ustawienia → Utwórz kopię zapasową**, potwierdź hasło i wybierz frazę odzyskiwania o długości co najmniej 16 znaków. Plik `.vcbackup` zachowaj na innym urządzeniu, a frazę w innym miejscu.

!!! danger "Samo hasło niczego nie odzyska"
    Wartości zależą od klucza przechowywanego w systemowym pęku kluczy. Jeśli oryginalny pęk kluczy przepadnie, a nie ma kopii, którą można odzyskać, hasło VaultCenter nie przywróci wartości. [Przewodnik po sejfie lokalnym](local-vault.md#criar-uma-copia) wyjaśnia, jak przetestować odzyskiwanie.

## Wypróbuj z przykładowymi danymi {#experimentar-com-dados-de-exemplo}

Na pierwszym ekranie wybierz **Wypróbuj z przykładowymi danymi**. Demo używa wartości syntetycznych, nie łączy się z AWS, nie otwiera plików z sekretami i nie uruchamia programów.

1. Wybierz **OpenAI**. Oba projekty używają tego samego klucza pod różnymi nazwami.
2. Kliknij **Symuluj rotację**. Wersja klucza rośnie, a oba projekty zostają oznaczone jako nieaktualne.
3. Kliknij **Uruchom ponownie** tylko w jednym projekcie. Porównaj wersje i otwórz **Historia**, aby zasymulować przywrócenie.

Demo zachowuje stan między sesjami. Ten sam scenariusz istnieje w terminalu:

```sh
vaultcenter demo
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

## Następne kroki {#proximos-passos}

- Poznaj słownictwo aplikacji w [Pojęciach](concepts.md).
- Podłącz konto AWS, aby dzielić klucze z zespołem, w [AWS Parameter Store](aws.md).
- Pozwól agentowi AI prosić o klucze bez widzenia wartości w [Agenci i MCP](agents.md).
- Skonfiguruj przypomnienia o terminach w [Rotacja i alerty](rotation.md).
