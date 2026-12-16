# Matakan farko

Wannan jagorar tana kai ka daga buɗewa ta farko har zuwa shirin da ke karɓar maɓallin da ya dace. Yana ɗaukar kusan minti goma. Idan ka fi son ganin manhajar tana aiki da farko, fara da [demo da samfur data](#experimentar-com-dados-de-exemplo).

## Ƙirƙiri kalmar sirri ta gida {#criar-a-senha-local}

Buɗe VaultCenter a zaman zane naka, ka ƙirƙiri kalmar sirri mai haruffa 12 ko fiye. Tana buɗe taga kuma tana kare ayyuka masu muhimmanci, a manhaja da a tasha. Wanda yake amfani da sigar 0.1 yana shiga da kalmar sirri iri ɗaya.

Harshe yana bin na tsarin a buɗewa ta farko. Don canza shi, yi amfani da mai zaɓe a shafin shiga ko, daga baya, a cikin **Saituna**.

## Adana maɓalli na farko {#guardar-a-primeira-chave}

1. A cikin **Ma'ajiyar sirri ta na'ura**, buɗe **Maɓallai** ka danna **Sabuwar maɓalli**. Idan ma'ajiya babu komai, maɓallin ana kiransa **Ƙirƙiri maɓalli**.
2. A cikin **Hanyar kwandon**, zaɓi suna da zai nuna abin da maɓallin yake yi, misali `/local/shared/model`. Liƙa ƙimar a cikin **Mahimmin darajar**.
3. Adana. Maɓallin yana bayyana a jerin da sigar `v1`.

Don duba ƙimar daga baya, **Nuna maɓalli** yana nuna abin da ke ciki na daƙiƙa 15, kuma **Kwafi maɓalli** yana ƙoƙarin share kwafin daga allon kwafi bayan daƙiƙa 30. Ayyukan biyu suna buƙatar kalmar sirri ta gida.

Don shigo da cikakken fayil, yi amfani da **Shigo da fayil .env**. Manhajar tana nuna sunaye, tana nuna masu maimaituwa kuma tana barin ka zaɓi inda kowane mai canji zai tafi. Fayil ɗin asali yana nan a wurinsa, kuma shigowar tana ƙin maye gurbin wata ƙima daban da aka riga aka adana.

!!! warning "Dole ne keyring ya kasance a shirye"
    A Linux, ma'ajiya tana amfani da Secret Service na zaman, kamar GNOME Keyring. Idan manhajar ta gargaɗe cewa keyring ba ya samuwa, buɗe keyring ɗin ka sake gwadawa. Duba [Magance matsaloli](troubleshooting.md#chaveiro-indisponivel).

## Haɗa maɓalli da aiki {#ligar-a-chave-a-um-projeto}

1. A cikin **Ayyuka**, yi rajistar babban fayil ɗin aikin da muhalli, yawanci `dev`.
2. Danna **Haɗin** ka haɗa sunan da shirin yake tsammani, kamar `MODEL_KEY`, da hanyar `/local/shared/model`.
3. Maimaita a wani aiki idan kana so. Kowane aiki zai iya amfani da suna daban don maɓalli ɗaya.

| Aiki | Mai canji da ake karɓa | Asali |
| --- | --- | --- |
| Edita | `MODEL_KEY` | `/local/shared/model` |
| Mai ƙididdiga | `API_KEY` | `/local/shared/model` |

## Ba da izini da gudanarwa {#autorizar-e-executar}

VaultCenter yana ba da ƙimomi ga umarnin da ka duba kaɗai. Duba fayil ɗin da zai gudana, babban fayil da hujjoji kafin ka ba da izini. Izinin yana da iyakar lokaci kuma yana faɗuwa da kansa idan ka canza babban fayil ko haɗe-haɗen aikin.

A tasha, tsarin yana kama da haka:

```sh
vaultcenter -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -p editor run -- /opt/tools/editor check
```

Shirin yana karɓar masu canji a muhallinsa. Idan maɓalli ya sami sabuwar sigar, shirin yana karɓar sabuwar sigar a gudanarwa ta gaba. Umarnin `vaultcenter -p editor doctor` yana nuna waɗanda har yanzu suke kan tsohuwar sigar. Cikakkun bayanai suna a [VaultCenter a tasha](cli.md#autorizar-e-executar).

## Ƙirƙiri madadin na farko {#criar-o-primeiro-backup}

Buɗe **Saituna → Ƙirƙiri madadin**, tabbatar da kalmar sirri ka zaɓi jimlar dawowa mai haruffa 16 ko fiye. Ajiye fayil ɗin `.vcbackup` a wata na'ura, jimlar kuma a wani wuri dabam.

!!! danger "Kalmar sirri kaɗai ba ta dawo da komai"
    Ƙimomin suna dogara da maɓallin da ke cikin keyring na tsarin. Idan keyring na asali ya ɓace kuma babu madadin da za a iya dawo da shi, kalmar sirrin VaultCenter ba za ta dawo da ƙimomin ba. [Jagorar ma'ajiyar gida](local-vault.md#criar-uma-copia) tana bayanin yadda ake gwada dawowa.

## Gwada tare da samfur data {#experimentar-com-dados-de-exemplo}

A shafin farko, zaɓi **Gwada tare da samfur data**. Demo yana amfani da ƙimomi na ƙirƙira, ba ya kiran AWS, ba ya buɗe fayilolin sirri kuma ba ya fara shirye-shirye.

1. Zaɓi **OpenAI**. Ayyukan biyu suna amfani da maɓalli ɗaya da sunaye daban-daban.
2. Danna **Yin kwaikwayon juyawa**. Sigar maɓallin tana ci gaba kuma ayyukan biyu suna samun alamar tsohon.
3. Danna **Sake farawa** a aiki ɗaya kaɗai. Kwatanta sigogin ka buɗe **Tarihi** don kwaikwayon dawo da tsohuwar sigar.

Demo yana tuna yanayi tsakanin zama. Irin wannan yanayin yana nan a tasha:

```sh
vaultcenter demo
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

## Matakai na gaba {#proximos-passos}

- Fahimci kalmomin manhajar a [Ma'anoni](concepts.md).
- Haɗa asusun AWS don raba maɓallai da ƙungiya a [AWS Parameter Store](aws.md).
- Bari wakilin AI ya nemi maɓallai ba tare da ya ga ƙimomin ba a [Wakilai da MCP](agents.md).
- Saita tunatarwar wa'adi a [Sauya maɓalli da faɗakarwa](rotation.md).
