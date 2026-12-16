# યોગદાન આપો

VaultCenter [MIT લાઇસન્સ](https://github.com/DanielMendesSensei/VaultCenter/blob/main/LICENSE) હેઠળ ઓપન સોર્સ છે. પરીક્ષણ માટે કાલ્પનિક ડેટા અને અસ્થાયી ફોલ્ડર વાપરો. `.env` ફાઇલો, વાસ્તવિક એકાઉન્ટના સ્ક્રીનશૉટ કે SQLite કૅટલૉગ જોડશો નહીં. સુરક્ષામાં ખામી માટે [ખાનગી માધ્યમ](security.md#comunicar-problemas) વાપરો.

## કોડનું માળખું {#estrutura-do-codigo}

| ફોલ્ડર | સામગ્રી |
| --- | --- |
| `core/` | Rustમાં કોર: સ્થાનિક તિજોરી, એન્ક્રિપ્શન, AWS, પરવાનગીઓ, વિનંતીઓ, કી બદલવી અને બેકઅપ. |
| `cli/` | `vaultcenter` CLI, MCP સર્વર અને `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate` અને `vaultcenter-session` બાઇનરી. |
| `src-tauri/` | Tauri 2 માં ડેસ્કટૉપ. |
| `src/` | Reactમાં ઇન્ટરફેસ, ભાષાની કૅટલૉગ અને સ્ટાઇલ. |
| `scripts/` | Linux પૅકેજિંગ, S3 સેવા, systemd યુનિટ અને કીરિંગના પરીક્ષણો. |
| `plugins/` | MCP ક્લાયન્ટ માટે સમીક્ષા કાર્ડ સાથેનું સ્થાનિક પ્લગિન. |
| `tests/` | Playwright સાથે ઇન્ટરફેસના પરીક્ષણો. |
| `docs-site/` | MkDocsમાં આ દસ્તાવેજીકરણ. |

## સ્થાનિક ચકાસણી {#verificacao-local}

[બિલ્ડની પૂર્વશરતો](install.md#compilar) ઇન્સ્ટૉલ કર્યા પછી, રૂટમાં ચલાવો:

```sh
npm ci
npm run check:i18n
npm run build
npm run test:ui
cargo test --workspace --locked
```

કીરિંગના પરીક્ષણો ફેંકી દેવાય એવું સત્ર વાપરે છે. તમારી વાસ્તવિક તિજોરી સામે ક્યારેય પરીક્ષણો ન ચલાવો.

## દસ્તાવેજીકરણ {#documentacao}

બ્રાઝિલનું પોર્ટુગીઝ મૂળ ભાષા છે. પાનાં `docs-site/docs/pt-BR/`માં રહે છે અને દરેક અનુવાદ ભાષાના કોડવાળા ફોલ્ડરમાં, એ જ ફાઇલનામો સાથે. દરેક ભાષાના નૅવિગેશનનાં લેબલ અને થીમનાં લખાણ `docs-site/i18n/<código>.json`માં રહે છે.

```sh
uv venv docs-site/.venv
uv pip install --python docs-site/.venv/bin/python -r docs-site/requirements.txt
docs-site/.venv/bin/python docs-site/tools/build_config.py
docs-site/.venv/bin/python docs-site/tools/build_site.py serve -f docs-site/mkdocs.yml
```

`build_config.py` `mkdocs.yml` બનાવે છે અને ફક્ત એવી ભાષાઓ સામેલ કરે છે જેનાં બધાં પાનાં અનુવાદિત હોય. પોર્ટુગીઝ પાનું બદલો ત્યારે અનુવાદો અપડેટ કરો, અથવા પુલ રિક્વેસ્ટમાં જણાવો કે કયા પાછળ રહ્યા. શીર્ષકની ઓળખ (`{#...}`), કોડ બ્લૉક અને પાથને અનુવાદ વિના રાખો.

## ઍપના અનુવાદ {#traducoes-do-app}

ઇન્ટરફેસની ભાષા સુધારવાની કે ઉમેરવાની પ્રક્રિયા [ભાષાઓ](languages.md#como-contribuir)માં છે.

## બ્રાન્ડ {#marca}

V લીલા અને ફુદીના રંગની બે વળેલી પટ્ટીઓને ભેગી કરે છે. વચ્ચે ષટ્કોણીય કાપ તિજોરીની યંત્રરચનાના બેસવાની યાદ અપાવે છે. મૂળ ફાઇલ `public/vaultcenter.png` છે, પારદર્શકતા સાથેનું 1024 × 1024નું PNG, અને વિતરણના આઇકન `npm run tauri -- icon public/vaultcenter.png -o src-tauri/icons`થી બને છે. ડિઝાઇન અને કોડ એ જ MIT લાઇસન્સ વાપરે છે.

આ દસ્તાવેજીકરણના આઇકન [Lucide](https://lucide.dev/)ના છે, એ જ સમૂહ જે ઍપમાં વપરાય છે, ISC લાઇસન્સ હેઠળ.
