<!-- AIOSON:BEGIN -->
Before anything else, read `.aioson/gateway/agents.kernel.md` and follow it: it holds this project's AIOSON instructions.
<!-- AIOSON:END -->

<!-- AIOSON-PLAY-CONTRACT:START (gerado pelo AIOSON Play — não edite entre os marcadores) -->
## AIOSON Play integration

Este app roda **dentro do AIOSON Play**: o Play inicia o processo, escolhe a porta, injeta as variáveis e mostra a tela num webview. Não é um servidor standalone.

Antes de mexer em porta, login, `manifest.json`, variáveis, dados externos ou API, leia `.aioson/docs/integrations/ai-app-integration.md`: arquivos obrigatórios (§4), variáveis injetadas (§5), login e erros do Auth (§6) e o checklist "pronto pra Play" (§8).

Regras invioláveis:
1. Porta só por `process.env.PORT` (split-stack: também `BACKEND_PORT`). Nunca fixa.
2. Tela de login própria, mas pelo `@aioson/auth-sdk` (`createAuthClient` + `AuthProvider`). Nunca `fetch('/api/auth/*')`, token guardado por fora nem tela para configurar o Auth: o Play injeta `VITE_AIOSON_AUTH_URL` e `VITE_AIOSON_AUTH_BINDING_ID`.
3. Nunca chame `https://aioson.com` do navegador; passe pelo backend.
4. Só as variáveis que o Play injeta (§5 do guia). Nunca invente outra.
5. `manifest.json` é a fonte da verdade: mude-o primeiro (runtime, portas, `processes`, `requires_services`, `auth.permissions[]`).
6. Dados externos: slots em `app-config.yaml` (`data_bindings`), executados por `POST http://localhost:5180/api/mcp/execute`.
7. Com API HTTP, exponha `GET /api/aioson-play` listando só rotas que existem.

Preview rodando: `.aioson/preview.json` diz `running`, `url` e `port`. Leia sob demanda.
<!-- AIOSON-PLAY-CONTRACT:END -->
