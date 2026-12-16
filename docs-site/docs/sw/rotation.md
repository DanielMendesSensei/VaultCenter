---
title: Ubadilishaji wa ufunguo na arifa
---

# Ubadilishaji wa ufunguo na arifa kwenye hazina ya ndani

Sasisho huhifadhi funguo zilizopo. **Hakuna ubadilishaji wa kiotomatiki unaokuja ukiwa umewashwa.** VaultCenter huonyesha umri wa funguo za ndani na hukuwezesha kuchagua sera kwa kila marejeleo. Muunganisho na Parameter Store, peke yake, haitoi idhini ya kutoa wala kubatilisha vitambulisho.

## Kufuatilia muda wa kuisha {#acompanhar-vencimentos}

1. Fungua **Hazina ya ndani → Funguo → Ubadilishaji wa ufunguo na arifa** kwenye ufunguo unaotaka. Kagua njia, toleo na programu zilizounganishwa.
2. Washa ratiba na utumie kikumbusho kwa vitambulisho vinavyotolewa na huduma za nje. Weka muda wa siku 1 hadi 365 na tahadhari ya mapema iliyo ndogo kuliko muda huo. Unaweza pia kuweka tarehe ya kuisha kwa toleo la sasa kwa mtoa huduma.
3. Kagua marekebisho, andika nenosiri la ndani na uidhinishe uthibitisho wa asili. Historia ya sera huonyesha matukio 50 ya hivi karibuni yenye tarehe, matokeo na matoleo. Historia ya thamani iko kando.

Tahadhari inayofuata huzingatia tarehe ya kwanza kufika kati ya umri wa toleo la ndani na tarehe uliyoweka. Hesabu ya umri huanza kwenye uhifadhi wa ndani, ambao huenda ulitokea baada ya kutolewa. Tarehe ya kuisha uliyoweka ni halali hadi mwisho wa siku kwa saa za eneo lako na hukoma kuwa halali toleo linapobadilika. Usisubiri siku ya mwisho kubadilisha kitambulisho kinachoweza kuisha mapema. Skrini pia huashiria marejeleo yasiyo na sera kuanzia siku 83, ukaguzi ukiwa siku 90. Ni tahadhari ya umri tu, bila kufuta wala kubadilisha thamani.

## Kuzalisha siri ya matumizi ya ndani {#gerar-um-segredo-de-uso-interno}

Tumia **Zalisha siri mpya ya ndani** tu ikiwa pande zote za muunganisho zinasoma marejeleo yaleyale na unaweza kuziwasha upya kwa uratibu. Sehemu ya mwisho ya njia lazima iwe `internal_service_token`, `internal_token`, `internal_shared_secret`, `local_service_token` au `landing_bff_service_token`. Jina ni kichujio cha awali tu. Kagua madhumuni na muundo anaohitaji programu.

Chaguo hili huzalisha baiti 32 nasibu zinazowakilishwa na herufi 64 za heksadesimali. Hazina huthibitisha toleo la sasa, huandika mgombea, husoma na kukagua thamani ndani ya muamala uleule. Hitilafu hughairi uandishi. Ukaguzi hujumuisha miradi, mazingira na vigeu vilivyounganishwa. Mabadiliko kwenye toleo au viungo yanahitaji ukaguzi mpya. Ili kuharakisha ubadilishaji, tumia **Badilisha ufunguo sasa** kwenye sera ya uzalishaji iliyokwisha idhinishwa.

**Anzisha upya watumiaji.** Michakato iliyopo huhifadhi mazingira ya zamani. Ukaguzi wa ndani hulinda uandishi, lakini haujaribu huduma za nje. Epuka kuweka otomatiki muunganisho usiovumilia mpito kati ya matoleo. Kwa JWT, usimbaji wa data, webhook, hifadhidata na nenosiri za wahusika wengine, tumia vikumbusho na utaratibu wa mtoaji.

## OpenAI kwa akaunti ya huduma {#openai-com-conta-de-servico}

Muunganisho huu ni wa hiari na unahitaji akaunti maalum ya huduma kwenye mradi wa OpenAI. Pendelea [shirikisho la utambulisho](https://developers.openai.com/api/docs/guides/workload-identity-federation) mazingira yako yakiweza kuacha kitambulisho cha kudumu cha kiusimamizi. VaultCenter 0.7.0 hutumia [Admin API](https://developers.openai.com/api/docs/guides/api-keys) kuunda marejeleo mapya. Haikubali funguo za kibinafsi au zilizopo. Kagua ruhusa za shirika na mipaka ya uhalali kabla ya kuwasha.

Mfano hutumia vitambulisho vya kubuni na hutoa ruhusa ya kusoma modeli pekee. Kwa programu halisi, kagua wigo unaohitajika na rudia `--scope` kwa kila ruhusa ya ziada. Jukumu la akaunti na ufunguo lazima viruhusu `api.model.read`. Usiweke kamwe kitambulisho cha kiusimamizi kwenye hoja, faili za mradi wala kwenye gumzo.

```sh
vaultcenter-rotate enable-openai --alias exemplo \
  --project proj_exemplo --service-account svc_acct_exemplo \
  --scope api.model.read --interval-days 30 --lifetime-days 45 --warning-days 7
```

1. Kagua mpango kwenye terminali ya ndani. Idhini kwa `ATIVAR` na nenosiri la hazina huidhinisha utoaji wa kwanza mara moja na ubadilishaji unaofuata. Weka ufunguo wa kiusimamizi kwenye sehemu iliyofichwa pekee. Unabaki umesimbwa kwenye usakinishaji huu na nje ya viungo, MCP na nakala rudufu inayohamishika.
2. Mteja huhitaji uthibitisho wa uhalali, hukagua mradi, mmiliki na hali, na hujaribu uthibitishaji kwa kuorodhesha modeli. Uulizaji huo hauendeshi utambuzi wa modeli. Mtoa huduma anaweza kuacha wigo kwenye jibu. Kagua pia ruhusa kwenye paneli kabla ya kubadilisha sera ya ufikiaji.
3. Unganisha `/local/managed/openai/exemplo` kwenye programu. Jaribu amri iliyoidhinishwa kwenye kila mradi na mazingira yanayotumia muunganisho kikweli. Kwenye kizinduzi cha ndani, tumia ukaguzi unaopokea viungo vyote. Mzunguko wa kwanza husubiri angalau kiungo kimoja na rekodi za mafanikio zenye toleo la sasa.
4. Muda ukifika, VaultCenter hutoa, huthibitisha na kuandika toleo jingine. La awali linabaki likisubiri. Anzisha upya michakato mingine kabla ya kumaliza ukaguzi. **Amri yenye pato la sifuri kwa kila mradi na mazingira haithibitishi kwamba michakato yote imehamia.** Ukaguzi mpya wa uthibitishaji na wa viungo hutangulia kubatilisha ufunguo wa awali uliozalishwa na VaultCenter peke yake.
5. Kuisha kwa muda kwa mtoa huduma kunaendelea kuhesabiwa kompyuta ikizimwa, mtandao ukishindwa, kiweka funguo kikiwa kimefungwa au mtumiaji mmoja akibaki akisubiri. Chagua uhalali mrefu kuliko muda wa mzunguko, ukiwa na nafasi ya kutosha ya majaribio. Hakutakuwa na utoaji mwingine ilimradi ubadilishaji wa awali unasubiri.

### Kusimamisha au kuoanisha baada ya hitilafu {#interromper-ou-reconciliar-uma-falha}

Mtoa huduma asipothibitisha utoaji au ufutaji, otomatiki husimamisha majaribio mapya ya shughuli hiyo. Kagua kwenye paneli akaunti ya huduma na jina `VaultCenter-<alias>-v<N>`. Jibu lisilokamilika linaweza kumaanisha kwamba ufunguo uliundwa. Tambua ni toleo gani linatumika kabla ya kuondoa vitambulisho. Usirudie utoaji kwa upofu kamwe.

```sh
vaultcenter-rotate disable-openai --alias exemplo
```

Kuzima kunahitaji uthibitisho na nenosiri. Huondoa idhini ya kiusimamizi ya ndani na huhifadhi funguo zilizokwisha tolewa. Ili kuanza upya baada ya kuzima, kagua mtoa huduma, tumia alias nyingine na uhamishe viungo. Baada ya kurejesha nakala rudufu kwenye usakinishaji mwingine, historia iliyosimbwa inabaki inapatikana bila kuingiza sera au idhini za mashine ya awali.

## Kipanga ratiba kinaendeshwa lini {#quando-o-agendador-roda}

Desktop ikiwa wazi, kipanga ratiba huuliza sera inapoanza na kisha kila dakika 15. Dirisha linaweza kuwa limefungwa. Kiweka funguo cha kipindi lazima kipatikane. Kufunga programu husimamisha kipanga ratiba hiki. Kwenye Linux, kipima muda cha hiari cha mtumiaji hukagua kila saa, hata desktop ikiwa imefungwa. Hakuna kipima muda kinachosakinishwa au kuwashwa na sasisho.

Amri `vaultcenter-rotate tick --notify` huchakata vitendo vilivyoidhinishwa ambavyo muda wake tayari umefika. **Inaweza kufanya ubadilishaji halisi.** Pato lina hesabu tu. Arifa za hiari hutumia `/usr/bin/notify-send`. Njia zote mbili za utekelezaji hutumia kufuli ileile kuepuka mizunguko ya wakati mmoja.

Ili kusakinisha kipima muda cha hiari kwa faili za kifurushi cha RPM au DEB, kagua maudhui ya vipengele kabla ya kuviwezesha. Kwenye kifurushi kinachohamishika, badilisha mstari wa kwanza kwa folda iliyotolewa. Ikiwa tayari kuna faili inayotekelezwa yenye jina hilohilo kwenye `~/.local/bin`, kagua asili yake kabla ya kuibadilisha.

```sh
base=/usr/lib/vaultcenter
mkdir -p "$HOME/.local/bin" "$HOME/.config/systemd/user"
install -m 700 "$base/bin/vaultcenter-rotate" "$HOME/.local/bin/"
install -m 600 "$base"/scripts/systemd/vaultcenter-rotate.{service,timer} "$HOME/.config/systemd/user/"
systemctl --user daemon-reload
systemctl --user enable --now vaultcenter-rotate.timer
systemctl --user list-timers vaultcenter-rotate.timer
```

Ili kusimamisha kipima muda, endesha `systemctl --user disable --now vaultcenter-rotate.timer`. Zima pia sera ya kila ufunguo ili kusimamisha utekelezaji kupitia desktop. Kipima muda kinachosambazwa kinadhania folda ya data ya chaguo-msingi kwenye Linux.

Tazama pia [vipindi vya AWS vya muda](temporary-sessions.md), [uwezo kwa kila mtoa huduma](providers.md) na [mipaka ya usalama](security.md).
