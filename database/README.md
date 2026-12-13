# Banco de dados local

SQLite é a fonte primária de dados do AGENTFLOW (local-first). Migrações
versionadas ficam em `migrations/` e são aplicadas pelo crate `agent-core`
na abertura do banco.

Regras:

- Nunca edite uma migração já publicada; crie a próxima numerada.
- Segredos não ficam no SQLite em texto puro: credenciais vivem no cofre do
  sistema operacional.
- Sincronização remota (fase futura) é seletiva e criptografada; nada é
  sincronizado por padrão.
