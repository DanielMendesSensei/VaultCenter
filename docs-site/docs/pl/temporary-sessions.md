---
title: Tymczasowe sesje AWS
---

# Tymczasowe sesje AWS dla zadania lokalnego

`vaultcenter-session` przekazuje tymczasowe dane uwierzytelniające programowi wybranemu przez właściciela sejfu. Używa profilu, konta i regionu [już połączonego obszaru roboczego AWS](aws.md). Działa w terminalu, bez narzędzia wykonywania w MCP i bez tworzenia klucza w sejfie, w SSM ani w pliku `.env`.

## Kiedy używać {#quando-usar}

Używaj do krótkiego zadania, którego wynik można zweryfikować kodem wyjścia albo oczekiwanym skutkiem w usłudze. Program działa w bieżącym folderze, bez standardowego wejścia, standardowego wyjścia i wyjścia błędów. VaultCenter podaje kod wyjścia. Nie używaj z usługami, które muszą działać stale, ani do otwierania interaktywnego terminala.

Skompiluj poleceniem `cargo build --release --locked -p vaultcenter --bin vaultcenter-session`. Przykłady używają fikcyjnych nazw. Zamień obszar roboczy, rolę i ścieżkę na zainstalowany program.

### Przejęcie roli na 15 minut {#assumir-uma-funcao-por-15-minutos}

```sh
vaultcenter-session -w equipe \
  --role-arn arn:aws:iam::111122223333:role/dev/Leitor \
  --minutes 15 -- /opt/exemplo/bin/verificar
```

Rola musi istnieć na koncie obszaru roboczego i pozwalać podmiotowi profilu na jej przejęcie. Wybierz rolę z minimalnymi uprawnieniami potrzebnymi do zadania. [STS AssumeRole](https://docs.aws.amazon.com/STS/latest/APIReference/API_AssumeRole.html) wydaje nową sesję po zatwierdzeniu. W tym poleceniu domyślny czas to 15 minut, a limit 60. Stałe dane uwierzytelniające profilu mogą podpisać żądanie do STS, ale nigdy nie są przekazywane programowi. Nie ma tworzenia ról ani zmiany polityk IAM.

### Wykorzystanie pozostałego czasu sesji profilu {#reutilizar-o-tempo-restante-de-uma-sessao-de-perfil}

```sh
vaultcenter-session -w equipe -- /opt/exemplo/bin/verificar
```

Bez `--role-arn` profil musi dostarczyć tymczasowe dane uwierzytelniające z tokenem, znanym terminem ważności i pozostałą ważnością od 30 sekund do 60 minut. Jeśli sesja SSO trwa dłużej, użyj roli o krótszym czasie. Polecenie nie otwiera przeglądarki, nie odnawia logowania interaktywnie ani nie przyjmuje stałych danych uwierzytelniających jako zastępstwa.

## Co sprawdzić przed zatwierdzeniem {#o-que-conferir-antes-de-aprovar}

1. Sprawdź konto, profil, region, rolę lub tryb sesji, folder, plik wykonywalny, SHA-256 i argumenty. Nie umieszczaj sekretów w argumentach. Pojawiają się w przeglądzie i mogą zostać zapisane w historii terminala.
2. Wpisz `EXECUTAR` i lokalne hasło VaultCenter. Przegląd wygasa po pięciu minutach i obowiązuje jednokrotnie. Program jest sprawdzany ponownie przed startem. Kolejne uruchomienie wymaga kolejnej autoryzacji.
3. Sprawdź kod wyjścia. Zdarzenie `awsSession` rejestruje obszar roboczy, region, godzinę i wynik po próbie, bez argumentów i wartości danych uwierzytelniających.

Klient odpytuje [GetCallerIdentity](https://docs.aws.amazon.com/STS/latest/APIReference/API_GetCallerIdentity.html), aby potwierdzić konto źródłowe. Gdy jest rola, weryfikuje też tożsamość nowej sesji wydanymi danymi uwierzytelniającymi. Inne konto, niezgodna rola, brak tokenu, klucz stały, nieznany termin ważności lub czas poza zakresem przerywają operację.

Program otrzymuje `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`, `AWS_SESSION_TOKEN`, `AWS_REGION` i `AWS_DEFAULT_REGION` w czystym środowisku. Zapytania do metadanych EC2 i zastępowanie punktów końcowych przez konfigurację są wyłączone. Profil źródłowy i inne klucze z sejfu nie są wstrzykiwane. Launcher ogranicza oczekiwanie do pozostałego czasu sesji i próbuje zakończyć zadanie po osiągnięciu tego limitu. Faktyczne wygaśnięcie wymusza AWS.

**Program i jego potomkowie mogą używać lub kopiować dane uwierzytelniające.** Uruchamiaj tylko zaufany kod. Sprawdzenie pliku wykonywalnego nie obejmuje zależności, skryptów przekazanych jako argumenty ani dostępów wykonywanych przez sam program. Prefiks SSM obszaru roboczego ogranicza operacje VaultCenter, nie uprawnienia sesji w IAM. Zakończenie zadania nie unieważnia sesji w AWS. Dane mogą pozostać ważne do wygaśnięcia.

## Amazon Bedrock {#amazon-bedrock}

Program używający SDK AWS z uwierzytelnianiem SigV4 może użyć powyższej sesji, o ile rola dopuszcza operację i model. Klient wymagający `AWS_BEARER_TOKEN_BEDROCK` potrzebuje innego formatu. AWS oferuje [oficjalny generator krótkotrwałych tokenów dla Bedrock](https://docs.aws.amazon.com/bedrock/latest/userguide/api-keys-generate.html) dla Pythona, JavaScriptu i Javy. Zgodny konsument może wywołać generator w pamięci na podstawie sesji tymczasowej. Token dziedziczy uprawnienia podmiotu i wygasa najpóźniej wraz z sesją źródłową. VaultCenter nie konwertuje stałego klucza Bedrock ani nie zapisuje wygenerowanego tokenu.
