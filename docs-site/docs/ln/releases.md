# Bakopi

VaultCenter elandaka versionnement sémantique. Ba paki ya kopi nyonso ebimisami ezali na [lokasa ya bakopi ya GitHub](https://github.com/DanielMendesSensei/VaultCenter/releases), na fichier `SHA256SUMS`. Kopi 0.7.1 ebimaki na 16/12/2026; bakopi mosusu ya nsima ebimaki na 15/12/2026.

## 0.7.1 {#0-7-1}

Kobongisa MCP App.

- Carte ya botali ezongi kosala na Claude mpe Codex. Na bakopi 0.6.0 mpe 0.7.0, client ekangaki script ya carte mpo hash na yango na politique ya libateli (CSP) ezalaki ya kala.
- Carte ebengami sikoyo MCP App mpe elandi design system ya app.
- Botali ya sika ekokanisaka hash ya script na CSP mpe na kopi ebimisami, mpo ete libunga ezonga te.

Carte euti kati ya `vaultcenter`. Nsima ya kobongisa, bandisá client ya AI lisusu mpo processus ya MCP efungola kopi ya sika.

## 0.7.0 {#0-7-0}

Kobongola fungola mpe ba identifiant ya mwa ntango.

- Mayebisi ya ntango ekosila mpe lisolo mpo na fungola moko na moko na **Esika ya kobomba bafungola → Bafungola → Mbongwana ya fungola mpe mayebisi**.
- Kosala ntango na ntango bisekele ya kati oyo ekokani, na politique endimami mpo na fungola moko na moko.
- Kobongola, soki olingi, bafungola ya sika ya ba compte ya service ya OpenAI.
- `vaultcenter-session`: ba session ya AWS STS ya miniti 15 kino 60 mpo na programɛ oyo endimami na terminal.
- Matrice ya [makoki ya mopesi moko na moko](providers.md).

Bandingisa ya kobongola mpe ya session esɛngaka ndimisi ya local, libanda ya MCP. Bafungola oyo etindami etikalaka na bokundoli kaka.

## 0.6.0 {#0-6-0}

Sauvegarde ya otomatikɛ na S3.

- Service ya soki olingi mpo na Linux oyo etindaka kopi ya sika ebombami na kobomba mabombi mbala nyonso kofre ebongwani.
- Installateur ya service eyaki na RPM, DEB mpe paki mobimba.
- Kobongisa: banzela ya molai ebukisaki milɔngɔ ya bafungola mpe ya misala lisusu te.

## 0.5.0 {#0-5-0}

Botali na lisolo mpe na lisanga.

- Carte MCP App oyo efungolaka botali na app mpe elandaka etat mpe ntango ya masɛngi, komonisa ntalo te.
- Botali ya lisanga ya misala 20 ya développement na mot de passe moko mpe ndimisi moko.
- `vaultcenter-app`: ndingisa ya baprogramɛ ya local na Linux, ekabolami na MCP.

## 0.4.0 {#0-4-0}

Minɔkɔ mpe misala na folda.

- Interface na minɔkɔ 50, na kobongola na internet te.
- **Bobongisi → Na ntina na VaultCenter**, na kopi, lisansi mpe code ya ebandeli.
- Mwango ya moko ya misala mpo na kosalela client MCP moko na bafolda ebele, na komisa oyo endimami na app.

## 0.3.0 {#0-3-0}

Masɛngi ya AI.

- Liste **Masɛngi ya AI**: ajɛnti asɛngi kosala, kobomba, kotinda to kokangisa, mpe yo ondimi na mot de passe mpe ndimisi ya système.
- Masɛngi esilaka nsima ya miniti 15. Kobongola baliyanganisi elongolaka bandingisa ya mabele yango.

## 0.2.0 {#0-2-0}

Esika ya kobomba bafungola ya ebandeli. Kopi ya kati, na paki ebimisami te.

- Esika ya kobomba bafungola ebombami na kobomba mabombi na fungola na chaveiro ya système. AWS ekomi ya soki olingi.
- Sauvegarde oyo ekoki komema ebatelami na liloba ya kozongisa.
- Bandingisa ya kala ya baprogramɛ ya solo esilaka na kolongwa.

## 0.1.0 {#0-1-0}

Kopi ya liboso: desktop na Rust mpe Tauri, CLI mpe serveur MCP mpo na kobongisa bisekele ya misala na AWS Parameter Store.
