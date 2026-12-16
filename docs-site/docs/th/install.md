# การติดตั้ง

VaultCenter เผยแพร่สำหรับ Linux x86-64 แพ็กเกจอยู่ที่[หน้ารุ่นบน GitHub](https://github.com/DanielMendesSensei/VaultCenter/releases) พร้อมไฟล์ `SHA256SUMS` สำหรับตรวจสอบไฟล์ที่ดาวน์โหลดเสมอ

!!! tip "ต้องการให้ AI ติดตั้งให้หรือไม่"
    หากคุณใช้เอเจนต์ที่รันคำสั่งได้ เช่น Claude Code หรือ Codex ให้คัดลอก[คำขอติดตั้ง](ai-setup.md)ไปวางในการสนทนา เอเจนต์จะทำตามขั้นตอนในหน้านี้ และหยุดรอในจุดที่มีแต่คุณเท่านั้นที่ทำได้

## ข้อกำหนด {#requisitos}

| รายการ | ใช้ทำอะไร |
| --- | --- |
| Linux x86-64 ที่มี glibc 2.39 ขึ้นไป | บิลด์ที่เผยแพร่ต้องใช้เวอร์ชันนี้ Fedora 40+, Ubuntu 24.04+ และ Debian 13+ รองรับ |
| เซสชันกราฟิกที่ปลดล็อก Secret Service แล้ว เช่น GNOME Keyring | เก็บคีย์เข้ารหัสของคลังในเครื่อง หากไม่มีคีย์ริง แอปจะไม่ยอมบันทึกค่า |
| Zenity | หน้าต่างยืนยันของระบบและตัวเลือกโปรเจกต์ของ MCP แพ็กเกจ RPM และ DEB ติดตั้งให้เป็นส่วนที่ต้องพึ่งพาอยู่แล้ว |
| AWS CLI v2 (ไม่บังคับ) | ใช้เฉพาะเมื่อเชื่อมต่อบัญชี AWS แสดงรายการโปรไฟล์ และเปิดหน้าล็อกอิน |
| Python 3 และ systemd ระดับผู้ใช้ (ไม่บังคับ) | ใช้เฉพาะ[สำรองข้อมูลอัตโนมัติไปยัง S3](s3-backup.md) และ[ตัวเปิดโปรแกรมในเครื่อง](local-apps.md) |

## เลือกแพ็กเกจ {#escolher-o-pacote}

| ไฟล์ | เนื้อหา |
| --- | --- |
| `VaultCenter-<versão>-1.x86_64.rpm` | เดสก์ท็อปสำหรับ Fedora และดิสโทรที่สืบทอดมา มี CLI และโปรแกรมเสริมใน `/usr/lib/vaultcenter/bin` ด้วย |
| `VaultCenter_<versão>_amd64.deb` | เนื้อหาเดียวกันสำหรับ Debian และ Ubuntu |
| `vaultcenter-<versão>-linux-x86_64.tar.gz` | แพ็กเกจครบชุดแบบไม่มีตัวติดตั้ง: `vaultcenter-desktop`, `vaultcenter`, `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate`, `vaultcenter-session` สคริปต์ S3 และยูนิตของ systemd |
| `vaultcenter-widget-<versão>-linux-x86_64.tar.gz` | MCP App ในรูปปลั๊กอินในเครื่องสำหรับ Codex และ ChatGPT Desktop ส่วนบน Claude การ์ดใบเดียวกันมาจากเซิร์ฟเวอร์ `vaultcenter mcp` โดยไม่ต้องมีแพ็กเกจเพิ่ม ดู[เอเจนต์และ MCP](agents.md#widget-e-revisao-em-lote) |
| `SHA256SUMS` | ค่าตรวจสอบของไฟล์ทั้งหมดข้างต้น |

## ตรวจสอบไฟล์ที่ดาวน์โหลด {#conferir-os-downloads}

ดาวน์โหลด `SHA256SUMS` ไว้ในโฟลเดอร์เดียวกับแพ็กเกจ แล้วรัน:

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

ไฟล์ที่ดาวน์โหลดทุกไฟล์ต้องแสดงผลเป็น `OK` ค่าตรวจสอบยืนยันว่าสำเนาสมบูรณ์ แต่ไม่ได้บอกว่าใครเป็นผู้สร้าง แพ็กเกจถูกคอมไพล์ในเครื่องของผู้พัฒนาและไม่มีลายเซ็นดิจิทัล หัวข้อ[การเผยแพร่](security.md#distribuicao)อธิบายวิธีตรวจสอบการรับรองเมื่อมี

## ติดตั้ง {#instalar}

=== "Fedora (RPM)"

    ```sh
    sudo dnf install ./VaultCenter-0.7.1-1.x86_64.rpm
    ```

=== "Debian และ Ubuntu (DEB)"

    ```sh
    sudo apt install ./VaultCenter_0.7.1_amd64.deb
    ```

=== "แพ็กเกจครบชุด (tar.gz)"

    ```sh
    tar -xzf vaultcenter-0.7.1-linux-x86_64.tar.gz
    install -d -m 700 "$HOME/.local/bin"
    install -m 755 vaultcenter-0.7.1-linux-x86_64/bin/* "$HOME/.local/bin/"
    ```

    ตรวจสอบว่า `~/.local/bin` อยู่ใน `PATH` เดสก์ท็อปเปิดด้วย `vaultcenter-desktop`

เปลี่ยน `0.7.1` เป็นเวอร์ชันที่คุณดาวน์โหลด หลังติดตั้งเสร็จ ให้เปิด VaultCenter จากเมนูแอปพลิเคชันแล้วทำตาม[ขั้นตอนเริ่มต้น](quickstart.md)

!!! note "CLI ในแพ็กเกจ RPM และ DEB"
    แพ็กเกจของระบบวาง CLI ไว้ที่ `/usr/lib/vaultcenter/bin` ซึ่งอยู่นอก `PATH` หากต้องการใช้ `vaultcenter` บนเทอร์มินัล ให้สร้างลิงก์ในโฟลเดอร์ส่วนตัวของคุณ:

    ```sh
    ln -s /usr/lib/vaultcenter/bin/vaultcenter "$HOME/.local/bin/vaultcenter"
    ```

## อัปเดต {#atualizar}

ติดตั้งแพ็กเกจใหม่ทับของเดิม แค็ตตาล็อก รหัสผ่าน โปรเจกต์ และการเชื่อมโยงจะยังอยู่ที่เดิม ก่อนอัปเดตครั้งใหญ่ ให้สร้าง[ข้อมูลสำรองที่เข้ารหัส](local-vault.md#criar-uma-copia)ไว้ก่อน บันทึกประจำรุ่นของแต่ละเวอร์ชันอยู่ใน[รุ่น](releases.md)

## ไฟล์อยู่ที่ไหน {#onde-ficam-os-arquivos}

บน Linux แค็ตตาล็อกอยู่ที่ `~/.local/share/vaultcenter` หรือ `$XDG_DATA_HOME/vaultcenter` เมื่อกำหนดตัวแปรนั้นไว้ หากต้องการแยกการติดตั้งสองชุด ให้กำหนด `VAULTCENTER_HOME` เป็นพาธสัมบูรณ์ก่อนเปิดแอปหรือ CLI [คู่มือคลังในเครื่อง](local-vault.md#recuperar-em-outro-computador)มีตัวอย่าง

## คอมไพล์จากซอร์สโค้ด {#compilar}

ติดตั้ง Rust รุ่นเสถียร Node.js 22.12 หรือใหม่กว่าในซีรีส์ 22 และ[ข้อกำหนดเบื้องต้นของ Tauri 2](https://v2.tauri.app/start/prerequisites/) บน Linux ให้ติดตั้งไฟล์สำหรับพัฒนาของ D-Bus, WebKitGTK 4.1 และ GTK 3 ด้วย

```sh
git clone https://github.com/DanielMendesSensei/VaultCenter.git
cd VaultCenter
npm ci
npm run desktop
```

หากต้องการสร้างแพ็กเกจ Linux x86-64 ให้รันที่รากของโปรเจกต์ ตัวแปรการแมปพาธช่วยไม่ให้พาธของโฟลเดอร์ส่วนตัวของคุณถูกฝังอยู่ในไบนารี

```sh
npm run build
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
export CFLAGS="-ffile-prefix-map=$HOME=/build"
export CXXFLAGS="$CFLAGS"
cargo build --workspace --release --locked --features vaultcenter-desktop/custom-protocol
out="$(mktemp -d)"
bash scripts/package-linux.sh "$out"
```

ไฟล์ปฏิบัติการอยู่ใน `target/release` ส่วนโฟลเดอร์ `$out` จะได้แพ็กเกจทั้งสี่และ `SHA256SUMS` หากต้องการเฉพาะ CLI โดยไม่มีเดสก์ท็อป:

```sh
cargo install --locked --path cli
```

## ถอนการติดตั้ง {#desinstalar}

ชื่อแพ็กเกจในระบบคือ `vault-center` ลบด้วย `sudo dnf remove vault-center` หรือ `sudo apt remove vault-center` แค็ตตาล็อกใน `~/.local/share/vaultcenter` และรายการในคีย์ริงจะยังคงอยู่ในคอมพิวเตอร์ ก่อนลบโฟลเดอร์นั้น ให้ตรวจสอบว่าคุณมีข้อมูลสำรองที่กู้คืนได้ หากไม่มี ค่าทั้งหมดจะไม่กลับมา
