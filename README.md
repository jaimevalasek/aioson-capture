# Aioson Capture

Captura visual **local-first** para quem trabalha com terminais e agentes de IA.

Aperte um atalho, selecione uma região da tela e o Aioson Capture deixa a imagem e o
caminho absoluto do arquivo no clipboard, prontos para colar no Claude Code, Codex CLI,
numa IDE ou em qualquer chat multimodal. Nada é enviado para a nuvem: tudo fica no seu
computador.

> **Capturar → selecionar → anotar → copiar referência → enviar para a IA.**

## Recursos

- **Screenshot de região** — seleção ajustável, com cópia da imagem e do caminho do
  arquivo numa única ação.
- **Sequência de frames** — observa a região e salva um frame só quando a tela muda de
  verdade, gerando poucas imagens representativas em vez de dezenas de quadros iguais.
- **Vídeo MP4** — gravação H.264 com o ponteiro do mouse, áudio do sistema e do
  microfone, e pausa/retomada.
- **Editor de anotações** — seta, linha, retângulo, elipse, caneta, marca-texto, texto,
  marcadores numerados, tarja para ocultar dados sensíveis e recorte.
- **Histórico** das capturas recentes, com revisão antes de copiar.
- **Retenção controlada** — capturas temporárias são apagadas automaticamente (padrão de
  24 h, configurável de 1 hora a 30 dias); o que você quiser guardar vai para um
  diretório permanente.
- **Residente no tray** — inicia com o Windows, instância única e atalhos globais
  configuráveis.
- **Janelas protegidas** — quando uma área sai preta na captura (DRM, janelas
  protegidas), o app tenta recuperar os pixels por um caminho alternativo e avisa quando
  não consegue.

### Atalhos padrão

| Ação | Atalho |
|------|--------|
| Abrir o launcher | `Ctrl` `Shift` `Space` |
| Screenshot | `Ctrl` `Shift` `4` |
| Sequência de frames | `Ctrl` `Shift` `5` |
| Vídeo | `Ctrl` `Shift` `6` |

Todos podem ser alterados nas configurações do app.

## Plataforma

Hoje o app roda **apenas no Windows 10/11**: a captura usa Desktop Duplication (DXGI) e
GDI, o vídeo usa Media Foundation e o áudio usa WASAPI. O instalador gerado é NSIS, por
usuário (sem precisar de administrador).

## Conta AIOSON

O app se conecta a uma conta [AIOSON](https://aioson.com) para identificar o usuário e o
plano. O token fica só em memória durante a sessão e, em disco, protegido pela DPAPI do
Windows. As capturas em si nunca saem da máquina.

## Desenvolvimento

### Pré-requisitos

- Windows 10/11 com [WebView2](https://developer.microsoft.com/microsoft-edge/webview2/)
- [Rust](https://rustup.rs/) 1.85+ com o toolchain MSVC (Visual Studio Build Tools)
- [Node.js](https://nodejs.org/) 22.12+ com Corepack (o projeto usa `pnpm@9`)

### Comandos

```bash
corepack pnpm install          # dependências do frontend
corepack pnpm tauri dev        # app em modo desenvolvimento
corepack pnpm tauri build      # instalador NSIS em src-tauri/target/release/bundle/

corepack pnpm test             # testes do frontend (Vitest)
cargo test --manifest-path src-tauri/Cargo.toml   # testes do núcleo Rust
```

O build é configurado para usar pouca memória (`cargo` com `jobs = 1` e limites de heap
no Node). Em máquinas com bastante RAM, a compilação continua funcionando, só não usa todo
o paralelismo disponível.

### Estrutura

```
src/          Interface (TypeScript + Vite, sem framework de UI)
src-tauri/    Núcleo nativo em Rust (Tauri 2): captura, vídeo, clipboard, tray, conta
scripts/      Scripts PowerShell de verificação (runtime, offline, instalação)
plans/        Briefing original do produto
.aioson/      Contexto, PRDs e planos do fluxo de desenvolvimento AIOSON
```

## Licença

Distribuído sob a licença [MIT](LICENSE).
