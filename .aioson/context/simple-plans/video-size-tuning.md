---
slug: video-size-tuning
status: done
lane: simple-plan
owner: dev
created_at: 2026-09-03
requested_by: owner
reason_for_simple_plan: "Ajuste de constantes de codificação numa capacidade já entregue; nenhuma capacidade, contrato ou integração nova. O comportamento observável (gravar, parar, arquivo .mp4 reproduzível) não muda."
---

# Simple Plan — Vídeo menor sem perder a legibilidade do texto

## Objetivo

Um minuto de tela de trabalho sai menor do que sai hoje, mantendo texto de
terminal e de IDE legível na reprodução em tamanho real.

## Pedido do dono (2026-09-03)

> "Estava testando e ele está gerando video com tamanho pesado, daria para
> compactar o tamanho em KB do video agora nos testes ou é implementação pesada?"

Não é implementação pesada: são constantes em `src-tauri/src/video/encoder.rs`.

## Medição atual (catálogo real, gravações do dono)

| item | duração | tamanho | taxa total |
|---|---|---|---|
| `216e5730` | 15 731 ms | 1 190 862 B | **605 kbps** (4,54 MB/min) |
| `efc66fa1` | 10 688 ms | 290 234 B | **217 kbps** (1,63 MB/min) |

Os dois já cumprem AC-video-recording-07 (teto de 10 MB/min). O pedido é ficar
**abaixo da spec**, não corrigir uma violação. Do pior caso, 128 kbps são só do
áudio; o vídeo em si já está em ~477 kbps.

## Intelligence de implementação (leia antes de codar)

- **A alavanca é `ENCODER_QUALITY`, não `target_bitrate`.** `encoder.rs:340-352`
  declara `eAVEncCommonRateControlMode_Quality` + `CODECAPI_AVEncCommonQuality`
  (`ENCODER_QUALITY = 72`, `encoder.rs:129`). Nesse modo o `MF_MT_AVG_BITRATE`
  vira advisory. `target_bitrate` (`encoder.rs:41`) só governa o encoder que
  **recusa** o modo qualidade e cai no `SetInputMediaType(..., None)`. Mexer só
  no divisor `/25` provavelmente não muda nada nesta máquina — meça antes de
  concluir que mexeu.
- **O AAC do Media Foundation não aceita qualquer bitrate.** `MF_MT_AUDIO_AVG_BYTES_PER_SECOND`
  (`encoder.rs:377`) só negocia 12 000, 16 000, 20 000 e 24 000 B/s (96, 128, 160
  e 192 kbps) a 48 kHz. Hoje está em 16 000. **12 000 é o único degrau para baixo
  que existe**; 8 000 faz a negociação do stream de áudio falhar e derruba
  CAP-video-recording-audio inteira.
- **`AUDIO_CHANNELS` não é uma constante isolada.** Ela guia a grade do mixer em
  `audio.rs:30,41,61,247,329,348` e os testes em `:398,410`. Mono é mudança
  mecânica mas espalhada — fica fora desta lane (ver *Defer*).
- **Padrão a seguir:** o teste `the_bitrate_follows_the_recorded_area_inside_a_shipping_envelope`
  (`encoder.rs:541`) já fixa o envelope por asserção direta. Qualquer mudança em
  `target_bitrate` atualiza esses três valores no mesmo estilo, sem inventar
  helper novo.
- **Alavanca de framework antes de código próprio:** nenhuma. O controle já é o do
  Media Foundation; não escrever controle de taxa próprio.

## Context selected

- `.aioson/rules/simple-plan-lane.md` — orçamento da lane
- `.aioson/rules/output-brevity.md`, `.aioson/rules/disk-first-artifacts.md`
- `.aioson/context/project.context.md` — comentários pt-BR, identificadores em inglês técnico
- `.aioson/context/prd-video-recording.md` — AC-video-recording-07 (piso de
  legibilidade + teto de 10 MB/min) e PROM-video-recording-02

## Escopo

| Path | Tipo |
|---|---|
| `src-tauri/src/video/encoder.rs` | behavior |
| `src-tauri/tests/video_contract.rs` | support (só se o envelope mudar) |

1 arquivo de comportamento, 2 no total — bem dentro do orçamento da lane.

## Useful options considered

- **Include now:** `ENCODER_QUALITY` 72 → 62, medindo o efeito real. É o único
  parafuso que age no caminho que esta máquina usa.
- **Include now:** `AUDIO_BYTES_PER_SECOND` 16 000 → 12 000 (128 → 96 kbps).
  Narração e som de sistema não perdem nada audível nesse degrau, e é o único
  degrau para baixo que o AAC do MF aceita.
- **Include now:** divisor de `target_bitrate` `/25` → `/40`, para que o encoder
  que cai no fallback de bitrate também encolha. Sem efeito nesta máquina; é
  coerência, não ganho medido.
- **Defer — áudio mono:** ganho de ~48 kbps, mas espalha por `audio.rs` e seus
  testes. Só vale se depois da medição o áudio ainda pesar.
- **Escalate — 30 fps → 20 fps:** é o maior ganho isolado (~30-40% do fluxo de
  vídeo), mas o PRD escolheu 30 explicitamente para "uma transição de UI parecer
  transição em vez de sequência de fotos" (`encoder.rs:18-20`). Trocar isso é
  decisão do dono depois de ver a medição, não do implementador.

## Done criteria

1. Uma gravação da mesa real fica mensuravelmente menor que a linha de base de
   605 kbps, com o número antes/depois registrado.
2. Texto de terminal continua legível na reprodução em tamanho real — conferido
   com olho humano, não por métrica.
3. O stream de áudio continua negociando: o arquivo sai com uma faixa `mp4a` e
   som audível das duas fontes (RULE-video-recording-09 intacta).
4. `the_bitrate_follows_the_recorded_area_inside_a_shipping_envelope` reflete o
   envelope novo, se ele mudou.
5. Nenhum outro AC de video-recording regride.

## Verificação

```bash
cargo test --manifest-path src-tauri/Cargo.toml -j 2
AIOSON_PROBE_SECONDS=30 cargo test --manifest-path src-tauri/Cargo.toml -j 2 \
  --test native_video_probe -- --ignored --nocapture --test-threads=1 \
  native_video_probe_records_the_real_desktop_through_the_session
```

O probe imprime bytes e duração — é a medição antes/depois. Compare com a linha
de base atual: **2 628 198 B em 29 798 ms (5,0 MB/min)** numa região 960×540,
medida pelo QA em 2026-09-03.

> Máquina com pouca memória: `-j 2`, e nunca `npm` e `cargo` ao mesmo tempo.

## Verificação executada (2026-09-03)

**O que mudou** (`src-tauri/src/video/encoder.rs`):

| Constante | Antes | Depois |
|---|---|---|
| `ENCODER_QUALITY` | 72 | 62 |
| `AUDIO_BYTES_PER_SECOND` | 16 000 (128 kbps) | 12 000 (96 kbps) |
| divisor de `target_bitrate` | `/25` | `/40` |

**Medição no mesmo probe, mesma máquina, mesma região:**

| | antes | depois |
|---|---|---|
| bytes / duração | 2 628 198 B / 29 798 ms | 1 450 751 B / 29 812 ms |
| taxa | 5,03 MB/min | **2,78 MB/min** |

**−45%.** Os tiques do probe imprimiram `Sistema: ativo · Microfone: ativo` do
começo ao fim, então o degrau de 12 000 B/s negociou — que era o risco real da
mudança.

**Varredura independente do arquivo** (script Node fora do código do produto):
`ftyp uuid pdin moov moof/mdat ×100 mfra`, `trak: 2`, codecs `avc1` + `mp4a`,
`fully parsed: true`. Uma faixa de áudio só: RULE-video-recording-09 intacta.

- `cargo test --manifest-path src-tauri/Cargo.toml -j 2` → 75 unitários (+1) e 90
  de contrato, exit 0. Nenhum contrato existente precisou de edição.
- Teste novo `the_audio_average_is_one_the_media_foundation_aac_encoder_accepts`:
  trava a lista de médias que o AAC do MF negocia. Sem ele, baixar o áudio de
  novo sairia mudo sem quebrar teste nenhum.
- `a_minute_of_a_typical_work_screen_stays_far_below_the_ten_megabyte_ceiling`
  segue verde por desigualdade; só o valor exato de 720p mudou (1 105 920 →
  691 200).

**Pendente do dono:** conferir com olho humano que texto de terminal continua
legível em `ENCODER_QUALITY = 62`. É o único critério de aceite deste plano que
não tem prova automatizável — se ficar borrado, o número volta para 66-68 e a
medição se repete.
