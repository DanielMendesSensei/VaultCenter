---
title: Programy lokalne
---

# Programy lokalne w Linuksie

Opcjonalny program `vaultcenter-app` uruchamia programy powiązane z projektami deweloperskimi z sejfu lokalnego. Przegląd wykonuje właściciel sejfu w terminalu. To uprawnienie jest niezależne od zatwierdzeń poleceń MCP i nie dodaje narzędzi do serwera MCP.

## Zanim zaczniesz {#antes-de-usar}

Używaj tylko w sesji osobistej i z adapterem, którego kod został sprawdzony. Każdy adapter to lokalny program w Pythonie. Otrzymuje wartości zmiennych przez środowisko. Kod aplikacji i procesy potomne mogą mieć dostęp do danych uwierzytelniających. Wybieraj tylko potrzebne nazwy i usuwaj zmienne ze środowiska podprocesów, które ich nie używają. Każdy proces tego samego użytkownika, który potrafi uruchomić launcher, może zażądać autoryzowanego profilu. Chroń także to konto systemowe.

Launcher sprawdza ścieżkę, tożsamość folderu, powiązania, interpreter, adapter i pliki wymienione w profilu. Sprawdzenie nie obejmuje automatycznie wszystkich zależności ani nie zapobiega równoczesnej podmianie plików przez inny proces tego samego konta. Używaj prywatnych folderów i unikaj projektów, które wykonują cudzy kod bez przeglądu. Izolację sieciową trzeba zaimplementować w weryfikatorze każdego projektu. Opcja `check` zamyka standardowe wejście i odrzuca wyjścia.

## Przygotuj profil {#preparar-um-perfil}

Skompiluj poleceniem `cargo build --release --locked -p vaultcenter --bin vaultcenter-app`. Zainstaluj plik binarny w chronionym folderze osobistym. Utwórz prywatny folder w `~/.local/lib/vaultcenter/consumers/` na swoje adaptery. Każdy plik musi mieć uprawnienie `0600` lub `0700`. Systemowy Python wykonuje plik z `-I -B`. Między launcherem a adapterem nie ma interpretera poleceń.

Plan trzymaj w prywatnym pliku JSON, poza repozytorium. Używaj rzeczywistych ścieżek bezwzględnych. Przykład zakłada, że projekt jest już zarejestrowany w środowisku `dev`.

```json
[
  {
    "id": "exemplo-check",
    "project": "exemplo",
    "dir": "/home/usuario/projeto",
    "source": ".env",
    "script": "/home/usuario/.local/lib/vaultcenter/consumers/conferir.py",
    "args": [],
    "files": ["/home/usuario/projeto/carregador.py"],
    "forward": false,
    "check": true,
    "names": ["EXAMPLE_TOKEN"]
  }
]
```

Brak pola `names` lub puste `names` obejmuje wszystkie powiązania. Pole `source` wskazuje plik używany do początkowego porównania. Gdy `forward` jest włączone, adapter musi zweryfikować argumenty, zanim ich użyje. Nigdy nie akceptuj dowolnego programu, polecenia powłoki, folderu wtyczek ani pliku konfiguracji wybranego przez wywołującego. Nie umieszczaj danych uwierzytelniających w argumentach.

## Sprawdź i autoryzuj {#conferir-e-autorizar}

Przy lokalnym zatwierdzeniu wpisz `ATIVAR` i użyj hasła VaultCenter. Wpisywany tekst jest ukryty. Możesz spróbować do trzech razy na przegląd albo nacisnąć Enter przy pustym polu, aby anulować.

```sh
plano="$HOME/.config/vaultcenter/applications.json"
vaultcenter-app review "$plano" --details
vaultcenter-app approve "$plano" --compare --checks-only
vaultcenter-app run exemplo-check
vaultcenter-app status
```

Opcja `--compare` porównuje powiązane wartości w sejfie i w pliku oryginalnym, zanim zarejestruje autoryzacje. Różnica anuluje całą partię. Przydatny test powinien otworzyć loader aplikacji z prywatną kopią konfiguracji bez zmigrowanych linii. Sprawdź wynik, zanim usuniesz te linie z oryginału. Zachowaj szyfrowaną kopię i powtórz test po wymianie.

Aby uwzględnić profile do normalnego użytku, przejrzyj ten sam plan i zatwierdź bez `--checks-only`. Domyślna ważność to 24 godziny. Jawna opcja `--until-revoked` utrzymuje autoryzację profili do unieważnienia albo zmiany powiązań. Po wyczyszczeniu plików pomiń `--compare` przy odnawianiu. Zmiana w przypiętym pliku blokuje uruchomienie do czasu nowego przeglądu.

```sh
vaultcenter-app revoke exemplo-check
vaultcenter-app revoke --all
```

Unieważnienie dotyczy nowych uruchomień. Istniejące procesy mogą działać dalej z poprzednimi danymi uwierzytelniającymi aż do restartu. Profile nie podróżują w przenośnej kopii sejfu. Przechowuj plan i adaptery osobno i sprawdź uprawnienia po odzyskaniu instalacji.

## Dodawanie identyfikatorów po migracji {#acrescentar-identificadores-depois-da-migracao}

Gdy identyfikator publiczny ma ten sam tekst co testowe dane uwierzytelniające, utrzymuj odrębne odniesienia. Dzięki temu wymiana danych uwierzytelniających nie zmienia identyfikatora. Przygotuj plan ze wszystkimi profilami jednego projektu, tym samym folderem i tym samym plikiem źródłowym. Użyj `review` przed `approve` z opcją `--add-id=EXAMPLE_CLIENT_ID`. Opcję można powtarzać dla nazw kończących się na `_CLIENT_ID` lub `_ACCESS_KEY_ID`. Każda zmienna dostaje własne odniesienie w `/local/<projeto>/dev/`.

Przegląd pokazuje nazwy i miejsca docelowe. Plik musi pozostać taki sam aż do potwierdzenia. Nowa rewizja projektu unieważnia poprzednie autoryzacje i rejestruje tylko zatwierdzone profile. Operacja nie usuwa linii z pliku źródłowego. Powtórz testy z czystą konfiguracją, zanim zedytujesz plik. Zaktualizuj manifesty i kopie po zmianie.
