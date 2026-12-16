# Utatuzi wa matatizo

Matatizo ya kawaida, yanamaanisha nini na la kufanya. Kama hali yako haipo hapa, fungua [issue kwenye GitHub](https://github.com/DanielMendesSensei/VaultCenter/issues) ukitumia data ya kubuni. Kwa dosari za usalama, tumia [njia ya faragha](security.md#comunicar-problemas).

## Kiweka funguo hakipatikani {#chaveiro-indisponivel}

Hazina ya ndani huhifadhi ufunguo wa usimbaji kwenye kiweka funguo cha mfumo. Kwenye Linux, hii inahitaji kipindi cha kielelezo chenye Secret Service, kama GNOME Keyring.

1. Hakikisha uliingia kupitia kipindi cha kielelezo, si kwa SSH pekee.
2. Fungua kiweka funguo na ujaribu tena.
3. Kipengee cha kiweka funguo kikipotea, usifute katalogi wala kusakinisha upya programu: hilo halirejeshi ufunguo. Hifadhi folda ya zamani na urejeshe nakala rudufu kwenye usakinishaji tofauti, kama inavyoonyeshwa kwenye [mwongozo wa hazina ya ndani](local-vault.md#recuperar-em-outro-computador).

## Programu haifunguki: toleo la glibc {#o-app-nao-abre-versao-da-glibc}

Matoleo yaliyochapishwa yanahitaji glibc 2.39 au mpya zaidi. Usambazaji wa zamani huonyesha hitilafu yenye `GLIBC_2.39 not found`. Sasisha usambazaji au [kusanya kutoka kwenye msimbo](install.md#compilar).

## `vaultcenter: command not found` {#vaultcenter-command-not-found}

Vifurushi vya RPM na DEB huweka CLI kwenye `/usr/lib/vaultcenter/bin`, nje ya `PATH`. Tengeneza kiungo kwenye `~/.local/bin`, kama inavyoonyeshwa kwenye [usakinishaji](install.md#instalar).

## Wakala haoni zana za VaultCenter {#o-agente-nao-ve-as-ferramentas}

Kwa ramani ya faragha ya miradi, seva ya MCP hutoa zana tu mchakato unapoanza ndani ya folda iliyosajiliwa. Nje ya ramani haina zana, kwa makusudi.

- Kagua kama mteja alifungua kipindi kwenye folda ya mradi.
- Kagua kama folda ipo kwenye `~/.config/vaultcenter/projects.json`.
- Baada ya kubadilisha viungo, anzisha upya kipindi cha MCP. Kipindi cha zamani kinaendelea na marekebisho ya awali.

Maelezo yako kwenye [Mawakala na MCP](agents.md#usar-varios-projetos-locais-com-uma-configuracao).

## Ombi la AI limetoweka {#o-pedido-da-ia-sumiu}

Maombi yanayosubiri huisha baada ya dakika 15. Mwombe wakala tena na ufungue **Maombi ya AI** kwenye hazina husika. Kadi ya ukaguzi isipoonekana kwenye gumzo, tumia **Hazina ya ndani → Maombi ya AI → Kagua kwa pamoja**.

## Kadi inaonekana bila vitufe {#o-cartao-aparece-sem-botoes}

Kwenye matoleo 0.6.0 na 0.7.0, kadi ya MCP App hukwama kwenye "Review in VaultCenter", bila **Kagua kwenye kompyuta hii**. Mteja huzuia hati ya kadi kwa sababu heshi yake kwenye sera ya usalama (CSP) ya kadi ilikuwa imepitwa na wakati kwenye matoleo hayo. Toleo la 0.7.1 linarekebisha kasoro hiyo: sasisha VaultCenter na uanzishe upya mteja wa AI. Hadi usasishe, ombi bado ni halali: fungua **Hazina ya ndani → Maombi ya AI** kwenye programu na uidhinishe huko.

## Kichaguzi cha mradi hakionekani {#o-seletor-de-projeto-nao-aparece}

Hali ya `--choose-project`, inayotumika kwa wateja wasio na folda isiyobadilika kama Claude Desktop, hufungua kichaguzi kupitia Zenity. Sakinisha Zenity na uhakikishe mteja anaendeshwa kwenye kipindi chako cha kielelezo.

## `doctor` huisha na msimbo 2 {#doctor-termina-com-codigo-2}

Uchunguzi hutumia misimbo mitatu ya kutoka:

| Msimbo | Maana |
| --- | --- |
| `0` | Kila kitu kiko sawa. |
| `2` | Jina fulani linakosekana au programu fulani iliendeshwa kwa toleo la zamani. Anzisha upya programu au kagua viungo. |
| `1` | Uchunguzi ulishindwa, kwa mfano kwa sababu kipindi cha AWS kimeisha. |

## Utekelezaji ulikataliwa {#a-execucao-foi-recusada}

Idhini huisha folda, kiungo au faili inayotekelezwa inapobadilika. Kiini hulinganisha SHA-256 ya faili inayotekelezwa kila utekelezaji, kwa hivyo sasisho la programu pia linahitaji idhini mpya. Kagua amri na uidhinishe tena.

Nje ya terminali shirikishi, utekelezaji hufanyika kwa hali ya vikwazo: bila ingizo na bila pato, kwa kikomo cha dakika tano.

## Kipindi cha AWS kimeisha {#a-sessao-aws-expirou}

Sasisha kuingia kwa wasifu kwa `aws sso login --profile <perfil>` au `aws login --profile <perfil>` na ujaribu tena. Wasifu unaotegemea `credential_process` hautumiki, wala maeneo ya China. Tazama [AWS Parameter Store](aws.md#perfis).

## Uingizaji ulikataa thamani {#a-importacao-recusou-um-valor}

Uingizaji hauchukui nafasi ya thamani tofauti iliyokwisha hifadhiwa kwenye lengo. Chagua njia nyingine au kagua ni ipi kati ya mbili iliyo sahihi kabla ya kuandika toleo jipya. Hitilafu ya mtandao ikikatiza uundaji kadhaa kwenye AWS, kagua `list` na `audit` kabla ya kurudia.

## Tafsiri inaonekana kuwa na makosa {#uma-traducao-parece-errada}

Tafsiri za programu na za nyaraka hizi zilifanywa kwa AI na bado hazijapitiwa na wasemaji asilia. Kwenye visanduku vya mazungumzo vya programu, kitufe cha **English** huonyesha maandishi ya rejeleo. Kabla ya kuidhinisha chochote, kagua folda, mazingira, kitendo na lengo. Marekebisho yanakaribishwa; tazama [Lugha](languages.md#como-contribuir).
