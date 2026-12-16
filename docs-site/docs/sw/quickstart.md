# Hatua za kwanza

Mwongozo huu unakupeleka kutoka kufungua kwa mara ya kwanza hadi programu inayopokea ufunguo sahihi. Inachukua takriban dakika kumi. Ukipenda kuona programu ikifanya kazi kwanza, anza na [onyesho lenye data ya mfano](#experimentar-com-dados-de-exemplo).

## Kuunda nenosiri la ndani {#criar-a-senha-local}

Fungua VaultCenter kwenye kipindi chako cha kielelezo na uunde nenosiri lenye angalau herufi 12. Linafungua dirisha na kulinda shughuli nyeti, kwenye programu na kwenye terminali. Anayetumia toleo la 0.1 huingia kwa nenosiri lilelile.

Lugha hufuata ya mfumo wakati wa kufungua kwa mara ya kwanza. Ili kuibadilisha, tumia kichaguzi kwenye skrini ya kuingia yenyewe au, baadaye, kwenye **Mipangilio**.

## Kuhifadhi ufunguo wa kwanza {#guardar-a-primeira-chave}

1. Kwenye **Hazina ya ndani**, fungua **Funguo** na ubofye **Ufunguo mpya**. Hazina ikiwa tupu, kitufe kinaitwa **Unda ufunguo**.
2. Kwenye **Njia ya hazina**, chagua jina linaloeleza ufunguo unatumikia nini, kwa mfano `/local/shared/model`. Bandika thamani kwenye **Thamani ya ufunguo**.
3. Hifadhi. Ufunguo unaonekana kwenye orodha ukiwa na toleo `v1`.

Ili kukagua thamani baadaye, **Onyesha ufunguo** huonyesha maudhui kwa sekunde 15, na **Nakili ufunguo** hujaribu kufuta nakala kutoka kwenye ubao wa kunakili baada ya sekunde 30. Vitendo vyote viwili vinaomba nenosiri la ndani.

Ili kuleta faili nzima, tumia **Ingiza faili ya .env**. Programu inaonyesha majina, inaonyesha nakala mbili na inakuwezesha kuchagua mahali pa kila kigeu. Faili ya asili inabaki mahali pake, na uingizaji unakataa kuchukua nafasi ya thamani tofauti iliyokwisha hifadhiwa.

!!! warning "Kiweka funguo lazima kipatikane"
    Kwenye Linux, hazina hutumia Secret Service ya kipindi, kama GNOME Keyring. Programu ikikuarifu kwamba kiweka funguo hakipatikani, fungua kiweka funguo kisha ujaribu tena. Tazama [Utatuzi wa matatizo](troubleshooting.md#chaveiro-indisponivel).

## Kuunganisha ufunguo na mradi {#ligar-a-chave-a-um-projeto}

1. Kwenye **Miradi**, sajili folda ya mradi na mazingira, kwa kawaida `dev`.
2. Bofya **Unganisha** na uhusishe jina ambalo programu inatarajia, kama `MODEL_KEY`, na njia `/local/shared/model`.
3. Rudia kwenye mradi mwingine ukipenda. Kila mradi unaweza kutumia jina tofauti kwa ufunguo uleule.

| Mradi | Kigeu kinachopokelewa | Chanzo |
| --- | --- | --- |
| Kihariri | `MODEL_KEY` | `/local/shared/model` |
| Kiorodheshaji | `API_KEY` | `/local/shared/model` |

## Kuidhinisha na kuendesha {#autorizar-e-executar}

VaultCenter hukabidhi thamani kwa amri uliyoikagua pekee. Kagua faili inayotekelezwa, folda na hoja kabla ya kuidhinisha. Idhini ina muda mdogo na huisha yenyewe ukibadilisha folda au viungo vya mradi.

Kwenye terminali, mtiririko ni huu:

```sh
vaultcenter -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -p editor run -- /opt/tools/editor check
```

Programu hupokea vigeu kwenye mazingira yake. Ufunguo unapopata toleo jipya, programu hupokea toleo jipya katika utekelezaji unaofuata. Amri `vaultcenter -p editor doctor` inaonyesha ni nani bado ana toleo la zamani. Maelezo yako kwenye [VaultCenter kwenye terminali](cli.md#autorizar-e-executar).

## Kuunda nakala rudufu ya kwanza {#criar-o-primeiro-backup}

Fungua **Mipangilio → Unda nakala rudufu**, thibitisha nenosiri na uchague msemo wa urejeshaji wenye angalau herufi 16. Hifadhi faili ya `.vcbackup` kwenye kifaa kingine na msemo mahali pengine.

!!! danger "Nenosiri peke yake halirejeshi chochote"
    Thamani zinategemea ufunguo uliohifadhiwa kwenye kiweka funguo cha mfumo. Kiweka funguo cha awali kikipotea na hakuna nakala rudufu inayoweza kurejeshwa, nenosiri la VaultCenter halirudishi thamani. [Mwongozo wa hazina ya ndani](local-vault.md#criar-uma-copia) unaeleza jinsi ya kujaribu urejeshaji.

## Kujaribu kwa data ya mfano {#experimentar-com-dados-de-exemplo}

Kwenye skrini ya kwanza, chagua **Jaribu kwa data ya mfano**. Onyesho hutumia thamani za kubuni, haliiti AWS, halifungui faili za siri na haliwashi programu.

1. Chagua **OpenAI**. Miradi miwili hutumia ufunguo uleule kwa majina tofauti.
2. Bofya **Igiza kubadilisha ufunguo**. Toleo la ufunguo linaongezeka na miradi yote miwili inawekewa alama ya kuwa imepitwa na wakati.
3. Bofya **Anzisha upya** kwenye mradi mmoja tu. Linganisha matoleo na ufungue **Historia** ili kuigiza urejeshaji.

Onyesho huhifadhi hali kati ya vipindi. Hali hiyohiyo ipo kwenye terminali:

```sh
vaultcenter demo
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

## Hatua zinazofuata {#proximos-passos}

- Elewa msamiati wa programu kwenye [Dhana](concepts.md).
- Unganisha akaunti ya AWS ili kushiriki funguo na timu kwenye [AWS Parameter Store](aws.md).
- Mruhusu wakala wa AI aombe funguo bila kuona thamani kwenye [Mawakala na MCP](agents.md).
- Weka vikumbusho vya muda wa kuisha kwenye [Ubadilishaji wa ufunguo na arifa](rotation.md).
