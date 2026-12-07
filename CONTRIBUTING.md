# Contribuição e desenvolvimento / Contributing

O ArkhMD é um leitor Markdown desktop da Arkh-Tech, somente leitura. Esta documentação orienta desenvolvimento local; não anuncia abertura do repositório, publicação ou aceitação automática de contribuições. Leia [AGENTS.md](AGENTS.md) antes de modificar o projeto. O padrão contém a versão vigente, as decisões históricas e as regras de entrega incremental.

## Ambiente

- Rust edition 2024, Cargo, rustfmt e Clippy; registrar a toolchain efetivamente utilizada. A versão exata do compilador ainda depende de homologação. Tauri CLI 2.13.0, Node 22.16.0/npm 10.9.2 como referências e Python 3.11+ para ferramentas auxiliares.
- Instalar os pré-requisitos nativos da plataforma conforme a documentação do Tauri 2. Não tratar a validação em Arch/KDE/Wayland como validação de Windows ou macOS.
- Preservar `Cargo.lock` e `package-lock.json`. Não executar `cargo update` ou `npm audit fix` sem autorização. Instalar frontend com `npm ci` quando necessário. Cargo usa `--locked`; o build pode precisar baixar dependências ausentes sem mudar as versões resolvidas.

## Fluxo recomendado

Na raiz do repositório, conferir primeiro `git status --short` e preservar alterações locais. Implementar apenas a etapa autorizada. Priorizar Rust para estado, arquivos, segurança, parsing e persistência; usar HTML/CSS e TypeScript apenas para a apresentação e integração necessárias. Revisar [arquitetura](docs/ARCHITECTURE.md) e [contrato IPC](docs/IPC.md).

```bash
npm ci
bash scripts/validate.sh --no-run
python3 -m unittest discover -s tests -p 'test_*.py'
```

`validate.sh` confere versões locais, rustfmt, TypeScript, build, testes Node, Cargo check/test e Clippy. Não executa todos os testes Python nem benchmarks/stress ignorados; consulte [VALIDATION.md](docs/VALIDATION.md), [PERFORMANCE.md](docs/PERFORMANCE.md) e [STRESS.md](docs/STRESS.md). `--fix-format` modifica fontes Rust explicitamente; não usar se a intenção for apenas conferir. Para teste visual:

```bash
npm run dev:local
npm run desktop:build
```

O segundo comando gera release local sem bundle. Fechar outras instâncias antes de executar. No Linux, respeitar o perfil gráfico salvo; usar o procedimento de recuperação descrito em [LINUX-GRAPHICS.md](docs/LINUX-GRAPHICS.md) se necessário. Para diagnóstico de espaço, `npm run size`; limpeza somente explícita e com app/builds fechados, conforme [DEPENDENCIES.md](docs/DEPENDENCIES.md).

## Revisão e entrega

1. Testar alterações no nível correspondente (Rust, DOM, scripts) e executar a validação integral; distinguir testes executados, falhas, simulações e pendências nativas. Acrescentar regressão quando corrigir defeito.
2. Revisar `git diff --check`, `git diff --stat`, diffs de manifestos e locks. Não modificar arquivos gerados em `dist/`, `target/` ou `gen/` como fontes. Alteração de permissão/IPC exige revisão e autorização específica.
3. Atualizar documentação vigente, CHANGELOG, ROADMAP, README bilíngue e AGENTS.md conforme escopo. Manter padrão externo idêntico a AGENTS.md. Documentar decisões, riscos e limitações. Não inventar resultados nem atualizar versão do produto sem autorização.
4. Gerar patch incremental em cópia da base real, incluindo arquivos novos; verificar `git apply --check`, aplicação e reversão em cópia limpa. Não aplicar documento Markdown como patch. Não forçar conflitos nem descartar trabalho local.
5. Exportar fonte validada com `bash scripts/export-source.sh`, revisar lista e hashes. Arquivar o ZIP anterior antes de gerar outro; excluir backups, credenciais, caches, artefatos, evidências de licença e arquivos privados. A exportação não é auditoria de segredos.

## Segurança, licenças e relato de falhas

Não introduzir scripts no leitor, acesso de rede direto pelo Markdown, permissões amplas ou caminhos arbitrários por IPC. Manter a autorização nativa para recursos. Use fixtures sintéticas e diretório temporário de configuração nos testes. Não compartilhe documentos privados, caminhos pessoais, histórico ou logs sensíveis. Registre cenário, versão, sistema, perfil gráfico, comandos e resultado esperado/obtido. Para vulnerabilidades, encaminhar ao responsável por canal privado acordado, sem divulgar detalhes sensíveis publicamente; a política formal é etapa 09.7.

Código próprio permanece Apache-2.0. Preservar avisos de terceiros e documentar a origem de novos recursos; não adicionar dependências sem autorização. Consulte [LICENSE](LICENSE), [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md), [LICENSES.md](docs/LICENSES.md) e [QUALIFICATION.md](docs/QUALIFICATION.md). Publicação e pacotes de distribuição permanecem fora desta etapa.

## English summary

Read [AGENTS.md](AGENTS.md) and the [current architecture](docs/ARCHITECTURE.md) before changing code. Keep Rust authoritative for file access, parsing, security, application state and persistence; use the trusted TypeScript layer only for presentation and narrow IPC. Preserve the pinned manifests and lockfiles, run `bash scripts/validate.sh --no-run` and the Python tests above, and document native validation separately from simulations. Keep changes incremental, test patch application/reversal, preserve third-party notices and never publish or change dependency versions without maintainer authorization. The project is not yet cleared for public release.

## Integração contínua

Consultar [CI](docs/CI.md) para configurar a versão Rust aprovada e acompanhar as verificações do GitHub Actions. Não presumir aprovação antes da execução dos jobs; manter as verificações nativas e a revisão de distribuição separadas.
