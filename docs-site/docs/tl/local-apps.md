---
title: Mga lokal na programa
---

# Mga lokal na programa sa Linux

Ang opsyonal na binary na `vaultcenter-app` ay nagsisimula ng mga programang naka-link sa mga development project ng lokal na vault. Ang may-ari ng vault ang gumagawa ng pagsusuri sa terminal. Hiwalay ang pahintulot na ito sa mga pag-apruba ng command ng MCP at hindi ito nagdaragdag ng mga tool sa MCP server.

## Bago gamitin {#antes-de-usar}

Gamitin lang sa personal na session at sa adapter na nasuri mo na ang code. Bawat adapter ay isang lokal na Python program. Tumatanggap ito ng mga halaga ng variable sa pamamagitan ng environment. Maaaring magkaroon ng access sa mga credential ang code ng application at ang mga child process. Piliin lang ang mga kinakailangang pangalan at alisin ang mga variable sa environment ng mga subprocess na hindi gumagamit sa mga ito. Anumang process ng parehong user na kayang magpatakbo ng launcher ay maaaring humiling ng awtorisadong profile. Protektahan din ang system account na iyon.

Sinusuri ng launcher ang path, ang pagkakakilanlan ng folder, ang mga link, ang interpreter, ang adapter at ang mga file na nakalista sa profile. Hindi awtomatikong sinasaklaw ng pagsusuri ang lahat ng dependency at hindi nito napipigilan ang sabay na pagpapalit ng mga file ng ibang process ng parehong account. Gumamit ng mga pribadong folder at iwasan ang mga proyektong nagpapatakbo ng code ng ibang taong hindi nasuri. Dapat ipatupad sa verifier ng bawat proyekto ang paghihiwalay ng network. Isinasara ng opsyong `check` ang standard input at itinatapon ang mga output.

## Maghanda ng profile {#preparar-um-perfil}

Mag-compile gamit ang `cargo build --release --locked -p vaultcenter --bin vaultcenter-app`. I-install ang binary sa protektadong personal na folder. Gumawa ng pribadong folder sa `~/.local/lib/vaultcenter/consumers/` para sa mga adapter mo. Dapat may pahintulot na `0600` o `0700` ang bawat file. Pinapatakbo ng Python ng system ang file gamit ang `-I -B`. Walang command interpreter sa pagitan ng launcher at ng adapter.

Itago ang plano sa pribadong JSON, sa labas ng repository. Gumamit ng mga totoong absolute path. Ipinapalagay ng halimbawa na nakarehistro na ang proyekto sa kapaligirang `dev`.

```json
[
  {
    "id": "exemplo-check",
    "project": "exemplo",
    "dir": "/home/usuario/projeto",
    "source": ".env",
    "script": "/home/usuario/.local/lib/vaultcenter/consumers/conferir.py",
    "args": [],
    "files": ["/home/usuario/projeto/carregador.py"],
    "forward": false,
    "check": true,
    "names": ["EXAMPLE_TOKEN"]
  }
]
```

Kapag wala o walang laman ang field na `names`, kasama ang lahat ng link. Itinuturo ng field na `source` ang file na ginagamit sa unang paghahambing. Kapag naka-on ang `forward`, dapat patunayan ng adapter ang mga argumento bago gamitin. Huwag kailanman tumanggap ng arbitraryong programa, shell command, direktoryo ng plugin o configuration file na pinili ng tumatawag. Huwag maglagay ng mga credential sa mga argumento.

## Suriin at pahintulutan {#conferir-e-autorizar}

Sa lokal na pag-apruba, i-type ang `ATIVAR` at gamitin ang password ng VaultCenter. Nakatago ang pag-type. Maaari kang sumubok hanggang tatlong beses bawat pagsusuri o pindutin ang Enter nang walang laman ang field para kanselahin.

```sh
plano="$HOME/.config/vaultcenter/applications.json"
vaultcenter-app review "$plano" --details
vaultcenter-app approve "$plano" --compare --checks-only
vaultcenter-app run exemplo-check
vaultcenter-app status
```

Sinusuri ng opsyong `--compare` ang mga naka-link na halaga sa vault at sa orihinal na file bago itala ang mga pahintulot. Kinakansela ng pagkakaiba ang buong batch. Dapat buksan ng isang kapaki-pakinabang na pagsubok ang loader ng application gamit ang pribadong kopya ng configuration na walang mga linyang nailipat. Suriin ang resulta bago alisin ang mga linyang iyon sa orihinal. Mag-imbak ng naka-encrypt na kopya at ulitin ang pagsubok pagkatapos ng pagpapalit.

Para isama ang mga profile sa karaniwang paggamit, suriin ang parehong plano at aprubahan nang walang `--checks-only`. 24 oras ang default na bisa. Pinananatili ng tahasang opsyong `--until-revoked` na awtorisado ang mga profile hanggang sa pagbawi o pagbabago ng mga link. Pagkatapos linisin ang mga file, huwag isama ang `--compare` kapag nagre-renew. Pinipigilan ng pagbabago sa nakapirming file ang pagpapatakbo hanggang sa bagong pagsusuri.

```sh
vaultcenter-app revoke exemplo-check
vaultcenter-app revoke --all
```

Nakakaapekto ang pagbawi sa mga bagong takbo. Maaaring magpatuloy ang mga umiiral na process gamit ang mga naunang credential hanggang sa restart. Hindi kasama ng portable na kopya ng vault ang mga profile. Itabi nang hiwalay ang plano at ang mga adapter at suriin ang mga pahintulot kapag nagbabawi ng installation.

## Magdagdag ng mga identifier pagkatapos ng paglilipat {#acrescentar-identificadores-depois-da-migracao}

Kapag may pampublikong identifier na kapareho ng teksto ng test credential, panatilihin ang magkakaibang reference. Sa gayon, hindi nababago ang identifier kapag pinalitan ang credential. Maghanda ng planong may lahat ng profile ng iisang proyekto, iisang folder at iisang source file. Gamitin ang `review` bago ang `approve` na may opsyong `--add-id=EXAMPLE_CLIENT_ID`. Maaaring ulitin ang opsyon para sa mga pangalang nagtatapos sa `_CLIENT_ID` o `_ACCESS_KEY_ID`. Nagkakaroon ng sariling reference sa `/local/<projeto>/dev/` ang bawat variable.

Ipinapakita ng pagsusuri ang mga pangalan at ang mga destinasyon. Dapat manatiling pareho ang file hanggang sa kumpirmasyon. Pinapawalang-bisa ng bagong rebisyon ng proyekto ang mga naunang pahintulot at mga naaprubahang profile lang ang itinatala. Hindi nag-aalis ng mga linya sa source file ang operasyon. Ulitin ang mga pagsubok gamit ang malinis na configuration bago i-edit ang file. I-update ang mga manifest at ang mga kopya pagkatapos ng pagbabago.
