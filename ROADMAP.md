# Roadmap — ArkhMD

| Etapa | Escopo | Estado |
|---|---|---|
| 01 | Estrutura inicial, dependências, janela, interface demonstrativa, padrão de desenvolvimento | Inicialização no Arch confirmada por captura; demais verificações pendentes |
| 02 | Conversão Markdown, HTML seguro, sanitização, tabelas, listas e testes de segurança | Código entregue; homologação pendente |
| 03 | Interface de leitura, toolbar, sumário responsivo, quatro temas e ícone existente | Código entregue; homologação pendente |
| 03.1 | Correção do empacotamento da API JS e diagnóstico | Renderização do exemplo confirmada por captura |
| 03.2 | Inicialização debug com recursos incorporados | Mais de cinco ciclos debug local confirmados no Arch; release repetido e causa raiz pendentes |
| 04.1 | Arquivos: seleção explícita, Ctrl+O/Cmd+O, drag and drop HTML, validação UTF-8 e identificação | Código entregue; homologação nativa pendente |
| 04.1.1 | Corrigir Ctrl+O e arraste nativo; impedir navegação para arquivo bruto | Botão Abrir confirmado; correção entregue, validar |
| 04.1.2 | Diagnóstico do arraste pela janela nativa | Entregue; validar |
| 04.1.3 | Seletor oficial e atalho nativo da janela | Ctrl+O e arraste confirmados pelo responsável no Arch; demais verificações pendentes |
| 04.2.1 | Âncoras internas, IDs de títulos em Rust | Build e âncoras confirmados após hotfix no Arch |
| 04.2.2a | Validação de destinos externos e catálogo local copiável | Entregue; validar |
| 04.2.2b | Abertura de links no navegador padrão via Opener oficial e confirmação nativa | Funcionamento confirmado pelo responsável no Arch |
| 04.2.2c | Confirmação por ativação do link, sem barra fixa | Funcionamento confirmado pelo responsável no Arch |
| 04.2.3 | Imagens locais raster, autorização por documento, escopo de pasta | Funcionamento confirmado pelo responsável no Arch |
| 04.2.4 | Imagens remotas HTTPS raster, consentimento, DNS e limites | Funcionamento confirmado pelo responsável no Arch; auditoria de rede e SVG pendentes |
| 04.3.1 | Abertura por argumento do processo e registro opcional Linux | Funcionamento confirmado pelo responsável no Arch |
| 04.3.1a | Tema na barra inferior, modal Sobre e ícone | Layout e modal aprovados pelo responsável; ícone refinado em 04.3.1b |
| 04.3.1b | Ícone de documento verde com símbolo Markdown (M e seta) | Ícone aprovado; menu e barra de título confirmados no KDE após hotfix; demais verificações pendentes |
| 04.3.2a | Instância única Rust, encaminhamento de argumento e identificação GTK | Instância única confirmada no Arch |
| 04.3.2a.1 | Alias oculto de compatibilidade KDE/Wayland | Ícone da barra de título confirmado pelo responsável no Arch |
| 04.3.2b | Integração nativa nas demais plataformas, incluindo Finder/Launch Services | Checklist de regressão confirmado pelo responsável no Arch; homologação Windows/macOS pendente |
| 04.3.2c | Associação de arquivos nos futuros pacotes | Funcionamento confirmado pelo responsável no Arch; validação de pacotes e associações reais na etapa 10 |
| 05.1 | Pesquisa literal no documento, Ctrl+F/Cmd+F, destaques e navegação | Checklist aprovado pelo responsável no Arch; demais plataformas pendentes |
| 05.1.1 | Alternar barra de pesquisa pelo botão e atalho nativo | Funcionamento confirmado pelo responsável no Arch |
| 05.2 | Zoom e tamanho de texto | Atalhos nativos confirmados pelo responsável no Arch; demais plataformas pendentes |
| 05.3a | Sessão Rust, identidade, snapshots e alternância pela abertura existente | Aprovada pelo responsável no Arch; demais plataformas pendentes |
| 05.3b | Painel de documentos, sumários expansíveis e fechamento | Aprovada pelo responsável no Arch; demais plataformas pendentes |
| 05.3b.1 | Alinhamento da barra de rolagem do painel | Aprovada pelo responsável no Arch |
| 05.3c | Posição de leitura e pesquisa independente por documento | Funcionamento confirmado pelo responsável no Arch com contorno gráfico; causa raiz WebKitGTK pendente |
| 05.3c.1 | Perfis opcionais de compatibilidade gráfica Linux | Funcionamento confirmado pelo responsável no Arch; demais plataformas não abrangidas |
| 05.4 | Seleção e cópia de blocos de código | Funcionamento confirmado pelo responsável no Arch; demais plataformas pendentes |
| 05.5 | Usabilidade, foco, acessibilidade e desativação do inspetor | Entregue; homologação nativa pendente |
| 06 | Renderização avançada | Implementada; avanço autorizado, checklist final não registrado |
| 06.1 | Realce sintático em Rust (Syntect) | Resolução Cargo presente na exportação V36; avanço autorizado; checklist nativo integral não registrado |
| 06.2 | Identificação visual de linguagens | Rótulos confirmados pelo responsável; cópia corrigida em 06.2.1 |
| 06.2.1 | Compatibilidade do botão Copiar | Funcionamento confirmado pelo responsável no Arch |
| 06.3 | Alertas Markdown no padrão GitHub | Funcionamento confirmado pelo responsável após patch corrigido |
| 06.4 | Refinamento de tabelas, listas e HTML permitido | Funcionamento confirmado pelo responsável no Arch |
| 06.5 | Revisão de compatibilidade, segurança e temas | Entregue para homologação; auditoria integral nas etapas 08/09 |
| 06.5.1 | Correção de delimitadores raw string em teste Rust | Entregue; responsável autorizou avanço |
| 07 | Recentes, preferências, recarregamento e sessão | Implementada; homologação integrada pendente |
| 07.1 | Base de configurações locais em Rust | Compilação confirmada pelo responsável; checklist integral pendente |
| 07.2 | Interface de configurações | Funcionamento confirmado pelo responsável no Arch Linux |
| 07.3 | Aplicação e persistência de tema/zoom | Funcionamento confirmado no Arch Linux |
| 07.4 | Compatibilidade gráfica Linux | Avanço autorizado pelo responsável; checklist integral não registrado |
| 07.5 | Documentos recentes | Avanço autorizado após hotfix 07.5.1; checklist integral não registrado |
| 07.6a | Detecção de mudanças externas e recarga manual | Funcionamento confirmado pelo responsável no Arch |
| 07.6b | Recarga automática opcional com política de recursos | Avanço autorizado; checklist integral não registrado |
| 07.7 | Restauração opcional de sessão | Implementada; homologação nativa pendente |
| 07.8 | Revisão e homologação | Revisão e correção de retry entregues; homologação nativa pendente |
| 08 | Segurança, desempenho, documentos grandes e regressões | Implementação e revisão concluídas; homologação integral pendente |
| 08.1 | Diagnóstico e linha de base | Benchmark release e repouso inicial recebidos; demais cenários pendentes |
| 08.2 | Renderer Markdown e Syntect | Iterador e cache de regras entregues; benchmark V50 favorável; homologação integral pendente |
| 08.3 | Memória e gerenciamento de documentos | Benchmark de sessão V51 aprovado; cinco cenários desktop V52 recebidos; homologação integral pendente |
| 08.4 | WebView e controladores visuais | Agendamento de overlay e polling ativo/visível entregues; medições V52 favoráveis; homologação integral pendente |
| 08.5 | Segurança HTML, CSS e IPC | Fixture visual e cancelamento de link confirmados por captura; auditoria nativa integral pendente |
| 08.6 | Segurança de arquivos e imagens | Reforço de metadados, raster estático e política remota entregue; testes Rust e homologação pendentes |
| 08.7 | Documentos grandes e extremos | 5/5 stress Rust aprovados no Arch; duas coletas desktop recebidas; série de cinco ciclos e demais testes nativos pendentes |
| 08.8 | Revisão e homologação | Evidências consolidadas em V56; validação integral e riscos residuais registrados em docs/QUALIFICATION.md |
| 09 | Documentação, licenças, CI e auditoria | Iniciada |
| 09.1 | Inventário e auditoria de dependências | Inventário e auditorias locais recebidos; revisão de dependências do SO pendente |
| 09.1.1 | Atualização controlada de segurança | Três versões corrigidas confirmadas no ZIP; nenhuma vulnerabilidade reportada nas novas auditorias; cinco avisos de manutenção; validação pós-atualização pendente |
| 09.2 | Licenças e atribuições de terceiros | Coleta real e triagem concluídas; 34 lacunas e revisão de distribuição pendentes |
| 09.3 | Documentação técnica | Referência vigente, contrato IPC e contribuição entregues |
| 09.4 | Manual do usuário PT-BR/EN | Manuais entregues; revisão de leitura nativa pendente |
| 09.5 | README e apresentação | READMEs bilíngues, identidade e captura histórica entregues; galeria nativa atual pendente |
| 09.6 | Automação de testes e CI | Workflows entregues; configurar toolchain e confirmar primeira execução hospedada |
| 09.7 | Privacidade e segurança | Planejada |
| 09.8 | Preparação para distribuição | Planejada |
| 10 | Homologação Linux/Windows/macOS, empacotamento e primeira release | Planejada |

Painel de documentos substitui abas horizontais na etapa 05.3 (planejamento V2). Pós-MVP: impressão, PDF, Mermaid e matemática, somente mediante autorização. A execução do exemplo foi confirmada no Arch Linux; abertura nativa e imagens confirmadas pelo responsável no Arch; integração OS pendente de homologação. Edição fora do escopo.
