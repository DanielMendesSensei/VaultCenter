---
title: ટર્મિનલ
---

# ટર્મિનલમાં VaultCenter

`vaultcenter` બાઇનરી ડેસ્કટૉપ જેવી જ કૅટલૉગ, પાસવર્ડ અને લિંક વાપરે છે. `-w` વિના ગંતવ્ય સ્થાનિક તિજોરી હોય છે. સુરક્ષિત કામગીરી માટે પાસવર્ડ ટર્મિનલમાંથી, અક્ષરો દેખાડ્યા વિના વંચાય છે. પહેલા સુરક્ષિત ઉપયોગ વખતે પાસવર્ડ ગોઠવી શકાય છે. વિન્ડો લૉક હોય ત્યારે પણ મેટાડેટા અને ચાલુ પરવાનગીવાળાં કાર્યોનો અમલ ઉપલબ્ધ રહે છે.

પૂર્ણ પૅકેજમાં બે વૈકલ્પિક પ્રોગ્રામ આવે છે. પહેલેથી મંજૂર થયેલી પૉલિસીઓ ચલાવવા અને OpenAI સર્વિસ એકાઉન્ટ સંભાળવા [`vaultcenter-rotate`](rotation.md) વાપરો. AWSનાં અસ્થાયી ઓળખપત્રો સાથે કાર્ય અધિકૃત કરવા [`vaultcenter-session`](temporary-sessions.md) વાપરો. RPM અને DEB પૅકેજમાં આ પ્રોગ્રામ `/usr/lib/vaultcenter/bin`માં રહે છે.

## સ્થાનિક તિજોરી {#cofre-local}

પ્રોજેક્ટના ફોલ્ડરમાં ચલાવો. નકલમાં સ્થાનિક કીનાં બધાં સંસ્કરણો આવે છે. પ્રોજેક્ટની બહાર નવી ફાઇલ પસંદ કરો.

```sh
vaultcenter save /local/shared/model
vaultcenter -p editor init
vaultcenter -p editor bind MODEL_KEY=/local/shared/model
vaultcenter -p editor doctor
vaultcenter backup "$HOME/VaultCenter.vcbackup"
```

ખાલી તિજોરીવાળા ઇન્સ્ટૉલેશનમાં `vaultcenter recover "$HOME/VaultCenter.vcbackup"` વાપરો. કમ્પ્યુટર બદલતાં પહેલાં [પુનઃપ્રાપ્તિ માર્ગદર્શિકા](local-vault.md) જુઓ.

## AWS એકાઉન્ટ વિના પરીક્ષણ {#teste-sem-conta-aws}

રિપોઝિટરીના રૂટમાં, સ્થિર Rust સાથે CLI ઇન્સ્ટૉલ કરો.

```sh
cargo install --locked --path cli
vaultcenter demo
vaultcenter -w demo projects
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

`demo` પ્રોફાઇલ ફક્ત કાલ્પનિક સંસ્કરણો અને ડેટા રાખે છે. `simular` આદેશ પ્રક્રિયા શરૂ કર્યા વિના વપરાયેલું સંસ્કરણ અપડેટ કરે છે. ડેમો `save`નું ઇનપુટ અવગણે છે અને સિક્રેટ ફાઇલો વાંચવા અને નિકાસ કરવાનો ઇનકાર કરે છે.

દરેક આદેશ `--help` સ્વીકારે છે. દરેક પરિણામ માટે JSONની એક લીટી મેળવવા `--json` વાપરો. મૂળભૂત પર્યાવરણ `dev` છે. AWS એકાઉન્ટ અને ડેમો `-w` વડે અને પ્રોજેક્ટ `-p` વડે સ્પષ્ટપણે પસંદ કરો. વર્તમાન ડિરેક્ટરી પોતાની મેળે ક્યારેય એકાઉન્ટ નક્કી કરતી નથી.

## એકાઉન્ટ જોડો {#conectar-uma-conta}

નીચેનાં ઉદાહરણ કાલ્પનિક નામ વાપરે છે. તમારા પ્રીફિક્સ માટે ઓછામાં ઓછી પરવાનગીઓ સાથે AWS CLI v2માં પ્રોફાઇલ ગોઠવો. IAM Identity Center સાથે `--sso` વાપરો. જો પ્રોફાઇલ `aws login` વાપરતી હોય તો આ વિકલ્પ કાઢી નાખો. `ACCOUNT_ID`માં અપેક્ષિત એકાઉન્ટના 12 અંક મૂકો અને જોડતાં પહેલાં તેને `identify`ના પરિણામ સાથે સરખાવો.

```sh
vaultcenter profiles
vaultcenter login --profile equipe-dev --region us-east-1 --sso
vaultcenter identify --profile equipe-dev --region us-east-1
vaultcenter -w equipe connect --profile equipe-dev --account "$ACCOUNT_ID" --region us-east-1 --prefix /equipe/dev/
vaultcenter workspaces
vaultcenter -w equipe list
```

VaultCenter STSમાં ઓળખ ચકાસે છે અને સંદર્ભોને પસંદ કરેલા પ્રીફિક્સ સુધી મર્યાદિત રાખે છે. AWS પ્રોફાઇલ અને IAM પૉલિસીએ પણ આ અલગતા અનુસરવી જોઈએ. અંગત એકાઉન્ટ, કંપનીઓ અને જુદા સ્તરની પહોંચ માગતાં પર્યાવરણ માટે અલગ વર્કસ્પેસ વાપરો.

## કી બનાવો અને વહેંચો {#criar-e-compartilhar-uma-chave}

`save` આદેશ મૂલ્ય અક્ષરો દેખાડ્યા વિના પૂછે છે. સિક્રેટ આર્ગ્યુમેન્ટમાં ન મૂકો. `--stdin` સાથે, મૂલ્ય બીજી પ્રક્રિયાની ખાનગી ચેનલથી સીધું આપો. વાંચનાર અંતની નવી લીટી કાઢે છે અને 4096 બાઇટ સુધી સ્વીકારે છે. પાથ પહેલેથી હોય તો સામાન્ય બનાવટ નિષ્ફળ જાય છે.

```sh
vaultcenter -w equipe save /equipe/dev/shared/model
```

દરેક પ્રોજેક્ટના ફોલ્ડરમાં, દરેક પર્યાવરણ માટે એક વાર `init` વાપરો. નીચે, પહેલો બ્લૉક એડિટરના ફોલ્ડરને લાગુ પડે છે અને બીજો ઇન્ડેક્સરના ફોલ્ડરને.

```sh
vaultcenter -w equipe -p editor init
vaultcenter -w equipe -p editor bind MODEL_KEY=/equipe/dev/shared/model
vaultcenter -w equipe -p editor doctor
```

```sh
vaultcenter -w equipe -p indexador init
vaultcenter -w equipe -p indexador bind API_KEY=/equipe/dev/shared/model
vaultcenter -w equipe -p indexador doctor
```

ઍપ એક જ પેરામીટર માટે જુદાં નામ વાપરી શકે છે. `bind` સંદર્ભોને ભેગા કરે છે. હાલની લિંકનો પાથ બદલવા, સ્રોત ચકાસો અને `bind --replace NOME=/caminho` વાપરો. ફક્ત સ્થાનિક લિંક કાઢવા `unbind NOME` વાપરો. ફોલ્ડર કે લિંકમાં ફેરફાર થવાથી તે પર્યાવરણની અમલની પરવાનગીઓ અમાન્ય થાય છે.

જુદા પાથ પર પહેલેથી સાચવેલી નકલો તપાસવા `vaultcenter -w equipe compare --confirm` વાપરો. પુષ્ટિ તે એકાઉન્ટમાં લિંક થયેલા 60 પેરામીટર સુધી ડિક્રિપ્ટ કરીને વાંચવાની પરવાનગી આપે છે. સરખામણી મેમરીમાં થાય છે અને ફક્ત સમાન પાથનાં જૂથ પાછાં આપે છે. કોઈ સંદર્ભ આપમેળે બદલાતો નથી.

## આયાત અને નિકાસ {#importar-e-exportar}

પ્રોજેક્ટના રૂટમાં, સ્થાનિક ફાઇલોનાં નામ યાદી કરવા `scan` વાપરો અને પૂર્વાવલોકન વાંચવા `--apply` વિના `import` વાપરો. નામ, સંવેદનશીલ ડેટાના સંકેતો અને નકલો ચકાસો. નામ પ્રમાણેનું વર્ગીકરણ સમીક્ષામાં મદદ છે.

```sh
vaultcenter scan
vaultcenter -w equipe -p editor import .env.local
vaultcenter -w equipe -p editor import .env.local --map DB_PASSWORD=/equipe/dev/editor/db --apply
```

- વાંચનાર `.env`, `.env.sufixo` અને `nome.env` સ્વરૂપની, 1 MiB સુધીની, 512 ચલ સુધીની, UTF-8 સામાન્ય ફાઇલો સ્વીકારે છે. આયાત માટે ફાઇલ પ્રોજેક્ટની અંદર હોવી જરૂરી છે. શેલનો અમલ કે ચલનું વિસ્તરણ થતું નથી.
- ઘણાં ચલ પસંદ કરવા `--map` પુનરાવર્તિત કરો. `--apply` સાથે CLI ફાઇલ ફરી વાંચે છે, લખતી વખતે તે વાંચનની સુસંગતતા ચકાસે છે અને તે અમલમાં હાજર મૂલ્યો વાપરે છે. અગાઉનું પૂર્વાવલોકન ફાઇલનું સંસ્કરણ અનામત રાખતું નથી.
- ગંતવ્ય પર સમાન મૂલ્યનો ફરી ઉપયોગ થઈ શકે છે. જુદું મૂલ્ય આયાત અટકાવે છે. ઘણી બનાવટોની વચ્ચે નેટવર્ક નિષ્ફળ જાય તો કેટલાક પેરામીટર SSMમાં રહી જઈ શકે છે. પુનરાવર્તન પહેલાં `list` અને `audit` ચકાસો. મૂળ ફાઇલ અકબંધ રહે છે.
- પ્રોગ્રામને ડિસ્ક પર ડેટા જોઈતો હોય તો જ નિકાસ કરો. `vaultcenter -w equipe -p editor export .env.local --confirm` પ્રોજેક્ટના ફોલ્ડરમાં સાદા લખાણની નવી ફાઇલ બનાવે છે, Unix પર `0600` મોડ સાથે. હાલની ફાઇલો બદલાતી નથી. ડિરેક્ટરીની પરવાનગીઓ અને Gitના બાકાત નિયમો ચકાસો.

## અધિકૃત કરો અને ચલાવો {#autorizar-e-executar}

એક્ઝિક્યુટેબલ, ડિરેક્ટરી, સ્ક્રિપ્ટ અને નિર્ભરતાઓ ચકાસો. શક્ય હોય ત્યારે સંપૂર્ણ પાથ વાપરો. પૅકેજ મૅનેજરને મંજૂર કરવાથી તે જે કોડ શરૂ કરે તેની પહોંચ પણ મળે છે. આર્ગ્યુમેન્ટ સ્થાનિક નોંધણીનો ભાગ છે અને તેમાં ક્યારેય સિક્રેટ ન હોવાં જોઈએ.

```sh
vaultcenter -w equipe -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -w equipe -p editor run -- /opt/tools/editor check
vaultcenter -w equipe -p editor revoke -- /opt/tools/editor check
```

મંજૂરી પાસવર્ડ અને ટર્મિનલમાં પુષ્ટિ માગે છે. તે મૂળભૂત રીતે 60 મિનિટ માટે માન્ય રહે છે, 1 થી 1440 મિનિટ સુધી. બોલાવતી વખતે `--` પછી એ જ આદેશ અને આર્ગ્યુમેન્ટ ફરી આપવા જરૂરી છે. કોર આવૃત્તિ, ફોલ્ડર, લિંક અને એક્ઝિક્યુટેબલનો SHA-256 ચકાસે છે. ઇન્ટરપ્રિટર દ્વારા લોડ થતી સ્ક્રિપ્ટ અને નિર્ભરતાઓ તમારી જવાબદારી રહે છે.

જ્યારે ત્રણેય સ્ટ્રીમ ઇન્ટરેક્ટિવ ટર્મિનલ સાથે જોડાયેલા હોય, ત્યારે પ્રોગ્રામને તે ટર્મિનલ મળે છે. જો કોઈ સ્ટ્રીમ રીડાયરેક્ટ થયો હોય, તો [એજન્ટ](agents.md)નો પ્રતિબંધિત મોડ લાગુ પડે છે, ઇનપુટ કે આઉટપુટ વિના અને પાંચ મિનિટની મર્યાદા સાથે. `run` આદેશ પ્રોગ્રામનો એક્ઝિટ કોડ પાછો આપે છે, જ્યારે તે 0 અને 255ની વચ્ચે હોય.

## કી બદલો અને ઉપભોક્તા શોધો {#trocar-a-chave-e-encontrar-os-consumidores}

```sh
vaultcenter -w equipe history /equipe/dev/shared/model
vaultcenter -w equipe save /equipe/dev/shared/model --expected-version 1
vaultcenter -w equipe projects
vaultcenter -w equipe -p editor doctor
vaultcenter -w equipe restore /equipe/dev/shared/model --version 1 --expected-version 2 --confirm
vaultcenter -w equipe audit
```

ઇતિહાસના સાચા નંબર વાપરો. પુનઃસ્થાપના SSMમાં બીજું સંસ્કરણ બનાવે છે. સેવા ચકાસણી અને લખાણ વચ્ચે અણુરૂપ શરતી અદલાબદલી આપતી નથી. વિસંગતતા કે નિષ્ફળતા થાય તો પુનરાવર્તન પહેલાં ઇતિહાસ જુઓ. પેરામીટર અપડેટ કરવાથી બહારના પ્રદાતા પાસે ઓળખપત્ર બનતું કે રદ થતું નથી.

નિદાન ઉપલબ્ધ પેરામીટરને VaultCenterએ નોંધેલા છેલ્લા અમલ સાથે સરખાવે છે. નવી કી પ્રોગ્રામ સુધી આગલી શરૂઆતમાં જ પહોંચે છે. બધું અદ્યતન હોય ત્યારે `doctor` 0 સાથે નીકળે છે, નામ ગેરહાજર હોય કે સંસ્કરણ જૂનું હોય તો 2 સાથે અને પૂછપરછ નિષ્ફળ જાય તો 1 સાથે.

## ફક્ત સંદર્ભો લઈ જાઓ {#transportar-apenas-referencias}

વર્તમાન ફોલ્ડરમાં નવું `vault.toml` બનાવવા `vaultcenter -w equipe -p editor manifest write` ચલાવો. મેનિફેસ્ટમાં પ્રોજેક્ટનાં નોંધાયેલાં પર્યાવરણ આવે છે. એક જ પર્યાવરણવાળા પ્રોજેક્ટ માટે ફાઇલ આવી હોઈ શકે.

```toml
[project]
name = "editor"
workspace = "equipe"

[dev]
MODEL_KEY = "/equipe/dev/shared/model"
```

ફાઇલ વહેંચતાં પહેલાં નામ અને પાથની સંવેદનશીલતા ચકાસો. તેમાં મૂલ્યો, અમલના સ્થાનિક પાથ કે પરવાનગીઓ નથી. બીજા મશીન પર વર્કસ્પેસ નોંધો, પ્રોજેક્ટના ફોલ્ડરમાં જાઓ અને ચકાસણી કરો.

```sh
vaultcenter -w equipe -p editor -e dev manifest apply
vaultcenter -w equipe -p editor -e dev manifest apply --confirm
```

બીજી લીટી **તે પર્યાવરણની** સ્થાનિક લિંકને, તે ક્ષણે ફાઇલમાં હોય તે લિંકથી બદલી નાખે છે. કોઈ આદેશ મેનિફેસ્ટ આપમેળે વાંચતો નથી. અમલ અધિકૃત કરતાં પહેલાં કાર્યની ફરી સમીક્ષા કરો.

## આદેશોનો સંદર્ભ {#referencia-de-comandos}

બધા આદેશોને લાગુ પડતા વિકલ્પો:

| વિકલ્પ | અસર |
| --- | --- |
| `-w`, `--workspace` | તિજોરી પસંદ કરે છે. તે વિના સ્થાનિક તિજોરી લાગુ પડે છે. AWS અને ડેમો માટે પસંદગી હંમેશાં સ્પષ્ટ હોય છે. |
| `-p`, `--project` | VaultCenterમાં નોંધાયેલો પ્રોજેક્ટ. |
| `-e`, `--env` | પ્રોજેક્ટનું પર્યાવરણ. મૂળભૂત `dev` છે. |
| `--json` | સ્ક્રિપ્ટ માટે દરેક પરિણામ દીઠ JSONની એક લીટી. |

| આદેશ | શું કરે છે |
| --- | --- |
| `demo` | AWS સુધી પહોંચ્યા વિના અલગ ડેમો તૈયાર કરે છે. |
| `profiles` | AWS CLIની સ્થાનિક પ્રોફાઇલની યાદી આપે છે. |
| `login --profile P --region R [--sso]` | બ્રાઉઝરમાં પ્રોફાઇલનું પ્રમાણીકરણ ખોલે છે. |
| `identify --profile P --region R` | STS દ્વારા પ્રોફાઇલનું એકાઉન્ટ ચકાસે છે. |
| `workspaces` | નોંધાયેલી તિજોરીઓની યાદી આપે છે. |
| `connect --profile P --account N --region R --prefix /x/ [--kms-key-id ARN]` | સત્ર ચકાસ્યા પછી `-w`ની તિજોરીને એકાઉન્ટ, રિજન અને પ્રીફિક્સ સાથે જોડે છે. |
| `list` | ફક્ત કીનો મેટાડેટા યાદી કરે છે. |
| `compare --confirm` | મેમરીમાં 60 લિંક થયેલી કી સુધી સરખાવે છે અને ફક્ત નકલ થયેલા પાથ બતાવે છે. |
| `save CAMINHO [--expected-version N] [--stdin]` | કી બનાવે છે અથવા નવું સંસ્કરણ લખે છે. મૂલ્ય અક્ષરો દેખાડ્યા વિના વાંચે છે. |
| `history CAMINHO` | મૂલ્યો વિના સંસ્કરણોની યાદી આપે છે. |
| `restore CAMINHO --version N --expected-version M --confirm` | જૂનું સંસ્કરણ નવા સંસ્કરણ તરીકે કૉપિ કરે છે. |
| `projects` | પ્રોજેક્ટ અને લિંકની યાદી આપે છે. |
| `init` | `-w`, `-p` અને `-e` માટે વર્તમાન ફોલ્ડર નોંધે છે. |
| `bind NOME=/caminho... [--replace]` | લિંક ઉમેરે છે. ફેરફારો પર્યાવરણની પરવાનગીઓ રદ કરે છે. |
| `unbind NOME...` | કી કાઢ્યા વિના સ્થાનિક લિંક કાઢે છે. |
| `manifest write` / `manifest apply [--confirm]` | વર્તમાન ફોલ્ડરનું `vault.toml` લખે છે અથવા લાગુ કરે છે. |
| `scan` | વર્તમાન ફોલ્ડરની `.env` ફાઇલોને ખોલ્યા વિના યાદી કરે છે. |
| `import [ARQUIVO] [--map NOME=/caminho...] [--apply]` | આયાતનું પૂર્વાવલોકન બતાવે છે. `--map` અને `--apply` હોય ત્યારે જ લખે છે. |
| `doctor` | ગેરહાજર નામ અને જૂનાં સંસ્કરણો દર્શાવે છે. બાકી કામ હોય તો 2 સાથે નીકળે છે. |
| `export ARQUIVO --confirm` | મૂલ્યો સાદા લખાણમાં, પ્રતિબંધિત પરવાનગી સાથે નવી ફાઇલમાં લખે છે. |
| `backup ARQUIVO` | સ્થાનિક તિજોરીનાં બધાં સંસ્કરણોની એન્ક્રિપ્ટેડ નકલ બનાવે છે. |
| `recover ARQUIVO` | ખાલી સ્થાનિક તિજોરીમાં નકલ પુનઃસ્થાપિત કરે છે. |
| `approve [--ttl-minutes N] -- COMANDO...` | ચોક્કસ આદેશને 1 થી 1440 મિનિટ માટે (મૂળભૂત 60) અધિકૃત કરે છે. |
| `revoke -- COMANDO...` | ચોક્કસ આદેશની પરવાનગી રદ કરે છે. |
| `run -- COMANDO...` | અધિકૃત કાર્ય ચલાવે છે. |
| `audit` | મૂલ્યો વિના સ્થાનિક ઘટનાઓ બતાવે છે. |
| `request NOME` | પ્રવેશ આપ્યા વિના સ્થાનિક પ્રવૃત્તિમાં વિનંતી નોંધે છે. |
| `mcp [--project-map ARQUIVO] [--choose-project] [-- COMANDO...]` | stdio પર MCP સર્વર શરૂ કરે છે. [એજન્ટ અને MCP](agents.md) જુઓ. |

દરેક આદેશ `--help` સ્વીકારે છે, જેમાં વિકલ્પોનું પૂરું વર્ણન હોય છે.
