---
slug: sequence-motion-capture
status: in_progress
lane: micro
owner: dev
created_at: 2026-08-10
reason_for_micro: "Muda o contrato de gravação (janela, gatilho e semântica de frame); precisa de memória de produto, não é refactor bounded."
---

# MICRO — Gravação por detecção de mudança

## Problema

O worker tira 1 PNG por segundo por 30 s fixos (`commands.rs:419-505`). Em telas que
mudam a cada 10-15 s, isso gera ~28 PNGs redundantes e a janela acaba antes de a sessão
terminar.

## Decisões do dono do produto (2026-08-10)

| # | Decisão | Escolha |
|---|---|---|
| D1 | Janela máxima | 5 minutos como teto de segurança; os limites práticos são 30 frames ou o Parar do usuário |
| D2 | Modo | Substitui o intervalo fixo; sempre por mudança (sem toggle) |
| D3 | Sensibilidade | Limiar único calibrado, sem configuração |
| D4 | Sondagem | 1 por segundo — tela agitada rende 30 prints em 30 s como hoje; tela parada fica monitorando |

Correção do operador incorporada: a sondagem **não** gera print. O backend devolve
`RgbaFrame` em memória (`capture/mod.rs:71`); só depois vem `encode_png` e
`atomic_file::write_new_png`. Sondagem sem mudança não escreve nada em disco.

## Implementation intelligence

- **Ponto de inserção:** dividir `capture_with_backend` em `capture_frame` (pixels em
  memória) + `store_frame` (PNG + asset). `capture_and_store` continua delegando para as
  duas, então a captura de screenshot único não muda.
- **Assinatura:** grade 32×18 de luminância média por célula (`capture/motion.rs`).
  Compara contra a assinatura do último frame **gravado**, não da última sondagem, para
  que mudança lenta e contínua não passe despercebida célula a célula.
- **Calibração (D3):** célula muda com delta de luma ≥ 8/255; frame muda com ≥ 2 células
  alteradas. Uma célula isolada é cursor piscando ou dígito de relógio; qualquer mudança
  real de conteúdo (janela, aba, diálogo, scroll) altera dezenas.
- **Offsets:** com gatilho por mudança os frames não caem mais numa grade fixa, então o
  offset gravado passa a ser o tempo real decorrido. `scheduled_frame_offset` vira
  `scheduled_probe_offset` porque a semântica agora é sondagem, não frame.

## Escopo

- `src-tauri/src/capture/motion.rs` — assinatura e comparação (behavior, novo)
- `src-tauri/src/capture/mod.rs` — split capture/store (behavior)
- `src-tauri/src/capture/sequence.rs` — constantes, `scheduled_probe_offset`, contagem (behavior)
- `src-tauri/src/commands.rs` — worker por mudança (behavior)
- `src/recording-overlay.ts` — progresso por frames e cópia do HUD (behavior)
- `src-tauri/tests/sequence_contract.rs`, `src/recording-overlay.test.ts` — testes (support)

## Done criteria

1. Sondagem sem mudança não cria PNG nem entrada de frame.
2. Mudança real dispara gravação; tela agitada preenche 30 frames em ~30 s.
3. Gravação termina em 30 frames, 5 min ou Parar/Cancelar do usuário.
4. Offset de cada frame reflete o tempo real em que a mudança aconteceu.
5. HUD mostra frames capturados sobre 30 e o tempo corrido, sem prometer 1 frame/s.

## Verificação

```bash
npm test
npm run build
cargo test --manifest-path src-tauri/Cargo.toml
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
```

## Verificação executada (2026-08-10)

- `npm test` → 43 passando (novos: relógio até 05:00 e progresso por frames).
- `npm run build` → limpo.
- `cargo test` → 55 passando, 0 falhas; novos: 4 unitários de `capture::motion`
  (tela idêntica não dispara, célula isolada piscando não dispara, mudança real dispara,
  recorte redimensionado conta como mudança) e 2 de contrato de sequência.
- `cargo clippy --all-targets -- -D warnings` → limpo.
- Smoke de gravação pendente do operador.

## Ajustes pedidos pelo operador após o primeiro smoke (2026-08-10)

| # | Pedido | Solução |
|---|---|---|
| A1 | "a interface poderia ficar parada sem ficar piscando" | `shell::exclude_chrome_from_capture` aplica `WDA_EXCLUDEFROMCAPTURE` nas janelas `capture` e `recording`: elas somem da captura sem sumir da tela, então o worker para de esconder/mostrar o chrome a cada sondagem. Sem suporte (Windows anterior ao 10 2004) o retorno é `false` e o esconde-mostra acontece só quando uma mudança é detectada, não a cada segundo. |
| A2 | "tecla de atalho para parar" | O atalho global de gravação virou toggle: com sequência ativa ele emite `RECORDING_STOP`; sem sequência, abre a seleção como antes. O HUD exibe a tecla. |

Efeito colateral positivo de A1: no modo excluído a sondagem já devolve um frame limpo,
então cada mudança gera **uma** captura em vez de duas, e some o `sleep(48ms)` por segundo.

Comparação passou a ser contra a sondagem que provocou a última gravação (não contra o
último PNG), para que todas as assinaturas venham do mesmo tipo de frame — no modo de
fallback o HUD visível apareceria em toda sondagem e criaria diferença falsa.

## Diagnóstico da demora ao parar (2026-08-10)

O sinal em si é rápido: `wait_until` acorda a cada 25 ms. A espera percebida é a
**iteração em voo terminando**, entre a checagem de sinal anterior e a próxima:
captura DXGI → assinatura → e, quando a sondagem pegou uma mudança, codificação PNG e
escrita em disco do frame. Numa região grande o PNG domina esse rabo. `finalize_sequence`
é leve (evento, esconder janelas, upsert do catálogo em JSON atômico).

O frontend não ajudava: o clique só disparava a IPC e o HUD continuava desenhando o
estado normal até chegar `sequence-finished` — nenhum retorno visual no intervalo.

Ações:

- HUD entra em estado `closing` **antes** da IPC: botões desabilitados, primário vira
  "Parando…", ponto âmbar pulsando e mensagem explicando que o frame em andamento está
  sendo salvo. `recordingClosingCopy` é pura e testada.
- `SAMPLE_STRIDE = 4` em `capture::motion`: a assinatura passa a amostrar 1 pixel a cada
  4 em cada eixo. Numa região 4K são ~520 mil leituras por sondagem em vez de 8,3 milhões,
  o que encurta justamente o trecho que atrasa o Parar e reduz o custo de CPU ao longo de
  uma gravação de cinco minutos. Cada célula ainda recebe centenas de amostras, então a
  média por célula não muda de forma perceptível e os quatro testes de detecção seguem
  válidos.

Não mexi no frame em andamento: se a sondagem detectou mudança, o PNG é salvo antes de
encerrar. Descartá-lo economizaria alguns décimos de segundo ao custo de perder evidência
que o usuário mandou capturar.

## Correção de ambiente incluída

`vite.config.ts` ganhou `server.watch.ignored: ["**/src-tauri/**"]`. O dev server morria
com `EBUSY` ao vigiar artefatos que o cargo reescrevia durante o build — foi o que
derrubou o preview duas vezes nesta sessão. O frontend não depende de nada em `src-tauri`.
