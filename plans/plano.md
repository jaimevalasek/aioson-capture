# AIOSON Capture — Briefing do Produto

Quero criar um aplicativo desktop chamado **AIOSON Capture**.

O produto deve ser uma ferramenta moderna de captura visual voltada principalmente para desenvolvimento de software, debugging, documentação e interação com agentes de IA.

A ideia não é criar apenas outro aplicativo de screenshot.

O AIOSON Capture deve funcionar como uma ponte entre aquilo que está acontecendo visualmente na tela e ferramentas como:

* Codex CLI
* Claude Code
* terminais
* agentes AIOSON
* AIOSON Play
* AIOSON Cockpit
* IDEs
* chats com modelos multimodais
* qualquer aplicação capaz de receber caminhos de arquivos de imagens

O princípio central do produto é:

**Capturar → selecionar → anotar → copiar referências → enviar para IA.**

---

# 1. Objetivo principal

Permitir que o usuário capture rapidamente informações visuais da tela e forneça essas imagens como contexto para uma IA.

O aplicativo deve trabalhar principalmente com dois tipos de captura:

1. Screenshot individual.
2. Gravação curta da tela com extração automática de frames.

Todos os arquivos gerados devem, por padrão, ficar armazenados temporariamente no computador do usuário.

O aplicativo deve ser **local-first**.

Não deve existir necessidade de upload para nuvem para que as funções principais funcionem.

---

# 2. Screenshot comum

O usuário deve conseguir realizar uma captura simples da tela.

Tipos de captura desejados:

* região selecionada
* janela
* monitor inteiro
* todos os monitores
* área previamente utilizada

Após capturar, o usuário poderá escolher entre:

* copiar imagem para clipboard
* copiar caminho do arquivo
* abrir editor
* salvar permanentemente
* usar como captura temporária
* adicionar a uma sessão atual
* abrir pasta do arquivo

Exemplo de arquivo temporário:

```text
C:\Users\jaime\AppData\Local\AIOSON Capture\temp\capture-2026-08-08-194501.png
```

Para uma captura única, a ação **Copy Path** deve colocar no clipboard o caminho absoluto do arquivo.

---

# 3. Gravação rápida para geração de frames

Essa é uma das funcionalidades centrais do AIOSON Capture.

O usuário poderá iniciar uma gravação visual curta da tela.

A gravação deve possuir limite máximo inicial de:

**30 segundos.**

A finalidade principal dessa gravação não é produzir vídeos para edição.

A finalidade é produzir uma sequência de imagens que possa representar visualmente o que aconteceu durante aquele período.

---

# 4. Limite de frames

Uma gravação poderá gerar no máximo:

**30 frames.**

No comportamento padrão:

* até 30 segundos de gravação
* aproximadamente 1 frame por segundo
* máximo absoluto de 30 imagens

Exemplo:

```text
00:01 → frame-001.png
00:02 → frame-002.png
00:03 → frame-003.png
...
00:30 → frame-030.png
```

Para gravações menores, gerar frames proporcionalmente.

Exemplo:

```text
8 segundos → aproximadamente 8 frames
```

Não é necessário obrigatoriamente manter os 30 frames se a gravação tiver duração menor.

O objetivo é evitar gerar centenas ou milhares de imagens desnecessárias para enviar para uma LLM.

---

# 5. Modal após a gravação

Assim que a gravação terminar, abrir um modal de revisão.

Esse modal é extremamente importante para o produto.

Ele deverá apresentar os frames em ordem cronológica.

Cada frame deve possuir:

* thumbnail
* índice
* timestamp
* checkbox ou estado visual de seleção
* possibilidade de abrir ampliado
* possibilidade de editar/anotar
* possibilidade de remover

Exemplo:

```text
[✓] 01 — 00:01
[✓] 02 — 00:02
[ ] 03 — 00:03
[✓] 04 — 00:04
```

O usuário poderá escolher exatamente quais imagens quer enviar como contexto para uma IA.

---

# 6. Seleção dos frames

O modal deve permitir:

* selecionar todos
* desmarcar todos
* selecionar individualmente
* selecionar intervalo
* remover determinados frames
* visualizar frame ampliado
* navegar usando teclado
* editar um frame
* manter a ordem cronológica

A ordem da seleção deve sempre seguir naturalmente a timeline da gravação, exceto caso futuramente seja criada uma função explícita de reordenação.

---

# 7. Copy Paths

Uma das principais ações deve ser:

**Copy Paths**

Quando o usuário clicar nessa opção, o AIOSON Capture deverá copiar para o clipboard os caminhos absolutos de todos os frames selecionados.

Eles deverão ser separados por vírgula.

Exemplo:

```text
"C:\Users\jaime\AppData\Local\AIOSON Capture\temp\frame-001.png", "C:\Users\jaime\AppData\Local\AIOSON Capture\temp\frame-004.png", "C:\Users\jaime\AppData\Local\AIOSON Capture\temp\frame-007.png"
```

Os caminhos devem preferencialmente ser colocados entre aspas para evitar problemas quando existirem espaços nos diretórios.

Isso permitirá que o usuário vá diretamente para um terminal executando Codex, Claude Code ou outro agente e faça:

```text
Analise este problema usando estas imagens:
[CTRL+V]
```

sem precisar procurar manualmente os arquivos.

---

# 8. Outros formatos de cópia

Além do padrão:

**Copy Paths**

considerar também:

### Copy Path

Para somente uma imagem.

### Copy Paths

```text
"path1", "path2", "path3"
```

### Copy Paths Lines

```text
"path1"
"path2"
"path3"
```

### Copy JSON

```json
[
  "path1",
  "path2",
  "path3"
]
```

### Copy Markdown

```markdown
- path1
- path2
- path3
```

### Copy as Prompt

Essa função pode ser um diferencial importante.

Ela poderia gerar algo semelhante a:

```text
Analise as imagens abaixo em ordem cronológica.

Elas representam uma captura da minha tela durante aproximadamente 12 segundos.

Arquivos:

"C:\...\frame-001.png",
"C:\...\frame-002.png",
"C:\...\frame-003.png"
```

O usuário então cola tudo diretamente dentro do agente.

---

# 9. Editor de screenshot

Quero um editor leve integrado ao AIOSON Capture.

O editor não precisa competir com Photoshop ou ferramentas complexas.

Ele deve ser extremamente rápido para explicar visualmente problemas para outra pessoa ou para uma IA.

Ferramentas desejadas:

* seta
* linha
* retângulo
* círculo/elipse
* desenho livre
* texto
* highlight
* crop
* blur
* pixelização
* redaction
* números/markers
* desfazer
* refazer
* escolha de espessura
* escolha de cor

---

# 10. Marcadores numerados

Adicionar uma ferramenta específica muito útil para debugging:

**Number Marker**

Ao clicar em regiões diferentes:

```text
①
②
③
④
```

O usuário poderá marcar diferentes pontos da interface e depois dizer para a IA:

```text
1. Este botão não funciona.
2. Este campo deveria estar alinhado.
3. Esta mensagem está sendo cortada.
```

Isso pode tornar o AIOSON Capture particularmente útil para desenvolvimento assistido por IA.

---

# 11. Anotações rápidas

Seria interessante permitir associar pequenas anotações aos frames.

Exemplo:

```text
Frame 03
"Neste momento o modal desaparece."

Frame 07
"Aqui aparece o erro."

Frame 11
"O botão deveria continuar habilitado."
```

Essas informações poderão futuramente ser incluídas pelo **Copy as Prompt**.

---

# 12. Sessions

Introduzir o conceito de:

**Capture Session**

Uma sessão reúne imagens relacionadas ao mesmo problema.

Exemplo:

```text
Session
Bug — Login Modal

capture-001.png
capture-002.png
frame-003.png
frame-004.png
```

Isso permite realizar vários screenshots e gravações antes de enviar tudo para a IA.

Uma sessão poderia possuir:

* nome
* data
* descrição opcional
* screenshots
* gravações
* frames
* anotações
* arquivos selecionados

---

# 13. Quick Session

Não obrigar o usuário a criar uma sessão manualmente.

Ao iniciar uma captura, o sistema pode trabalhar automaticamente com uma sessão temporária.

Algo como:

```text
Quick Capture
```

O usuário só dá um nome se quiser preservar aquela sessão.

---

# 14. Histórico

Criar um histórico recente de capturas.

Exemplo:

```text
Today

19:42 — Screenshot
19:40 — 12 frames
19:32 — Screenshot
19:18 — 7 frames
```

O histórico deve permitir:

* visualizar novamente
* copiar caminhos novamente
* editar
* salvar permanentemente
* excluir
* adicionar a uma sessão

---

# 15. Arquivos temporários

O gerenciamento dos arquivos temporários precisa ser tratado como parte importante do produto.

Sugestão:

```text
/temp/
/sessions/
/saved/
```

Porém a implementação e organização física definitiva devem ser definidas durante o planejamento técnico do projeto.

Capturas temporárias devem possuir política de limpeza automática.

Exemplos configuráveis:

* 1 hora
* 6 horas
* 24 horas
* 3 dias
* 7 dias

Padrão sugerido:

**24 horas.**

---

# 16. Pin / Keep

Um screenshot ou sessão temporária pode ser importante.

Adicionar ação:

**Keep**

ou:

**Pin**

Quando ativada, aquela captura não será removida pela limpeza automática.

Também pode existir:

**Save Permanently**

permitindo mover a captura para um diretório permanente escolhido pelo usuário.

---

# 17. Privacidade

O AIOSON Capture poderá frequentemente registrar:

* código-fonte
* credenciais
* terminais
* mensagens
* informações privadas
* dashboards
* dados de clientes

Portanto:

* processamento local por padrão
* nenhum upload automático
* nenhuma telemetria contendo imagens
* arquivos temporários controlados
* limpeza previsível
* indicar claramente onde os arquivos estão armazenados

Se futuramente houver recursos em nuvem, eles devem ser explicitamente habilitados pelo usuário.

---

# 18. Blur e Redact

Como o aplicativo será usado para compartilhar contexto visual, ferramentas de privacidade devem ser fáceis de acessar.

Adicionar:

**Blur**

e:

**Redact**

Exemplo:

```text
API KEY: ███████████████████
```

Idealmente o usuário consegue ocultar uma região antes de copiar a imagem ou fornecer o arquivo para uma IA.

---

# 19. Atalhos globais

O AIOSON Capture deverá ser extremamente rápido de acessar.

Atalhos devem ser configuráveis.

Conceitualmente:

```text
Capture Region
Capture Window
Capture Screen
Start/Stop Recording
Open History
Open Last Capture
```

Evitar assumir atalhos definitivos durante o briefing porque eles podem entrar em conflito com Windows, ferramentas de screenshot ou outras aplicações.

---

# 20. System Tray

O aplicativo deve poder permanecer discretamente ativo na bandeja do sistema.

Menu rápido:

```text
Capture Region
Capture Window
Capture Screen
Record
History
Open AIOSON Capture
Settings
Exit
```

O objetivo é que o aplicativo fique disponível sem ocupar espaço ou interromper o fluxo de desenvolvimento.

---

# 21. Multi-monitor

Considerar usuários com vários monitores.

O aplicativo deve conseguir:

* identificar monitores
* capturar monitor específico
* selecionar região atravessando telas quando tecnicamente possível
* gravar monitor específico
* deixar claro visualmente qual monitor está sendo capturado

---

# 22. Cursor

Durante gravação, permitir configurar:

```text
Show Cursor: Yes / No
```

Posteriormente também pode existir opção de destacar:

* clique esquerdo
* clique direito
* posição do cursor

Isso pode ajudar bastante a explicar comportamento de interfaces.

---

# 23. Recording Overlay

Enquanto estiver gravando, apresentar um pequeno indicador discreto.

Exemplo:

```text
● REC 00:12 / 00:30
```

Com controles simples:

```text
Stop
Cancel
```

Evitar um overlay grande que atrapalhe justamente aquilo que o usuário está tentando capturar.

---

# 24. Countdown opcional

Permitir:

```text
Start immediately
3 seconds
5 seconds
```

Útil quando o usuário precisa preparar alguma ação antes de iniciar a gravação.

---

# 25. Timeline

Após uma gravação, apresentar uma pequena timeline visual.

Exemplo:

```text
00:00 ─────────────────────────── 00:30

[01][02][03][04][05][06][07][08]
```

Isso torna fácil compreender temporalmente os frames.

---

# 26. Frame inteligente

O comportamento inicial deve continuar simples e previsível:

**aproximadamente 1 frame por segundo.**

Entretanto, preparar conceitualmente o produto para futuramente possuir:

**Smart Frames**

O modo poderia evitar imagens praticamente idênticas.

Exemplo:

O usuário grava durante 20 segundos.

A tela fica parada durante 8 segundos.

Em vez de gerar 8 imagens praticamente iguais, o AIOSON Capture poderia manter somente frames visualmente relevantes.

Isso NÃO precisa fazer parte obrigatoriamente do primeiro MVP.

---

# 27. Change Detection

Outra evolução de Smart Frames:

Capturar prioritariamente quando existir uma mudança significativa na tela.

Exemplo:

```text
00:02 página carregada
00:05 modal aberto
00:07 botão clicado
00:08 erro apareceu
00:12 modal fechado
```

A gravação de 12 segundos poderia resultar em apenas 5 frames realmente úteis.

Essa função é particularmente interessante para fornecer contexto para LLMs sem desperdiçar tokens visuais.

---

# 28. Manual Frame

Durante uma gravação, futuramente permitir um comando:

**Mark Frame**

Ao acioná-lo, aquele momento deve obrigatoriamente ser mantido entre os frames finais.

Isso permitiria ao usuário indicar:

> "Este momento é importante."

---

# 29. Screenshot após captura

Após uma captura simples, evitar obrigatoriamente abrir uma janela grande.

O fluxo padrão deve ser rápido.

Algo parecido com:

```text
Screenshot captured

[Copy]
[Copy Path]
[Edit]
[Keep]
```

Uma pequena interface de confirmação pode desaparecer automaticamente.

---

# 30. Last Capture

Uma ação extremamente útil:

**Copy Last Capture Path**

Permite capturar e imediatamente voltar para o terminal.

Fluxo:

```text
atalho
↓
selecionar região
↓
captura
↓
voltar ao Codex
↓
atalho Copy Last Capture Path
↓
CTRL+V
```

---

# 31. Copy Last Session

Também considerar:

**Copy Current Session Paths**

Isso permite realizar:

```text
Screenshot
Screenshot
Recording
Screenshot
```

e depois copiar todas as imagens relacionadas de uma única vez.

---

# 32. Drag & Drop

Onde o sistema operacional permitir, seria interessante poder arrastar uma captura do histórico para:

* IDE
* explorador
* navegador
* chat
* aplicativo de mensagens

---

# 33. Open in Explorer

Toda captura deve possuir:

**Show in Folder**

para facilitar acesso manual ao arquivo.

---

# 34. Rename

Permitir opcionalmente renomear uma captura.

Exemplo:

```text
login-modal-error.png
```

em vez de somente:

```text
capture-20260808-194342.png
```

---

# 35. Export

Uma sessão poderá futuramente ser exportada.

Possíveis formatos:

```text
Folder
ZIP
Markdown
JSON
```

Exemplo:

```text
bug-login/
  capture-001.png
  capture-002.png
  frame-003.png
  context.md
```

---

# 36. Context.md

Uma função futura muito interessante seria gerar automaticamente:

```text
context.md
```

contendo:

```markdown
# Capture Context

Session: Login modal bug

## Files

1. capture-001.png
2. frame-002.png
3. frame-005.png

## Notes

### 1
Modal inicial.

### 2
Após clicar em login.

### 3
Erro apresentado.
```

Esse arquivo poderia ser entregue junto das imagens para um agente.

---

# 37. AI Context Package

Pensar futuramente em uma ação:

**Create AI Context Package**

Ela poderia reunir:

* imagens selecionadas
* ordem temporal
* timestamps
* notas
* descrição do usuário
* contexto.md

Tudo preparado para uso por um agente.

O diferencial do AIOSON Capture deve ser justamente:

**não apenas capturar a tela, mas preparar contexto visual para IA.**

---

# 38. Integração com AIOSON

O AIOSON Capture deve funcionar perfeitamente de forma independente.

Não tornar o aplicativo dependente do AIOSON Play ou AIOSON Cockpit.

Porém deve ser pensado para futuramente integrar profundamente com:

* AIOSON
* AIOSON Play
* AIOSON Cockpit

Exemplo futuro:

```text
Send to AIOSON
```

O usuário selecionaria uma sessão e ela seria automaticamente entregue ao agente ativo.

---

# 39. Uso independente

O produto também deve ser útil com:

* PowerShell
* Windows Terminal
* CMD
* Git Bash
* WSL
* Codex CLI
* Claude Code
* VS Code
* Cursor
* qualquer IDE
* qualquer ferramenta de IA

O mecanismo baseado em arquivos locais e clipboard é importante justamente para evitar dependência de integração específica.

---

# 40. Experiência desejada

O AIOSON Capture deve transmitir:

* velocidade
* simplicidade
* leveza
* precisão
* modernidade
* foco em produtividade
* foco em desenvolvimento
* foco em IA

Não quero que o produto pareça um editor de imagem completo.

Ele deve ser uma ferramenta que permanece invisível durante a maior parte do tempo e aparece somente quando necessária.

---

# 41. Princípio de UX

A maior parte das ações comuns deve exigir pouquíssimos passos.

### Screenshot → Codex

```text
Capture
↓
Copy Path
↓
Paste
```

### Recording → Codex

```text
Record
↓
Stop
↓
Review Frames
↓
Select
↓
Copy Paths
↓
Paste
```

### Screenshot com anotação

```text
Capture
↓
Edit
↓
Arrow / Text / Marker
↓
Copy Path
↓
Paste
```

---

# 42. MVP

Priorizar inicialmente um MVP muito sólido.

O MVP deve incluir principalmente:

* aplicação desktop
* system tray
* screenshot de região
* screenshot de janela/tela se viável
* captura temporária
* Copy Image
* Copy Path
* gravação de até 30 segundos
* geração de até 30 frames
* modal de revisão
* timeline simples
* seleção de frames
* Select All
* Deselect All
* exclusão de frames
* Copy Selected Paths
* caminhos separados por vírgula
* editor básico
* seta
* retângulo
* desenho
* texto
* marcador numerado
* blur/redact se viável no MVP
* histórico recente
* limpeza dos temporários
* Keep/Pin
* Open Folder
* atalhos configuráveis

---

# 43. Segunda etapa

Após o MVP estar estável:

* Sessions
* notas por frame
* Copy as Prompt
* Copy JSON
* Copy Markdown
* Context.md
* exportação
* Smart Frames
* detecção de mudança
* remoção de frames duplicados
* marcação manual durante gravação
* integração AIOSON
* AI Context Package

---

# 44. Cuidados importantes

Prestar especial atenção a:

* desempenho durante captura
* uso de CPU
* uso de memória
* tamanho dos arquivos
* limpeza de temporários
* comportamento com múltiplos monitores
* escalas diferentes de DPI
* monitores em resoluções diferentes
* coordenadas corretas de regiões capturadas
* segurança do clipboard
* caminhos com espaços
* caracteres especiais nos caminhos
* arquivos ainda em uso
* interrupção inesperada de gravação
* cancelamento
* fechamento abrupto do aplicativo
* permissões do sistema operacional
* conflitos de atalhos globais

---

# 45. Plataforma inicial

Priorizar inicialmente uma excelente experiência no:

**Windows 11**

Mas evitar decisões desnecessárias que impossibilitem suporte futuro a:

* macOS
* Linux

O projeto faz parte do ecossistema AIOSON, que possui forte uso desktop.

---

# 46. Identidade do produto

Nome:

# AIOSON Capture

Conceito:

> Capture visual context for AI.

O produto deve ser percebido como uma ferramenta de captura criada para a era dos agentes de IA.

Não simplesmente:

> ferramenta para tirar screenshot.

Mas:

> ferramenta para transformar acontecimentos visuais da tela em contexto utilizável por agentes de IA.

---

# 47. Diferencial central

A principal pergunta que deve orientar as decisões de produto é:

> Como tornar extremamente simples mostrar para uma IA exatamente o que estou vendo ou o que acabou de acontecer na minha tela?

Toda funcionalidade deve ser avaliada com base nisso.

---

# 48. Orientação para o agente de briefing

Com base neste documento:

1. compreenda profundamente o problema que o produto pretende resolver;
2. identifique requisitos que estejam faltando;
3. identifique fluxos críticos;
4. identifique riscos técnicos;
5. identifique edge cases;
6. diferencie claramente MVP de evoluções futuras;
7. proponha uma experiência extremamente rápida;
8. mantenha o produto leve;
9. preserve o princípio local-first;
10. não transforme o projeto em uma ferramenta excessivamente complexa;
11. considere a integração futura com o ecossistema AIOSON;
12. garanta que ele continue funcionando perfeitamente como aplicativo independente;
13. prepare o projeto para implementação incremental usando Codex;
14. produza o briefing e planejamento necessário antes da implementação.

Evite adicionar funcionalidades apenas por parecerem interessantes.

Priorize tudo aquilo que reduz a distância entre:

**“estou vendo um problema”**

e:

**“o agente de IA está vendo exatamente o problema que eu estou vendo”.**
