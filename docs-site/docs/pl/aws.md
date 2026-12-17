---
title: AWS Parameter Store
---

# AWS Parameter Store

Sejf lokalny wystarcza osobie pracującej samodzielnie. Aby dzielić klucze z zespołem, podłącz prefiks AWS Systems Manager Parameter Store. VaultCenter pracuje z hierarchicznymi parametrami typu `SecureString` i nigdy nie przenosi wartości między sejfem lokalnym a AWS.

## Połącz z poziomu aplikacji {#conectar-pelo-app}

1. Skonfiguruj profil AWS CLI v2 z [dostępem ograniczonym do prefiksu projektu](#exemplo-de-politica-de-leitura). Otwórz selektor sejfów i wybierz połączenie konta. Wybierz profil i region.
2. Sprawdź konto, które rozpoznał STS. Nadaj sejfowi nazwę i podaj folder, na przykład `/equipe/dev`. Używaj osobnych sejfów dla konta prywatnego i konta organizacji.
3. W sekcji **Klucze** wybierz istniejący parametr albo utwórz `SecureString`. W sekcji **Projekty** zarejestruj folder i środowisko. Użyj **Powiąż**, aby powiązać ścieżkę z nazwą, jakiej oczekuje program.
4. Aby przenieść dane z pliku, otwórz **Import pliku .env**. Sprawdź nazwy, duplikaty i miejsca docelowe. Oryginalny plik zostaje zachowany, a import odmawia nadpisania innej wartości.
5. Autoryzuj zaufane polecenie i uruchom je. Proces otrzymuje zmienne w środowisku, a przy następnym uruchomieniu zaktualizowane wersje.

Jeden parametr może obsługiwać więcej niż jeden projekt w tym samym sejfie.

| Projekt | Otrzymana zmienna | Źródło w SSM |
| --- | --- | --- |
| Edytor | `MODEL_KEY` | `/equipe/dev/shared/model` |
| Indekser | `API_KEY` | `/equipe/dev/shared/model` |

Porównywanie duplikatów jest opcjonalne i odbywa się w pamięci. Zwykłe wyszukiwanie kluczy pobiera tylko metadane. Historia pozwala przywrócić poprzednią wersję jako nową. Wymiana w SSM nie wydaje ani nie unieważnia klucza u zewnętrznego dostawcy. Te same kroki w terminalu są w [VaultCenter w terminalu](cli.md#conectar-uma-conta).

## Znajdź parametry w konsoli {#encontrar-os-parametros-no-console}

Parameter Store jest częścią AWS Systems Manager (SSM). W [konsoli Systems Manager](https://console.aws.amazon.com/systems-manager/parameters/) wybierz to samo konto i ten sam region co sejf i otwórz **Parameter Store**.

## Profile {#perfis}

Używaj tożsamości deweloperskiej z ograniczonymi uprawnieniami. Dla IAM Identity Center skonfiguruj profil poleceniem `aws configure sso` i odnawiaj sesję poleceniem `aws sso login --profile equipe-dev`. Profile logowania przez konsolę używają `aws login --profile equipe-dev`, jeśli obsługuje je Twoja instalacja AWS CLI v2.

Aplikacja desktopowa używa AWS CLI z `PATH`, aby wyliczyć profile i otworzyć logowanie. SDK Rust rozwiązuje wybrany profil i sprawdza konto przez STS. Profile zależne od `credential_process` nie są obsługiwane. Używaj regionów komercyjnych partycji `aws`. Punkty końcowe STS i SSM są ustalane przez aplikację. Nie używaj własnych punktów końcowych ani regionów chińskich.

## Przykład polityki odczytu {#exemplo-de-politica-de-leitura}

Przykład używa fikcyjnego konta. Przed przypisaniem uprawnień dostosuj region, konto i prefiks. Zacznij od środowiska testowego. Sprawdź uprawnienia już przyznane przez inne polityki.

```json
{
  "Version": "2012-10-17",
  "Statement": [
    {
      "Sid": "ListMetadataInRegion",
      "Effect": "Allow",
      "Action": "ssm:DescribeParameters",
      "Resource": "*",
      "Condition": { "StringEquals": { "aws:RequestedRegion": "us-east-1" } }
    },
    {
      "Sid": "ReadOnlyProjectParameters",
      "Effect": "Allow",
      "Action": ["ssm:GetParameter"],
      "Resource": "arn:aws:ssm:us-east-1:123456789012:parameter/equipe/dev/*"
    }
  ]
}
```

Akcja [DescribeParameters](https://docs.aws.amazon.com/service-authorization/latest/reference/list_ssm.html) wymaga `Resource: "*"`. Nawet jeśli ekran filtruje wyniki, to uprawnienie pozwala poza aplikacją odpytywać metadane innych parametrów w regionie. Nie umieszczaj sekretów w nazwach ani opisach. Jeśli same nazwy wymagają izolacji, rozdziel konta.

- Aby odpytywać i przywracać wersje, dodaj `ssm:GetParameterHistory` do drugiego bloku. To uprawnienie może też ujawnić bieżącą wersję. Traktuj je jak dostęp do odczytu sekretów.
- Aby tworzyć, importować, aktualizować lub przywracać, dodaj `ssm:PutParameter` do drugiego bloku. Weryfikacja zapisu wymaga odczytu. Żaden przepływ nie wymaga uprawnienia do usuwania.
- Porównanie i uruchomienie używają `GetParameter` pojedynczo. Nie trzeba udostępniać `GetParametersByPath` ani szerokiego dostępu do wszystkich ścieżek.
- W przypadku parametrów chronionych kluczem KMS zarządzanym przez klienta sprawdź także politykę tego klucza. Ogranicz uprawnienia do właściwego klucza. Odczyt wymaga `kms:Decrypt`, zapis w warstwie Standard używa `kms:Encrypt`, a w zaawansowanej `kms:GenerateDataKey`. Zobacz [dokumentację szyfrowania Parameter Store](https://docs.aws.amazon.com/systems-manager/latest/userguide/secure-string-parameter-kms-encryption.html).
- Nowe parametry używają warstwy Standard. Aby wymusić własny klucz przy zapisie, podaj pełny ARN klucza KMS podczas łączenia obszaru roboczego albo użyj `connect --kms-key-id ARN`. Klucz musi należeć do wybranego regionu i konta. Gdy ARN nie zostanie podany, domyślnym wyborem przy tworzeniu jest `alias/aws/ssm`. Aktualizacje zachowują istniejący klucz i warstwę, a są odrzucane, jeśli identyfikator różni się od wymaganego ARN. Opcja nie migruje istniejących parametrów ani nie ogranicza odczytów przez KMS. Ograniczenie odczytu zastosuj przez IAM i politykę klucza. Limit zapisu w aplikacji to 4096 bajtów.

Aplikacja nie tworzy użytkowników, nie zmienia polityk IAM, nie przyznaje dostępu między kontami ani nie zakłada kluczy KMS. Przed włączeniem zapisu przejrzyj [wskazówki dotyczące dostępu do Parameter Store](https://docs.aws.amazon.com/systems-manager/latest/userguide/parameter-store-setting-up.html).
