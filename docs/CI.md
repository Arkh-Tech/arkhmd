# Integração contínua — etapa 09.6

ArkhMD 0.1.0. Workflows entregues para primeira execução; não constituem homologação nativa, autorização de release ou verificação de configuração remota.

## Ativação no repositório

1. No ambiente de desenvolvimento, registre `rustc --version`, `cargo --version`, `rustfmt --version` e `cargo clippy --version`. Confirme a versão exata do compilador que será usada no CI. A edition 2024 não é uma versão de compilador.
2. No GitHub, em Settings > Secrets and variables > Actions > Variables, crie a variável de repositório `ARKHMD_CI_RUST_TOOLCHAIN` com a versão numérica aprovada `X.Y.Z` (somente os números, sem `rustc`, canal ou sufixo). Não é um segredo. Se estiver ausente ou inválida, os jobs que precisam de Rust falharão com instrução de configuração. A seleção vale somente no runner; não cria `rust-toolchain.toml` nem muda a instalação local.
3. Confira Settings > Actions > General, a política da organização, a permissão para as três Actions oficiais fixadas por SHA e a disponibilidade/cota de runners. Não habilite acesso de escrita nem envio de segredos a forks. Mantenha o repositório privado conforme decisão vigente do responsável.
4. Revise o diff, faça commit e push na branch escolhida. Abra Actions, selecione **ArkhMD validation** e **ArkhMD dependency audit**, confira os logs; use Run workflow quando a definição estiver disponível na branch padrão. O push e o pull request também disparam execução.

## Fluxo de validação

| Job | Runner hospedado | Verificações |
| --- | --- | --- |
| Validate (ubuntu-24.04) | Ubuntu x64 | npm ci, validate.sh, suíte Python, inventário |
| Validate (windows-2025) | Windows x64 | npm ci, validate.sh em Git Bash |
| Validate (macos-15) | macOS ARM64 | npm ci, validate.sh em Bash |
| RustSec audit | Ubuntu x64 | cargo-audit 0.23.0, Cargo.lock completo |
| npm audit | Ubuntu x64 | auditoria do package-lock.json incluindo dev |

A matriz executa em paralelo, sem cancelar outras plataformas se uma falhar. `validate.sh --no-run` verifica versões dos módulos locais, rustfmt sem correção, TypeScript, build frontend, testes Node, Cargo check (all-targets), testes Rust regulares e Clippy (all-targets, warnings como erros), usando `--locked --features custom-protocol` nas operações Cargo. Não lança a janela. Os testes Python são executados no Linux devido à cobertura de /proc, symlinks, registro desktop e ferramentas GNU. A validação local continua disponível pelo mesmo script; CI não usa `--fix-format`.

Linux instala pré-requisitos nativos Tauri 2 no runner descartável via apt. Windows/macOS dependem dos SDKs e toolchains nativos das imagens hospedadas; confirmar WebView2/MSVC e Xcode no primeiro run. A lista de plataformas não é a lista de plataformas homologadas. Labels fixam a família de imagem, não uma imagem imutável; Python 3.13 permite revisão de patch e sua versão é registrada. Node usa 22.16.0 (npm 10.9.2 de referência); o Rust numérico escolhido pelo responsável é instalado via rustup com rustfmt e Clippy.

Não há cache compartilhado de dependências/builds nesta etapa, nem instaladores ou uploads de binários. Para limitar disco nos runners, desabilitar compilação incremental e informações de debug dos perfis dev/test apenas via ambiente do job; não altera manifestos, release local, debug assertions ou política de segurança. Ainda pode haver falta de espaço ou timeout. Jobs têm timeout e cancelam execuções superadas da mesma referência. Push em branch com PR aberto pode executar os dois eventos; workflows em repositórios privados consomem a cota de Actions e podem gerar custos conforme plano, runner e orçamento da organização. Verifique Usage e Billing antes de habilitar. Não há garantia de duração ou custo.

## Auditoria contínua

Executa em push de branch, pull request, manualmente e às segundas-feiras às 07:23 UTC (04:23 em São Paulo, UTC-3), na branch padrão para o agendamento. GitHub pode atrasar ou deixar de executar agendamentos; não substitui auditoria local antes da release. RustSec e npm são jobs independentes para uma falha não ocultar o outro resultado.

`cargo install cargo-audit --version '=0.23.0' --locked` instala ferramenta externa no runner, não uma dependência do ArkhMD. `cargo audit --file src-tauri/Cargo.lock` baixa a base de avisos vigente. `npm run audit:npm` consulta o registro npm usando o lockfile, sem instalar módulos nem executar scripts. Os scanners consultam serviços externos e enviam metadados conforme suas implementações. Falhas de rede/ferramentas e vulnerabilidades falham o job; não usar `continue-on-error`, `--ignore` ou correção automática. Avisos de manutenção permanecem visíveis conforme a política padrão do cargo-audit; zero vulnerabilidades reportadas não significa ausência absoluta de riscos. Revisar também dependências nativas e ferramentas CI.

## Segurança e manutenção

- Permissões explícitas `contents: read`, checkout sem persistir credenciais, runners hospedados descartáveis, nenhuma chave de assinatura ou token de publicação fornecido pelo workflow. Não usar `pull_request_target` para executar código de PR. Código em PR e dependências ainda são código não confiável; revisar antes de executar e respeitar as aprovações do GitHub.
- Actions oficiais fixadas em commits completos: [checkout v7.0.1](https://github.com/actions/checkout/commit/3d3c42e5aac5ba805825da76410c181273ba90b1), [setup-node v7.2.0](https://github.com/actions/setup-node/commit/8fccf151e3ba8038c300f83b40c8fd1e94f9c5ce), [setup-python v7.1.0](https://github.com/actions/setup-python/commit/6d4fd22b20465ccc0f7354476588e8df7c9ca0e0). Revisar origem, avisos e SHA antes de qualquer atualização. Fixar SHA não garante segurança do código ou de downloads internos.
- `npm ci --ignore-scripts --no-audit --no-fund` instala versões travadas para validação; o build explícito continua executando código das ferramentas. Nenhum `cargo update`, `npm audit fix`, mudança de pins ou publicação automática. A última etapa de cada job confere alterações nos dois manifestos e lockfiles rastreados com `git diff --exit-code HEAD`, mesmo se etapa anterior falhar. O inventário Linux verifica consistência e registra SHA-256, sem fixar hashes históricos como regra de CI para futuras alterações autorizadas.
- Após a primeira execução bem-sucedida, configurar manualmente as verificações obrigatórias em Settings > Rules (ou Branches), conforme plano e política do repositório: os três `Validate (...)`, `RustSec audit` e `npm audit`. Não foram criadas regras de proteção nem feita alteração remota. Não ignorar jobs falhos; corrigir incrementalmente ou documentar a indisponibilidade antes de avançar.

## O que permanece manual

Validação da WebView, diálogos, atalhos, clipboard, consentimentos, rede controlada, associações, instância única, regressões pós-09.1.1, benchmarks e cinco testes stress ignorados (roteiros em [VALIDATION.md](VALIDATION.md), [STRESS.md](STRESS.md), [PERFORMANCE.md](PERFORMANCE.md) e [QUALIFICATION.md](QUALIFICATION.md)). Linux CI é Ubuntu, não Arch/KDE. Windows e macOS CI não provam funcionamento em todas as versões/arquiteturas, nem iniciam a aplicação. A etapa 10 continua responsável pela homologação e pacotes. Não publicar automaticamente.

Referências: [GitHub workflow syntax](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax), [runner images](https://docs.github.com/en/actions/reference/runners/github-hosted-runners), [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/), [RustSec cargo-audit](https://github.com/rustsec/rustsec/tree/cargo-audit/v0.23.0/cargo-audit).
