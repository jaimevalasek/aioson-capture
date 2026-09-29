---
slug: video-recording
stage: intake
captured_by: dev
captured_at: 2026-09-02
status: aguardando PRD (@product)
---

# Intake — Gravação de vídeo real

Pedido do dono do produto, verbatim (2026-09-02):

> "a opção de ter a opção de gravar pequenos videos reais e salvar em .web2 não
> lembro o nome correto da extensão, mas é uma versão web que fica uma qualidade
> excelente e tamanho bem pequeno, sem limite de tempo, pois daí o usuário pode
> usar tanto para gravar para enviar para a IA analisar quanto mostrar alguma
> funcionalidade e enviar via whatsapp ou telegram seria bem útil"

## Decisões já tomadas pelo dono (não reabrir)

| # | Decisão | Escolha | Por quê |
|---|---|---|---|
| D1 | Container/codec | **MP4 / H.264** | O formato lembrado era WebM. Investigação do stack: o Windows não tem encoder VP9 confiável (só decoder; o encoder depende da extensão da Store + hardware específico) e libvpx em Rust exige toolchain C. Media Foundation já entrega H.264 por hardware sem depender de nada novo, e é o único formato que o WhatsApp aceita nativamente — que era metade do objetivo declarado. |
| D2 | Áudio | **Áudio do sistema + microfone** | Permite narrar a demonstração além de capturar o som do que está na tela. |
| D3 | Limite de tempo | **Sem limite** | Declarado no pedido. Difere da gravação por mudança atual, que tem teto de 30 frames / 5 min. |

## Restrições técnicas levantadas na investigação (evidência de repositório)

- `src-tauri/Cargo.toml` já traz o crate `windows` 0.62 com features Win32; o
  caminho Media Foundation custa **features novas do mesmo crate**, não uma
  dependência nova.
- `src-tauri/src/capture/windows_dxgi.rs` + `capture::capture_frame` já entregam
  `RgbaFrame` da região sem tocar disco (`capture/mod.rs:71`) — a fonte de
  vídeo já existe; falta o loop com cadência de fps e o encoder.
- A seleção de região multi-monitor já existe (`shell.rs`, `capture-overlay.ts`)
  e deve ser reaproveitada — foi o argumento contra o caminho
  `getDisplayMedia`/MediaRecorder do WebView2, que imporia o seletor de tela do
  Chromium por cima do que o app já faz.
- `shell::exclude_chrome_from_capture` (`WDA_EXCLUDEFROMCAPTURE`) já resolve o
  problema de a própria UI aparecer na captura; vale para o vídeo também.

## Perguntas de produto ainda abertas (para o PRD)

1. Vídeo convive com a gravação por mudança (dois modos) ou substitui algo?
2. O vídeo entra no catálogo/histórico e na retenção de 24 h como os PNGs?
3. O histórico precisa reproduzir o vídeo ou basta abrir a pasta / copiar o path?
4. Sem limite de tempo: existe aviso de tamanho, espaço em disco ou duração?
5. Qual a saída para o operador — copiar path (como os PNGs), abrir a pasta,
   ou também "salvar permanentemente" como o histórico já oferece?
6. Fps e resolução: fixos e calibrados (como o limiar de movimento) ou ajustáveis?
7. Microfone exige seleção de dispositivo e indicador de nível, ou pega o padrão?

## Próximo agente

@product — PRD de `video-recording` a partir deste intake, sem reabrir D1–D3.

## Pedido posterior do dono — SRC-owner-pause (2026-09-23)

> "Outra coisa que percebi também que sinto falta é a opção de ter opção de pausar e continuar após clicar em iniciar, pois tem pontos do video que é basicamente inútil que não precisa gravar entende?"

Este pedido estende a gravação de vídeo já entregue. O intervalo pausado deve sair do arquivo final; as decisões D1–D3 continuam válidas.

## Pedido posterior do dono — SRC-owner-armed-start e SRC-owner-selection-black (2026-09-26)

> "poderia corrigir esta parte de que eu tinha mencionado que no video e gravar não dá o play automatico para ter a tecla para iniciar a a gravação e outra coisa tente melhorar a questão da área selecionada dos monitores, em alguns casos ele até está deixando a tela toda preta daí não dá para ver o conteúdo a ser selecionado para gravar ou tirar print, como seguir em auto até corrigir tudo"

| # | Decisão | Escolha | Por quê |
|---|---|---|---|
| D4 | Início da gravação (vídeo e "Gravar 30 s") | Soltar o mouse **arma** a região; a gravação só começa pelo atalho global do modo, pelo Enter ou pelo botão Iniciar do painel | Pedido direto do dono. Substitui o "confirmar a região inicia a gravação" de AC-video-recording-02; o mesmo atalho do modo seleciona, inicia e para |
| D5 | Seleção de região | O overlay pinta a imagem congelada do display como fundo opaco; durante a região armada e a gravação, a moldura é nativa (quatro faixas Win32) e nada cobre a tela | A tela preta vinha da transparência do overlay webview em tela cheia; o screenshot passa a sair da mesma imagem em que o operador arrastou |

AC-video-recording-02 precisa ser reescrito por @product para refletir D4.
