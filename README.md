<div align="center">

<img src="app/assets/icon.png" alt="Ícone oficial do Soundyh" width="110" />

# Soundyh

**Zero-Latency Live Keyboard Sampler & Soundboard para Windows**

<p>
  <a href="https://github.com/engspindula-png/soundyh/releases/latest">
    <img src="https://img.shields.io/github/v/release/engspindula-png/soundyh?style=flat-square&label=Vers%C3%A3o&color=f5b82e" alt="Última Versão" />
  </a>
  <a href="https://github.com/engspindula-png/soundyh/releases">
    <img src="https://img.shields.io/github/downloads/engspindula-png/soundyh/total?style=flat-square&label=Downloads&color=2ed583" alt="Total de Downloads" />
  </a>
  <img src="https://img.shields.io/badge/Plataforma-Windows%2010%2F11-0078D4?style=flat-square&logo=windows11&logoColor=white" alt="Windows 10/11" />
  <img src="https://img.shields.io/badge/Rust-Native-dea584?style=flat-square&logo=rust&logoColor=black" alt="Rust" />
  <img src="https://img.shields.io/badge/%C3%81udio-WASAPI-06b6d4?style=flat-square" alt="WASAPI" />
  <a href="LICENSE">
    <img src="https://img.shields.io/badge/Licen%C3%A7a-MIT-8b5cf6?style=flat-square" alt="Licença MIT" />
  </a>
</p>

<br />

<p>
  <a href="https://github.com/engspindula-png/soundyh/releases/latest">
    <img src="https://img.shields.io/badge/%E2%AC%87%20BAIXAR%20SOUNDYH.EXE%20(PORT%C3%81TIL)-22c55e?style=for-the-badge&logo=windows11&logoColor=white" alt="Baixar Soundyh.exe Portátil" />
  </a>
</p>

<p>
  <a href="#preview">Preview</a> •
  <a href="#download">Download</a> •
  <a href="#recursos">Recursos</a> •
  <a href="#atalhos-úteis">Atalhos</a> •
  <a href="#compilar">Compilar</a>
</p>

</div>

---

## Preview

<div align="center">

### Visualização Cheia (Modo Completo de Estúdio)

<img src="docs/screenshot-full.jpg" alt="Soundyh — Visualização Cheia com Teclado 3D Backlit, Rack DSP, Waveform, Vinhetas e Letreiro Neon" width="880" />

<br />

<table>
  <tr>
    <td align="center" width="70%">
      <strong>Modo Reduzido (Mini Deck DJ)</strong><br /><br />
      <img src="docs/screenshot-compact.png" alt="Soundyh — Modo Reduzido Mini Deck DJ" width="500" />
    </td>
    <td align="center" width="30%">
      <strong>Ícone Nativo (Windows)</strong><br /><br />
      <img src="app/assets/icon.png" alt="Ícone Nativo do Soundyh" width="150" />
      <br />
      <sub>Embutido no <code>.exe</code>, barra de tarefas, título e <code>Alt + Tab</code></sub>
    </td>
  </tr>
</table>

</div>

---

## Download

> [!TIP]
> **100% Portável (~9,7 MB) — Sem instalador, sem dependências.**
> Basta baixar o `soundyh.exe` e executar diretamente de qualquer pasta ou pendrive. O Soundyh também possui **verificador automático de atualizações** silencioso integrado ao GitHub Releases: quando sair uma nova versão, um botão discreto aparece na barra superior.

1. Acesse a página oficial da [**Última Release**](https://github.com/engspindula-png/soundyh/releases/latest).
2. Baixe o arquivo **`soundyh.exe`**.
3. Dê um duplo-clique para abrir e comece a disparar suas vinhetas e samples pelo teclado!

> [!NOTE]
> **Aviso do Windows SmartScreen:** Por ser um software independente e gratuito distribuído sem certificado comercial pago, o Windows Defender SmartScreen pode exibir um alerta na primeira abertura. Clique em **"Mais informações"** → **"Executar assim mesmo"**.

---

## Recursos

| Pilar | O que o Soundyh entrega |
| :--- | :--- |
| **Motor de Áudio WASAPI** | Engine nativa de baixíssima latência via `cpal` + decodificação em memória via `symphonia` (**WAV, MP3, FLAC e OGG**), micro-fade de 3 ms sem cliques, soft saturation master, VU Meter estéreo (`L/R`) com *peak hold* e **Corte Auto** exclusivo. |
| **Teclado QWERTY 3D Backlit & 10+ Keymodes** | Teclas em relevo 3D retroiluminadas com 9 cores por pad, barra de progresso ao vivo e **modos de disparo individuais**: `Restart`, `Sustain`, `Kill`, `Kill/Hold`, `Fade`, `Fade/Hold`, `Mute`, `Mute/Hold`, `Pause`, `Pause/Hold`, `Loop Contínuo` e `Toggle / Stop`. |
| **Rack DSP em Tempo Real** | **Output/Tuning** (Vol, Pan, Pitch ±24 st), **EQ Biquad de 3 Bandas** real + filtros **Lowpass / Highpass** em Hz (`40 Hz – 18 kHz`) com ressonância `Q`, **Distortion** quente normalizada, **Ring Mod**, **Reverb estéreo Freeverb** com cauda natural (`Small Room`, `Medium Hall`, `Large Arena`) e **Reset FX** em 1 clique. |
| **Editor de Waveform** | Osciloscópio com cursor ao vivo, **zoom até 32x** (scroll do mouse ou `+ / - / 1:1`), **corte não-destrutivo** com alças `S` / `E`, **Fade In / Fade Out** (ms), **Normalizar** e **Exportar WAV** do trecho cortado. |
| **Modo Cabine Ao Vivo** | **Mini Deck DJ** (`Reduzir` / `Expandir`), **Fixar no Topo** (`Topo`), **Barra Lateral de Vinhetas** com filtro instantâneo, **Letreiro Neon `NO AR`** personalizável (Rolagem, Estático ou Piscando em 5 cores) e **3 Temas Studio**: *Clássico*, *Vermelho* e *Fogo*. |
| **Atualizações & Perfis** | Salve e carregue mapeamentos completos de teclado + efeitos em arquivos **`.json`** (`Load` / `Save`) e receba avisos discretos de novas versões direto do **GitHub Releases**. |

---

## Atalhos Úteis

| Ação | Atalho / Interação |
| :--- | :--- |
| Disparar amostra / vinheta | Tecla física no teclado ou clique na tecla virtual |
| **PANIC STOP** (cortar todos os áudios na hora) | `ESC` ou botão vermelho **PANIC [ESC]** |
| Parar apenas uma tecla específica | `Shift + Tecla` |
| Carregar áudio rapidamente em uma tecla | **Duplo-clique** na tecla ou **arrastar o arquivo** para a janela |
| Resetar um knob ou o fader `Master` | **Duplo-clique** no knob ou fader |
| Ajuste fino nos knobs | Segure **`Shift` + arrastar** verticalmente |
| Zoom na Waveform | **Scroll do mouse** sobre a waveform (ou botões `+`, `-`, `1:1`) |
| Resetar corte e zoom da Waveform | **Duplo-clique** na waveform ou clique em **Reset** |

---

## Compilar

<details>
<summary><strong>Arquitetura do Projeto</strong></summary>

```text
SounDyh/
├── docs/
│   ├── screenshot-full.jpg      # Preview do Modo Completo
│   └── screenshot-compact.png   # Preview do Mini Deck DJ
└── app/
    ├── Cargo.toml               # Dependências e metadados (v1.0.0)
    ├── build.rs                 # Embute ícone .ico e metadados nativos no .exe (winres)
    ├── assets/
    │   ├── icon.png             # Ícone RGBA 512x512 (janela e README)
    │   └── icon.ico             # Ícone multicamadas Windows (16..256 px)
    └── src/
        ├── main.rs              # Inicialização eframe, janela e carga do ícone nativo
        ├── ui.rs                # Interface completa, top bar responsiva, teclado e rack
        ├── audio.rs             # Engine WASAPI (cpal), mixer polifônico e cauda de reverb
        ├── dsp.rs               # Filtros Biquad (EQ/LP/HP), Distortion, Ring Mod e Freeverb
        ├── keyboard.rs          # Layout QWERTY, perfis .json e 10+ Keymodes
        ├── waveform.rs          # Osciloscópio com zoom 32x, trim, normalização e export WAV
        ├── sidebar.rs           # Navegador de pasta de vinhetas com busca instantânea
        ├── neon.rs              # Letreiro OLED/Neon NO AR personalizável
        ├── theme.rs             # Paletas e tokens dos 3 temas (Clássico, Vermelho, Fogo)
        ├── widgets.rs           # Botões táteis, teclas 3D backlit, knobs, fader e VU stereo
        └── updater.rs           # Checagem assíncrona no GitHub Releases via ureq + mpsc
```

</details>

<details>
<summary><strong>Compilação a partir do Código-Fonte (Rust / Windows)</strong></summary>

**Pré-requisitos:** [Rust (toolchain MSVC)](https://rustup.rs/) + Visual Studio Build Tools (C++).

```bash
# 1. Clonar o repositório
git clone https://github.com/engspindula-png/soundyh.git
cd soundyh

# 2. Rodar os testes unitários (DSP e verificador SemVer)
cargo test --manifest-path app/Cargo.toml

# 3. Compilar o executável portável otimizado
cargo build --manifest-path app/Cargo.toml --release
```

O executável final será gerado em `app/target/release/soundyh.exe` já com o ícone nativo embutido.

</details>

---

<div align="center">
  Distribuído sob a licença <a href="LICENSE"><strong>MIT</strong></a> • Feito em Rust para performance ao vivo.
</div>
