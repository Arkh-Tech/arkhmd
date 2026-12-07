# ArkhMD — Revisão integrada 08.8 (V56)

Data: 2026-12-07. Produto 0.1.0, não publicado. Revisão da implementação da etapa 08; não é certificação de segurança ou autorização de release. A etapa 09 depende de autorização do responsável.

## Evidências e pendências

| Área | Evidência disponível | Ainda necessário |
|---|---|---|
| 08.1–08.2 | Benchmarks release V49/V50, saída em bytes e spans preservados | Repetição pareada se necessário; equivalência integral e suíte comum |
| 08.3 | Benchmark sessão V51, orçamento final zero; stress V55 | Homologação de abertura/alternância/fechamento real |
| 08.4 | 90 → 10 consultas no ensaio Chromium isolado; coletas V52 e V55 | Rolagem, foco, cópia, visibilidade e modais em WebKitGTK |
| 08.5 | 24 comandos declarados, testes estáticos e captura de fixture | Testes nativos de CSP, sandbox, navegação e IPC |
| 08.6 | Código, fixtures e verificações estáticas | Consentimentos, imagens estáticas/animadas, caminhos e rede controlada |
| 08.7 | 5/5 stress release, 88 filtrados, limites e ciclos Rust aprovados | Suíte comum, testes de fronteira desktop, série de cinco ciclos PSS |
| 08.8 | Consolidação, TypeScript 5.8.3, 108 Node e 18 Python | Validação nativa integral, aprovação formal antes de publicar |

Fontes: capturas recebidas do responsável e código V55 reconstruído da exportação V53 com patches 08.6/08.7; não é exportação pós-rustfmt. Não registrar aprovações ausentes. Dados brutos e ressalvas em [PERFORMANCE.md](PERFORMANCE.md) e [STRESS.md](STRESS.md). Nenhuma mudança de runtime nesta revisão.

## Validação final no Arch

1. Registrar versão/commit, toolchain, ambiente KDE/Wayland, versão WebKitGTK e perfil gráfico efetivo. Fechar todas as instâncias. Não usar documentos privados ou configurações reais em testes destrutivos; usar diretório temporário conforme STRESS.md. Preservar lockfiles.
2. Executar na raiz, verificando o código de saída de cada comando:

```bash
bash scripts/validate.sh --fix-format --no-run
python3 -m unittest discover -s tests -p 'test_*.py'
cargo test --manifest-path src-tauri/Cargo.toml --locked --release \
  --features custom-protocol --lib stress -- --ignored --nocapture --test-threads=1
npm run desktop:build
```

3. Conferir `git diff --check` e mudanças locais após formatação. Confirmar que Cargo.lock e package-lock.json não foram alterados inadvertidamente. Se uma etapa falhar, não registrar as posteriores como aprovadas; corrigir sem ampliar limites ou permissões.
4. Repetir os testes integrados de preferências, histórico, recarga e restauração descritos em [VALIDATION.md](VALIDATION.md). Testar quatro temas, pesquisa, cópia, zoom, sumário, foco, diálogos, arquivos locais, instância única, abertura pelo Dolphin, perfil DMA-BUF e recuperação gráfica.
5. Executar fixtures e roteiro de [SECURITY.md](SECURITY.md) e [STRESS.md](STRESS.md): consentimento negado/permitido, navegação cancelada, recursos bloqueados, entradas válidas/inválidas, limite de 64 documentos e recuperação após recusa. Não conceder rede à fixture offline. Testes remotos apenas em infraestrutura controlada e com autorização; não relaxar proteções para realizá-los.
6. Se possível, executar cinco ciclos desktop com mesma instância, os seis fixtures e configuração temporária; capturar PSS/CPU inicial e após cada ciclo. Manter perfil, foco, tema, zoom e dimensões constantes e aguardar estabilização. Uma coleta final não comprova tendência; orçamento lógico zero não implica RSS/PSS zero. Registrar observações e falhas, sem impor metas exploratórias como requisito.

## Riscos residuais e critérios de distribuição

- **Arquivos:** verificações de identidade/metadata reduzem, mas não eliminam corridas TOCTOU, substituição de ancestrais, montagens ou bloqueio por FIFO em corrida. Hardlinks Windows não cobertos integralmente.
- **Imagens:** filtros estruturais não substituem decodificação, verificação de metadados descomprimidos ou proteção contra falhas de decoder; animações e certos estáticos incomuns recusados.
- **Rede:** SSRF residual em roteamento não convencional; DNS/TLS/redirect/timeout e consentimento efetivo exigem testes controlados. Não presumir proteção absoluta.
- **Processamento:** casos testados não saturam o limite de 16 MiB de HTML; não há garantia rígida de latência ou cobertura de todas as entradas patológicas. Medições de CPU/PSS e inicialização não constituem comparações pareadas completas.
- **IPC/isolamento:** configuração estática e fixtures não equivalem a pentest ou garantia contra código privilegiado comprometido. Manter 24 comandos específicos, CSP e sandbox scriptless.
- **Dependências e licenças:** auditoria das versões resolvidas e transitivas, inventário de licenças/avisos e CI na etapa 09. Não atualizar dependências automaticamente; registrar achados e obter autorização para correções.
- **Plataformas:** homologação Linux integral e Windows/macOS, empacotamento, associações, assinatura e distribuição na etapa 10 conforme planejamento e autorização. Bundle permanece desativado; não declarar release pronto.

A etapa 08 pode ser encerrada como implementação revisada, com pendências rastreadas. Antes de distribuir, exigir validação integral registrada, auditoria de dependências e licenças, testes nativos por plataforma suportada e revisão/aceitação explícita dos riscos restantes. Falhas de segurança ou estabilidade impeditivas devem ser corrigidas antes da publicação. A autorização de continuar para a etapa 09 não equivale à autorização de publicar.

## Continuidade 09.1

Inventário, auditorias locais e resolução 09.1.1/V58 registrados em [DEPENDENCIES.md](DEPENDENCIES.md). Em 2026-12-07, as auditorias posteriores às correções não reportaram vulnerabilidades; permanecem cinco avisos Rust de manutenção. Confirmar validação integral, stress, benchmark e regressões de segurança após a alteração de Ammonia, Pulldown-cmark e serde_json. Avaliar avisos residuais, dependências nativas e licenças; homologação por plataforma continua requisito de distribuição. A evidência V55/V56 não comprova o comportamento com as novas versões.

## Continuidade 09.2

Índice preliminar e coletor de evidências disponíveis em [LICENSES.md](LICENSES.md). Coleta real recebida e triada: 496 registros, 862 arquivos conferidos, 34 pacotes sem candidatos. Complementar lacunas, revisar licenças e avisos de gramáticas Syntect, helpers JS, recursos e bibliotecas nativas, e incluir os textos exigidos nos artefatos finais continuam critérios de distribuição. Não homologar automaticamente nem publicar.

## Continuidade 09.3

Referência de arquitetura vigente em [ARCHITECTURE.md](ARCHITECTURE.md), contrato dos 24 comandos em [IPC.md](IPC.md) e fluxo de contribuição em [CONTRIBUTING.md](../CONTRIBUTING.md). A revisão documental não modifica nem homologa o runtime. Validação Rust pós-atualização 09.1.1 e revisão de licenças por artefato continuam pendentes.

## Continuidade 09.4

Manuais [PT-BR](USER-GUIDE.pt-BR.md) e [EN](USER-GUIDE.en.md), com interface atual em português e limites de compatibilidade explícitos. Abrir cada arquivo no ArkhMD, verificar sumário, âncora, pesquisa, cópia do bloco Rust, alertas, detalhes e quatro temas; nenhuma imagem ou rede necessária. Conferir rótulos, atalhos e comportamento de preferências na janela nativa. Documentação não substitui homologação, não traduz a interface e não autoriza distribuição. Pendências de 09.1.1 e 09.2 preservadas.

## Continuidade 09.5

READMEs bilíngues atualizados para apresentação do produto, com ícone vigente, badges locais, recursos e limitações reais, histórico V61 arquivado e captura nativa histórica 08.5 identificada. Galeria atual dos quatro temas pendente conforme [roteiro de mídia](media/README.md). Revisar apresentação e imagens antes de distribuir. Não presumir homologação Rust pós-09.1.1, revisão jurídica final, publicação ou compatibilidade Windows/macOS.

## Continuidade 09.6

Workflows de [CI](CI.md) entregues para Ubuntu, Windows e macOS; RustSec e npm separados, com agendamento semanal na branch padrão. Configurar versão exata de Rust aprovada pelo responsável e validar os cinco jobs antes de considerar CI operacional. Sem evidência de execução hospedada nesta entrega. CI headless não substitui homologação desktop, benchmark/stress ignorados, testes de rede controlada ou revisão de licenças por artefato. Manter pendências anteriores e bundle inativo.
