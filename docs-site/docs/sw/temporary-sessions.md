---
title: Vipindi vya AWS vya muda
---

# Vipindi vya AWS vya muda kwa kazi ya ndani

`vaultcenter-session` hukabidhi vitambulisho vya muda kwa programu iliyochaguliwa na mmiliki wa hazina. Hutumia wasifu, akaunti na eneo la [nafasi ya AWS iliyokwisha unganishwa](aws.md). Hufanya kazi kupitia terminali, bila zana ya utekelezaji kwenye MCP na bila kuunda ufunguo kwenye hazina, kwenye SSM wala kwenye faili ya `.env`.

## Wakati wa kutumia {#quando-usar}

Tumia kwa kazi fupi ambayo matokeo yake yanaweza kuthibitishwa kwa msimbo wa kutoka au kwa athari inayotarajiwa kwenye huduma. Programu huendeshwa kwenye folda ya sasa, bila ingizo la kawaida, pato la kawaida wala pato la hitilafu. VaultCenter hutoa msimbo wa kutoka. Usitumie na huduma zinazohitaji kufanya kazi mfululizo au kufungua terminali shirikishi.

Kusanya kwa `cargo build --release --locked -p vaultcenter --bin vaultcenter-session`. Mifano hutumia majina ya kubuni. Badilisha nafasi, jukumu na njia kwa programu iliyosakinishwa.

### Kuchukua jukumu kwa dakika 15 {#assumir-uma-funcao-por-15-minutos}

```sh
vaultcenter-session -w equipe \
  --role-arn arn:aws:iam::111122223333:role/dev/Leitor \
  --minutes 15 -- /opt/exemplo/bin/verificar
```

Jukumu lazima liwepo kwenye akaunti ya nafasi na liruhusu mhusika wa wasifu kulichukua. Chagua jukumu lenye ruhusa za chini kabisa za kazi hiyo. [STS AssumeRole](https://docs.aws.amazon.com/STS/latest/APIReference/API_AssumeRole.html) hutoa kipindi kipya baada ya idhini. Kwenye amri hii, chaguo-msingi ni dakika 15 na kikomo ni 60. Kitambulisho cha kudumu cha wasifu kinaweza kusaini ombi kwa STS, lakini hakikabidhiwi kamwe kwa programu. Hakuna uundaji wa jukumu wala mabadiliko ya sera ya IAM.

### Kutumia tena muda uliobaki wa kipindi cha wasifu {#reutilizar-o-tempo-restante-de-uma-sessao-de-perfil}

```sh
vaultcenter-session -w equipe -- /opt/exemplo/bin/verificar
```

Bila `--role-arn`, wasifu lazima utoe kitambulisho cha muda chenye tokeni, muda wa kuisha unaojulikana na uhalali uliobaki wa kati ya sekunde 30 na dakika 60. Kipindi cha SSO kikidumu zaidi, tumia jukumu la muda mfupi zaidi. Amri haifungui kivinjari, haisasishi kuingia kwa mwingiliano wala haikubali kitambulisho cha kudumu kama mbadala.

## Cha kukagua kabla ya kuidhinisha {#o-que-conferir-antes-de-aprovar}

1. Kagua akaunti, wasifu, eneo, jukumu au hali ya kipindi, folda, faili inayotekelezwa, SHA-256 na hoja. Usiweke siri kwenye hoja. Zinaonekana kwenye ukaguzi na zinaweza kubaki kwenye historia ya terminali.
2. Andika `EXECUTAR` na nenosiri la ndani la VaultCenter. Ukaguzi huisha baada ya dakika tano na hutumika mara moja. Programu hukaguliwa tena kabla ya kuanza. Utekelezaji mpya unahitaji idhini nyingine.
3. Kagua msimbo wa kutoka. Tukio `awsSession` hurekodi nafasi, eneo, saa na matokeo baada ya jaribio, bila hoja wala thamani za vitambulisho.

Mteja huuliza [GetCallerIdentity](https://docs.aws.amazon.com/STS/latest/APIReference/API_GetCallerIdentity.html) kuthibitisha akaunti ya chanzo. Kukiwa na jukumu, pia hukagua utambulisho wa kipindi kipya kwa vitambulisho vilivyotolewa. Akaunti tofauti, jukumu lisilolingana, kukosekana kwa tokeni, ufunguo wa kudumu, muda wa kuisha usiojulikana au muda nje ya kiwango husimamisha shughuli.

Programu hupokea `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`, `AWS_SESSION_TOKEN`, `AWS_REGION` na `AWS_DEFAULT_REGION` kwenye mazingira safi. Uulizaji wa metadata ya EC2 na ubadilishaji wa endpoint kwa usanidi umezimwa. Wasifu wa chanzo na funguo nyingine za hazina haziingizwi. Kizinduzi hupunguza kusubiri hadi muda uliobaki wa kipindi na hujaribu kumaliza kazi kikomo kikifikiwa. Kuisha kwa uhalisia kunatekelezwa na AWS.

**Programu na vizazi vyake vinaweza kutumia au kunakili vitambulisho.** Endesha msimbo unaoaminika tu. Ukaguzi wa faili inayotekelezwa haukagui vitegemezi, hati zinazopitishwa kama hoja wala ufikiaji unaofanywa na programu yenyewe. Kiambishi cha SSM cha nafasi huzuia shughuli za VaultCenter, si ruhusa za kipindi kwenye IAM. Kumaliza kazi hakubatilishi kipindi kwenye AWS. Kitambulisho kinaweza kuendelea kuwa halali hadi kiishe.

## Amazon Bedrock {#amazon-bedrock}

Programu inayotumia SDK ya AWS yenye uthibitishaji wa SigV4 inaweza kutumia kipindi kilicho hapo juu, mradi jukumu liruhusu operesheni na modeli. Mteja anayehitaji `AWS_BEARER_TOKEN_BEDROCK` anahitaji muundo mwingine. AWS hutoa [kizalishaji rasmi cha tokeni fupi za Bedrock](https://docs.aws.amazon.com/bedrock/latest/userguide/api-keys-generate.html) kwa Python, JavaScript na Java. Mtumiaji anayeoana anaweza kuita kizalishaji kwenye kumbukumbu kutoka kwenye kipindi cha muda. Tokeni hurithi ruhusa za mhusika na huisha kwa kiwango cha juu pamoja na kipindi cha chanzo. VaultCenter haibadilishi ufunguo wa kudumu wa Bedrock wala haihifadhi tokeni iliyozalishwa.
