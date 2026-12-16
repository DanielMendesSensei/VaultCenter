# ร่วมพัฒนา

VaultCenter เป็นโอเพนซอร์สภายใต้[สัญญาอนุญาต MIT](https://github.com/DanielMendesSensei/VaultCenter/blob/main/LICENSE) ใช้ข้อมูลสมมติและโฟลเดอร์ชั่วคราวสำหรับการทดสอบ อย่าแนบไฟล์ `.env` ภาพหน้าจอของบัญชีจริง หรือแค็ตตาล็อก SQLite สำหรับช่องโหว่ด้านความปลอดภัย ให้ใช้[ช่องทางส่วนตัว](security.md#comunicar-problemas)

## โครงสร้างโค้ด {#estrutura-do-codigo}

| โฟลเดอร์ | เนื้อหา |
| --- | --- |
| `core/` | แกนหลักด้วย Rust: คลังในเครื่อง การเข้ารหัส AWS การอนุญาต คำขอ การเปลี่ยนคีย์ และการสำรองข้อมูล |
| `cli/` | CLI `vaultcenter` เซิร์ฟเวอร์ MCP และไบนารี `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate` และ `vaultcenter-session` |
| `src-tauri/` | เดสก์ท็อปด้วย Tauri 2 |
| `src/` | อินเทอร์เฟซด้วย React แค็ตตาล็อกภาษา และสไตล์ |
| `scripts/` | การแพ็กเกจ Linux บริการ S3 ยูนิตของ systemd และการทดสอบคีย์ริง |
| `plugins/` | ปลั๊กอินในเครื่องที่มีการ์ดตรวจสอบสำหรับไคลเอนต์ MCP |
| `tests/` | การทดสอบอินเทอร์เฟซด้วย Playwright |
| `docs-site/` | เอกสารนี้ด้วย MkDocs |

## การตรวจสอบในเครื่อง {#verificacao-local}

เมื่อติดตั้ง[ข้อกำหนดเบื้องต้นสำหรับการคอมไพล์](install.md#compilar)แล้ว ให้รันที่ราก:

```sh
npm ci
npm run check:i18n
npm run build
npm run test:ui
cargo test --workspace --locked
```

การทดสอบคีย์ริงใช้เซสชันแบบใช้แล้วทิ้ง อย่ารันการทดสอบกับคลังจริงของคุณเด็ดขาด

## เอกสาร {#documentacao}

ภาษาโปรตุเกสแบบบราซิลเป็นภาษาต้นฉบับ หน้าต่าง ๆ อยู่ใน `docs-site/docs/pt-BR/` และแต่ละคำแปลอยู่ในโฟลเดอร์ที่ตั้งชื่อตามรหัสภาษา โดยใช้ชื่อไฟล์เดียวกัน ป้ายนำทางและข้อความของธีมสำหรับแต่ละภาษาอยู่ใน `docs-site/i18n/<código>.json`

```sh
uv venv docs-site/.venv
uv pip install --python docs-site/.venv/bin/python -r docs-site/requirements.txt
docs-site/.venv/bin/python docs-site/tools/build_config.py
docs-site/.venv/bin/python docs-site/tools/build_site.py serve -f docs-site/mkdocs.yml
```

`build_config.py` สร้าง `mkdocs.yml` และรวมเฉพาะภาษาที่แปลครบทุกหน้า เมื่อแก้หน้าภาษาโปรตุเกส ให้อัปเดตคำแปล หรือแจ้งใน pull request ว่าภาษาใดยังตามไม่ทัน คงตัวระบุหัวข้อ (`{#...}`) บล็อกโค้ด และพาธไว้โดยไม่แปล

## คำแปลของแอป {#traducoes-do-app}

ขั้นตอนการแก้ไขหรือเพิ่มภาษาของอินเทอร์เฟซอยู่ใน[ภาษา](languages.md#como-contribuir)

## เครื่องหมายการค้า {#marca}

ตัว V ประกอบจากแถบพับสองแถบสีเขียวและมินต์ ตรงกลางมีช่องเจาะหกเหลี่ยมที่นึกถึงกลไกล็อกของตู้เซฟ ไฟล์ต้นฉบับคือ `public/vaultcenter.png` เป็น PNG ขนาด 1024 × 1024 ที่มีความโปร่งใส และไอคอนสำหรับการเผยแพร่สร้างจาก `npm run tauri -- icon public/vaultcenter.png -o src-tauri/icons` การออกแบบและโค้ดใช้สัญญาอนุญาต MIT เดียวกัน

ไอคอนในเอกสารนี้มาจาก [Lucide](https://lucide.dev/) ชุดเดียวกับที่ใช้ในแอป ภายใต้สัญญาอนุญาต ISC
