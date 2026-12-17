# Mga release

Sumusunod ang VaultCenter sa semantic versioning. Nasa [pahina ng mga release sa GitHub](https://github.com/DanielMendesSensei/VaultCenter/releases) ang mga package ng bawat nailathalang bersyon, kasama ang file na `SHA256SUMS`. Lumabas ang 0.7.3 at ang 0.7.2 noong 17/12/2026 at ang 0.7.1 noong 16/12/2026; lumabas ang iba pang bersyon sa ibaba noong 15/12/2026.

## 0.7.3 {#0-7-3}

Pagsusuri sa mga mensahe ng app.

- Sinuri ang mga mensahe ng interface sa 20 wika. May mga salitang mali ang kahulugan, mga pangungusap na kabaligtaran ng sinasabi ng orihinal, at mga bahaging nakasulat sa kalapit na pamantayang wika sa halip na sa mismong barayti.
- Sinusunod na ng mga pahina ng dokumentasyong ito ang mga bagong label sa 16 na wika.

Hindi pa nasusuri ng mga katutubong nagsasalita ang mga salin.

## 0.7.2 {#0-7-2}

Mga wika ng app at ng MCP App.

- Lumalabas na ngayon ang card ng MCP App sa 50 wika ng app. Sinusunod nito ang wika ng AI client at sumusulat ito mula kanan pakaliwa sa mga wikang nangangailangan nito.
- Itinama ang mga label ng interface sa 46 na wika. May mga salitang mali ang kahulugan na galing sa machine translation, at may konseptong may dalawa o tatlong pangalan.
- Hindi na isinasalin ang halimbawa sa field na Proyekto, ang command na `aws login`, ang file na `desktop.phc` at ang numero ng bersyon.

Hindi pa nasusuri ng mga katutubong nagsasalita ang mga salin. Kasama sa `vaultcenter` ang card. Pagkatapos mag-update, i-restart ang AI client para mai-load ng MCP process ang bagong bersyon.

## 0.7.1 {#0-7-1}

Pag-aayos sa MCP App.

- Gumagana muli ang review card sa Claude at Codex. Sa mga bersyon 0.6.0 at 0.7.0, hinarang ng client ang script ng card dahil luma na ang hash nito sa patakaran sa seguridad (CSP).
- MCP App na ang tawag sa card at sinusunod nito ang design system ng app.
- May bagong pagsubok na naghahambing ng hash ng script sa CSP at sa nailathalang bersyon, para hindi na bumalik ang depekto.

Kasama sa `vaultcenter` ang card. Pagkatapos mag-update, i-restart ang AI client para mai-load ng MCP process ang bagong bersyon.

## 0.7.0 {#0-7-0}

Pagpapalit at mga pansamantalang credential.

- Mga alerto sa pag-expire at talaan ayon sa key sa **Lokal na vault → Mga key → Pagpapalit at mga alerto**.
- Pana-panahong paggawa ng mga compatible na panloob na secret, na may patakarang inaprubahan ayon sa key.
- Opsyonal na pagpapalit ng mga bagong key ng mga service account ng OpenAI.
- `vaultcenter-session`: mga AWS STS session na 15 hanggang 60 minuto para sa programang inaprubahan sa terminal.
- Matrix ng [mga kakayahan ayon sa provider](providers.md).

Nangangailangan ng lokal na kumpirmasyon, sa labas ng MCP, ang mga pahintulot sa pagpapalit at sa session. Mga paalala lang ang nananatili para sa mga na-import na key.

## 0.6.0 {#0-6-0}

Awtomatikong backup sa S3.

- Opsyonal na serbisyo para sa Linux na nagpapadala ng bagong naka-encrypt na kopya sa bawat pagbabago sa vault.
- Kasama na sa RPM, DEB at kumpletong package ang installer ng serbisyo.
- Pag-aayos: hindi na umaapaw sa mga hilera ng mga key at proyekto ang mahahabang path.

## 0.5.0 {#0-5-0}

Pagsusuri sa chat at nang pangkat.

- MCP App card na nagbubukas ng pagsusuri sa app at sumusubaybay sa estado at palugit ng kahilingan, nang hindi nagpapakita ng mga halaga.
- Pagsusuring pangkat ng hanggang 20 development project gamit ang isang password at isang kumpirmasyon.
- `vaultcenter-app`: pahintulot para sa mga lokal na programa sa Linux, hiwalay sa MCP.

## 0.4.0 {#0-4-0}

Mga wika at proyekto ayon sa folder.

- Interface sa 50 wika, na nagpapalit nang walang network.
- **Mga setting → Tungkol sa VaultCenter**, na may bersyon, lisensya at source code.
- Pribadong mapa ng mga proyekto para magamit ang parehong MCP client sa maraming folder, na may rehistrong inaprubahan sa app.

## 0.3.0 {#0-3-0}

Mga kahilingan ng AI.

- Pila ng **Mga kahilingan ng AI**: humihiling ang ahente na gumawa, mag-save, mag-import o mag-link, at ikaw ang aaprub gamit ang password at kumpirmasyon ng system.
- Nag-e-expire sa loob ng 15 minuto ang mga kahilingan. Binabawi ng pagbabago ng mga link ang mga pahintulot ng kapaligirang iyon.

## 0.2.0 {#0-2-0}

Lokal na vault bilang default. Panloob na bersyon, walang nailathalang package.

- Naka-encrypt na lokal na vault na may key sa keyring ng system. Naging opsyonal ang AWS.
- Portable na backup na protektado ng recovery phrase.
- Nag-e-expire sa migration ang mga lumang pahintulot ng mga totoong programa.

## 0.1.0 {#0-1-0}

Unang bersyon: desktop sa Rust at Tauri, CLI at MCP server para ayusin ang mga secret ng proyekto sa AWS Parameter Store.
