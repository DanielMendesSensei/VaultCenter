---
title: Start
hide:
  - toc
---

<div class="vc-hero" markdown>
<div markdown>
<span class="vc-brand">![](../assets/images/logo.png){ .vc-logo } VaultCenter</span>

# Jeden klucz do wielu projektów, bez plików `.env` rozrzuconych po dysku

VaultCenter przechowuje sekrety deweloperskie na Twoim komputerze, szyfrowane przez systemowy pęk kluczy, i przekazuje każdą wartość tylko programowi, który zostanie przez Ciebie autoryzowany. Gdy trzeba je dzielić z zespołem, podłącz AWS Parameter Store.

<div class="vc-actions" markdown>
[:lucide-download: Instalacja](install.md){ .md-button .md-button--primary }
[:lucide-bot: Instalacja z pomocą AI](ai-setup.md){ .md-button }
[:lucide-circle-play: Pierwsze kroki](quickstart.md){ .md-button }
</div>
</div>

<figure markdown>
![Ekran kluczy VaultCenter: klucz OpenAI jest w wersji 2 i zasila dwa projekty, jeden zaktualizowany, a drugi nadal w wersji 1.](../assets/images/vaultcenter.png)
</figure>
</div>

<span class="vc-status">Wersja 0.7.2 · Linux x86-64 · licencja MIT</span>

## Co możesz zrobić {#o-que-da-para-fazer}

<div class="grid cards" markdown>

-   :lucide-key-round:{ .lg } **Sejf lokalny**

    ---

    Twórz klucze, importuj plik `.env` i przechowuj każdą wersję z użyciem XChaCha20-Poly1305. Działa offline i nigdzie nie wymaga konta.

    [Sejf lokalny i odzyskiwanie](local-vault.md)

-   :lucide-folder:{ .lg } **Projekty i powiązania**

    ---

    Powiąż ten sam klucz z wieloma projektami, każdy z nazwą zmiennej, jakiej oczekuje program, i sprawdź, kto nadal używa starej wersji.

    [Pojęcia](concepts.md)

-   :lucide-bot:{ .lg } **Prośby AI**

    ---

    Agent prosi przez MCP o wygenerowanie, zapisanie, zaimportowanie lub powiązanie klucza. Ty zatwierdzasz to w aplikacji, hasłem i potwierdzeniem systemu. Wartość nigdy nie trafia do czatu.

    [Agenci i MCP](agents.md)

-   :lucide-refresh-cw:{ .lg } **Rotacja i alerty**

    ---

    Otrzymuj przypomnienia o terminach ważności, co jakiś czas generuj nowe sekrety wewnętrzne i odnawiaj klucze kont usługowych OpenAI.

    [Rotacja i alerty](rotation.md)

-   :lucide-cloud:{ .lg } **AWS, opcjonalnie**

    ---

    Podłącz prefiks Parameter Store według profilu, konta i regionu albo przekaż programowi sesję AWS, która wygasa po kilku minutach.

    [AWS Parameter Store](aws.md)

-   :lucide-hard-drive:{ .lg } **Zaszyfrowana kopia zapasowa**

    ---

    Utwórz kopię chronioną frazą odzyskiwania i, w Linuksie, wysyłaj nową kopię do własnego bucketu S3 po każdej zmianie.

    [Automatyczna kopia zapasowa w S3](s3-backup.md)

-   :lucide-terminal:{ .lg } **Terminal**

    ---

    CLI `vaultcenter` korzysta z tego samego sejfu co aplikacja: importuje, tworzy powiązania, sprawdza wersje i wykonuje autoryzowane zadania.

    [VaultCenter w terminalu](cli.md)

-   :lucide-languages:{ .lg } **50 języków**

    ---

    Interfejs podąża za językiem systemu i działa bez sieci. Ta dokumentacja jest dostępna w tych samych językach.

    [Języki](languages.md)

</div>

## Jak to działa {#como-funciona}

1. **Klucz zapisujesz raz.** Wartość jest zaszyfrowana w sejfie lokalnym. Klucz szyfrowania leży w systemowym pęku kluczy, poza bazą.
2. **Każdy projekt wskazuje na ten klucz.** Edytor otrzymuje `MODEL_KEY`, a indekser `API_KEY`, obie odczytane z `/local/shared/model`.
3. **Wartość dostaje tylko autoryzowany program.** Sprawdzasz plik wykonywalny, folder i argumenty, autoryzujesz i uruchamiasz. Przy następnym uruchomieniu program od razu dostaje nową wersję klucza.

!!! tip "Bez danych uwierzytelniających, żeby wypróbować"
    Na pierwszym ekranie aplikacji wybierz **Wypróbuj z przykładowymi danymi**. Demo używa fikcyjnych wartości, nie łączy się z AWS i nie uruchamia programów. Instrukcja krok po kroku jest w [Pierwszych krokach](quickstart.md#experimentar-com-dados-de-exemplo).

## Zanim użyjesz prawdziwych danych {#antes-de-usar-com-dados-reais}

Aplikacja desktopowa była testowana na Fedorze 44 x86-64. Windows i macOS nie zostały jeszcze zweryfikowane. Autoryzowany program może odczytać i przesłać dalej otrzymywane zmienne, więc autoryzuj tylko to, co zostało sprawdzone. Zanim umieścisz w sejfie sekrety produkcyjne, przeczytaj [model bezpieczeństwa](security.md).
