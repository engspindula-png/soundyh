# Soundyh — Zero-Latency Live Keyboard Sampler

**Soundyh** é um *soundboard* e *sampler* ao vivo nativo em Rust para Windows, desenvolvido para DJs, streamers, rádios, podcasts e apresentações ao vivo que exigem disparo instantâneo pelo teclado QWERTY, interface estilo hardware de estúdio e efeitos DSP em tempo real — tudo em um único executável portável.

---

## Download (Versão Portável — Sem Instalação)

Não precisa programar nem instalar nada:

1. Acesse a aba [**Releases**](https://github.com/engspindula-png/soundyh/releases/latest) do repositório.
2. Baixe o arquivo **`soundyh.exe`** da versão mais recente.
3. Execute diretamente de qualquer pasta ou pendrive!

> **Aviso do Windows SmartScreen:** Por ser um software independente e gratuito distribuído sem certificado comercial pago, o Windows Defender SmartScreen pode exibir a tela *"O Windows protegeu o computador"* na primeira abertura. Basta clicar em **"Mais informações"** → **"Executar assim mesmo"**.

O Soundyh também conta com **verificador automático de atualizações**: ao abrir o app, ele consulta silenciosamente o GitHub Releases em segundo plano (sem travar a interface nem o áudio) e exibe um botão discreto na barra superior sempre que houver uma versão nova disponível.

---

## Principais Recursos

### Motor de Áudio Nativo de Baixíssima Latência
- Engine nativa via **WASAPI (`cpal`)** com decodificação em memória via **`symphonia`** para **WAV, MP3, FLAC e OGG**.
- Mixer polifônico em tempo real com *soft saturation* no barramento master, fader `Master` metálico e **VU Meter estéreo (`L/R`)** em LEDs segmentados com *peak hold*.

### Teclado QWERTY Virtual 3D & 10+ Modos de Disparo (*Keymodes*)
- Teclado completo com teclas em relevo 3D retroiluminadas, 9 cores personalizáveis por pad, barra de progresso ao vivo na tecla e suporte a **arrastar e soltar** arquivos ou **duplo-clique** na tecla.
- **Modos de disparo por tecla**: `Restart`, `Sustain` (sobreposição/polifonia), `Kill`, `Kill/Hold`, `Fade`, `Fade/Hold`, `Mute`, `Mute/Hold`, `Pause`, `Pause/Hold`, `Loop Contínuo` e `Toggle / Stop`.
- Botão **Corte Auto** para alternar disparo exclusivo (corta automaticamente o áudio anterior) ou livre, além de perfis salvos em `.json` (`Load` / `Save`).

### Rack DSP Profissional em Tempo Real
Todos os efeitos atuam em tempo real por tecla, com botão **Reset FX** para voltar tudo ao padrão sem remover o áudio:
- **Output / Tuning**: Volume (`0.00x – 2.00x`), Pan estéreo (`-1.0 – +1.0`) e Pitch (`-24 st` a `+24 st`).
- **Filter / EQ**: Equalizador **Biquad de 3 Bandas** real (*Low Shelf* 180 Hz, *Mid Peaking* 1 kHz, *High Shelf* 4.5 kHz) + modos **Lowpass (LP)** e **Highpass (HP)** com corte em Hz (`40 Hz – 18 kHz`) e ressonância (`Q`).
- **Distortion**: Overdrive/saturação quente normalizada (`Wet` e `Drive`).
- **Ring Mod**: Modulação em anel limpa (`Wet` e `Freq` de 20 Hz a 2000 Hz).
- **Reverb**: Reverb estéreo amortecido estilo **Freeverb** com cauda natural após o término do sample e 3 ambientes: `Small Room`, `Medium Hall` e `Large Arena`.

### Editor de Waveform Integrado
- Visualização de forma de onda estilo osciloscópio com cursor de reprodução ao vivo.
- **Zoom** com a roda do mouse ou botões (`+`, `-`, `1:1`) e barra de navegação horizontal.
- **Corte não-destrutivo** arrastando as alças `S` (Início) e `E` (Fim), além de **Normalizar** e **Exportar WAV** do trecho cortado.
- Controles de **Fade In / Fade Out** (em milissegundos) e botão **Testar Tocar**.

### Fluxo Ao Vivo: Mini Deck DJ, Vinhetas, Letreiro Neon e Temas
- **Mini Deck DJ (`Reduzir` / `Expandir`)**: alterna para uma grade compacta de pads para ocupar o mínimo de espaço na tela durante transmissões.
- **Fixar no Topo (`Topo`)**: mantém a janela do Soundyh sempre acima de outros programas (OBS, navegador, player).
- **Barra Lateral de Vinhetas**: carregue uma pasta inteira de áudios com filtro de busca instantâneo e atribuição em 1 clique.
- **Letreiro Neon (`NO AR`)**: faixa luminosa personalizável (modos *Rolagem*, *Estático* ou *Piscando*, 5 cores neon e exibição automática do nome da vinheta tocando).
- **3 Temas Studio**: **Clássico**, **Vermelho** e **Fogo**.

---

## Atalhos Úteis

| Ação | Atalho / Interação |
| :--- | :--- |
| Disparar tecla | Pressione a tecla física ou clique na tecla virtual |
| **PANIC STOP** (parar todos os sons imediatamente) | `ESC` ou botão vermelho **PANIC [ESC]** |
| Parar apenas uma tecla específica | `Shift + Tecla` |
| Carregar áudio rápido em uma tecla | **Duplo-clique** na tecla ou **arraste o arquivo** para a janela |
| Resetar um knob ou fader individual | **Duplo-clique** no knob ou no fader `Master` |
| Ajuste fino nos knobs | Segure `Shift` enquanto arrasta o knob |
| Resetar zoom e corte na Waveform | **Duplo-clique** na waveform ou clique em **Reset** |

---

## Compilando a partir do Código-Fonte

Requisitos: [Rust (MSVC toolchain no Windows)](https://rustup.rs/) e Visual Studio Build Tools (C++).

```bash
# Rodar os testes unitários (DSP e verificador de atualizações)
cargo test --manifest-path app/Cargo.toml

# Gerar o executável portável otimizado (.exe)
cargo build --manifest-path app/Cargo.toml --release
```

O executável final será gerado em `app/target/release/soundyh.exe`.

---

## Licença

Distribuído sob a licença **MIT**. Veja o arquivo [LICENSE](LICENSE) para mais detalhes.
