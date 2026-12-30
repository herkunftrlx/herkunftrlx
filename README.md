<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/hero-dark.svg" />
  <source media="(prefers-color-scheme: light)" srcset="assets/hero-light.svg" />
  <img alt="Deniz Ilgaz — AI Mühendisi & Sistem Programcısı (Rust)" src="assets/hero-dark.svg" width="100%" />
</picture>

</div>

<br />

### Hakkımda

- **Birincil dilim:** **Türkçe** ve **Rust** *(sıfır maliyetli soyutlamalar, derleme zamanı bellek güvenliği)*
- **Odak alanlarım:** Makine Öğrenimi / Derin Öğrenme (`PyTorch`), LLM Güvenliği (`guardrail-rs`, `guardrail-evaluator`, `guardrail-ml`), GPU VRAM Telemetrisi (`rs-vram-radar`), Çok Dilli Tokenizer / Yerel RAG (`rs-bpe-lab`, `rs-local-rag`) ve düşük gecikmeli `Win32` / `TUI` araçlar
- **Hedefim:** C++ saçmalığını hem kendi hayatımdan hem de insanların hayatından uzak tutmak

> *AI Engineer & Rust Systems Programmer — building bloat-free, portable pure-Rust tools for Windows.*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/divider-dark.svg" />
  <source media="(prefers-color-scheme: light)" srcset="assets/divider-light.svg" />
  <img alt="" src="assets/divider-dark.svg" width="100%" />
</picture>

### Bunlara bakabilirsin, özenle yaptım

<div align="center">

<a href="https://github.com/herkunftrlx/guardrail-rs"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/card-guardrail-rs-dark.svg" /><source media="(prefers-color-scheme: light)" srcset="assets/card-guardrail-rs-light.svg" /><img alt="guardrail-rs" src="assets/card-guardrail-rs-dark.svg" width="48.5%" /></picture></a>&nbsp;<a href="https://github.com/herkunftrlx/rs-net-radar"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/card-rs-net-radar-dark.svg" /><source media="(prefers-color-scheme: light)" srcset="assets/card-rs-net-radar-light.svg" /><img alt="rs-net-radar" src="assets/card-rs-net-radar-dark.svg" width="48.5%" /></picture></a>

<a href="https://github.com/herkunftrlx/victus-rgb"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/card-victus-rgb-dark.svg" /><source media="(prefers-color-scheme: light)" srcset="assets/card-victus-rgb-light.svg" /><img alt="victus-rgb" src="assets/card-victus-rgb-dark.svg" width="48.5%" /></picture></a>&nbsp;<a href="https://github.com/herkunftrlx/rs-clip-guard"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/card-rs-clip-guard-dark.svg" /><source media="(prefers-color-scheme: light)" srcset="assets/card-rs-clip-guard-light.svg" /><img alt="rs-clip-guard" src="assets/card-rs-clip-guard-dark.svg" width="48.5%" /></picture></a>

<a href="https://github.com/herkunftrlx/rs-music-overlay"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/card-rs-music-overlay-dark.svg" /><source media="(prefers-color-scheme: light)" srcset="assets/card-rs-music-overlay-light.svg" /><img alt="rs-music-overlay" src="assets/card-rs-music-overlay-dark.svg" width="48.5%" /></picture></a>&nbsp;<a href="https://github.com/herkunftrlx/rs-input-overlay"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/card-rs-input-overlay-dark.svg" /><source media="(prefers-color-scheme: light)" srcset="assets/card-rs-input-overlay-light.svg" /><img alt="rs-input-overlay" src="assets/card-rs-input-overlay-dark.svg" width="48.5%" /></picture></a>

</div>

<details>
<summary><b>Diğer 5 Rust aracım</b> — <i>rs-audio-duck, rs-lexisnap, rs-hid-battery, rust-manager, snow-overlay</i></summary>

<br />

| Araç | Ne yapar? | Teknoloji |
| :--- | :--- | :--- |
| [rs-audio-duck](https://github.com/herkunftrlx/rs-audio-duck) | Uygulama bazlı WASAPI ses mikseri, akıllı auto-ducking ve `Ctrl+Alt+M` hızlı sessize alma | `Rust` `WASAPI` |
| [rs-lexisnap](https://github.com/herkunftrlx/rs-lexisnap) | Çevrimdışı çok dilli ekran OCR (`TR/EN/RU/JA`) ve Anki uyumlu kelime defteri | `Rust` `WinRT OCR` |
| [rs-hid-battery](https://github.com/herkunftrlx/rs-hid-battery) | Bluetooth (BLE GATT + klasik HFP/PnP) kulaklık ve çevre birimi pil HUD'ı | `Rust` `WinRT` `BLE` |
| [rust-manager](https://github.com/herkunftrlx/rust-manager) | Etkileşimli, yıldırım hızında terminal Görev Yöneticisi ve canlı süreç monitörü | `Rust` `Ratatui` |
| [snow-overlay](https://github.com/herkunftrlx/snow-overlay) | Neredeyse sıfır RAM/CPU tüketen 144 Hz şirin kış & yılbaşı masaüstü kar efekti | `Rust` `Win32` |

</details>

<details>
<summary><b>AI &amp; ML araçlarım</b> — <i>guardrail-evaluator, guardrail-ml, rs-vram-radar, rs-bpe-lab, rs-local-rag</i></summary>

<br />

| Araç | Ne yapar? | Teknoloji |
| :--- | :--- | :--- |
| [guardrail-evaluator](https://github.com/herkunftrlx/guardrail-evaluator) | Kapalı döngü 3-ajanlı (Red-Team, Target, Judge) otonom LLM güvenlik duvarı test arenası | `Python` `Pydantic` `httpx` |
| [guardrail-ml](https://github.com/herkunftrlx/guardrail-ml) | PyTorch ile eğitilip sıfır bağımlılıklı saf Rust ile çalışan çok dilli enjeksiyon sınıflandırıcısı | `PyTorch` `Rust` `MLP` |
| [rs-vram-radar](https://github.com/herkunftrlx/rs-vram-radar) | Windows WDDM süreç bazlı RTX VRAM telemetrisi, OOM erken uyarısı ve zombi süreç TUI/CLI | `Rust` `NVML` `Ratatui` |
| [rs-bpe-lab](https://github.com/herkunftrlx/rs-bpe-lab) | Sıfır bağımlılıklı saf Rust BPE eğitici, `TR/RU/EN` fertility analizi ve PyTorch eşlik lab'ı | `Rust` `PyTorch` `BPE` |
| [rs-local-rag](https://github.com/herkunftrlx/rs-local-rag) | Docker'sız, sıfır bağımlılıklı yerel hibrit kod/not arama (BM25 + vektör + RRF) motoru | `Rust` `BM25` `RAG` |

</details>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/divider-dark.svg" />
  <source media="(prefers-color-scheme: light)" srcset="assets/divider-light.svg" />
  <img alt="" src="assets/divider-dark.svg" width="100%" />
</picture>

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/snake-dark.svg" />
  <source media="(prefers-color-scheme: light)" srcset="assets/snake-light.svg" />
  <img alt="GitHub contribution snake" src="assets/snake-dark.svg" width="100%" />
</picture>

<br /><br />

<a href="https://vk.com/herkunftrlx"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/social-vk-dark.svg" /><source media="(prefers-color-scheme: light)" srcset="assets/social-vk-light.svg" /><img alt="VKontakte" src="assets/social-vk-dark.svg" width="136" /></picture></a>
<a href="https://habr.com/ru/users/herkunftrlx/"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/social-habr-dark.svg" /><source media="(prefers-color-scheme: light)" srcset="assets/social-habr-light.svg" /><img alt="Habr" src="assets/social-habr-dark.svg" width="136" /></picture></a>
<a href="https://t.me/herkunftrlx"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/social-telegram-dark.svg" /><source media="(prefers-color-scheme: light)" srcset="assets/social-telegram-light.svg" /><img alt="Telegram" src="assets/social-telegram-dark.svg" width="136" /></picture></a>
<a href="https://www.instagram.com/herkunftrlx/?hl=tr"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/social-instagram-dark.svg" /><source media="(prefers-color-scheme: light)" srcset="assets/social-instagram-light.svg" /><img alt="Instagram" src="assets/social-instagram-dark.svg" width="136" /></picture></a>
<a href="https://open.spotify.com/user/d3yyybwhxknjk61vco877wy46"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/social-spotify-dark.svg" /><source media="(prefers-color-scheme: light)" srcset="assets/social-spotify-light.svg" /><img alt="Spotify" src="assets/social-spotify-dark.svg" width="136" /></picture></a>
<a href="https://steamcommunity.com/id/denizilgaz"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/social-steam-dark.svg" /><source media="(prefers-color-scheme: light)" srcset="assets/social-steam-light.svg" /><img alt="Steam" src="assets/social-steam-dark.svg" width="136" /></picture></a>

<br /><br />

<sub>Bu profildeki tüm dinamik SVG bileşenleri harici üçüncü parti sunucu olmadan, bu repodaki <a href="profile-gen">Rust CLI</a> &amp; GitHub Actions ile üretiliyor. Zero GC • Zero Unsafe • Zero C++.</sub>

</div>
