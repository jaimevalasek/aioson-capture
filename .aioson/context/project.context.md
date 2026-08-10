---
project_name: "Aioson Capture"
project_type: "desktop_app"
profile: "developer"
framework: "Rust"
framework_installed: false
classification: "SMALL"
interaction_language: "pt-BR"
conversation_language: "pt-BR"
design_skill: "interface-design"
test_runner: "cargo test"
auto_handoff: true
web3_enabled: false
aioson_version: "1.47.0"
generated_at: "2026-08-08T20:00:30.9515608-03:00"
---

# Project Context

## Produto
- Aplicativo desktop instalável para desenvolvedores que trabalham com terminais e LLMs.
- Captura screenshots ou sessões curtas em vídeo, seleciona frames representativos e disponibiliza caminhos locais prontos para colar como contexto.
- Deve equilibrar qualidade e efetividade: completo no essencial, simples de usar, clean e sem complexidade ornamental.

## Stack
- Núcleo e integrações nativas: Rust.
- Casca desktop: decisão pendente do briefing; não presumir Tauri ou outro framework antes da análise do plano.
- Banco de dados: nenhum no escopo inicial.
- Autenticação: nenhuma no escopo inicial.
- UI/UX: `interface-design`, com baixa fricção operacional e hierarquia visual limpa.

## Integrações locais
- Captura de tela e vídeo: APIs nativas do sistema operacional por uma abstração Rust.
- Armazenamento: arquivos locais e temporários com ciclo de vida controlado.
- Clipboard: cópia de caminhos absolutos e seguros para uso em terminais.
- Serviços externos: nenhum confirmado.

## Instalação
- O toolchain Rust/Cargo está disponível localmente.
- A estrutura do aplicativo ainda não foi criada; o bootstrap dependerá da casca desktop aprovada no fluxo de produto e planejamento.

## Notas
- Fonte bruta principal: `plans/plano.md`.
- O produto desejado é standalone e instalável no sistema operacional. O bloco gerado de integração com o AIOSON Play permanece intocado; a fronteira de distribuição deve ser formalizada antes da implementação.
- A matriz de sistemas operacionais ainda precisa ser decidida; o workspace atual está em Windows.
- O escopo de vídeo inclui extrair bons frames para contexto, não criar um editor de vídeo completo.

## Convenções
- Idioma dos artefatos: pt-BR.
- Idioma dos comentários de código: pt-BR.
- Rust: `snake_case` para módulos, funções e variáveis; `PascalCase` para tipos e traits.
- Dados locais e temporários devem ter política explícita de retenção e limpeza.
